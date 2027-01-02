//! Brute Force playable demo: run around as one of the squad, driven by the game's own
//! locomotion animations, root motion and sounds (read straight from Brute Force/data/*.tgz).
//!
//!   cargo run --bin bf_play
//!   cargo run --bin bf_play -- --test    the test map (every weapon and pickup, instant kill,
//!                                        the controls panel; see play_testmap.rs)
//!
//! Keyboard / mouse (no gamepad for now)
//!   WASD        move (camera-relative)
//!   Shift       sprint
//!   Ctrl        walk
//!   Space       jump
//!   C           dodge roll / sidestep
//!   Z           crouch / stand (kneel standing still, crouch walk on the move)
//!   Right mouse aim: upper body turns to the camera direction, legs keep running;
//!               backpedal when moving away
//!   Mouse       look (click to capture; Esc opens the pause menu, which frees it)
//!   Left mouse  fire (hold)
//!   Q           switch weapon
//!   R           reload early (the demo's own: the game reloads only by itself, see play_ammo.rs)
//!   G           use the item in the item box (grenade: hold to charge, release to throw;
//!               Roller / Sentry: set down at the press)
//!   Tab         the game's B: tap for the next item; hold 0.25 s for the item list (the game
//!               pauses; W/D or the wheel up the next item, S/A or the wheel down the previous)
//!   B           the game's Black: the Medkit shortcut (play_itembox.rs)
//!   E (hold)    use (a gate's wall panel)
//!   M           next ground surface (footstep / landing sounds)
//!   Backspace   twice, leave a test session for the menu (not in a campaign mission or a match);
//!               in a match, the score board (play_score_board.rs)
//!   1-4         Brutus / Flint / Hawk / Tex
//!   V           the special skill on / off (the game's White button; play_skills.rs)
//!   Backspace / I   in a mission, the objectives menu (the game's BACK; play_objectives.rs)
//!   Esc         the pause menu (the game's START; play_pause_menu.rs)
//!
//! Movement is root motion: each frame the character moves by exactly what the playing clip's
//! root channel moves. Clips are looked up by their real names (animation names are hashes of
//! the motion-sequence script names, e.g. "Sc_w1_run"); jumps follow the game's MOTION chain
//! crouch -> launch -> fall (loop) -> land. Sounds: footsteps are triggered when a foot plants
//! (from the animated pose) and use the character's footstep type on the current surface (their
//! volume, place and pitch are FUN_00119020's: play_liquids.rs `step`); the
//! jump grunt comes from the character's movement-sounds; landing / dodge use the surface's
//! jump-land / slide sets.
//!
//! Weapons: each character carries their two starting weapons from the game's inventory
//! (objecttypes), modelled from the level's weapon archetypes. The held one is joined to the
//! hand by hardpoints (see bf::weapon), the other is stowed on its slot's back / hip hardpoint. Firing uses the weapon's rate and fire sounds; the spine twists so the muzzle (not
//! the chest) lines up with the crosshair, and shots fly from the muzzle to what the crosshair
//! is on (ground or pillars).

// A release build (no debug assertions: the zip a player downloads, #765) is a Windows program with
// no console window; its output goes to a log file (play_release.rs `start_log`). A debug build,
// `cargo run`'s, keeps the console.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::HashMap;
use std::sync::Arc;

use bevy::{
    app::{MainScheduleOrder, PostStartup, PreStartup},
    ecs::schedule::ScheduleLabel,
    audio::{AudioPlayer, AudioSource, PlaybackSettings},
    input::gamepad::GamepadSettings,
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    math::Affine2,
    prelude::*,
    pbr::NotShadowCaster,
    render::mesh::skinning::SkinnedMeshInverseBindposes,
    window::{CursorGrabMode, PrimaryWindow},
};
use bf_viewer::bf::character::{Character, Game, LIQUID_SHOT};
use bf_viewer::bf::locomotion::{self, Locomotion};
use bf_viewer::bf::personality;
use bf_viewer::bf::weapon::{self, Hardpoint, WeaponDef, WeaponModel};
use bf_viewer::scene::{spawn_model, spawn_static, ModelAssets};
use bf_viewer::bf::level::Level;
use settings::Settings;

/// The squad's four by squad slot (`Player::character`): the names their motion sets, their
/// types (common's objecttypes) and the name-keyed `Game::character_*` tables go by; then OTHER's.
const CHARACTERS: [&str; 5] = ["brutus", "flint", "hawk", "tex", ""];
/// BF_CHARACTER: the character the player starts as, a squad slot: a name from CHARACTERS
/// ("brutus", "flint", "hawk", "tex"; any case) or its number (0-3, the numbers the docs' recipes
/// use); Tex when unset. Before #330 only the number parsed, so a name silently gave Tex.
fn start_character(chosen: Option<usize>) -> usize {
    // (the front end's join page picks the slot; BF_CHARACTER still wins, as a test hook: #420)
    let default = chosen.map_or(3, |c| c % SQUAD);
    let Ok(v) = std::env::var("BF_CHARACTER") else { return default };
    let v = v.trim().to_lowercase();
    match CHARACTERS[..SQUAD].iter().position(|c| *c == v) {
        Some(slot) => slot,
        None => v.parse::<usize>().map_or_else(|_| {
            eprintln!("BF_CHARACTER={v:?} is neither a squad name nor a number: Tex");
            default
        }, |n| n % SQUAD),
    }
}

/// How many of CHARACTERS are the squad: the slots control passes between.
const SQUAD: usize = 4;
/// The CHARACTERS index of a character of any other type: a test map NPC's slot (#128), and the
/// data slot (`Player::data_slot`) of any character whose type isn't one of the squad's four (a
/// test map squad member of another type, #302), whose own data is its type's (`Player::kind`:
/// its model, HP, weapons, flesh, decals, and its damage, play_damage.rs). Its name is empty:
/// what's still looked up by the squad's names (chatter, skills, the scope and camera) finds
/// nothing there, so it says nothing and has no skill.
const OTHER: usize = 4;
/// The crossfade between two gait or action clips (s): the demo's (the game's MOTION
/// `transition`s aren't read here); a change between the carried and the ready set takes the
/// ready times instead (`ready_times`, #140).
const FADE: f32 = 0.2;
/// The ready times (in-time, out-time; s) of a character whose type has no motion set loaded
/// (every type in the data names one): the demo's raise before #140 (0.2 s, fitted to the takes'
/// input-to-log times, which hold the rig's delay and the log's lateness: todo/140 answer §2) and
/// the crossfade.
const READY_FALLBACK: (f32, f32) = (0.2, FADE);

/// `p`'s ready times (in-time, out-time; s), `l` its loaded character: its motion set's
/// `pc-transition-ready` while a human player controls it, else its `npc-transition-ready`
/// (FUN_0010fce0 for the raise: 4.0 + type+0x230 or +0x238; FUN_0011a440 by FUN_00112800 for the
/// ready pose's blend). The squad's: pc 0.1 / 0.2, npc 0.2 / 0.2 (Brutus 0.3 / 0.2); e40's
/// Shrikes pc 0.01 / 0.2, npc 0.4 / 0.3.
fn ready_times(p: &Player, l: &Loaded) -> (f32, f32) {
    if p.controlled { l.ready_pc } else { l.ready_npc }
}

/// Raise the gun before a first shot (FUN_00123ea0 with the ready timer out): FUN_00123f60 starts
/// the timer at 4 + the in-time (FUN_0010fce0) and the fire command (CT_FIRE_WEAPON, 0x1225d7)
/// fires nothing while it's over 4, so the first round waits the in-time. The game tests the
/// timer in the command (0x1225d7) before the item update counts it down (FUN_0011a440,
/// 0x11a636), where the demo's fire loop counts a cooldown down and then tests it in one game
/// frame: so both hands' cooldowns are held at the in-time and one game frame (shots::TICK), and
/// with 0.1 s the round comes on the 3rd or 4th 30 Hz frame after the press (as the frames' time
/// wobbles), 0.10-0.13 s, as the game's timer gives it (todo/140 answer §1.1). The ready timer
/// runs from here (`FireState::raise`), shot or not. BF_SHOT_LOG logs it.
fn raise(p: &mut Player, in_time: f32) {
    p.fire_state.raise(in_time);
    let wait = in_time + shots::TICK;
    p.cooldown = p.cooldown.max(wait);
    if let Some(s) = p.second.as_mut() {
        s.cooldown = s.cooldown.max(wait);
    }
    if std::env::var("BF_SHOT_LOG").is_ok() {
        println!("t={:.2} {}: raises the gun: the first round in {in_time} s ({}-transition-ready in-time)", p.sim_time, unit_name(p),
                 if p.controlled { "pc" } else { "npc" });
    }
}

/// Hold a shot until the first-person body view's gun is up (#468, **demo-own**,
/// play_first_person.rs `shot_wait`: `wait` s): as `raise` holds the first round for the in-time,
/// both hands' cooldowns held at the wait and one game frame and the press latched as long
/// (`FireState::latch_for`), the ready timer left as it is. The view lowers its gun after a shot's
/// 0.7 s hold (`aim_hold`), inside the ready timer's 4 s, where the game raises nothing; a shot
/// then left the lowered gun's muzzle (#468's review). Outside the view nothing calls it, so the
/// third person's timing is the game's. BF_SHOT_LOG logs it.
fn view_raise(p: &mut Player, wait: f32) {
    p.fire_state.latch_for(wait);
    let hold = wait + shots::TICK;
    p.cooldown = p.cooldown.max(hold);
    if let Some(s) = p.second.as_mut() {
        s.cooldown = s.cooldown.max(hold);
    }
    if std::env::var("BF_SHOT_LOG").is_ok() {
        println!("t={:.2} {}: the first-person view raises its gun: the round in {wait:.3} s", p.sim_time, unit_name(p));
    }
}
/// Whether `p`'s motion can aim now (FUN_0011e000's "may aim", char+0x260 bit 3: the motion's
/// +0x250 bit 6, its `h_174cc57f` (#952; aim="false" is bit 3, the arm off the aim), and an
/// overlay's +0x3d bit 0, the overlay's `h_174cc57f`, true on the reloads' (FUN_001314c0 packs
/// it)). In the squad's motion sets the flag is on the dash, the dive, the dodges, the grenade's
/// throw and the crouch's transitions (stand2crouch, crouch2stand; the crouch itself can), Flint's
/// on the dash and the transitions alone; here a jump and a slide can't either, and Flint's dive,
/// dodges and throw can't, where her data says they can (not looked at). Nor a reload, a weapon
/// switch or a weapon pickup (FUN_00121670, the pickup's start: #17) or dead (FUN_00115d50), nor
/// through a special use (#145, the demo's: its clips stow the gun, and the use's start isn't read
/// for a lowering). While it can't, the ready timer is held at 0 (`FireState::lower`; todo/126
/// answers.md Q7, Q11), and the raise starts none (FUN_00123ea0 at 0x123ec7-0x123ee0, `ai_fire`,
/// `hold_up`).
fn can_aim(p: &Player) -> bool {
    let dash = matches!((p.action, p.gait), (Action::None, Gait::Sprint));
    let moving = matches!(p.action, Action::Crouching | Action::Rising | Action::Dodge { .. } | Action::Dive
        | Action::JumpCrouch | Action::JumpLaunch | Action::JumpFall | Action::JumpLand);
    !(p.dead || dash || moving || p.slide_on || p.throwing.is_some() || p.reloading.is_some() || p.switching.is_some() || p.gun_use.is_some()
        || p.special.is_some())
}
const TURN_RATE: f32 = 9.0;
/// yaw (radians) the spine takes when aiming standing; the feet turn for the rest
const AIM_SPINE_YAW: f32 = 0.2;
/// the gun aims at least this far out along the camera heading (looking straight down, the
/// crosshair point would otherwise sit under the gun and swing its yaw around)
const MIN_AIM_REACH: f32 = 1.5;
/// The character's pelvis (skeleton origin) sits about this high above its feet.
const GROUND: f32 = -1.05;
/// The game's gravity (m/s^2): FUN_0012cd10 takes 18 x dt (0x3c0584) off the vertical speed in
/// each step while the falling flag (char+0x262 bit 2) is set, and nothing else: no drag on the
/// vertical speed and no top speed (#270). The #264 takes' falls lose 17.9, 18.2 and 18.3 m/s a
/// second of the game's clock (take02, take05, take03's 20 Hz watch logs).
const GRAVITY: f32 = 18.0;
/// The jump's launch speed (m/s): FUN_0012b630 sets the vertical speed to 5.8 (0x3c0588) at the
/// jump_launch event (0xf2702e0c, 0x118f47) or, on the run, at once (0x12275b).
const JUMP_SPEED: f32 = 5.8;
/// The game's step (s; shots::TICK, 30 Hz). FUN_0012cd10 steps a character once a world update
/// (FUN_0011caa0), with its time; in single play the main loop (0x68d20) runs one update a frame
/// with the frame's own time (0x68f1f-0x68f77; network play steps a fixed 1/30 s, [0x3ffc10] =
/// 30), and the console's frames are 1/30 s: the #264 falls' horizontal speed keeps 0.99 a step
/// 30.5-31 times a second of the game's clock, and their vertical speed drops 0.47-0.70 a step,
/// 0.59 on average (18 x dt, dt about 1/30; take02, take03, take05).
const GAME_FRAME: f32 = shots::TICK;
/// The speed (m/s) a jump's height grows at as it leaves the ground: the 5.8 m/s launch as
/// FUN_0012cd10 steps it. Each step moves by the speed it has (move = v dt) before it takes
/// gravity off, and the first step after the launch takes none: gravity applies while the
/// falling flag is set, and that step's own sweep sets it once it finds no ground (FUN_00153810,
/// 0x1539de). So after n steps the game's height is 5.8 n dt - 9 dt^2 (n - 1)(n - 2): the
/// parabola of a 6.7 m/s take-off (5.8 + 1.5 x 18 x dt), 2 cm lower (18 dt^2, left out). The
/// demo's: apex 1.25 m (the game's steps reach 1.23), 0.74 s in the air, against #126 take07's
/// two standing jumps (Tex, e34, its watch log): 1.18 and 1.22 m, 0.73 and 0.74 s, leaving the
/// ground at 6.5 and 6.6 m/s with gravity 17.8 and 18.0. The bare 5.8 gave 0.93 m and 0.64 s,
/// three frames short.
const JUMP_TAKE_OFF: f32 = JUMP_SPEED + 1.5 * GRAVITY * GAME_FRAME;
/// In the air the horizontal speed keeps 0.99 of itself a game frame (0x3c058c, FUN_0012cd10;
/// GAME_FRAME).
const AIR_DRAG: f32 = 0.99;
/// A foot counts as planted below its resting height plus this.
const FOOT_CONTACT: f32 = 0.035;

// (the game's data folder, which every module reads through `data_dir()`: the lib's one lookup for
// the three binaries, #762: BF_DATA_DIR, `game\data` beside the exe, then the developers' places)
use bf_viewer::game_dir::data_dir;

/// Where bf_play is: the front end (its menus, and the loading screen while a map loads on a
/// thread) or a map. One window throughout: leaving a test session (Backspace twice, or the
/// BF_TEST_BACK hook) tears the map down and goes back to the menu.
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AppState {
    /// starting up: the loading screen while the game data is read, then the intro
    #[default]
    Boot,
    Intro,
    Menu,
    Loading,
    Playing,
    /// the test tools' level switch (play_testworld.rs): between one map and the next, the next
    /// one loading on a thread (no menu)
    Switching,
    /// a mission's briefing movies with their subtitles (play_briefing.rs)
    Briefing,
}

/// The game mode being played: deathmatch is alone, without the squad's radar.
#[derive(Resource, Clone, Copy, Default)]
pub struct Mode {
    pub deathmatch: bool,
}

/// The game data for a map to start from: the shared archives (common's) and the squad's voice
/// lines. The map's own data comes next (`load_map`), and after it the default level's
/// (`load_default_level`).
pub fn load_game() -> Result<Game, String> {
    let mut game = Game::load(&data_dir())?;
    if let Err(e) = game.load_voices(&data_dir(), "en") {
        eprintln!("no voice lines: {e}");
    }
    Ok(game)
}

/// What a class's base names, after the '@' of `Class::base`: a campaign archive ("e01", "m03_c"),
/// or a squad deathmatch library of mp_common after a slash ("mp_common/sdm_ferg": the V-Squad's
/// Confed Marine, a type of the Ferguson Platoon's squad).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BaseTarget<'a> {
    Archive(&'a str),
    Library(&'a str),
}

/// `base` as a base target: None when it names no archive or library.
fn base_target(base: &str) -> Option<BaseTarget<'_>> {
    let (_, at) = base.split_once('@')?;
    Some(match at.split_once('/') {
        Some((_, library)) => BaseTarget::Library(library),
        None => BaseTarget::Archive(at),
    })
}

/// Adds what one of Reloaded's own types is made of (`source`: `SquadMember::source`,
/// `OwnType::base`) to what `load_match_squads` loads: its campaign archive ("e06"), or its squad
/// deathmatch library of mp_common and that library's four types (`add_option_squad`: the V-Squad's
/// Confed Marine, a preset's McTavish).
fn add_source(game: &Game, source: &'static str, archives: &mut Vec<&'static str>, libraries: &mut Vec<String>, types: &mut Vec<u32>) {
    match base_target(source) {
        Some(BaseTarget::Library(library)) => add_option_squad(game, library, libraries, types),
        Some(BaseTarget::Archive(archive)) if !archives.contains(&archive) => archives.push(archive),
        _ => {}
    }
}

/// Adds the option squad of `library` (`Game::option_squads`: a squad deathmatch library of
/// mp_common) to what `load_match_squads` loads: the library's name (its skill rates, read from
/// mp_common) and the four types its game-options characters name (`GameCharacter::squad_type`, the
/// `<character h_fa8c572a>` entries).
fn add_option_squad(game: &Game, library: &str, libraries: &mut Vec<String>, types: &mut Vec<u32>) {
    let Some(squad) = game.option_squads.iter().find(|s| s.library == library) else {
        if std::env::var("BF_COMBAT_LOG").is_ok() {
            println!("squads: no option squad of library {library}");
        }
        return;
    };
    if !libraries.contains(&squad.library) {
        libraries.push(squad.library.clone());
    }
    for &a in &squad.members {
        if let Some(c) = game.option_characters.iter().find(|c| c.archetype == a) {
            if !types.contains(&c.squad_type) {
                types.push(c.squad_type);
            }
        }
    }
}

/// Loads, for the picked deathmatch character `kind` of Reloaded's own (own_types.rs `DEATHMATCH`)
/// whose camera would be Reloaded's guess (`Game::player_camera`'s `CameraFit::Guess`), the types of
/// mp_common's deathmatch library `dm` that give it a player's camera by the same rule
/// (`character_class::camera_donor`: the same character, else the same body), with their models and
/// guns as `load_type_assets` loads any type. Those are the tuned characters, the Feral Meancast, the
/// Lesser Priest and the Seer Slave, whose campaign bases carry the enemies' `1.55 10 0`: in a squad
/// deathmatch their squads' own types are loaded and give their member types a camera by body (the
/// Feral Meancast the ferals' `3.4 7 0`, #795), and in a deathmatch nothing else of the same body is
/// loaded. `dm` alone is enough: each of its twenty is the twin of one of the sdm libraries' twenty,
/// with the same block. Nothing else of theirs plays: a deathmatch's bots are the squad's own types
/// (play_bots.rs `spawn`), and only the types are loaded, no squad library's skill rates and
/// damage-multiplier (`Game::load_squad_library`), so nothing the match reads by name changes. The
/// keys loaded, none where the camera isn't a guess (a class has its own). Reloaded's own (#832).
fn load_camera_donors(game: &mut Game, kind: u32) -> Vec<u32> {
    use bf_viewer::bf::character_class::{camera_donor, CameraFit};
    if game.player_camera(kind, 0.0).1 != CameraFit::Guess {
        return vec![];
    }
    let Some(t) = game.character_types.get(&kind).cloned() else { return vec![] };
    let before = game.character_type_order.len();
    for (archive, r) in game.load_type_assets(&data_dir(), &["mp_common"], "en", |d| d.library == "dm" && camera_donor(&t, d)) {
        if let Err(e) = r {
            eprintln!("squads: no camera donors from {archive}: {e}");
        }
    }
    game.character_type_order[before.min(game.character_type_order.len())..].to_vec()
}

/// Loads what the match's squads are made of (play_bots.rs `team_squad`), once the map is in. The
/// game's own squads name the four types of their library in mp_common (game-options `<character
/// h_fa8c572a>`), so those types are loaded with their models (`Game::load_type_assets` on
/// mp_common, the four names its entries give) and their library's skills by name
/// (`Game::load_squad_library`: the squad deathmatch damage multiplier and skill rates). Reloaded's
/// squads (`character_class::RELOADED_SQUADS`) load what each member is made of
/// (`SquadMember::source`): a class's base, a campaign type the map hasn't (`Class::base`, e.g.
/// "edward kingman@m03_c"), so the archives those types are in are loaded and the classes added
/// (`Game::add_classes`); a base or a preset's member that is a squad deathmatch type of mp_common
/// (the V-Squad's Confed Marine, "confed marine@mp_common/sdm_ferg"; the McTavish Clan's McTavish,
/// the Feral Colonist Pack's Brutus; the Hunter Lodge's and the Shrike Assault Team's four and the
/// Seer Zealots' Seer Priest and Seer Follower) loads that squad library and its four types as for
/// its option squad; the Feral Outcast Pack's Feral Meancast (a tuned copy of "feral meancast@e06",
/// `character_class::FERAL_MEANCAST_PACK_TYPE`) and the Seer Zealots' Lesser Priest and Seer Slave
/// (tuned copies of "lesser priest@m02_a" and "seer slave@m02_a", `LESSER_PRIEST_ZEALOT_TYPE` and
/// `SEER_SLAVE_ZEALOT_TYPE`) their campaign archive, as a class's base does. Whatever still isn't
/// there keeps its slot's own type (`team_squad`'s filter).
/// A deathmatch's picked character (`Rules::character_type`) is loaded too: a game-options
/// character's `mp_*` archetype is that one type of mp_common's deathmatch library `dm` (its data,
/// model, weapons, motion set, chatter and sounds); one of Reloaded's own deathmatch characters
/// (own_types.rs `DEATHMATCH`: a class's own type key, `Class::type_key`, or a tuned one's: the
/// Feral Meancast's, the Lesser Priest's, the Seer Slave's)
/// has its base's archive or squad library loaded instead and `Game::add_classes` run, so it is made
/// with the rest of Reloaded's types (`base_target`, the class squads' way), its guns loaded from
/// `GUN_ARCHIVES` where the map lacks one. The player then plays either as its own type
/// (`begin_play` `seat_deathmatch_type`), listed under BF_COMBAT_LOG as `character type h_<key>:
/// <label> (model)` for one of Reloaded's own.
/// What was loaded is listed under BF_COMBAT_LOG. A class's gun, a preset's loadout gun or a
/// deathmatch character's own gun that the loaded data lacks (the L-Shot-75 is not in sdm_e01's
/// data, the Jax-iP in no sdm map's, the Feral Cutter in no map's but mp_common's own) is loaded
/// from an archive that defines it (`character_class::GUN_ARCHIVES`, `Game::load_weapon_assets`).
/// `Game::add_classes` makes all of Reloaded's own types (own_types.rs `own_types`, #832): the
/// deathmatch characters of "reloaded/dm" and each Reloaded squad's member types of
/// "reloaded/<library>", so a Reloaded squad plays its member types, each with its seat's slot and
/// loadout. The classes' own guns are loaded as before #832, when a class's base archive comes with
/// the match or a class is picked: those of every class made then, the match's or not
/// (play_missile.rs readies the effects of every gun that flies, so the guns loaded stay the ones
/// the match loaded before). A deathmatch's bots (#852, `bots`: their types, play_bots.rs
/// `slot_bots`) load as a picked character does: a game-options character's `mp_*` archetype as
/// that type of `dm`, one of Reloaded's own (own_types.rs `DEATHMATCH`, the product owner's
/// decision of 2026-12-19) by its base's archive and `Game::add_classes`; each with its type's own
/// guns where the map lacks one, and listed under BF_COMBAT_LOG as `bot type h_<key>: <label>
/// (model)` for one of Reloaded's own.
pub fn load_match_squads(game: &mut Game, rules: &match_rules::Rules, bots: &[u32]) {
    use bf_viewer::bf::{character_class::{MemberKind, RELOADED_SQUADS}, own_types::own_type};
    let mut archives: Vec<&str> = vec![];
    let mut libraries: Vec<String> = vec![];
    let mut types: Vec<u32> = vec![];
    let mut loadouts: Vec<u32> = vec![];
    // (whether any of Reloaded's own types plays: a Reloaded squad's member types, an own
    // deathmatch character's; and the member types that play)
    let mut own_wanted = false;
    let mut members: Vec<u32> = vec![];
    for place in rules.squads.into_iter().flatten() {
        if let Some(squad) = game.option_squads.get(place) {
            add_option_squad(game, &squad.library, &mut libraries, &mut types);
            continue;
        }
        let Some(squad) = place.checked_sub(game.option_squads.len()).and_then(|i| RELOADED_SQUADS.get(i)) else { continue };
        own_wanted = true;
        for m in squad.members() {
            add_source(game, m.source, &mut archives, &mut libraries, &mut types);
            loadouts.extend(m.guns.unwrap_or(&[]));
            if let MemberKind::Key(k) = m.kind {
                members.push(k);
            }
        }
    }
    // (the picked character: one of Reloaded's own, a class's or a tuned one's, with its own guns,
    // or a game-options character's dm type)
    let mut class_picked = false;
    let mut character_guns: Vec<u32> = vec![];
    let mut own_character: Option<u32> = None;
    if let Some(kind) = rules.character_type {
        match own_type(kind) {
            Some(own) => {
                own_wanted = true;
                class_picked = own.class().is_some();
                add_source(game, own.base(), &mut archives, &mut libraries, &mut types);
                character_guns.extend(own.guns().unwrap_or(&[]));
                own_character = Some(kind);
            }
            None => types.push(kind),
        }
    }
    // (the deathmatch's bots, #852: a game-options character's dm type, or one of Reloaded's own
    // deathmatch characters, whose base comes as a picked one's does)
    for &kind in bots {
        match own_type(kind) {
            Some(own) => {
                own_wanted = true;
                add_source(game, own.base(), &mut archives, &mut libraries, &mut types);
            }
            None if !types.contains(&kind) => types.push(kind),
            None => {}
        }
    }
    if archives.is_empty() && libraries.is_empty() && types.is_empty() && !own_wanted {
        return;
    }
    for library in &libraries {
        if let Err(e) = game.load_squad_library(&data_dir(), library) {
            eprintln!("squads: no {library} skills from mp_common: {e}");
        }
    }
    // (the types with their models, out of mp_common's objecttypes-sdm_*.xmb: the four a squad
    // names are the only ones kept)
    let mut results = if types.is_empty() {
        vec![]
    } else {
        game.load_type_assets(&data_dir(), &["mp_common"], "en", |t| types.contains(&t.key))
    };
    if !archives.is_empty() {
        results.extend(game.load_type_assets(&data_dir(), &archives, "en", |_| true));
    }
    let made = if archives.is_empty() && !own_wanted {
        vec![]
    } else {
        let made = game.add_classes();
        // (the data's Feral Meancast types, loaded with the squads' archives, have no portrait of their own)
        game.feral_meancast_portraits();
        made
    };
    let made_count = made.iter().filter(|r| r.1.is_ok()).count();
    // the guns the classes carry (their own: a class's deathmatch type and a class squad's seats;
    // as before #832, when a class's base archive came or a class is picked), the presets' loadouts,
    // the picked character's own guns and those the match's member types carry: where the match's
    // data lacks one (the L-Shot-75 is not in sdm_e01's data, the Jax-iP in no sdm map's), load it
    // from an archive that defines it
    let classes_guns = !archives.is_empty() || class_picked;
    let carried = |k: &u32| game.character_types.get(k).map_or(vec![], |t| t.weapons.clone());
    let mut missing: Vec<(u32, &str)> = made.iter().filter(|_| classes_guns).filter_map(|r| r.1.as_ref().ok())
        .filter(|&&k| own_type(k).is_some_and(|o| o.class().is_some() && o.guns().is_none()))
        .flat_map(carried).map(|w| (w, "class"))
        .chain(loadouts.iter().map(|&w| (w, "loadout")))
        .chain(character_guns.iter().map(|&w| (w, "character")))
        .chain(members.iter().flat_map(carried).map(|w| (w, "member")))
        .chain(bots.iter().flat_map(carried).map(|w| (w, "bot")))
        .filter(|&(w, _)| !game.weapons.contains_key(&w)).collect();
    missing.sort_unstable();
    missing.dedup_by_key(|m| m.0);
    let mut loaded: Vec<(u32, &str, Option<&str>)> = vec![];
    for (gun, of) in missing {
        let archive = bf_viewer::bf::character_class::GUN_ARCHIVES.iter().find(|&&(w, _)| w == gun).map(|&(_, a)| a);
        let left = archive.map_or(vec![gun], |a| game.load_weapon_assets(&data_dir(), &[a], &[gun]));
        loaded.push((gun, of, if left.is_empty() { archive } else { None }));
    }
    // (the picked character's camera, where it would be the guess: after the guns, so a gun the
    // match needed comes from where it came before)
    let donors = own_character.map_or(vec![], |kind| load_camera_donors(game, kind));
    if std::env::var("BF_COMBAT_LOG").is_ok() {
        println!("squads: {} libraries ({}), {} types, {} archives ({made_count} of Reloaded's own types made)", libraries.len(),
                 libraries.join(", "), types.len(), archives.len());
        for &(gun, of, from) in &loaded {
            match from {
                Some(archive) => println!("squads: {of} gun h_{gun:08x} loaded from {archive}"),
                None => println!("squads: {of} gun h_{gun:08x} not in the data"),
            }
        }
        for &k in &types {
            let t = game.character_type(k);
            println!("squad type h_{k:08x}: {} ({})", t.map_or_else(|| "not loaded".into(), |_| game.type_label(k)),
                     if t.is_some_and(|t| game.has_model(t)) { "model" } else { "no model" });
        }
        if let Some(kind) = own_character {
            let t = game.character_type(kind);
            println!("character type h_{kind:08x}: {} ({})", t.map_or_else(|| "not loaded".into(), |_| game.type_label(kind)),
                     if t.is_some_and(|t| game.has_model(t)) { "model" } else { "no model" });
        }
        let mut own_bots: Vec<u32> = vec![];
        for &kind in bots.iter().filter(|&&k| own_type(k).is_some()) {
            if !own_bots.contains(&kind) {
                own_bots.push(kind);
            }
        }
        for &kind in &own_bots {
            let t = game.character_type(kind);
            println!("bot type h_{kind:08x}: {} ({})", t.map_or_else(|| "not loaded".into(), |_| game.type_label(kind)),
                     if t.is_some_and(|t| game.has_model(t)) { "model" } else { "no model" });
        }
        for &k in &donors {
            println!("camera donor h_{k:08x}: {} of mp_common's {} (load_camera_donors)", game.type_label(k),
                     game.character_type(k).map_or("?", |t| t.library.as_str()));
        }
        for (archive, r) in results {
            if let Err(e) = r {
                eprintln!("squads: no types from {archive}: {e}");
            }
        }
    }
}

/// The data the demo adds beside the map's (`map`: "flat" for none): the default level's, `BF_LEVEL`
/// (e01), and the multiplayer bank's sounds. The first mission's sounds are what the footsteps and
/// landings play (its world materials: the surfaces' footstep / landing sets; the multiplayer bank
/// has everyone's footsteps, as a mission carries only its own squad's), and its objects, types
/// and the rest fill in what a map's own data lacks. It loads AFTER the map's (`Game::load_level`),
/// as entries already loaded win: the game loads common's data and the map's and nothing of
/// another level, so what the map names must be the map's, not e01's (#338: the blockers' and
/// hinters' collision surfaces are numbered alike in every level and took e01's shapes when e01
/// came first). The first mission's texture library isn't loaded (`Game::load_level_data`): the
/// map's is, by `load_level` (#284). A default that is the map itself, or the multiplayer bank
/// when it is, is already in.
fn load_default_level(game: &mut Game, map: &str) {
    let level = std::env::var("BF_LEVEL").unwrap_or_else(|_| "e01".into());
    if level != map {
        if let Err(e) = game.load_level_data(&data_dir(), &level) {
            eprintln!("no level audio from {level}: {e}");
        }
    }
    if level != "mp1" && map != "mp1" {
        if let Err(e) = game.load_extra_sounds(&data_dir(), "mp1") {
            eprintln!("no extra sounds from mp1: {e}");
        }
    }
}

/// The library the deathmatch characters name (game-options-en.xml lines 64-67, `<character
/// h_f4db1dd4="dm" archetype-name="mp_tex">` ...): mp_common's textures-dm, what an arena's
/// player wears (`Game::load_match_textures`).
const DM_LIBRARY: &str = "dm";

/// Load a map (its level, streamed sounds and collision, made the current arena); "flat" or a
/// map that won't load: the flat test floor (None). The map's data goes in first, after common's,
/// and the default level's after it (`load_default_level`, #338). The map's texture library
/// becomes the one after common's (`Game::load_level`): the squad wears its outfit (#284); on a
/// multiplayer map mp_common's library of the match comes after it and its skins win. The flat
/// floor loads none, so the search by archive name finds the squad's skins in e01's (the tan
/// set).
pub fn load_map(game: &mut Game, map: &str) -> Option<Level> {
    world::Arena::uninstall();
    let loaded = (map != "flat").then(|| game.load_level(&data_dir(), map));
    // door and gate sounds stream from the map's language wave bank: attached right after its
    // sound bank is read, before another is (`SoundBank::add` keeps only the last bank's
    // streamed files to attach)
    if matches!(loaded, Some(Ok(()))) {
        if let Err(e) = game.load_level_streams(&data_dir(), map, "en") {
            eprintln!("no streamed sounds for {map}: {e}");
        }
        // the waves of its music bank give their names to the sounds that play them, for the
        // logs (the game finds a wave by its file record's place, never by its name: #398)
        game.load_music_names(&data_dir(), map);
    }
    load_default_level(game, map);
    let loaded = loaded?;
    match loaded.and_then(|_| Level::load(game)) {
        Ok(mut l) => {
            // a squad deathmatch map: the deathmatch squad's skill rates (play_skills.rs)
            if map.starts_with("sdm_") {
                if let Err(e) = game.load_squad_library(&data_dir(), skills::SDM_SQUAD) {
                    eprintln!("no squad deathmatch skills: {e}");
                }
            }
            // a multiplayer map: the match's library from mp_common after the map's, the squad
            // deathmatch squad's or the deathmatch characters' (its skins win: #284)
            if damage::multiplayer_map(game, map) {
                let library = if testworld::arena(game, map) { DM_LIBRARY } else { skills::SDM_SQUAD };
                if let Err(e) = game.load_match_textures(&data_dir(), library) {
                    eprintln!("no {library} textures from mp_common: {e}");
                }
            }
            // test hook: BF_COLLISION_CHECK=1 counts the collision surfaces the map uses that
            // aren't the map's own (#338), then exits
            if std::env::var("BF_COLLISION_CHECK").is_ok() {
                collision_check(game, &l, map);
                std::process::exit(0);
            }
            // a map with a hummer: the engine and door sounds its libraries lack are read from other levels' (#639), the horn's (#645),
            // and a damaged hummer's zap and fire loop (#663)
            if l.objects.iter().any(|o| o.kind == vehicles::HUMMER) {
                vehicle_sound::borrow(game);
                vehicle_horn::borrow(game);
                vehicle_damage::borrow(game);
            }
            // a map with a chopper: its engine loop the same way (#562; read already where a hummer's borrow has read it)
            if l.objects.iter().any(|o| o.kind == chopper::CHOPPER) {
                chopper::borrow(game);
            }
            let a = world::Arena::install(game, &l);
            a.settle_pickups(game, &mut l);
            // test hook: BF_FIND_HINTER=1 scans the map's terrain extent every half metre and
            // lists the spots where the floor or the flank a character finds under it depends on
            // whose it is, the AI's or the player's (#341: a hinter's faces are the AI's alone),
            // with the heights each finds; then exits
            if std::env::var("BF_FIND_HINTER").is_ok() {
                let (lo, hi) = a.terrain_bounds().unwrap_or((Vec2::splat(-200.0), Vec2::splat(200.0)));
                let (mut cells, mut differs, mut floors) = (0, 0, 0);
                let mut z = lo.y;
                while z <= hi.y {
                    let mut x = lo.x;
                    while x <= hi.x {
                        cells += 1;
                        let floor = |who| a.floor_at(x, z, 1e4, who).map(|f| f.0);
                        let flank = |who| a.flank_below(x, z, 1e4, who).map(|f| f.0);
                        let (ai, pl) = ((floor(world::Mover::Ai), flank(world::Mover::Ai)), (floor(world::Mover::Player), flank(world::Mover::Player)));
                        // (a flank only counts where it's over the floor by more than a step,
                        // as the ground loop takes it)
                        let stands = |f: (Option<f32>, Option<f32>)| (f.0, f.1.filter(|&k| f.0.is_none_or(|g| k > g + STEP_UP)));
                        floors += (ai.0 != pl.0) as usize;
                        if stands(ai) != stands(pl) {
                            differs += 1;
                            if differs <= 40 || ai.0 != pl.0 && floors <= 10 {
                                println!("hinter spot ({x:.1}, {z:.1}): AI floor {:?} flank {:?}, player floor {:?} flank {:?}", ai.0, ai.1, pl.0, pl.1);
                            }
                        }
                        x += 0.5;
                    }
                    z += 0.5;
                }
                println!("hinter scan: {differs} of {cells} cells differ, {floors} of them by their floor");
                std::process::exit(0);
            }
            // test hook: BF_FIND_STEEP=1 lists spots on slide surfaces steeper than 50 degrees
            if std::env::var("BF_FIND_STEEP").is_ok() {
                for z in (-100..100).step_by(6) {
                    for x in (-100..100).step_by(6) {
                        let (x, z) = (x as f32, z as f32);
                        if let Some((y, n, m)) = a.floor_at(x, z, 200.0, world::Mover::Ai) {
                            let deg = n.y.clamp(-1.0, 1.0).acos().to_degrees();
                            if deg > 50.0 && world::Arena::slides(m) {
                                println!("steep {x},{z} y {y:.1} {deg:.0} deg, slide surface, down {:.2},{:.2}", n.x, n.z);
                            }
                            // a ledge: flat here, much lower 2 m away
                            if deg < 20.0 {
                                for (dx, dz) in [(2.0, 0.0), (-2.0, 0.0), (0.0, 2.0), (0.0, -2.0)] {
                                    if let Some((y2, _, _)) = a.floor_at(x + dx, z + dz, y + 0.5, world::Mover::Ai) {
                                        if y - y2 > 6.0 {
                                            println!("ledge {x},{z} y {y:.1} drops {:.1} m toward {},{}", y - y2, x + dx, z + dz);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                std::process::exit(0);
            }
            // test hook: BF_FIND_BODIES=1 lists the collision bodies of the placed objects and the
            // blockers (the terrain's in one line each): their size and shape, and how many of
            // their faces face into them (`Tri::inner`) (#285), then exits; BF_FIND_BODIES=b<n>
            // lists body n's triangles (#292)
            if let Some(body) = std::env::var("BF_FIND_BODIES").ok().and_then(|v| v.strip_prefix('b').and_then(|n| n.parse::<u32>().ok())) {
                for (v, front) in a.body_triangles(body) {
                    println!("{:.2} {:.2} {:.2}  {:.2} {:.2} {:.2}  {:.2} {:.2} {:.2}  facing {:.2}", v[0].x, v[0].y, v[0].z, v[1].x, v[1].y, v[1].z,
                             v[2].x, v[2].y, v[2].z, front);
                }
                std::process::exit(0);
            }
            if std::env::var("BF_FIND_BODIES").is_ok() {
                for s in a.survey() {
                    let size = s.hi - s.lo;
                    let what = match (s.terrain, s.blocker, s.object) {
                        (true, _, _) => "terrain".to_string(),
                        (_, true, o) => format!("{}{}", if s.hinter { "hinter" } else { "blocker" }, o.map_or(String::new(), |o| format!(" of object {o}"))),
                        (_, _, Some(o)) => format!("object {o} type h_{:08x} (object-type {}) arch h_{:08x}", l.objects[o as usize].kind,
                                                   game.object_types.get(&l.objects[o as usize].kind).map_or(-1, |t| t.object_type),
                                                   l.objects[o as usize].archetype.unwrap_or(0)),
                        _ => "remains".to_string(),
                    };
                    let shape = if s.open_edges == 0 { "closed" } else { "open" };
                    let what = format!("{what}{}{}", if s.liquid { " (liquid)" } else { "" }, if s.door { " (door)" } else { "" });
                    let [floors, steep, upright, down] = s.facing;
                    println!("body {} {what}: {} triangles, {:.2} .. {:.2} ({:.1} x {:.1} x {:.1} m), {shape} ({} open edges, {} shared by 3+, {} wound against their neighbour), {} twinned, {} facing in, volume {:.2} m3{}; faces {floors} floors, {steep} steep, {upright} upright, {down} facing down",
                             s.body, s.triangles, s.lo, s.hi, size.x, size.y, size.z, s.open_edges, s.shared_edges, s.flipped_edges, s.twins, s.inner, s.volume,
                             if s.convex { ", convex" } else { "" });
                }
                std::process::exit(0);
            }
            // test hook: BF_FIND_HOLES=1 or <file>.ppm (#292) scans the map, then exits
            if let Ok(out) = std::env::var("BF_FIND_HOLES") {
                // (where characters start: the start points, the spawn-triggers, the placed
                // characters)
                let h = bf_viewer::bf::hash::h;
                let seeds: Vec<Vec3> = a.starts.iter().map(|s| s.0).chain(l.objects.iter()
                    .filter(|o| o.tag == h("spawn-trigger") || o.tag == h("character-object")).map(|o| o.transform.w_axis.truncate())).collect();
                find_holes(&a, map, &seeds, (out != "1").then_some(out.as_str()));
                std::process::exit(0);
            }
            let (n, terrain, slide, doors) = a.stats();
            println!("map {map}: collision {n} triangles ({terrain} terrain, {slide} slide-flagged, {doors} door leaves; {} blockers), {} start points",
                     l.blockers.len(), a.starts.len());
            // BF_SHOT_LOG: the world materials of its collision (a shot's hit sounds and debris,
            // `world_hit`)
            if std::env::var("BF_SHOT_LOG").is_ok() {
                let list: Vec<String> = a.material_counts().iter().map(|(id, t, o)| format!("{id}: {t} terrain + {o}")).collect();
                println!("map {map}: world materials (id: triangles) {}", list.join(", "));
            }
            // BF_LIGHT_LOG: each start point's nearest point lights
            if std::env::var("BF_LIGHT_LOG").is_ok() {
                for (i, (at, _)) in a.starts.iter().enumerate() {
                    let mut near: Vec<(f32, f32)> = l.lamps.iter().map(|p| (p.at.distance(*at), p.range)).collect();
                    near.sort_by(|x, y| x.0.total_cmp(&y.0));
                    let list: Vec<String> = near.iter().take(3).map(|(d, r)| format!("{d:.1} m (range {r})")).collect();
                    println!("start {i} at {:.1} {:.1} {:.1}: nearest point lights {}", at.x, at.y, at.z, list.join(", "));
                }
            }
            Some(l)
        }
        Err(e) => {
            eprintln!("no map {map}: {e}; using the flat test floor");
            None
        }
    }
}

/// BF_COLLISION_CHECK (#338): how many of the collision surfaces the played map uses are the map's
/// own. The data the map's own archive holds is read again alone (`own`: common's and the map's, as
/// bf_level loads it) and so is the default level's (`other`: `BF_LEVEL`, e01); for each kind of
/// surface the map names (the terrain blocks, the blockers, the hinters, the parts of the placed
/// objects) it prints how many surfaces and uses there are, how many of the surfaces `other` has
/// under the same name too (what #338 counted first: the tutorial 11 of its 24 blockers and
/// hinters), how many `own` has no shape for, and how many `game` gives a shape other than `own`'s
/// (a surface that another level's data shadowed: the tutorial's five hinters before #338, none
/// after), with the first few names. The triangles are compared as the game's loader gives them
/// (`Game::collision`). maps/collision.md, "Which level's shapes", has the counts over the 53 maps.
fn collision_check(game: &Game, level: &Level, map: &str) {
    use std::collections::BTreeMap;
    let default = std::env::var("BF_LEVEL").unwrap_or_else(|_| "e01".into());
    let read = |name: &str| -> Option<Game> {
        let mut g = Game::load(&data_dir()).map_err(|e| eprintln!("collision check: {e}")).ok()?;
        g.load_level_data(&data_dir(), name).map_err(|e| eprintln!("collision check: no data of {name}: {e}")).ok()?;
        Some(g)
    };
    let (Some(own), Some(other)) = (read(map), read(&default)) else { return };
    // the surfaces by kind, each with how many times the map uses it
    let mut kinds: [(&str, BTreeMap<u32, usize>); 4] = [("terrain blocks", BTreeMap::new()), ("blockers", BTreeMap::new()),
                                                        ("hinters", BTreeMap::new()), ("object parts", BTreeMap::new())];
    for &s in &level.terrain_collision {
        *kinds[0].1.entry(s).or_default() += 1;
    }
    for &(s, _, _, kind) in &level.blockers {
        *kinds[if kind == bf_viewer::bf::level::HINTER_PID { 2 } else { 1 }].1.entry(s).or_default() += 1;
    }
    let mut parts: HashMap<u32, Vec<u32>> = HashMap::new();
    for o in level.objects.iter().filter(|o| o.tag != bf_viewer::bf::hash::h("character-object")) {
        let Some(arch) = o.archetype else { continue };
        let surfaces = parts.entry(arch).or_insert_with(|| WeaponModel::load(game, arch).map(|m| m.parts.iter().filter_map(|p| p.physics).collect()).unwrap_or_default());
        for &s in surfaces.iter() {
            *kinds[3].1.entry(s).or_default() += 1;
        }
    }
    for (kind, surfaces) in &kinds {
        let shared = surfaces.keys().filter(|&&s| !other.collision(s).is_empty()).count();
        let missing = surfaces.keys().filter(|&&s| own.collision(s).is_empty()).count();
        let foreign: Vec<String> = surfaces.keys().filter(|&&s| game.collision(s) != own.collision(s)).map(|s| format!("h_{s:08x}")).collect();
        println!("collision check {map} (default level {default}): {kind}: {} surfaces ({} uses), {shared} also in {default}, {missing} without a shape in {map}, {} not the map's own {}",
                 surfaces.len(), surfaces.values().sum::<usize>(), foreign.len(), foreign.iter().take(6).cloned().collect::<Vec<_>>().join(" "));
    }
}

/// BF_FIND_HOLES (#292): the map seen from above, a metre at a time over its terrain's extent, as
/// a character walking it finds it (the ground loop's tests, `update_player`): a floor under it
/// at some height (`Arena::floor_below`, the highest), else terrain too steep to stand on
/// (`slope_below`) or a rock's flank (`flank_below`), else nothing: a hole, where the demo puts a
/// character back where it stood, an invisible wall round the hole (the game would let it fall:
/// maps/holes.md "Holes", not applied pending #296). On each floor, the walls within half a metre
/// of the point at a body's heights over it (`Arena::holding`, as the AI meets them: the hinters
/// too), by what they are. What can be walked to from where characters start (`seeds`: from a
/// metre's middle to the next one's, a step up of at most CLIMB_CELL on a floor, half a metre
/// onto or off steep ground, any drop, and no wall in the way of a body of SCAN_RADIUS (the
/// player's sweep, closed doors among the walls); one floor a metre, the highest; the slides on
/// slide-flagged ground not counted) is counted apart: an upper bound on what the player can
/// reach. Prints the counts, then in connected runs
/// the holes' rims (hole cells beside a floor or a slope) beside ground walked to and the
/// hinters' walls on ground walked to; with a file, writes the picture (a binary PPM, a pixel a
/// metre, -z up): floors grey by height (darker where not walked to), steep terrain red, flanks
/// orange, holes black, and over the floors the hinters' walls magenta, the blockers' blue, the
/// placed objects' yellow.
fn find_holes(a: &world::Arena, map: &str, seeds: &[Vec3], file: Option<&str>) {
    let Some((lo, hi)) = a.terrain_bounds() else {
        println!("{map}: no terrain");
        return;
    };
    let (w, h) = ((hi.x - lo.x).ceil() as usize, (hi.y - lo.y).ceil() as usize);
    // per cell: 0 a hole, 1 a floor, 2 steep terrain, 3 a flank; its height; the walls on it
    // (bits: 1 a hinter's, 2 a blocker's, 4 an object's)
    let (mut kind, mut height, mut walls) = (vec![0u8; w * h], vec![0f32; w * h], vec![0u8; w * h]);
    for j in 0..h {
        for i in 0..w {
            let (x, z, k) = (lo.x + i as f32 + 0.5, lo.y + j as f32 + 0.5, j * w + i);
            if let Some((g, _)) = a.floor_below(x, z, 1e4, world::Body::Character) {
                (kind[k], height[k]) = (1, g);
                for b in a.holding(Vec2::new(x, z), None, 0.5, g, g + BODY_HEIGHT, STEP_UP, None, world::Mover::Ai) {
                    walls[k] |= match a.body_kind(b) {
                        world::BodyKind::Hinter(_) => 1,
                        world::BodyKind::Blocker(_) => 2,
                        world::BodyKind::Object(_) | world::BodyKind::Other => 4,
                        world::BodyKind::Terrain => 0,
                    };
                }
            } else if let Some((g, _)) = a.slope_below(x, z, 1e4) {
                (kind[k], height[k]) = (2, g);
            } else if let Some((g, _)) = a.flank_below(x, z, 1e4, world::Mover::Ai) {
                (kind[k], height[k]) = (3, g);
            }
        }
    }
    let count = |f: &dyn Fn(usize) -> bool| (0..w * h).filter(|&k| f(k)).count();
    let near = |k: usize| {
        let (i, j) = ((k % w) as i64, (k / w) as i64);
        [(-1, 0), (1, 0), (0, -1), (0, 1)].into_iter().map(move |(di, dj)| (i + di, j + dj))
            .filter(|&(i, j)| i >= 0 && j >= 0 && (i as usize) < w && (j as usize) < h).map(move |(i, j)| j as usize * w + i as usize)
    };
    // whether a body (SCAN_RADIUS) walks from cell k's middle to the next one's at its feet's
    // height without a wall holding it (`Arena::move_body`, the player's: no hinter holds it)
    let centre = |k: usize| Vec2::new(lo.x + (k % w) as f32 + 0.5, lo.y + (k / w) as f32 + 0.5);
    let walks = |k: usize, n: usize| {
        let (from, to) = (centre(k), centre(n));
        a.move_body(from, to, SCAN_RADIUS, height[k], height[k] + BODY_HEIGHT, STEP_UP, None, world::Mover::Player).distance(to) < 0.01
    };
    // (each cell to the next one east, back west, south, back north)
    let mut pass = vec![[false; 4]; w * h];
    for k in 0..w * h {
        if kind[k] == 0 {
            continue;
        }
        if k % w + 1 < w && kind[k + 1] != 0 {
            pass[k][0] = walks(k, k + 1);
            pass[k + 1][1] = walks(k + 1, k);
        }
        if k + w < w * h && kind[k + w] != 0 {
            pass[k][2] = walks(k, k + w);
            pass[k + w][3] = walks(k + w, k);
        }
    }
    let passes = |k: usize, n: usize| if n == k + 1 { pass[k][0] } else if n + 1 == k { pass[k][1] } else if n == k + w { pass[k][2] } else { pass[k][3] };
    // what can be walked to from the seeds (each seed's cell when its floor is within 3 m of it)
    let mut reach = vec![false; w * h];
    let mut stack: Vec<usize> = seeds.iter().filter_map(|s| {
        let (i, j) = ((s.x - lo.x).floor(), (s.z - lo.y).floor());
        let k = (i >= 0.0 && j >= 0.0 && (i as usize) < w && (j as usize) < h).then(|| j as usize * w + i as usize)?;
        (kind[k] != 0 && (height[k] - s.y).abs() < 3.0).then_some(k)
    }).collect();
    let seeded = stack.len();
    for &k in &stack {
        reach[k] = true;
    }
    while let Some(k) = stack.pop() {
        for n in near(k) {
            let climb = if kind[k] == 1 && kind[n] == 1 { CLIMB_CELL } else { STEP_UP };
            if !reach[n] && kind[n] != 0 && passes(k, n) && height[n] - height[k] <= climb {
                reach[n] = true;
                stack.push(n);
            }
        }
    }
    let rim: Vec<bool> = (0..w * h).map(|k| kind[k] == 0 && near(k).any(|n| kind[n] != 0)).collect();
    let rim_reached = |k: usize| rim[k] && near(k).any(|n| reach[n]);
    println!("{map}: {} x {} m from ({:.0}, {:.0}): {} floor, {} steep terrain, {} flank, {} hole cells ({} on a rim, {} of them beside ground walked to \
              from {seeded} of {} seeds); walls on {} floor cells: {} a hinter's ({} walked to), {} a blocker's, {} an object's",
             w, h, lo.x, lo.y, count(&|k| kind[k] == 1), count(&|k| kind[k] == 2), count(&|k| kind[k] == 3), count(&|k| kind[k] == 0),
             count(&|k| rim[k]), count(&rim_reached), seeds.len(), count(&|k| walls[k] != 0), count(&|k| walls[k] & 1 != 0),
             count(&|k| walls[k] & 1 != 0 && reach[k]), count(&|k| walls[k] & 2 != 0), count(&|k| walls[k] & 4 != 0));
    // in connected runs (8 ways round, within 2 m): the rims beside ground walked to, and the
    // hinters' walls on it: where, how many cells, the ground's height
    let runs = |mask: &[bool]| {
        let mut seen = vec![false; w * h];
        let mut out: Vec<Vec<usize>> = vec![];
        for start in 0..w * h {
            if !mask[start] || seen[start] {
                continue;
            }
            let (mut stack, mut cells) = (vec![start], vec![]);
            seen[start] = true;
            while let Some(k) = stack.pop() {
                cells.push(k);
                let (i, j) = ((k % w) as i64, (k / w) as i64);
                for di in -2..=2i64 {
                    for dj in -2..=2i64 {
                        let (ni, nj) = (i + di, j + dj);
                        if ni >= 0 && nj >= 0 && (ni as usize) < w && (nj as usize) < h && mask[nj as usize * w + ni as usize] && !seen[nj as usize * w + ni as usize] {
                            seen[nj as usize * w + ni as usize] = true;
                            stack.push(nj as usize * w + ni as usize);
                        }
                    }
                }
            }
            out.push(cells);
        }
        out
    };
    let print = |what: &str, cells: &[usize], ground: &dyn Fn(usize) -> Vec<f32>| {
        let at = |k: usize| Vec2::new(lo.x + (k % w) as f32 + 0.5, lo.y + (k / w) as f32 + 0.5);
        let (cl, ch) = cells.iter().fold((Vec2::MAX, Vec2::MIN), |(l, h), &k| (l.min(at(k)), h.max(at(k))));
        let (yl, yh) = cells.iter().flat_map(|&k| ground(k)).fold((f32::MAX, f32::MIN), |(l, h), y| (l.min(y), h.max(y)));
        println!("  {what} of {} cells from ({:.1}, {:.1}) to ({:.1}, {:.1}), the ground at {yl:.1} .. {yh:.1} m", cells.len(), cl.x, cl.y, ch.x, ch.y);
    };
    let rims: Vec<bool> = (0..w * h).map(rim_reached).collect();
    for cells in runs(&rims) {
        print("rim beside ground walked to", &cells, &|k| near(k).filter(|&n| reach[n]).map(|n| height[n]).collect());
    }
    let hinters: Vec<bool> = (0..w * h).map(|k| walls[k] & 1 != 0 && reach[k]).collect();
    for cells in runs(&hinters) {
        print("hinter's wall on ground walked to", &cells, &|k| vec![height[k]]);
    }
    let Some(file) = file else { return };
    let (fl, fh) = (0..w * h).filter(|&k| kind[k] != 0).fold((f32::MAX, f32::MIN), |(l, h), k| (l.min(height[k]), h.max(height[k])));
    let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
    for k in 0..w * h {
        let t = ((height[k] - fl) / (fh - fl).max(1e-3)).clamp(0.0, 1.0);
        let grey = if reach[k] { (60.0 + 180.0 * t) as u8 } else { (30.0 + 70.0 * t) as u8 };
        ppm.extend_from_slice(&match (kind[k], walls[k]) {
            (1, b) if b & 1 != 0 => [255, 0, 255],
            (1, b) if b & 2 != 0 => [40, 90, 255],
            (1, b) if b & 4 != 0 => [230, 200, 40],
            (1, _) => [grey, grey, grey],
            (2, _) => [grey.saturating_add(40), grey / 4, grey / 4],
            (3, _) => [220, 130, 40],
            _ => [0, 0, 0],
        });
    }
    match std::fs::write(file, ppm) {
        Ok(()) => println!("{map}: the picture in {file}"),
        Err(e) => eprintln!("{map}: can't write {file}: {e}"),
    }
}

/// How far up (m) a character may walk from one metre of floor to the next (`find_holes`'s count
/// of what can be walked to): a 65-degree slope's rise over a metre (the game's ground limit,
/// `Arena`'s FLOOR_NORMAL), and the scan's own allowance.
const CLIMB_CELL: f32 = 2.15;
/// The radius (m) of the body `find_holes` walks from a metre to the next: under a character's
/// (BODY_RADIUS 0.4), as the scan's metres are on a grid, not where a body would go through a
/// gap. The scan's own.
const SCAN_RADIUS: f32 = 0.25;

/// A loaded map, ready to play: the data, its level, and the mode; `test`: in a test session
/// (`--test`, `--edit`, the front end's EDITOR, #193), whose test map starts with its own squad.
pub struct LoadedMap {
    pub game: Game,
    pub level: Option<Level>,
    pub deathmatch: bool,
    pub map: String,
    pub test: bool,
}

/// The map being played (a return to the front end names it: `menu::Return`).
#[derive(Resource)]
struct CurrentMap(String);

/// The four places a squad's members take round the radar, by their types' HUD slots (h_072ab4af,
/// 1-4): `squad_menu::SLOT_ORDER` names each slot's CHARACTERS place (Tex 1 the top, Flint 2 the
/// right, Brutus 3 the bottom, Hawk 4 the left: FUN_000c84e0). None unless `slots` is the four
/// once each (every squad of the data's is, and every demo seat's).
fn seat_places(slots: [i64; SQUAD]) -> Option<[usize; SQUAD]> {
    let mut seen = [false; SQUAD];
    let mut places = [0; SQUAD];
    for (i, &slot) in slots.iter().enumerate() {
        let s = usize::try_from(slot).ok().filter(|s| (1..=SQUAD).contains(s))?;
        if std::mem::replace(&mut seen[s - 1], true) {
            return None;
        }
        places[i] = squad_menu::SLOT_ORDER[s - 1];
    }
    Some(places)
}

/// Seats the player's squad by its members' HUD slots (their types' h_072ab4af), as the game's
/// squad list puts a character at its type's place round the radar (FUN_000c84e0: 1 the top, 2 the
/// right, 3 the bottom, 4 the left) and as the test map's predefined squads are seated
/// (play_testsquad.rs `seat`, #339): the squad page's member order is the `<squad>` entry's, not
/// the radar's, so a squad deathmatch's four portraits would otherwise stand in roster order. A
/// squad the map has no type for (its campaign slot keeps its own), or one whose types aren't the
/// four slots once each, is left as it is.
fn seat_squad(game: &Game, player: &mut Player, squad: &mut Squad) {
    let members: Vec<usize> = (0..squad.0.len()).filter(|&i| squad.0[i].in_squad()).collect();
    if members.len() + 1 != SQUAD {
        return;
    }
    let kinds = [player.kind, squad.0[members[0]].kind, squad.0[members[1]].kind, squad.0[members[2]].kind];
    let slots = kinds.map(|kind| game.character_type(kind).map_or(0, |t| t.footstep_type));
    let Some(places) = seat_places(slots) else { return };
    player.character = places[0];
    for (n, &i) in members.iter().enumerate() {
        squad.0[i].character = places[n + 1];
    }
}

/// Puts the squad page's squad on the player's side (`begin_play`, `members` its `team_squad`): each
/// slot, numbered by the squad page's member order until it is seated (`Rules::character` picked the
/// player's; `own_side` has read the numbers by now), plays that member's type and carries its
/// loadout (`enemy.weapons`, which `spawn_unit` arms it with: `inventory_of`); a slot the map's data
/// has no type for keeps its own. Then the four sit round the radar: a Reloaded squad's at its places
/// (`TeamSquad::places`, `character_class::OWN_PLACES`, as the test map's squad menu seats a preset,
/// the leader at Tex's place; a member of no type there is its place's own character), the game's
/// squads by their types' HUD slots (`seat_squad`).
fn take_team(game: &Game, members: &play_bots::TeamSquad, player: &mut Player, squad: &mut Squad) {
    for u in std::iter::once(&mut *player).chain(squad.0.iter_mut().filter(|m| m.in_squad())) {
        let n = u.character;
        if let Some(list) = members.guns.get(n).and_then(Option::as_ref) {
            u.enemy.weapons = Some(list.clone());
        }
        let to = members.places.and_then(|p| p.get(n).copied()).unwrap_or(n);
        match members.types.get(n).copied().flatten() {
            Some(k) => u.kind = k,
            None if to != n => u.kind = squad_type(to),
            None => {}
        }
        u.character = to;
    }
    // (the game's radar seats each character at its type's HUD slot (h_072ab4af, FUN_000c84e0), as
    // the test map's predefined squads do: the squad page's member order is the roster's, so without
    // this the four portraits would stand in that order)
    if members.places.is_none() {
        seat_squad(game, player, squad);
    }
}

/// Gives the deathmatch player its picked character's type (`Rules::character_type`: a
/// game-options character's `mp_*` type from mp_common's deathmatch library `dm`, or one of
/// Reloaded's own deathmatch characters' types in "reloaded/dm", own_types.rs `DEATHMATCH`, both
/// loaded by `load_match_squads`), whose data the player then uses as a
/// type of its own (`Player::own_type`: model, hit points, weapons, skill, camera, portrait), and
/// whose type's HUD slot (h_072ab4af, `squad_menu::SLOT_ORDER`) seats it in the place round the
/// radar its type names (1 Tex's place 3, 2 Flint's 1, 3 Brutus's 0, 4 Hawk's 2: FUN_000c84e0). A
/// type not loaded keeps the slot's own type and place.
fn seat_deathmatch_type(game: &Game, player: &mut Player, kind: u32) {
    let Some(t) = game.character_type(kind) else { return };
    let place = usize::try_from(t.footstep_type).ok().filter(|s| (1..=SQUAD).contains(s))
        .map_or(player.character, |s| squad_menu::SLOT_ORDER[s - 1]);
    player.kind = kind;
    player.character = place;
}

/// The deathmatch type keys of the character the player plays, for play_bots.rs `slot_bots` to
/// leave out of the draw of the bots' characters (#852): its picked character's type
/// (`Rules::character_type`, unless BF_CHARACTER starts it as a squad slot), else its squad slot's
/// `mp_<name>` (mp_common's `dm` type of that character, as the join page's choices 0..3 name them:
/// play_multiplayer_menu.rs `SLOT_TYPES`).
fn own_keys(rules: &match_rules::Rules) -> Vec<u32> {
    match rules.character_type.filter(|_| std::env::var("BF_CHARACTER").is_err()) {
        Some(kind) => vec![kind],
        None => vec![bf_viewer::bf::hash::h(&format!("mp_{}", CHARACTERS[start_character(rules.character)]))],
    }
}

/// Put a loaded map in place to play (its resources; `setup` and the plugins spawn it as
/// AppState::Playing begins).
pub fn begin_play(commands: &mut Commands, map: LoadedMap, rules: match_rules::Rules) {
    // (the run's maps counted, for the memory log and the hook that plays them again: play_memory.rs)
    memory::map_begins();
    score_board::begin(commands);
    results::begin(commands);
    let LoadedMap { mut game, level, deathmatch, map, test } = map;
    // (the front end's match rules, from its rules page, and this match's clock: play_match.rs;
    // none from any other way of starting a map)
    commands.insert_resource(rules);
    commands.insert_resource(match_rules::Match::new());
    // the difficulty every hit on a character is stepped by (play_damage.rs)
    let difficulty = damage::Difficulty::for_session(&game, &map);
    if std::env::var("BF_COMBAT_LOG").is_ok() {
        println!("difficulty on {map}: {} (n {}): enemies take x{:.2}, the squad x{:.2}", difficulty.name, difficulty.n,
                 difficulty.step(testtools::ENEMY_TEAM), difficulty.step(0));
    }
    commands.insert_resource(difficulty);
    // (the test map of a test session: its own start squad, below)
    let test_map = test && map == editor::TEST_LEVEL;
    let multiplayer = damage::multiplayer_map(&game, &map);
    // (the limits and bots the match starts by, for the log: the rules page's, or BF_MATCH's; #883)
    if multiplayer && (rules.score_limit.is_some() || rules.time_limit.is_some()) {
        println!("match: rules: score limit {}, time limit {}, {} bot(s)",
                 rules.score_limit.map_or_else(|| "none".into(), |s| s.to_string()),
                 rules.time_limit.map_or_else(|| "none".into(), |t| format!("{t} s")), rules.bots);
    }
    // (a deathmatch on an arena played by match rules, #852: its characters are slots, the player
    // on its join page team's side and each bot one character on its slot's start point, the team
    // table alone saying who fights whom: play_bots.rs `slot_bots`, `start_slots`)
    let slots = deathmatch && testworld::arena(&game, &map) && (rules.bots > 0 || rules.color.is_some());
    // (the bot squads anywhere else: play_bots.rs; only a multiplayer map's match has them, and
    // only while it plays are the squad and their teams hostile: play_damage.rs `bots_hostile`)
    let bot_squads = if multiplayer && !slots { rules.bots } else { 0 };
    // (BF_BOTS lists a deathmatch's bots: anywhere else the log says what became of them, #852's
    // review)
    if rules.listed && !slots && rules.bots > 0 {
        let made = bot_squads.min(play_bots::SQUADS_MAX);
        let became = if made > 0 { format!("taken as {made} bot squad(s) of four, as BF_MATCH's third value is here") } else { "left out".into() };
        println!("bots: BF_BOTS lists a deathmatch's bots (BF_DEATHMATCH=1 on an arena, mp1-mp8), and {map} isn't played as one: its {} {became}",
                 rules.bots);
    }
    // (a deathmatch's bots, their characters loaded with the match's types below; those left to
    // chance drawn with this match's seed, the same in every test run, #852: play_bots.rs
    // `draw_seed`; none where the game's START check would refuse the match: everyone on one team,
    // FUN_000f23a0)
    let color = rules.color.unwrap_or(0);
    let mut bots = if slots && rules.bots > 0 {
        let (seed, seeded) = play_bots::draw_seed();
        println!("bots: the draw's seed {seed} ({})", seeded.describe(seed));
        play_bots::slot_bots(&game, &rules, &own_keys(&rules), seed)
    } else {
        vec![]
    };
    if play_bots::refused(color, &bots) {
        let why = game.strings.get(&play_bots::ONE_TEAM).cloned().unwrap_or_else(|| "All players may not be on the same team!".into());
        println!("bots: refused: \"{why}\" (the START check, FUN_000f2c60 and FUN_000f23a0: you and all {} bots on {}): no bots", bots.len(),
                 match_rules::TEAM_COLORS[color.min(match_rules::NO_ALLEGIANCE)]);
        bots.clear();
    }
    // (a deathmatch of slots has no squads: BF_MATCH's fourth and fifth values are left out)
    let squads = if slots { [None, None] } else { rules.squads };
    if slots && rules.squads.iter().any(Option::is_some) {
        println!("bots: a deathmatch has no squads: the match's squads {:?} are left out", rules.squads);
    }
    // (the squad page's two teams, from the squad list: game-options' <squad> entries, then
    // Reloaded's own: play_bots.rs `team_squad`; a mission's map plays the campaign squad, as it
    // always did)
    // (a Reloaded squad's classes are campaign types the map hasn't: their archives load here, before
    // the types are picked)
    let bot_types: Vec<u32> = bots.iter().map(|b| b.kind).collect();
    load_match_squads(&mut game, &match_rules::Rules { squads, ..rules }, &bot_types);
    let team = squads[0].filter(|_| multiplayer).and_then(|p| play_bots::team_squad(&game, p));
    let enemy = squads[1].filter(|_| multiplayer).and_then(|p| play_bots::team_squad(&game, p));
    if std::env::var("BF_COMBAT_LOG").is_ok() {
        for (n, members) in [("team 1", &team), ("team 2", &enemy)] {
            if let Some(m) = members {
                let names: Vec<String> = m.types.iter().zip(&m.guns).map(|(k, guns)| {
                    let name = k.map_or_else(|| "its own type".into(), |k| game.type_label(k));
                    match guns {
                        Some(list) => format!("{name} [{}]", list.iter().map(|&g| gun_choice::gun_label(&game.weapons, Some(g))).collect::<Vec<_>>().join(" ")),
                        None => name,
                    }
                }).collect();
                println!("squad {n}: {}", names.join(", "));
            }
        }
    }
    let squad_map = map.clone();
    commands.insert_resource(CurrentMap(map));
    // a level whose squad its spawn-triggers spawn starts each member at its own (#102,
    // play_triggers.rs), led by BF_CHARACTER's if the level has them
    let spawns = level.as_ref().map(|l| triggers::squad_spawns(&game, l)).unwrap_or_default();
    let start = spawns.leader(start_character(rules.character));
    let mut player = player_at_start(start, &spawns);
    // (a deathmatch's picked character plays its own type: its game-options character's `mp_*` type
    // or a Reloaded class's; BF_CHARACTER still wins as a test hook, as start_character reads it)
    if std::env::var("BF_CHARACTER").is_err() {
        if let Some(kind) = rules.character_type {
            seat_deathmatch_type(&game, &mut player, kind);
        }
    }
    // (a deathmatch's player on its team's side, #852: the join page's colour + 3, No Allegiance 7;
    // 0x89080 at 0x8913a)
    if slots {
        player.team = damage::deathmatch_side(color);
    }
    let mut squad = squad_at_start(start, deathmatch, &spawns);
    // (the player's side's member numbers before the radar seats them below: a match's team points
    // go by them; None where the player is alone or a test hook or spawn-trigger put it:
    // play_bots.rs `own_side`, `start_match`)
    let side = play_bots::own_side(&player, &squad, deathmatch, spawns.of(start).is_some());
    if let Some(members) = &team {
        take_team(&game, members, &mut player, &mut squad);
    }
    damage::set_bot_match(bot_squads > 0 || enemy.is_some());
    damage::set_slots(slots);
    // (the other team's squad and the bot squads, then where every squad starts: each together,
    // the squads apart, #792: play_bots.rs `start_match`; kept for a squad deathmatch's rounds,
    // play_match.rs `next_round`)
    let mut added = vec![];
    if let Some(members) = &enemy {
        added.push(play_bots::spawn_enemy(&mut squad, members, damage::BOT_TEAMS[0], 1 + bot_squads * play_bots::SQUAD_SIZE));
    }
    added.extend(play_bots::spawn(&mut squad, bot_squads));
    // (a deathmatch's bots, each on its slot's point and the player on start_point0, #852: the player
    // stays where a test hook put it)
    let made = if slots {
        let made = play_bots::spawn_slots(&game, &mut squad, &bots);
        let hooked = std::env::var("BF_START").is_ok() || test_goto().is_some();
        play_bots::start_slots(&mut player, &mut squad, &made, !hooked);
        // (each one's brain once it stands there, #854, and the line of its difficulty, #809: its own
        // level's n, or the match's)
        play_bots::give_brains(&game, &mut squad, &made, &difficulty);
        made
    } else {
        vec![]
    };
    // (its slots, the player's and each bot's: their respawns and records, #853, play_slots.rs; none on
    // any other map)
    commands.insert_resource(slots::Slots::begin(slots, &player, &squad, &made));
    let start = if added.is_empty() {
        play_bots::MatchStart::default()
    } else {
        play_bots::start_match(&mut player, &mut squad, side.as_deref(), rules.team, added)
    };
    // (a squad deathmatch's other squads hunt, each character with a bot's brain, #936: temporary until #856;
    // before their bodies load)
    play_bots::give_squad_brains(&game, &mut squad, &start, &squad_map);
    commands.insert_resource(start);
    // the test map starts with the player's character alone, or the squad its hooks ask for
    // (#302, play_testsquad.rs); any other map with its own squad
    if test_map {
        testsquad::start(&game, &mut player, &mut squad, deathmatch);
    }
    // (#938) a match's start, a replayed one's too: the controlled character's weapon panel opens with both switch sounds
    player.panel_due = weapon_panel::match_start(multiplayer, &rules);
    // (the map's squad slots, which the test tools' squad menu changes and the map editor's play
    // makes its squad from)
    commands.insert_resource(testsquad::Roster::of(&player, &squad));
    commands.insert_resource(player);
    commands.insert_resource(squad);
    commands.insert_resource(spawns);
    commands.insert_resource(GameData(game));
    commands.insert_resource(MapLevel(level));
    commands.insert_resource(Mode { deathmatch });
    commands.insert_resource(SoundCache::default());
    commands.insert_resource(TestDied::default());
    // (#928) the world's pair table starts empty on each map: its characters come in on the first pass
    // (play_pair_table.rs)
    commands.insert_resource(pair_table::PairTable::default());
    // (BF_TEST_SQUAD_HP's entries run again on each map, as BF_TEST_DIE's does)
    heal::new_map();
}

/// Whether BF_TEST_DIE has killed the player yet on this level (once per level: the member who
/// takes over lives on).
#[derive(Resource, Default)]
struct TestDied(bool);

/// The player at the map's start: its squad spawn-trigger's transform where the level has one
/// for it (`spawns`, #102: the feet on the ground under it, as the game's position setter puts
/// a copy, and its template's inventory), else the map's start point (BF_START=<n> picks
/// another); with the test hooks' starting camera and place. On the map editor's ground (#194) on
/// its terrain or over it (`stand_y`): a hill at the flat floor's middle is stood on.
fn player_at_start(start: usize, spawns: &triggers::SquadSpawns) -> Player {
    // test hooks: starting camera (yaw in radians, 0 = behind the character)
    let mut p = Player::new(start);
    let env = |k: &str| std::env::var(k).ok().and_then(|s| s.parse::<f32>().ok());
    if let Some(v) = env("BF_CAMERA_YAW") { p.cam_yaw = v; }
    if let Some(v) = env("BF_CAMERA_PITCH") { p.cam_pitch = v.clamp(-camera::PITCH_LIMIT, camera::PITCH_LIMIT); }
    // (the level's triggers know it by its spawn's copy name, and it carries its template's
    // weapons, wherever a test hook starts it)
    if let Some(s) = spawns.of(start) {
        s.dress(&mut p);
    }
    let spawn = spawns.of(start).filter(|_| test_goto().is_none());
    if let Some(s) = spawn {
        p.position = s.feet - Vec3::Y * GROUND;
        p.fall_from = s.feet.y;
        p.yaw = s.yaw;
        p.cam_yaw = s.yaw;
        // out of the world until its spawn-trigger spawns it (the tutorial's opening at 17.1 s;
        // not under BF_TEST_GOTO / BF_SCRIPT, whose runs skip the level's start scripts:
        // play_script.rs, #222)
        p.absent = s.trigger != 0 && script::spawns_wait();
    } else if let Some(a) = world::arena() {
        // on a map: at its first start point (BF_START=<n> picks another), facing its way
        let n = std::env::var("BF_START").ok().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
        if let Some(&(at, yaw)) = a.starts.get(n % a.starts.len().max(1)) {
            p.position = Vec3::new(at.x, at.y + 1.0 - GROUND, at.z);
            p.yaw = yaw;
            p.cam_yaw = yaw;
            p.start_wall = true;
        }
    }
    if spawn.is_some() {
        p.prev_xz = Vec2::new(p.position.x, p.position.z);
        return p;
    }
    if let Some(g) = test_goto() {
        // a 5th value starts at that height (on the floor below it), e.g. on a roof; with no
        // floor below, on the steep face there if there's one (#264: it slides down it)
        let face = g.get(4).and_then(|&y| world::arena().filter(|a| a.floor_below(g[0], g[1], y, world::Body::Player).is_none())
            .and_then(|a| a.slope_below(g[0], g[1], y)));
        // (without a height: on the terrain there, or, with no terrain there, on the highest
        // floor: #292, m14_c's squad spawn at (-167.14, 87.95) stands on an object's floor with
        // no terrain under it, where the feet came out at GROUND, -1.05 m, under the floor)
        let ground = match g.get(4) {
            Some(&y) => world::arena().and_then(|a| a.floor_below(g[0], g[1], y, world::Body::Player)).map_or(y, |f| f.0),
            None => world::arena().and_then(|a| a.ground(g[0], g[1]).or_else(|| a.floor_below(g[0], g[1], f32::MAX, world::Body::Player).map(|f| f.0)))
                .unwrap_or(GROUND),
        };
        p.position = Vec3::new(g[0], ground + 1.0 - GROUND, g[1]);
        p.yaw = (-(g[2] - g[0])).atan2(-(g[3] - g[1]));
        p.cam_yaw = p.yaw;
        // (#919: a start point's own place, to 5 cm, is that start point's: the test of walking off one)
        p.start_wall = world::arena().is_some_and(|a| a.starts.iter().any(|s| s.0.xz().distance(Vec2::new(g[0], g[1])) < 0.05));
        if let Some((y, _)) = face {
            p.position.y = y - GROUND;
            p.prev_xz = Vec2::new(p.position.x, p.position.z);
            return p;
        }
    }
    p.position.y = stand_y(p.position.x, p.position.z, p.position.y + GROUND, world::Body::Player) - GROUND;
    p.prev_xz = Vec2::new(p.position.x, p.position.z);
    p
}

/// Test hook: BF_TEST_FALL=<m> starts the controlled character that many metres above the
/// floor it would stand on, falling from rest, so its landing takes a fall's damage from that
/// drop (FALL_HURT, FUN_0012b740; #157: a 37 m drop deals 164). The drop is measured from the
/// height it starts at, as the game's char+0x6e8 holds the height a fall began. Called once its
/// body is loaded (`spawn_player`: loading stands a character on its feet).
fn test_fall(p: &mut Player) {
    let Some(m) = std::env::var("BF_TEST_FALL").ok().and_then(|v| v.trim().parse::<f32>().ok()).filter(|&m| m > 0.0) else { return };
    p.action = Action::JumpFall;
    p.height = m;
    p.vy = 0.0;
    p.air_velocity = Vec3::ZERO;
    p.fall_from = p.position.y + GROUND + m;
    p.was_air = true;
}

/// The rest of the squad (none in deathmatch): on a level whose spawn-triggers spawn its squad
/// (`spawns`, #102), the members it has, each at its own spawn as `player_at_start` puts the
/// leader (the tutorial has Tex alone); otherwise all four, in formation ahead of the start
/// character (`FORMATION`, turned to the start point's facing).
fn squad_at_start(start: usize, deathmatch: bool, spawns: &triggers::SquadSpawns) -> Squad {
    if !spawns.0.is_empty() {
        let members = spawns.0.iter().filter(|s| s.slot != start).map(|s| {
            let mut m = Player::new(s.slot);
            m.position = s.feet - Vec3::Y * GROUND;
            m.fall_from = s.feet.y;
            m.prev_xz = Vec2::new(m.position.x, m.position.z);
            m.yaw = s.yaw;
            m.cam_yaw = s.yaw;
            m.surface = usize::MAX;
            s.dress(&mut m);
            // (out of the world until its spawn-trigger spawns it, as the leader: #222)
            m.absent = s.trigger != 0 && script::spawns_wait();
            m
        }).collect();
        return Squad(if deathmatch { vec![] } else { members });
    }
    // the rest of the squad, in formation ahead of the start character (FORMATION)
    let origin = world::arena().and_then(|a| a.starts.get(std::env::var("BF_START").ok().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0) % a.starts.len().max(1)).copied());
    squad_around(start, origin, deathmatch, spawns)
}

/// The squad's leader `start` standing at `at` (its feet) facing `yaw`, the camera behind:
/// where the map editor's "play from here" puts it (play_editor.rs, #191). Out of any wall
/// there, as `squad_around` puts the others; on the map editor's ground on its terrain or over it
/// (`stand_y`, #194).
fn player_at(start: usize, at: Vec3, yaw: f32) -> Player {
    let mut p = Player::new(start);
    let xz = world::arena().map_or(at.xz(), |a| a.push_out(at.xz(), BODY_RADIUS, at.y, at.y + BODY_HEIGHT, STEP_UP, world::Body::Player));
    let feet = stand_y(xz.x, xz.y, at.y + STEP_UP, world::Body::Player);
    p.position = Vec3::new(xz.x, feet - GROUND, xz.y);
    p.prev_xz = xz;
    p.fall_from = feet;
    p.yaw = yaw;
    p.cam_yaw = yaw;
    // (BF_CAMERA_PITCH's pitch, as at the map's start, `player_at_start`: #191's review, #187)
    if let Some(v) = std::env::var("BF_CAMERA_PITCH").ok().and_then(|s| s.parse::<f32>().ok()) {
        p.cam_pitch = v.clamp(-camera::PITCH_LIMIT, camera::PITCH_LIMIT);
    }
    // (the follow camera starts on them, cut there: `camera::Rig`'s first frame)
    p
}

/// The squad but `start`, in formation round `origin` (a place and the way it faces; None: the
/// flat floor's origin, facing -z), each on the floor and out of the walls there (none in
/// deathmatch): the map's start (`squad_at_start`), or where the map editor's "play from here"
/// puts the leader (play_editor.rs). On a level whose spawn-triggers spawn its squad (`spawns`)
/// only the members it has come, keeping their spawns' names.
fn squad_around(start: usize, origin: Option<(Vec3, f32)>, deathmatch: bool, spawns: &triggers::SquadSpawns) -> Squad {
    let roster: Vec<usize> = if spawns.0.is_empty() { (0..SQUAD).collect() } else { spawns.0.iter().map(|s| s.slot).collect() };
    let members = roster.into_iter().filter(|&c| c != start).enumerate().map(|(slot, c)| {
        let mut m = Player::new(c);
        if let Some(s) = spawns.of(c) {
            s.dress(&mut m);
        }
        place_in_formation(&mut m, origin, slot);
        if slot == 0 {
            test_target(&mut m);
        }
        m
    }).collect();
    Squad(if deathmatch { vec![] } else { members })
}

/// Puts squad member `m` at formation place `place` (FORMATION) round `origin` (a place and the
/// way it faces; None: the flat floor's origin, facing -z): half the formation's spacing round a
/// place (a map's start, the map editor's play from here), its whole spacing round the flat
/// floor's origin; on the floor (under `origin`'s height + 1 m; on the map editor's ground on its
/// terrain or over it, `stand_y`, #194) and out of the walls there; a place past the edge of a map
/// that ends at its ground on the ground inside it (#674, play_editor_edge.rs `off_void`: a 16 m
/// ground's edge is in the formation's back rank), or on what the leader stands on there (#1022); one in
/// the rock of the map editor's volume ground,
/// or round a leader in a cave in the hill past the rock's cells, brought toward him into his cave
/// (#714, `into_cave`). `squad_around`'s, and the test map's squad menu's for a member it adds (#302,
/// play_testsquad.rs).
fn place_in_formation(m: &mut Player, origin: Option<(Vec3, f32)>, place: usize) {
    m.position = formation_place(origin, place);
    m.prev_xz = Vec2::new(m.position.x, m.position.z);
    m.surface = usize::MAX;
}

/// Where formation place `place` round `origin` is, as `Player::position` holds it (its y `GROUND`
/// under the feet): `place_in_formation`'s placement, which the squad's see-through copies share
/// (play_npc_ghost.rs).
fn formation_place(origin: Option<(Vec3, f32)>, place: usize) -> Vec3 {
    formation_place_on(world::arena().as_deref(), origin, place)
}

/// `formation_place` on the arena `a` (the current map's, or a test's own; None: no map).
fn formation_place_on(a: Option<&world::Arena>, origin: Option<(Vec3, f32)>, place: usize) -> Vec3 {
    let f = FORMATION[place % FORMATION.len()];
    let top = origin.map_or(GROUND, |(at, _)| at.y + 1.0);
    let mut position = match origin {
        Some((at, yaw)) => Vec3::new(at.x, 0.0, at.z) + Quat::from_rotation_y(yaw) * Vec3::new(f.x * 0.5, 0.0, f.y * 0.5),
        None => Vec3::new(f.x, 0.0, f.y),
    };
    // (its feet, for `off_void`, which looks for a floor from STEP_UP over them: round a map's start from `top`, as
    // `stand_y` does below, or a plate up to a step over the floor was something to stand on here and was missed
    // there, and the mate put on it fell out of the world, #1045)
    let feet = Vec3::new(position.x, origin.map_or(top - STEP_UP, |(at, _)| at.y), position.z);
    if let Some(on) = a.and_then(|a| editor_edge::off_void_on(a, feet, origin.map(|(at, _)| at), world::Body::Character)) {
        position = Vec3::new(on.x, 0.0, on.z);
    }
    // (#714: a place in the rock, or round a leader in a cave in the hill past it, in his cave)
    if let (Some(a), Some((at, _))) = (a, origin) {
        position = into_cave(a, position, at, top);
    }
    if let Some(a) = a {
        let feet = stand_y_on(Some(a), position.x, position.z, top, world::Body::Character);
        let q = a.push_out(Vec2::new(position.x, position.z), BODY_RADIUS, feet, feet + BODY_HEIGHT, STEP_UP, world::Body::Character);
        position = Vec3::new(q.x, 0.0, q.y);
    }
    position.y = stand_y_on(a, position.x, position.z, top, world::Body::Character) - GROUND;
    position
}

/// Test hook: BF_TEST_TARGET=1 stands `m`, the first squadmate, 8 m in front of a BF_TEST_GOTO
/// start (in the line of fire, for BF_TEST_FIRE), on the floor under 200 m. `squad_around`'s,
/// and the test map's start squad's (play_testsquad.rs `start`).
fn test_target(m: &mut Player) {
    if let (true, Some(g)) = (std::env::var("BF_TEST_TARGET").is_ok(), test_goto()) {
        m.position = Vec3::new(g[0], 0.0, g[1] - 8.0);
        m.position.y = floor_y(m.position.x, m.position.z, 200.0, world::Body::Character) - GROUND;
        m.prev_xz = Vec2::new(m.position.x, m.position.z);
    }
}

/// The entities there were when a map began: everything else is the map's, removed when it
/// ends.
#[derive(Resource, Default)]
struct Before(std::collections::HashSet<Entity>);

/// The map's initial snapshot precedes Startup on a direct start (#859).
fn snapshot_entities(mut commands: Commands, all: Query<Entity>) {
    commands.insert_resource(Before(all.iter().collect()));
}

/// The schedule just before PreStartup, after the initial state transition (#859).
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct StartupBegins;

/// The schedule just after PostStartup, once startup's entities exist (#859).
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct StartupEnds;

/// Entities present before Startup, so the first map is excluded from its additions (#859).
#[derive(Resource)]
struct BeforeStartup(std::collections::HashSet<Entity>);

/// Record the first map and other existing entities before the startup schedules (#859).
fn startup_begins(mut commands: Commands, all: Query<Entity>) {
    commands.insert_resource(BeforeStartup(all.iter().collect()));
}

/// Keep startup's new entities across map exits without keeping the first map (#859).
fn startup_ends(mut commands: Commands, from: Res<BeforeStartup>, before: Option<ResMut<Before>>, all: Query<Entity>) {
    if let Some(mut before) = before {
        before.0.extend(all.iter().filter(|e| !from.0.contains(e)));
    }
    commands.remove_resource::<BeforeStartup>();
}

/// What a map's end may remove (`despawn_map`): every entity but the window, a screenshot on its
/// way (BF_CAPTURE) with its observer, and a pad's entity (`GamepadSettings`, #863).
#[allow(clippy::type_complexity)]
type MapEntities<'w, 's> = Query<'w, 's, (Entity, Option<&'static ChildOf>),
    (Without<Window>, Without<GamepadSettings>, Without<bevy::render::view::screenshot::Screenshot>,
     Without<bevy::ecs::observer::Observer>)>;

/// Leaving a map: remove everything it spawned (its roots; children go with them, `despawn_map`), and its
/// collision. A screenshot on its way (BF_CAPTURE) is left to finish, with its observer (the
/// save to disk): the renderer marks it done a frame later, and panicked when it was gone, and
/// without the observer the last frame before the test tools' level switch wasn't saved (#116).
/// The screenshot and its observer go by themselves once it's saved. Startup's entities join
/// the first map's snapshot before play continues, so they survive its exit too (#859).
#[allow(clippy::type_complexity)]
fn end_play(mut commands: Commands, before: Option<Res<Before>>, all: MapEntities,
            mut cursor: Query<&mut Window, With<PrimaryWindow>>, mut saved: ResMut<focus::Saved>,
            mut turret: ResMut<turret_control::TurretControl>, mut hidden: ResMut<hud::HudHidden>, mut ride: ResMut<vehicles::VehicleControl>,
            mut driving: ResMut<driving::Driving>, mut hum: ResMut<vehicle_sound::Hum>, mut righting: ResMut<vehicle_righting::Righting>,
            (mut stats, game, me, mates): (ResMut<stats::Stats>, Option<Res<GameData>>, Option<Res<Player>>, Option<Res<Squad>>),
            mut fleet: ResMut<chopper::Fleet>, mut after: profile_stats::AfterGame) {
    // (the player's stats go with the world: folded into the running total, #214, play_stats.rs, and added
    // to the made profile's saved stats, "Saving...", #745, play_profile_stats.rs: the game's 0x7d6e0)
    let (mode, world) = stats::fold(&mut stats, game.as_deref().map(|g| &g.0), me.as_deref(), mates.as_deref());
    profile_stats::after_game(&mut after, mode, &world, game.as_deref().map(|g| &g.0), stats.logging());
    score_board::end(&mut commands);
    // (a grab saved across a lost focus belongs to this map: play_focus.rs)
    saved.0 = None;
    // (a turret the player runs is left with the map: play_turret_control.rs)
    turret_control::leave_map(&mut turret, &mut hidden);
    // (so is a hummer the player is in: play_vehicles.rs; and the driven hummers' bodies, play_driving.rs)
    vehicles::leave_map(&mut ride);
    driving::leave_map(&mut driving);
    // (and the righting of an overturned one, its hook's times too: play_vehicle_righting.rs)
    vehicle_righting::leave_map(&mut righting);
    // (and the sound of the hummers: play_vehicle_sound.rs)
    vehicle_sound::leave_map(&mut hum);
    // (and the choppers' flights, #562: play_chopper.rs)
    chopper::leave_map(&mut fleet);
    despawn_map(&mut commands, before.as_deref(), &all);
    world::Arena::uninstall();
    commands.insert_resource(ClearColor(Color::BLACK));
    if let Ok(mut w) = cursor.single_mut() {
        w.cursor_options.grab_mode = CursorGrabMode::None;
        w.cursor_options.visible = true;
    }
}

/// Removes the roots of what the map spawned: every entity not in its `Before` snapshot whose
/// parent is (children go with their root). A pad's entity is kept (#863): bevy_gilrs spawns a
/// pad first plugged in during a map after the snapshot, and keeps its gilrs id's entity across
/// an unplug (gilrs_system.rs, the Connected event's `get_entity`), so a removed one left that pad
/// dead for the rest of the run; `GamepadSettings` stays on the entity after a disconnect removes
/// `Gamepad`.
fn despawn_map(commands: &mut Commands, before: Option<&Before>, all: &MapEntities) {
    let new = |e: Entity| !before.is_some_and(|b| b.0.contains(&e));
    for (e, parent) in all.iter() {
        if new(e) && parent.is_none_or(|p| !new(p.parent())) {
            commands.entity(e).despawn();
        }
    }
}

fn main() {
    // a release build has no console (the `windows_subsystem` above): what it says goes to its log
    // file, logs\latest.log beside the exe, from here on (#765, play_release.rs); a debug build keeps
    // its console
    release::start_log();
    // the saves folder (#738), before anything looks for the game's files or writes them: its install file
    // says where the first-run setup put them when that isn't `game` beside the exe (#801, play_setup.rs),
    // and the lookup reads that folder first from here on, and --import writes it (play_saves.rs `start`;
    // #801's review). A test run reads none (play_settings.rs `private_run`), BF_PROMPT_SHEET's included
    let saves = saves::start();
    // --import <image.iso>  the disc's files imported from the player's image, on the console, and exit
    // (#763, play_import.rs): no window, no settings file, no game file read
    if let Some(code) = import::console() {
        std::process::exit(code);
    }
    // BF_PROMPT_SHEET=<file.png>  draw the key and mouse prompt sheet (#459, play_prompt_sheet.rs) and
    // exit: no window, no settings file, no saves, no map
    if let Some(out) = prompt_sheet::requested() {
        // (no window to say it on: without the game's files, what is missing and exit 1, #762)
        game_files::check(false);
        let mut game = load_game().unwrap_or_else(|e| game_files::fail(&game_files::unreadable(e)));
        if let Err(e) = prompt_sheet::run(&mut game, &out) {
            eprintln!("prompt sheet: {e}");
            std::process::exit(1);
        }
        return;
    }
    // the settings file, first: the window is made from it below (its monitor), and its warnings
    // and BF_SETTINGS_LOG's table come before anything else the demo says (play_settings.rs)
    let config = settings::load();
    // the menu first: the window opens at once and the game data is read behind its loading
    // screen (AppState::Boot); a map straight away (BF_MAP, test hooks): read here first
    let test_map = testmap::requested();
    // (BF_MOVIES plays a briefing after the boot, whatever other hooks are set)
    let menu_first = !test_map && (menu::wanted() || briefing::requested().is_some());
    // (an image named on the command line, #763: a run that starts a map imports it on the console
    // first; the front end's, in the first-run setup as its boot starts, play_menu.rs `start_boot`, #801)
    if !menu_first {
        import::first_on_console();
    }
    // the game's files (#762, play_game_files.rs): a run that can't find them and has no screen to
    // say it on for a player (a test run, BF_SETTINGS set, a BF_EDITOR_ hook, a map straight away)
    // says what is missing and stops here; a player's run opens its window, and its boot puts the
    // message up
    game_files::check(menu_first);
    // (--test with BF_MAP: the test tools on that map, play_testworld.rs)
    let mut map = std::env::var("BF_MAP").unwrap_or_else(|_| if test_map { "flat".into() } else { "sdm_e34".into() });
    let mut loaded = None;
    // (the map file BF_TEST_MAP_FILE names, #188: its level is the map, and it's loaded on it,
    // play_editor_maps.rs)
    let mut map_files = None;
    if !menu_first {
        let mut game = load_game().unwrap_or_else(|e| game_files::fail(&game_files::unreadable(e)));
        if editor_maps::requested() {
            map_files = editor_maps::start_file(&game, &mut map);
        }
        let level = load_map(&mut game, &map);
        if test_map {
            testmap::load_weapon_data(&mut game);
        }
        let start = start_character(None);
        // BF_DUMP_TYPES=1  the character types of the loaded archives (character_type.rs:
        // `character_type_report`), their placements and the squad's check, and exit; `all`:
        // every archive of data/ loaded first (the whole cast: 128 types, 542 placements);
        // BF_DUMP_TYPES_FAST=1 leaves the models unloaded. The demo's deathmatch classes (#394,
        // character_class.rs) whose base types are loaded follow the totals, with the columns of
        // the sdm types' rule each class and squad deathmatch type doesn't satisfy
        if let Ok(which) = std::env::var("BF_DUMP_TYPES") {
            if which == "all" {
                dump_all_archives(&mut game);
            }
            // (Reloaded's own types of the types loaded, #394 and #832: listed after the data's types,
            // the classes with the columns of the rule each squad deathmatch type and class doesn't
            // satisfy, then the rest)
            game.add_classes();
            // (the data's Feral Meancast types have no portrait of their own: Reloaded's own derives one)
            game.feral_meancast_portraits();
            for line in game.character_type_report(std::env::var("BF_DUMP_TYPES_FAST").is_err(), &CHARACTERS[..SQUAD]) {
                println!("{line}");
            }
            return;
        }
        // BF_DUMP_FACES=<dir>  write Reloaded's own derived portraits (#400, #401 and the Feral
        // Meancast's: the Red Hand's, the three mutants' and the Feral Meancast's,
        // `character_class::DERIVED_FACES`) as `<dir>/<name>.rgba`, the raw RGBA8 texels of
        // `Game::texture_rgba` (32 x 32, the picture's bottom row first), and exit
        if let Ok(dir) = std::env::var("BF_DUMP_FACES") {
            std::fs::create_dir_all(&dir).ok();
            // (the derived faces' source libraries: the Feral Meancast's picture is splash_screen's,
            // which the pending archives would reach only after many)
            game.load_derived_face_sources(&data_dir());
            for face in &bf_viewer::bf::character_class::DERIVED_FACES {
                match game.texture_rgba(bf_viewer::bf::hash::h(face.name)) {
                    Some((w, hh, px)) => {
                        println!("{}: {w} x {hh}", face.name);
                        std::fs::write(format!("{dir}/{}.rgba", face.name), px).ok();
                    }
                    None => println!("{}: its source {} isn't in the loaded data", face.name, face.source),
                }
            }
            return;
        }
        // BF_DUMP_MUSIC=<file.wav>  write the map's music track and exit
        if let Ok(out) = std::env::var("BF_DUMP_MUSIC") {
            let tracks = Game::load_music(&data_dir(), &map).unwrap_or_default();
            if let Some((name, wav)) = tracks.first() {
                std::fs::write(&out, wav).ok();
                println!("{name} -> {out}");
            }
            std::process::exit(0);
        }
        // BF_DUMP_SOUND_IDS=<dir>:<hex id>,<hex id>...  decode sound ids (or `all`) to WAV files and exit
        if let Some((dir, ids)) = std::env::var("BF_DUMP_SOUND_IDS").ok().as_deref().and_then(|v| v.rsplit_once(':')) {
            std::fs::create_dir_all(dir).ok();
            let ids: Vec<u32> = if ids == "all" { game.sounds.ids() } else {
                ids.split(',').filter_map(|x| u32::from_str_radix(x.trim().trim_start_matches("h_"), 16).ok()).collect()
            };
            for id in ids {
                match game.sounds.pcm(id) {
                    Some((rate, pcm)) => {
                        let path = format!("{dir}/{id:08x}.wav");
                        std::fs::write(&path, bf_viewer::bf::audio::wav_bytes(rate, &pcm)).ok();
                        println!("{id:08x} {rate} Hz {:.2} s", pcm.len() as f32 / rate as f32);
                    }
                    None => println!("{id:08x} not found"),
                }
            }
            return;
        }
        // BF_DUMP_TEXTURE=<path>:<hex id>  the decoded RGBA of a texture, as the viewer uploads it
        // (raw: u32 width, u32 height, then rows), and exit
        if let Some((path, id)) = std::env::var("BF_DUMP_TEXTURE").ok().as_deref().and_then(|v| v.rsplit_once(':')) {
            if let Some((w, h, px)) = u32::from_str_radix(id, 16).ok().and_then(|id| game.texture_rgba(id)) {
                std::fs::write(path, [w.to_le_bytes(), h.to_le_bytes()].concat().into_iter().chain(px).collect::<Vec<u8>>()).ok();
            }
            return;
        }
        // BF_ANIM_PROBE=<name>,<name>...  each character's clips by script name: duration and events
        if let Ok(names) = std::env::var("BF_ANIM_PROBE") {
            for (name, _) in game.characters.clone() {
                let Ok(model) = Character::load(&game, &name, 0) else { continue };
                for n in names.split(',') {
                    match model.anim_by_name(n) {
                        Some(c) => {
                            let a = &model.anims[c];
                            let ev: Vec<String> = game.events(a.event_channel).iter().map(|(t, e)| format!("{t:.2}:{e:08x}")).collect();
                            let root = locomotion::root_delta(&model, &game, c, 0.0, a.duration - 1e-3);
                            println!("{name:7} {n:24} clip {c:3} {:.2}s bones {:3} root {:.2} speed {:?} events [{}]", a.duration, a.targets.len(), root, a.move_speed, ev.join(" "));
                        }
                        None => println!("{name:7} {n:24} -"),
                    }
                }
            }
            return;
        }
        // BF_DUMP_HITPOINTS=1: each character's hitpoints and damage-type factors, and exit
        if std::env::var("BF_DUMP_HITPOINTS").is_ok() {
            let mut hp: Vec<_> = game.character_hitpoints.iter().collect();
            hp.sort_by(|a, b| a.0.cmp(b.0));
            for (name, hp) in hp {
                println!("{name:12} {hp}  damage-type factors {:?}", game.character_damage_factors.get(name).cloned().unwrap_or_default());
            }
            return;
        }
        if std::env::var("BF_DUMP_WEAPONS").is_ok() {
            dump_weapons(&game);
            return;
        }
        if let Ok(dir) = std::env::var("BF_DUMP_SOUNDS") {
            dump_sounds(&mut game, start, &dir);
            return;
        }
        // (a test session plays a deathmatch arena alone, as its level switch does: by the
        // game's level list, play_testworld.rs `arena`)
        let deathmatch = std::env::var("BF_NO_SQUAD").is_ok() || std::env::var("BF_DEATHMATCH").is_ok()
            || (test_map && testworld::arena(&game, &map));
        loaded = Some(LoadedMap { game, level, deathmatch, map: map.clone(), test: test_map });
    }
    let mut app = App::new();
    // (the window is made from the video settings before it shows, play_video.rs `window`: its mode, size, monitor
    // and VSync, none of them under BF_BACKGROUND or BF_CAPTURE (whose own rules shape it, play_background.rs, and the
    // first of which leaves the gamepads out); BF_WINDOW_MONITOR is the monitor's hook)
    let mut plugins = DefaultPlugins.set(WindowPlugin { primary_window: Some(video::window(&config.settings)), ..default() });
    if background::on() {
        plugins = plugins.disable::<bevy::gilrs::GilrsPlugin>();
    }
    // (a capture's frames repeat from one run to the next: pipelines built as they're queued and no
    // compute threads here, no indirect drawing below in `plugin`, one thread per schedule in
    // `finish`: play_determinism.rs)
    plugins = determinism::configure(plugins);
    app.add_plugins(plugins)
        .insert_resource(ClearColor(Color::BLACK))
        .insert_resource(AmbientLight { brightness: 220.0, ..default() })
        .init_state::<AppState>();
    // Direct starts enter Playing before Startup. Bracket the startup schedules so only their
    // additions join the map's snapshot (#859), leaving the first map itself removable.
    let mut order = app.world_mut().resource_mut::<MainScheduleOrder>();
    order.insert_startup_before(PreStartup, StartupBegins);
    order.insert_startup_after(PostStartup, StartupEnds);
    app.add_systems(StartupBegins, startup_begins).add_systems(StartupEnds, startup_ends);
    // (the settings as the file, the environment and the defaults made them; the saving system when
    // there is a file to write)
    settings::install(&mut app, config);
    // (the saves folder beside the settings file, #738: a resource for the later save tickets, no system;
    // BF_SAVE_LOG says what the folder holds; read first above, for the game files' folder, #801)
    saves::plugin(&mut app, saves);
    // (the player profiles, #744: the made ones from the saves folder, the last one in force with its options in
    // the settings; no system)
    profiles::plugin(&mut app);
    // (the profiles' saved stats, #745: SELECT PROFILE's panel; the save after a game is `end_play`'s; no
    // system)
    profile_stats::plugin(&mut app);
    // (the DNA unlocks, #739: the install file's, read once over common's defaults; the front end's once its
    // boot has read common, #872; no system)
    unlocks::plugin(&mut app, menu_first);
    // (the campaigns' saves, #741: SELECT CAMPAIGN's messages shown; the last campaign is the store's
    // `GlobalData`; no system)
    campaign_saves::plugin(&mut app);
    background::plugin(&mut app);
    // (the window's icon: the exe's splash_screen picture resource in a local build (build.rs), else
    // the game's picture h_10198036 read from the imported files: play_icon.rs, #849)
    icon::plugin(&mut app);
    // (the graphics device's out-of-memory and lost-device handlers, #845: the log, a message box
    // and exit code 1 in place of a silent close: play_gpu_failure.rs)
    gpu_failure::plugin(&mut app);
    focus::plugin(&mut app);
    bf_viewer::level_scene::plugin(&mut app);
    // the front end; its pictures and sounds come from the game data
    menu::plugin(&mut app);
    // (the check for a newer release, #770: GitHub asked once a run on a thread, once the boot has read the
    // game's files and no first-run setup is up, never in a test run; the title names a newer one)
    update::plugin(&mut app);
    briefing::plugin(&mut app);
    // the font records and the mission flow (#226: the status line shows in every state)
    fonts::plugin(&mut app);
    mission::plugin(&mut app);
    if let Some(mut l) = loaded {
        let data = menu::gather(&mut l.game, &data_dir());
        menu::install(app.world_mut(), data);
        let movies = briefing::gather(&mut l.game);
        briefing::install(app.world_mut(), movies);
        let records = fonts::gather(&mut l.game);
        fonts::install(app.world_mut(), records);
        // straight into the map (BF_MAP or a test hook)
        app.insert_state(AppState::Playing);
        if test_map {
            app.insert_resource(testmap::TestMap::for_session());
        }
        let mut commands = app.world_mut().commands();
        // (BF_MATCH's limits on a map started with BF_MAP: play_match.rs)
        begin_play(&mut commands, l, match_rules::Rules::from_env());
        app.world_mut().flush();
        // (before the plugins make the maps' state: this one has the file waiting for the first map)
        if let Some(files) = map_files {
            app.insert_resource(files);
        }
    }
    let playing = in_state(AppState::Playing);
    // (the map editor's edit mode has no character to drive or follow: play_editor.rs)
    let editing = || in_state(editor::EditorMode::Edit);
    app.add_plugins((hud::plugin, grenade::plugin, gas::plugin, energy::plugin, sonic::plugin, sentry::plugin, roller::plugin, fx::plugin, dna::plugin, pickups::plugin, text::plugin, deathcam::plugin, testmap::plugin, scenery::plugin, ammo::plugin))
        .add_plugins(bf_viewer::ale_fx::plugin)
        .add_plugins(shots::plugin)
        .add_plugins(missile::plugin)
        .add_plugins(bolts::plugin)
        .add_plugins(rays::plugin)
        .add_plugins(minigun::plugin)
        .add_plugins(shake::plugin)
        .add_plugins(effects::plugin)
        .add_plugins(skills::plugin)
        .add_plugins(effect_skills::plugin)
        .add_plugins(corpse_eater::plugin)
        .add_plugins(phase::plugin)
        .add_plugins(ground_pound::plugin)
        .add_plugins(bio::plugin)
        .add_plugins(molotov::plugin)
        .add_plugins(breath::plugin)
        .add_plugins(damage::plugin)
        .add_plugins(liquids::plugin)
        .add_plugins(reticle::plugin)
        .add_plugins(targeting::plugin)
        .add_plugins(enemies::plugin)
        .add_plugins(ragdoll::plugin)
        .add_plugins(vengar::plugin)
        // (after the Vengar view's: its pass follows that one's in the render graph)
        .add_plugins(scope_view::plugin)
        // (the Video tab's window, frame cap and brightness pass: after the glare's, the Vengar view's and the scope's passes,
        // whose labels the brightness pass is ordered between, play_brightness.rs)
        .add_plugins(video::plugin)
        // (after scope_view and video: its render-graph edges name their labels)
        .add_plugins(dof::plugin)
        .add_plugins(radar_disc::plugin)
        .add_plugins(warmup::plugin)
        .add_plugins(ui_guard::plugin)
        .add_plugins(stealth::plugin)
        .add_plugins(flags::plugin)
        .add_plugins(objectives::plugin)
        .add_plugins(triggers::plugin)
        .add_plugins(triggers::sounds::plugin)
        .add_plugins(script::plugin)
        .add_plugins(script_body::plugin)
        .add_plugins(brain::plugin)
        .add_plugins(orders::plugin)
        .add_plugins(placed_fx::plugin)
        .add_plugins(lamps::plugin)
        .add_plugins(camera::plugin)
        .add_plugins(inventory::plugin)
        .add_plugins(itembox::plugin)
        .add_plugins(usables::plugin)
        .add_plugins(special_use::plugin)
        .add_plugins(power_blade::plugin)
        .add_plugins(weapon_pickups::plugin)
        .add_plugins(pickup_spawns::plugin)
        .add_plugins(powerups::plugin)
        .add_plugins(item_pickups::plugin)
        .add_plugins(kingman::plugin)
        .add_plugins(vision::plugin)
        .add_plugins(faces::plugin)
        .add_plugins(chatter::plugin)
        .add_plugins(squad_menu::plugin)
        .add_plugins(pause_menu::plugin)
        .add_plugins(nav::plugin)
        .add_plugins(routes::plugin)
        .add_plugins(speed::plugin)
        .add_plugins(follow::plugin)
        .add_plugins(title::plugin)
        .add_plugins(goals::plugin)
        .add_plugins(cover::plugin)
        .add_plugins(hud_fade::plugin)
        .add_plugins(fallback::plugin)
        .add_plugins(throw::plugin)
        .add_plugins(ai_triggers::plugin)
        .add_plugins(demo_music::plugin)
        .add_plugins(sound_classes::plugin)
        .add_plugins(determinism::plugin)
        .add_plugins(first_person::plugin)
        .add_plugins(turrets::plugin)
        .add_plugins(turret_control::plugin)
        .add_plugins(turret_gun::plugin)
        .add_plugins(turret_hud::plugin)
        .add_plugins(turret_reprogram::plugin)
        .add_plugins(turret_ai::plugin)
        .add_plugins(turret_ray::plugin)
        .add_plugins(weapon_voice::plugin)
        .add_plugins(turret_contacts::plugin)
        .add_plugins(placed_turrets::plugin)
        // (after the turrets': its schedule goes after theirs)
        .add_plugins(cash_display::plugin)
        // (after the cash display's: the ride's schedule goes after that one's, so the schedules before it keep their order)
        .add_plugins(vehicles::plugin)
        // (in the ride's schedule, which the one before makes)
        .add_plugins(driving::plugin)
        .add_plugins(vehicle_camera::plugin)
        .add_plugins(vehicle_hud::plugin)
        // (the hummer's sound: in the ride's schedule too, after the view)
        .add_plugins(vehicle_sound::plugin)
        // (the hummer's horn, #645: in the ride's schedule too, after the view)
        .add_plugins(vehicle_horn::plugin)
        // (a hummer driven into deep liquid floods and stalls, #650: in the ride's schedule too, after the view)
        .add_plugins(vehicle_liquid::plugin)
        // (its systems only with its hooks: last, so the others' schedules are as they were)
        .add_plugins(moving::plugin)
        // (a hummer's death and its wreck, #559: in the ride's schedule too)
        .add_plugins(vehicle_wreck::plugin)
        // (what a driven hummer runs into and what hurts it, #557: in the ride's schedule too, around the drive)
        .add_plugins(vehicle_impacts::plugin)
        // (an overturned hummer righted by Y, #635: its resource alone; its work is in the ride's existing systems)
        .add_plugins(vehicle_righting::plugin)
        // (the AI and a driven hummer, #558: in the ride's schedule too, after the impacts)
        .add_plugins(vehicle_ai::plugin)
        // (the squad mates riding along, #561: in the ride's schedule too, after the drive)
        .add_plugins(vehicle_riders::plugin)
        // (a damaged hummer's smoke, sparks, fire and misfires, #663: in the ride's schedule too, after the wreck and the view; last, so
        // the others' systems are added as they were)
        .add_plugins(vehicle_damage::plugin)
        // (the hummers the map editor puts down, #662: a schedule of its own just before the ride's, so the others' schedules and systems
        // keep their order; last)
        .add_plugins(placed_vehicles::plugin)
        // (the player's stats, #214: its resource alone; its counts are made in the existing systems)
        .add_plugins(stats::plugin)
        // (squad deathmatch's rounds and banners, #800: a schedule of its own after `Update`, where the match's clock and score
        // stay, `match_rules::update` below)
        .add_plugins(match_rules::plugin)
        // (flying a chopper, #562: in the ride's schedule; last, so the others' systems are added as they were)
        .add_plugins(chopper::plugin)
        // (a deathmatch's slots, #853: their respawns in a schedule of their own at the frame's start, their credit and
        // end in another after the match's, which must be in place first; last, so the others' systems are added as
        // they were)
        .add_plugins(slots::plugin)
        .add_plugins(score_board::plugin)
        // (the deathmatch's kill message, #886: after the cash display's and the score board's, whose schedules its two
        // go before and after)
        .add_plugins(kill_message::plugin)
        // (a match's results screen, #217: its buttons in a schedule before `Update`, its timing in one
        // after the score board's, which must be in place first; added after the kill message's, so that
        // `ResultsUpdate` runs right after `ScoreUpdate` and the kill line's schedule stays the frame's last)
        .add_plugins(results::plugin)
        // (the world's pair table for the deathmatch bots' sight, #928: its resource alone, no system; its pass runs in
        // `update_player`, before the brains)
        .add_plugins(pair_table::plugin)
        // (the memory log and the hook that plays a match again, #1058: systems only with those hooks)
        .add_plugins(memory::plugin)
        // (two leaks of bevy's renderer closed, #1058: one in the render world, one in `Last`)
        .add_plugins(render_leaks::plugin)
        .init_resource::<UsePanel>()
        .init_resource::<AiHits>()
        .init_resource::<GameRandom>()
        .add_systems(OnEnter(AppState::Playing), (snapshot_entities, setup).chain())
        .add_systems(OnExit(AppState::Playing), end_play)
        .add_systems(Update, (spawn_player, read_input.run_if(not(editing())), squad_control, doors, update_player, play_sounds,
                               follow_camera.run_if(not(editing())), update_weapons, move_tracers, projectiles, update_hud, slide_dust, capture)
            .chain().run_if(playing.clone()))
        .add_systems(Update, lamp_characters.after(update_player).run_if(playing.clone()))
        .add_systems(Update, spawn_splashes.after(update_player).run_if(playing.clone()))
        .add_systems(Update, turn_sky.run_if(playing.clone()))
        .add_systems(Update, run_liquid_clock.run_if(playing.clone()))
        .add_systems(Update, (back_to_menu, audio_probe, match_rules::update).run_if(playing))
        .add_systems(PostUpdate, bf_viewer::level_scene::follow_sky.before(bevy::transform::TransformSystem::TransformPropagate));
    // (one thread for every schedule, and the app's clock the capture's: after every plugin has added its own)
    determinism::finish(&mut app);
    // (an error exit, `AppExit::error`, is the process's exit code too: with `run`'s answer left unread the
    // process ended with 0. A run with nobody at its menus ends with 1 on a map that doesn't load,
    // play_menu.rs `finish_loading`, #1062)
    if let AppExit::Error(code) = app.run() {
        std::process::exit(code.get().into());
    }
}

#[path = "play_match.rs"]
pub(crate) mod match_rules;
#[path = "play_slots.rs"]
mod slots;
#[path = "play_pair_table.rs"]
mod pair_table;
#[path = "play_kill_message.rs"]
mod kill_message;
#[path = "play_round_banner.rs"]
mod round_banner;
#[path = "play_round_hummers.rs"]
mod round_hummers;
mod play_bots;

#[path = "play_hud.rs"]
mod hud;
#[path = "play_portrait_parts.rs"]
mod portrait_parts;
#[path = "play_faces.rs"]
mod faces;
#[path = "play_grenade.rs"]
mod grenade;
#[path = "play_gas.rs"]
mod gas;
#[path = "play_energy.rs"]
mod energy;
#[path = "play_sonic.rs"]
mod sonic;
#[path = "play_sentry.rs"]
mod sentry;
#[path = "play_roller.rs"]
mod roller;
#[path = "play_fx.rs"]
mod fx;
#[path = "play_dna.rs"]
mod dna;
#[path = "play_pickups.rs"]
mod pickups;
#[path = "play_inventory.rs"]
mod inventory;
#[path = "play_itembox.rs"]
mod itembox;
#[path = "play_text.rs"]
mod text;
#[path = "play_deathcam.rs"]
mod deathcam;
#[path = "play_testmap.rs"]
mod testmap;
#[path = "play_testtools.rs"]
mod testtools;
#[path = "play_testworld.rs"]
mod testworld;
#[path = "play_testscenery.rs"]
mod testscenery;
#[path = "play_testsquad.rs"]
mod testsquad;
#[path = "play_testpickups.rs"]
mod testpickups;
#[path = "play_testgallery.rs"]
mod testgallery;
#[path = "play_testfx.rs"]
mod testfx;
#[path = "play_editor.rs"]
mod editor;
#[path = "play_editor_screen.rs"]
mod editor_screen;
#[path = "play_invincible.rs"]
mod invincible;
#[path = "play_editor_freeze.rs"]
mod editor_freeze;
#[path = "play_editor_select.rs"]
mod editor_select;
#[path = "play_editor_ground.rs"]
mod editor_ground;
#[path = "play_editor_volume.rs"]
mod editor_volume;
#[path = "play_editor_cubes.rs"]
mod editor_cubes;
#[path = "play_editor_edge.rs"]
mod editor_edge;
#[path = "play_editor_paint.rs"]
mod editor_paint;
#[path = "play_editor_pools.rs"]
mod editor_pools;
#[path = "play_editor_maps.rs"]
mod editor_maps;
#[path = "play_editor_lights.rs"]
mod editor_lights;
#[path = "play_editor_effects.rs"]
mod editor_effects;
#[path = "play_editor_fog.rs"]
mod editor_fog;
#[path = "play_editor_lighting.rs"]
mod editor_lighting;
#[path = "play_editor_indoor.rs"]
mod editor_indoor;
#[path = "play_editor_shade.rs"]
mod editor_shade;
#[path = "play_gun_choice.rs"]
mod gun_choice;
#[path = "play_thumbs.rs"]
mod thumbs;
#[path = "play_npc_ghost.rs"]
mod npc_ghost;
#[path = "play_menu.rs"]
mod menu;
#[path = "play_briefing.rs"]
mod briefing;
#[path = "play_fonts.rs"]
mod fonts;
#[path = "play_prompt_sheet.rs"]
mod prompt_sheet;
#[path = "play_mission.rs"]
mod mission;
#[path = "play_scenery.rs"]
mod scenery;
#[path = "play_effects.rs"]
mod effects;
#[path = "play_ammo.rs"]
mod ammo;
#[path = "play_shots.rs"]
mod shots;
#[path = "play_missile.rs"]
mod missile;
#[path = "play_bolts.rs"]
mod bolts;
#[path = "play_rays.rs"]
mod rays;
#[path = "play_minigun.rs"]
mod minigun;
#[path = "play_ground_pound.rs"]
mod ground_pound;
#[path = "play_shake.rs"]
mod shake;
#[path = "play_skills.rs"]
mod skills;
#[path = "play_effect_skills.rs"]
mod effect_skills;
#[path = "play_mirror_arm.rs"]
mod mirror_arm;
#[path = "play_holster.rs"]
mod holster;
#[path = "play_reach.rs"]
mod reach;
#[path = "play_air_strike.rs"]
mod air_strike;
#[path = "play_wrath.rs"]
mod wrath;
#[path = "play_breath.rs"]
mod breath;
#[path = "play_cloak.rs"]
mod cloak;
#[path = "play_molotov_mutant.rs"]
mod molotov;
#[path = "play_corpse_eater.rs"]
mod corpse_eater;
#[path = "play_phase.rs"]
mod phase;
#[path = "play_char_fade.rs"]
mod char_fade;
#[path = "play_bio.rs"]
mod bio;
#[path = "play_background.rs"]
mod background;
/// The window's icon, the exe's own (build.rs): the game's splash_screen picture h_10198036.
#[path = "play_icon.rs"]
mod icon;
/// The graphics device's failures (#845): out of memory or lost, a message box and exit code 1.
#[path = "play_gpu_failure.rs"]
mod gpu_failure;
/// What a release build adds (#765): the version's words, and the log file in the console's place.
#[path = "play_release.rs"]
mod release;
/// The check for a newer release (#770): GitHub asked once a run, the title's line when one is out.
#[path = "play_update.rs"]
mod update;
#[path = "play_video.rs"]
mod video;
#[path = "play_brightness.rs"]
mod brightness;
#[path = "play_settings.rs"]
mod settings;
#[path = "play_saves.rs"]
mod saves;
#[path = "play_profiles.rs"]
mod profiles;
/// The made profiles' saved stats (#745): added to after every game, shown on SELECT PROFILE's panel.
#[path = "play_profile_stats.rs"]
mod profile_stats;
/// The game's files at the start (#762): the check `main` makes, and the screen a player gets
/// without them.
#[path = "play_game_files.rs"]
mod game_files;
/// The import of the disc's files from the player's image (#763): `--import`, an image named first on
/// the command line, and the import's thread for the first-run setup.
#[path = "play_import.rs"]
mod import;
/// The first-run setup (#801): the pages that take a player from no game files to the menu (the disc,
/// the folder, ffmpeg, the copy), in the place of #762's message (play_game_files.rs).
#[path = "play_setup.rs"]
mod setup;
/// The first-run setup's look (#801): its panel, lines, buttons and fonts.
#[path = "play_setup_look.rs"]
mod setup_look;
#[path = "play_unlocks.rs"]
mod unlocks;
#[path = "play_campaign_saves.rs"]
mod campaign_saves;
#[path = "play_focus.rs"]
mod focus;
#[path = "play_damage.rs"]
mod damage;
#[path = "play_reticle.rs"]
mod reticle;
#[path = "play_targeting.rs"]
mod targeting;
#[path = "play_enemies.rs"]
mod enemies;
#[path = "play_ragdoll.rs"]
mod ragdoll;
#[path = "play_vengar.rs"]
mod vengar;
#[path = "play_scope_view.rs"]
mod scope_view;
#[path = "play_dof.rs"]
mod dof;
#[path = "play_radar_disc.rs"]
mod radar_disc;
#[path = "play_ui_guard.rs"]
mod ui_guard;
#[path = "play_warmup.rs"]
mod warmup;
#[path = "play_stealth.rs"]
mod stealth;
#[path = "play_triggers.rs"]
mod triggers;
#[path = "play_flags.rs"]
mod flags;
#[path = "play_objectives.rs"]
mod objectives;
#[path = "play_score_board.rs"]
mod score_board;
#[path = "play_results.rs"]
mod results;
#[path = "play_script.rs"]
mod script;
#[path = "play_script_body.rs"]
mod script_body;
#[path = "play_script_walk.rs"]
mod script_walk;
#[path = "play_brain.rs"]
mod brain;
#[path = "play_orders.rs"]
mod orders;
#[path = "play_placed_fx.rs"]
mod placed_fx;
#[path = "play_lamps.rs"]
mod lamps;
#[path = "play_camera.rs"]
mod camera;
#[path = "play_liquids.rs"]
mod liquids;
#[path = "play_usables.rs"]
mod usables;
#[path = "play_special_use.rs"]
mod special_use;
#[path = "play_power_blade.rs"]
mod power_blade;
#[path = "play_weapon_pickups.rs"]
mod weapon_pickups;
#[path = "play_weapon_panel.rs"]
mod weapon_panel;
#[path = "play_pickup_spawns.rs"]
mod pickup_spawns;
#[path = "play_powerups.rs"]
mod powerups;
#[path = "play_item_pickups.rs"]
mod item_pickups;
#[path = "play_kingman.rs"]
mod kingman;
#[path = "play_vision.rs"]
mod vision;
#[path = "play_chatter.rs"]
mod chatter;
#[path = "play_squad_menu.rs"]
mod squad_menu;
#[path = "play_pause_menu.rs"]
mod pause_menu;
#[path = "play_nav.rs"]
mod nav;
#[path = "play_routes.rs"]
mod routes;
#[path = "play_speed.rs"]
mod speed;
#[path = "play_avoid.rs"]
mod avoid;
#[path = "play_follow.rs"]
mod follow;
#[path = "play_title.rs"]
mod title;
#[path = "play_goals.rs"]
mod goals;
#[path = "play_cover.rs"]
mod cover;
#[path = "play_hud_fade.rs"]
mod hud_fade;
#[path = "play_fallback.rs"]
mod fallback;
#[path = "play_vary.rs"]
mod vary;
#[path = "play_idle_vary.rs"]
mod idle_vary;
#[path = "play_bot_hunt.rs"]
mod bot_hunt;
#[path = "play_bot_close.rs"]
mod bot_close;
#[path = "play_idle_pick.rs"]
mod idle_pick;
#[path = "play_arm_aim.rs"]
mod arm_aim;
#[path = "play_restart.rs"]
mod restart;
#[path = "play_squad_hit.rs"]
mod squad_hit;
#[path = "play_heal.rs"]
mod heal;
#[path = "play_gun_poll.rs"]
mod gun_poll;
#[path = "play_throw.rs"]
mod throw;
#[path = "play_alarm.rs"]
mod alarm;
#[path = "play_alert.rs"]
mod alert;
#[path = "play_hide.rs"]
mod hide;
#[path = "play_hearing.rs"]
mod hearing;
#[path = "play_special_goals.rs"]
mod special_goals;
#[path = "play_ai_triggers.rs"]
mod ai_triggers;
#[path = "play_event_filter.rs"]
mod event_filter;
#[path = "play_demo_music.rs"]
mod demo_music;
#[path = "play_sound_classes.rs"]
mod sound_classes;
#[path = "play_determinism.rs"]
mod determinism;
#[path = "play_memory.rs"]
mod memory;
#[path = "play_render_leaks.rs"]
mod render_leaks;
#[path = "play_first_person.rs"]
mod first_person;
#[path = "play_turrets.rs"]
mod turrets;
#[path = "play_turret_control.rs"]
mod turret_control;
#[path = "play_turret_gun.rs"]
mod turret_gun;
#[path = "play_turret_hud.rs"]
mod turret_hud;
#[path = "play_turret_reprogram.rs"]
mod turret_reprogram;
#[path = "play_turret_ai.rs"]
mod turret_ai;
#[path = "play_turret_ray.rs"]
mod turret_ray;
#[path = "play_weapon_voice.rs"]
mod weapon_voice;
#[path = "play_turret_contacts.rs"]
mod turret_contacts;
#[path = "play_placed_turrets.rs"]
mod placed_turrets;
#[path = "play_cash_display.rs"]
mod cash_display;
#[path = "play_vehicles.rs"]
mod vehicles;
#[path = "play_driving.rs"]
mod driving;
#[path = "play_vehicle_camera.rs"]
mod vehicle_camera;
#[path = "play_vehicle_hud.rs"]
mod vehicle_hud;
#[path = "play_vehicle_sound.rs"]
mod vehicle_sound;
#[path = "play_vehicle_horn.rs"]
mod vehicle_horn;
#[path = "play_vehicle_liquid.rs"]
mod vehicle_liquid;
#[path = "play_moving.rs"]
mod moving;
#[path = "play_vehicle_wreck.rs"]
mod vehicle_wreck;
#[path = "play_vehicle_impacts.rs"]
mod vehicle_impacts;
#[path = "play_vehicle_righting.rs"]
mod vehicle_righting;
#[path = "play_vehicle_ai.rs"]
mod vehicle_ai;
#[path = "play_vehicle_riders.rs"]
mod vehicle_riders;
#[path = "play_vehicle_seated.rs"]
mod vehicle_seated;
#[path = "play_vehicle_gunners.rs"]
mod vehicle_gunners;
#[path = "play_vehicle_boarding.rs"]
mod vehicle_boarding;
#[path = "play_vehicle_damage.rs"]
mod vehicle_damage;
#[path = "play_placed_vehicles.rs"]
mod placed_vehicles;
#[path = "play_stats.rs"]
mod stats;
#[path = "play_chopper.rs"]
mod chopper;
use bf_viewer::arena as world;

/// The map's level (drawn at startup), if playing on one.
#[derive(Resource)]
struct MapLevel(Option<Level>);

/// The map's doors (its wall panels and consoles are play_usables.rs's `Usables`).
#[derive(Resource)]
struct Doors {
    /// in level object order (`Arena::set_door_open`'s)
    list: Vec<DoorState>,
}

/// A door or gate as its anim-triggers play it (play_triggers.rs, #220): one clock for each of
/// its clips (`Clock`), as the game plays each anim entry's clip on its own. A gate has a clip a
/// leaf, and e34's, e23's and e16's start their two at different times (e16's h_e203f1ba plays
/// one for each of its two panels): the console's USE_OBJECT
/// opens e34's gate h_06676419 by one clip at once and the other 5 s later, from the timer
/// h_e4c2a242 (#262, take04: the left leaf is rising when the yard view starts, the middle one
/// starts 5.2 s after the activation).
struct DoorState {
    door: bf_viewer::level_scene::Door,
    /// one for each of the door's clips (`Door::clips`), in their order
    clocks: Vec<Clock>,
}

/// A door's clip on its clock: how far into the clip it is (s of the clip at its own speed),
/// whether it's playing forward (opening) or backward (closing), and how fast (the playing anim
/// entry's time-scale: the tutorial gate's 2.5 plays its 4.96 s clip in 2.0 s). It moves the
/// leaves that clip names (`Leaf::clip`).
///
/// A clip the entry loops (AM_FORWARD_LOOP, AM_BACKWARD_LOOP: m09's blade doors, the fans and
/// other props of e01, e16, e23, m03_a and the tutorial, #486) runs on without end instead: `t`
/// is where the clip is sampled, as for a door (`loop_time`), and the object is a prop that turns
/// and not a door, whose collision never opens (`DoorState::open`).
struct Clock {
    /// the clip (`DoorClip::name`; 0 for the leaves no clip names)
    clip: u32,
    /// how long the clip is (s)
    duration: f32,
    t: f32,
    opening: bool,
    rate: f32,
    /// the playing entry loops the clip (the mode's wrap 0xef2532de, FUN_000cdc40): `t` wraps
    /// instead of stopping at the clip's ends
    looping: bool,
    /// how many times a looping clock has wrapped since its loop began (for BF_DOOR_LOG; an entry
    /// that plays the loop again doesn't start it over, `DoorState::play`)
    laps: u32,
}

/// What `DoorState::play` did with an entry, for the door log.
struct Played {
    /// a loop that was already running went on
    carried: bool,
    /// a once-played clip that had ended started over from its first frame (#545)
    restarted: bool,
}

impl DoorState {
    /// A shut door: every clock at the start of its clip.
    fn new(door: bf_viewer::level_scene::Door) -> DoorState {
        let clocks = door.clips.iter().map(|c| Clock { clip: c.name, duration: c.duration, t: 0.0, opening: false, rate: 1.0, looping: false, laps: 0 }).collect();
        DoorState { door, clocks }
    }

    /// An anim entry plays `clip` forward or backward at `rate` (play_triggers.rs `Act::Anim`):
    /// that clip's clock, and the one for the leaves no clip names. An entry whose clip names none
    /// of the door's leaves plays them all, as the demo did before the clocks. Returns whether it
    /// carried a loop on that was already running (the door log says so) and whether a once-played
    /// clip that had ended started over (`restarted`, #545).
    ///
    /// A clock goes on from where it is, as the game's player does (#486). The world's animation
    /// queue shows an entry for a clip it already holds again (FUN_000cdcb0 finds it by object and
    /// clip; FUN_000cde60, case 0 for AC_PLAY): the new play record's start is the player's
    /// current time (asm 0xcdea1-0xcdea4; the record's defaults, FUN_000ce0e0, start at 0), turned
    /// into the length less the time when the direction changes (0xcdeb2-0xcdece), then the player
    /// is unbound and bound again with it (FUN_00234190 sets the player's time from that start).
    /// `t` is the sampled clip time, which the mirror keeps, so a replay changes the rate, the
    /// direction and the loop flag and leaves `t` alone. Only an entry for a clip the queue
    /// doesn't hold (FUN_000cdd10) starts at the clip's first frame, or for a backward one at its
    /// last (the player's time starts at 0 and a backward clip is sampled at its length less it,
    /// FUN_00233f80). A loop's entry is never dropped (FUN_000cdf90), so a replayed loop, as e23's
    /// props on each ENTER_DETECTOR, runs on; a clip played once leaves the queue as it ends (the
    /// clock at the end of its direction), so **an entry after that, a loop or a clip played once
    /// again, starts over** (#545): a forward one at the first frame, a backward one at the last.
    /// So m09_b's AA gun recoils on every pulse of its script's timer, and a door whose trigger
    /// sends "open" again once it is open shuts to its first frame and opens again. A clock no entry
    /// has played yet is at its first frame with nothing on the queue, so a backward entry for it
    /// starts at the clip's last frame (no door's first entry in the data is backward). A once-played clip
    /// still running when a loop entry for it comes carries on from where it is, the game's rule
    /// too; no object in the data has both a once and a loop entry. An entry that doesn't loop the
    /// clip ends a loop and takes the clock on from where it is (the same replay).
    fn play(&mut self, clip: u32, opening: bool, rate: f32, looped: bool) -> Played {
        let named = self.clocks.iter().any(|c| c.clip == clip && clip != 0);
        let mut out = Played { carried: false, restarted: false };
        for c in &mut self.clocks {
            if c.clip == 0 || c.clip == clip || !named {
                // (still on the queue: a loop's entry always; a once-played one until its time
                // reaches the end of its direction, FUN_000cdf90)
                let queued = c.looping || if c.opening { c.t < c.duration } else { c.t > 0.0 };
                out.carried |= c.looping && looped;
                (c.opening, c.rate, c.looping) = (opening, rate, looped);
                // (a new entry: the player's time starts at 0, FUN_000cdd10)
                if !queued {
                    let start = if opening { 0.0 } else { c.duration };
                    out.restarted |= !looped && c.t != start;
                    (c.t, c.laps) = (start, 0);
                }
            }
        }
        out
    }

    /// How long one loop of `clip` takes at `rate` (s): the clip's length over the time-scale, as
    /// the clock laps it. None when none of the door's clocks has the clip.
    fn period(&self, clip: u32, rate: f32) -> Option<f32> {
        self.clocks.iter().find(|c| c.clip == clip && clip != 0).map(|c| c.duration / rate)
    }

    /// Whether any of its clips is playing forward now. A looping clip isn't opening anything.
    fn opening(&self) -> bool {
        self.clocks.iter().any(|c| c.opening && !c.looping)
    }

    /// Whether its leaves have stopped blocking: some clip past 0.6 of its length. The door's
    /// collision is one flag (`Arena::set_door_open`: its triangles aren't told apart by leaf), so
    /// a gate stops blocking as its first leaf is up, the other still down for a while (e34's, 5 s),
    /// or for good (e16's h_e203f1ba opens the leaf of the panel that was used, and the panels go
    /// dead): a doorway that shows an open half stays passable. A looping clip never opens
    /// anything (#486): m09's blade doors turn at every angle with their ring and hub plate solid
    /// (`Arena::new` doesn't give those triangles the flag in any case).
    fn open(&self) -> bool {
        self.clocks.iter().any(|c| !c.looping && c.t > 0.6 * c.duration)
    }
}

/// A looping clip's time after `step` s of its clock (the entry's time-scale already in): the
/// time and how many times it wrapped. The player's time runs on by dt x the rate and past the
/// clip's end restarts at the overshoot modulo the clip's length (FUN_00233d40, the wrap
/// 0xef2532de: the overshoot less whole lengths, so there's no pause at the wrap). A backward
/// loop runs the same clock and is sampled at the length less the time (FUN_00233f80, the
/// request's backward flag), so here its time counts down and goes from 0 round to the length.
/// A clip of no length stays at 0.
fn loop_time(t: f32, step: f32, forward: bool, length: f32) -> (f32, u32) {
    if length <= 0.0 {
        return (0.0, 0);
    }
    // (the clip's own time, from its start: the played-back one counts down from the end)
    let time = if forward { t } else { length - t };
    let next = time + step;
    if next < length {
        return (if forward { next } else { length - next }, 0);
    }
    let over = next - length;
    let whole = (over / length).trunc();
    let wrapped = over - whole * length;
    (if forward { wrapped } else { length - wrapped }, (whole as u32).saturating_add(1))
}

/// The use key (E) and what it would act on now (see play_usables.rs for a wall panel or a
/// console, #262, and play_weapon_pickups.rs for a lying gun, #17), and the status message shown at
/// the character (text, seconds left).
#[derive(Resource, Default)]
pub struct UsePanel {
    /// the use prompt's line (play_hints.rs `draw_prompt`), while something's in reach
    pub prompt: Option<Prompt>,
    /// where the target ring goes (the panel's button, the lying gun; world)
    pub target: Option<Vec3>,
    /// which target that is (a panel's index + 1, a lying gun's entity bits; 0 none): the ring
    /// zooms in on a new one (`Ring`)
    pub target_id: u64,
    /// the target ring as the HUD draws it (play_weapon_pickups.rs `ring` moves it)
    pub ring: Ring,
    /// how long use has been held on it (s)
    pub held: f32,
    pub message: Option<(String, f32)>,
}

/// The use prompt's line (the prompt widget's update FUN_000aa600, by its target's kind; the
/// strings are play_hints.rs's).
#[derive(Clone, Debug, PartialEq)]
pub enum Prompt {
    /// a world button or a console: "Hold [X] to activate %s." with its name (h_f9d29692; its
    /// type's display name, "panel" or "console", #262)
    Activate(String),
    /// a lying gun the character can take: "Hold [X] to swap %s." (h_f1285f72) with its display
    /// name, or "... (%d shots)" (h_e456c40f) with its rounds for a gun with no magazine and no
    /// ammo-regen (#17)
    Swap { name: String, shots: Option<i64> },
    /// a lying gun the character can't take (its slots' classes, or no weapon of its own, #930): "%s
    /// cannot pick up %s." (h_0ff85d29) with the character's name and the gun's, no "Hold" and no
    /// button (#17)
    Refuse { who: String, name: String },
    /// a special-use object (#145, play_special_use.rs `prompt`, FUN_000aa600's RACT 6 cases): the
    /// line made from its format and words ("to bypass  (Moderate).", "to order Hawk to bypass
    /// (Moderate).", "to cancel bypass.", "console is in use."), after "Hold [X]" when `glyph`
    Special { glyph: bool, text: String },
}

/// The target ring (the reticle controller's ring widget, vtable 0x3a02e8, the texture h_1d2a68d0
/// at 48 units: its build 0xa9ec0): where it is, how far in it has zoomed (`open`, its +0x8c,
/// eased toward 1 with a target and 0 without: play_weapon_pickups.rs `ring`) and its colour.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ring {
    pub at: Option<Vec3>,
    pub open: f32,
    /// the target it was last on (`UsePanel::target_id`)
    pub on: u64,
    pub colour: RingColour,
}

/// The ring's colour (its update 0xa9bf0): blue for a target the character can use
/// (FUN_000a9910 agreeing), red for one it can't, a lighter blue while the character is using it
/// (char+0x640: a weapon pickup under way, #17).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum RingColour {
    #[default]
    Usable,
    Refused,
    InUse,
}

/// A level's ambience bed, under its music, in the mix `music_mix` makes for the test tools' picker and
/// `setup`'s fallback: the bed's own volume (the demo's, from the first version: no source in the game,
/// whose beds are sound entries' tracks at the entry's volume, 1, under the ambient class's volume,
/// which is Sound Effects here, #508).
const AMBIENCE_VOLUME: f32 = 0.8;

/// BF_TEST_DOOR_SHUT=<h_xxxxxxxx>[,...] (test hook, #346): the doors of those names (BF_DOOR_LOG
/// prints each door's) stay shut whatever their anim-triggers say: a door that doesn't open on a
/// squad member's route, for the walk's door step (play_routes.rs `door_step`) and the stuck
/// handling that follows it. Read once.
fn shut_door(name: u32) -> bool {
    static SHUT: std::sync::OnceLock<Vec<u32>> = std::sync::OnceLock::new();
    SHUT.get_or_init(|| std::env::var("BF_TEST_DOOR_SHUT").ok().map_or(vec![], |v| {
        v.split(',').filter_map(|x| u32::from_str_radix(x.trim().trim_start_matches("h_"), 16).ok()).collect()
    })).contains(&name)
}

/// Doors and gates move only when the level's anim-triggers play their clips (play_triggers.rs,
/// #220: on their detectors' signals, a panel's or a console's, a timer's ... or at the level's
/// start): their leaves move by their clips forward (opening) or back (closing), each clip on its
/// own clock (`Clock`), along a sliding joint's axis or as a transform or hinge joint's channel
/// sets them (#261, level_scene.rs `Leaf::pose`), and an open door stops blocking
/// (`DoorState::open`). Their sounds are the sound-triggers the anim-triggers send ANIM_START /
/// ANIM_BACK_START to (play_sound_triggers.rs, #223). The wall panels and consoles that send the
/// signals are play_usables.rs's (#262).
///
/// An object whose clip an entry loops (AM_FORWARD_LOOP, AM_BACKWARD_LOOP, #486: m09's blade
/// doors, the fans, pumpjacks and other props) is on the list too but turns on without end: its
/// clock wraps at the clip's length (`loop_time`) and its leaves follow it, and it is never open,
/// so its collision is as placed whatever the clock says (`DoorState::open`).
///
/// Each frame: the use prompt cleared (what's in reach is set after, by play_usables.rs and
/// play_weapon_pickups.rs); then each door's leaves where its anim-triggers send them, each clip on
/// its own clock (a door BF_TEST_DOOR_SHUT names held shut; a loop's wraps, BF_DOOR_LOG counts its
/// laps), its collision open once some clip that doesn't loop is past 0.6 of its length
/// (`DoorState::open`).
fn doors(time: Res<Time>, player: Res<Player>, doors: Option<ResMut<Doors>>, mut use_panel: ResMut<UsePanel>, mut transforms: Query<&mut Transform>) {
    let dt = frame_dt(&time);
    // (the status message runs out on any map: the flat test floor has no doors. On the editor's clock,
    // so a tool's message runs out under the map editor's freeze too, #192)
    if let Some((_, left)) = &mut use_panel.message {
        *left -= editor_dt(&time);
        if *left <= 0.0 {
            use_panel.message = None;
        }
    }
    // (nothing in reach until a panel, a console or a lying gun says so: play_usables.rs and
    // play_weapon_pickups.rs run after, on any map)
    (use_panel.prompt, use_panel.target, use_panel.target_id) = (None, None, 0);
    let Some(mut doors) = doors else { return };
    // the leaves, where their anim-triggers send them (play_triggers.rs)
    for (i, d) in doors.list.iter_mut().enumerate() {
        let DoorState { door, clocks } = d;
        let several = clocks.len() > 1;
        for c in clocks.iter_mut() {
            // (BF_TEST_DOOR_SHUT: held shut whatever its triggers say, #346; a looping prop isn't
            // a door that can be shut)
            if !c.looping && shut_door(door.name) {
                (c.opening, c.t) = (false, 0.0);
            }
            let was = c.t;
            // (a loop's clock wraps and runs on, `loop_time`; a door's stops at the clip's ends)
            let laps = if c.looping {
                let (t, laps) = loop_time(c.t, dt * c.rate, c.opening, c.duration);
                c.t = t;
                laps
            } else {
                c.t = if c.opening { (c.t + dt * c.rate).min(c.duration) } else { (c.t - dt * c.rate).max(0.0) };
                0
            };
            if c.t == was {
                continue;
            }
            let leaves = || door.leaves.iter().filter(|l| l.clip == c.clip);
            for leaf in leaves() {
                if let Ok(mut tr) = transforms.get_mut(leaf.entity) {
                    *tr = leaf.pose(c.t, c.duration);
                }
            }
            // BF_DOOR_LOG: a loop's laps (one line each time its clock wraps: the time and the
            // clip's second it restarts at; the period is the time between two of them, #486)
            if laps > 0 {
                c.laps = c.laps.saturating_add(laps);
                if std::env::var("BF_DOOR_LOG").is_ok() {
                    println!("t {:.2}: door h_{:08x} clip h_{:08x} loop {} (x{}: t {:.3}/{:.3})", player.sim_time, door.name, c.clip, c.laps, c.rate, c.t, c.duration);
                }
                continue;
            }
            if c.looping {
                continue;
            }
            // BF_DOOR_LOG: a door's leaves, each second of its clip (how far each sliding one has
            // slid; how far each other one has moved and turned); a door with several clips says
            // which one it is
            if (was == 0.0 || c.t == c.duration || c.t == 0.0 || c.t.floor() != was.floor()) && std::env::var("BF_DOOR_LOG").is_ok() {
                let round = |x: f32| (x * 100.0).round() / 100.0;
                let which = if several { format!(" clip h_{:08x}", c.clip) } else { String::new() };
                let animated = leaves().any(|l| matches!(l.motion, bf_viewer::level_scene::LeafMotion::Animated(_)));
                if animated {
                    let moved: Vec<(f32, f32)> = leaves().map(|l| l.moved(c.t, c.duration)).collect();
                    println!("t {:.2}: door h_{:08x}{which} t {:.2}/{:.2} (x{}) leaves moved {:?} m, turned {:?} deg", player.sim_time, door.name, c.t, c.duration, c.rate,
                             moved.iter().map(|m| round(m.0)).collect::<Vec<_>>(), moved.iter().map(|m| (m.1 * 10.0).round() / 10.0).collect::<Vec<_>>());
                } else {
                    println!("t {:.2}: door h_{:08x}{which} t {:.2}/{:.2} (x{}) leaves slid {:?} m", player.sim_time, door.name, c.t, c.duration, c.rate,
                             leaves().map(|l| round(l.slide(c.t, c.duration))).collect::<Vec<_>>());
                }
            }
        }
        if let Some(a) = world::arena() {
            a.set_door_open(i, d.open());
        }
    }
}

/// The level's point lights on the characters. The scenery takes them per surface (its
/// `LevelMaterial`); a character's materials are bevy's own, so each takes the light at its chest
/// from every direction, as its texture added to the picture (emissive), at CHARACTER_LAMP of it
/// (about the average N.L over a body). A body's stealth copies (play_stealth.rs `BodyCopy`)
/// have materials of their own and are passed over. The lamps put out with their object
/// (play_lamps.rs, #308) give none; those the map editor moved with their object light from where
/// they are now (`LampsOut::moved`, #624).
#[allow(clippy::too_many_arguments)]
fn lamp_characters(map: Res<MapLevel>, out: Res<lamps::LampsOut>, player: Res<Player>, squad: Res<Squad>, children: Query<&Children>,
                   parts: Query<&MeshMaterial3d<StandardMaterial>>, drawn: Query<(), (With<Mesh3d>, Without<stealth::BodyCopy>)>,
                   mut materials: ResMut<Assets<StandardMaterial>>, mut last: Local<HashMap<Entity, Vec3>>) {
    let Some(level) = &map.0 else { return };
    if level.lamps.is_empty() {
        return;
    }
    for u in std::iter::once(&*player).chain(squad.0.iter()) {
        let Some(l) = &u.loaded else { continue };
        let light = bf_viewer::level_scene::lamp_light_at(level, &out.off, &out.moved, u.position + Vec3::Y * CHEST) * CHARACTER_LAMP;
        // (only when it changes: a changed material is sent to the GPU again)
        if last.get(&l.root).is_some_and(|v| v.distance(light) < 0.005) {
            continue;
        }
        // (a part drawn with another material meanwhile, the Vengar view's heat figure, keeps the
        // light unset: it's set again once the part has its own back)
        let mut all = true;
        for e in children.iter_descendants(l.root) {
            let Ok(m) = parts.get(e) else {
                all &= !drawn.contains(e);
                continue;
            };
            let Some(mat) = materials.get_mut(&m.0) else { continue };
            if mat.unlit {
                continue;
            }
            mat.emissive = LinearRgba::rgb(light.x, light.y, light.z);
            if mat.emissive_texture.is_none() {
                mat.emissive_texture = mat.base_color_texture.clone();
            }
        }
        if all {
            last.insert(l.root, light);
        }
    }
}

/// The sky's clock on the game's (`frame_dt`: stopped under a menu, fixed steps while
/// capturing), which turns it (level_scene.rs `follow_sky`; FUN_00177ba0 from the world step).
fn turn_sky(time: Res<Time>, mut sky: Query<&mut bf_viewer::level_scene::SkyLayer>) {
    let dt = frame_dt(&time);
    if dt > 0.0 {
        for mut s in &mut sky {
            s.run(dt);
        }
    }
}

/// See `lamp_characters`: the share of the lamps' light a body takes, and where it's measured.
const CHARACTER_LAMP: f32 = 0.5;
const CHEST: f32 = 1.2;

/// The ALE effects' clock (fixed steps while capturing), and each character's slide dust: a
/// slide_puff effect at their feet, on while they slide.
fn slide_dust(mut commands: Commands, time: Res<Time>, mut player: ResMut<Player>, mut squad: ResMut<Squad>,
              game: Res<GameData>, ale: Option<ResMut<bf_viewer::ale_fx::AleAssets>>,
              mut effects: Query<(&mut bf_viewer::ale_fx::AleEffect, &mut Transform)>) {
    commands.insert_resource(bf_viewer::ale_fx::AleClock(frame_dt(&time)));
    let Some(mut ale) = ale else { return };
    let Some(&effect) = game.0.effect_types.get(&SLIDE_EFFECT).and_then(|l| l.first()) else { return };
    for (i, u) in std::iter::once(&mut *player).chain(squad.0.iter_mut()).enumerate() {
        let feet = Vec3::new(u.position.x, u.position.y + GROUND, u.position.z);
        match u.slide_fx.and_then(|e| effects.get_mut(e).ok()) {
            Some((mut fx, mut tr)) => {
                fx.active = u.slide_on && !u.dead;
                tr.translation = feet;
                tr.rotation = Quat::from_rotation_y(u.yaw);
            }
            None if u.slide_on => {
                // compiled at setup; no images or materials needed here
                if let Some(fx) = ale.cached(effect) {
                    u.slide_fx = Some(commands.spawn((Transform::from_translation(feet), Visibility::default(),
                        bf_viewer::ale_fx::AleEffect::new(fx, 0.0, 0x51DE_0000 + i as u32))).id());
                }
            }
            None => {}
        }
    }
}

/// BF_AUDIO_LOG=1: every 2 s, how many sounds are playing (sinks exist only once the audio
/// output is open) and how many are waiting for one.
fn audio_probe(time: Res<Time>, mut last: Local<f32>, sinks: Query<&AudioSink>, players: Query<(), With<AudioPlayer>>) {
    if std::env::var("BF_AUDIO_LOG").is_err() {
        return;
    }
    let t = time.elapsed_secs();
    if t - *last >= 2.0 {
        *last = t;
        let playing = sinks.iter().filter(|s| !s.is_paused() && !s.empty()).count();
        println!("audio t={t:.0}: {} players, {} sinks, {playing} playing, muted {:?}", players.iter().count(), sinks.iter().count(),
                 sinks.iter().next().map(|s| s.is_muted()));
    }
}

/// How long (s, real time) a first Backspace in a test session waits for the second that
/// leaves (the demo's choice): leaving drops the map and what was built on it (#191).
const LEAVE_CONFIRM: f32 = 2.0;

/// Leaving a map for the front end: Backspace in a test session (the test map's or the map
/// editor's, play_editor.rs), where only a second press within LEAVE_CONFIRM s leaves, so a
/// stray key doesn't throw away what was built, and the `BF_TEST_BACK` hook in any map. In a
/// campaign mission Backspace opens objectives, and in a match it opens the score board.
/// The pause menu's QUIT and the end screen's Quit are the ways
/// out. The map editor opened from the front end's EDITOR (#193, `editor::FromMenu`) goes back
/// to the main menu on EDITOR (its session ends there: play_editor.rs `leave_for_menu`). A
/// campaign mission (the mission flow is running, `mission::MissionMode::active`) goes to the
/// main menu on CAMPAIGN, as the end menu's Quit does (play_mission.rs `Go::Quit`, FUN_00084f50),
/// not to a deathmatch map list (#312); a test session on a campaign zone too.
#[allow(clippy::too_many_arguments)]
fn back_to_menu(keys: Res<ButtonInput<KeyCode>>, mut next: ResMut<NextState<AppState>>, mode: Res<Mode>, map: Res<CurrentMap>,
                mut commands: Commands, mut frames: Local<u32>, test_map: Option<Res<testmap::TestMap>>, time: Res<Time<Real>>,
                mut armed: Local<Option<f32>>, mut status: ResMut<UsePanel>, from_menu: Option<Res<editor::FromMenu>>,
                mission: Res<mission::MissionMode>) {
    // test hook: BF_TEST_BACK=<n> goes back after n frames of the map (not counting the frames
    // the LOADING cover is up, whose number varies from run to run: #311)
    if !loading_cover() {
        *frames += 1;
    }
    let test = std::env::var("BF_TEST_BACK").ok().and_then(|v| v.parse::<u32>().ok()) == Some(*frames);
    let now = time.elapsed_secs();
    // (Backspace leaves a test session; objectives and the score board read it elsewhere)
    let mut leave = test_map.is_some() && keys.just_pressed(KeyCode::Backspace);
    if leave && !armed.is_some_and(|at| now - at < LEAVE_CONFIRM) {
        leave = false;
        *armed = Some(now);
        status.message = Some(("Backspace again to leave for the menu: the map isn't kept".into(), LEAVE_CONFIRM));
    }
    if leave || test {
        *armed = None;
        *frames = 0;
        let editor = from_menu.is_some();
        if mission.active && !editor {
            // a campaign mission: the same return as the end menu's Quit (#312)
            commands.insert_resource(menu::Return { map: None, deathmatch: false, main: true, editor: false });
        } else {
            let map = (!editor).then(|| map.0.clone());
            commands.insert_resource(menu::Return { map, deathmatch: mode.deathmatch, main: false, editor });
        }
        next.set(AppState::Menu);
    }
}

fn test_goto() -> Option<Vec<f32>> {
    std::env::var("BF_TEST_GOTO").ok().map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect::<Vec<f32>>())
        .filter(|g| g.len() >= 4)
}

/// The floor's height at (x, z) no higher than `top` for `body`: the map's terrain or an object's
/// floor, else the flat test floor; where nothing is under `top`, the void's far down over the void
/// (past the edge of a map that ends at its ground, #674, a map the editor's CREATE LEVEL made, or over
/// a hole cut in the editor's ground, #692), and on a ground with a hole deep under it too (where what
/// fell through one drifted; a little under it, the ground's top), so what goes over the edge or into
/// a hole falls (play_editor_edge.rs VOID_FLOOR, `void_below`). A blocker's top is a character's floor
/// alone: a grenade, a pickup, a casing or a decal comes down on what's under it (`world::Body`, #298).
fn floor_y(x: f32, z: f32, top: f32, body: world::Body) -> f32 {
    floor_y_on(world::arena().as_deref(), x, z, top, body)
}

/// `floor_y` on the arena `a` (the current map's, or a test's own; None: no map).
fn floor_y_on(a: Option<&world::Arena>, x: f32, z: f32, top: f32, body: world::Body) -> f32 {
    a.and_then(|a| a.floor_below(x, z, top, body).map(|f| f.0).or_else(|| editor_edge::void_below(a, x, z, top))).unwrap_or(GROUND)
}

/// The height a character put at (x, z) stands at, its floor looked for from `top` (`floor_y`). On
/// the map editor's ground (#194, the flat test floor's) it's looked for from over the ground's
/// terrain there if that's higher (`Arena::ground` + STEP_UP), and the terrain is the least it gets:
/// inside a hill there's no floor under `top` (the flat floor's plane isn't under the ground) and a
/// face too steep to stand on is no floor, so the squad started on a hill stood at GROUND inside it,
/// and F5 on a steep face put the leader 2 m under it (#194's review). On a steep face it stands on
/// the face and slides down it, as BF_TEST_GOTO's start on one does (#264). Elsewhere `floor_y`, as
/// before. Where the squad starts or plays from (`player_at_start`, `player_at`,
/// `place_in_formation`) and the tools' point under the pointer (play_testtools.rs `ground_point`).
/// Over the editor's volume ground (#714, play_editor_volume.rs) with `top` in its air, a cave's or
/// over its rock (`Arena::in_rock`), the floor under `top` (a cave's floor, not the rock's top over
/// it), or the rock's face too steep to stand on under it where that's higher (`Arena::slope_below`,
/// which leaves out a ceiling: a tunnel's curved side by its floor, where it stands and slides down as
/// on the heights' steep face); with `top` in its rock and STEP_UP over it in the air, the same from
/// there (a place a little into a cave's wall by its floor: a squad mate's formation place round a
/// leader in a tunnel, which `place_in_formation` then pushes out of the wall). With both in its rock,
/// or no face under the air, the terrain's top as on the heights. Before #714's review the steep face
/// was left out: a mate's place 1.75 m to the side of a leader in a 1.9 m tunnel's middle found no
/// floor under it and stood on the hill over the tunnel.
fn stand_y(x: f32, z: f32, top: f32, body: world::Body) -> f32 {
    stand_y_on(world::arena().as_deref(), x, z, top, body)
}

/// `stand_y` on the arena `a` (the current map's, or a test's own; None: no map).
fn stand_y_on(a: Option<&world::Arena>, x: f32, z: f32, top: f32, body: world::Body) -> f32 {
    let terrain = a.filter(|a| a.ground_grid().is_some_and(|g| g.covers(x, z))).and_then(|a| a.ground(x, z).map(|t| (a, t)));
    match terrain {
        Some((a, t)) => {
            let air = a.over_volume(x, z).then(|| [top, top + STEP_UP].into_iter().find(|y| !a.in_rock(Vec3::new(x, *y, z)))).flatten();
            let cave = air.and_then(|y| [a.floor_below(x, z, y, body), a.slope_below(x, z, y)].into_iter().flatten().map(|f| f.0).reduce(f32::max));
            match cave {
                Some(y) => y,
                None => a.floor_below(x, z, top.max(t + STEP_UP), body).map_or(t, |f| f.0.max(t)),
            }
        }
        None => floor_y_on(a, x, z, top, body),
    }
}

/// Place `p` (its x and z) round a leader at `at`, its floor looked for from `top`, brought into the
/// leader's cave where it's buried in the map editor's volume ground or the hill round it (#714,
/// play_editor_volume.rs): with `top` and STEP_UP over it both buried at `p` and not at the leader's own
/// place, the first of eight points from it to the leader that isn't (the leader's own at the last).
/// Buried is in the rock over a cell the rock took (`Arena::in_rock`), and, with the leader in a cave
/// (over a cell the rock took and `top` under the rock's top there, `Arena::ground`), under the
/// terrain's top over a cell it didn't: a formation's place can be past the rock's cells, in the hill a
/// tunnel goes through (the cells taken round the recipe's 1.9 m tunnel end 3.5 m from its axis, BAND).
/// Where it was, `stand_y` stood it on the hill: a mate's place in a tunnel's wall on the rock's top
/// (#714's review: Flint 1.75 m to the side of a leader in its middle, y 6.95), then, the rock alone
/// asked, a place past its cells on the hill's (the second review: the leader facing across the tunnel,
/// Flint 4 m and Hawk 5.75 m to the side on the hill's top, y 6.95; a 3 m chamber's Hawk and the squad
/// menu's members alike). With the leader in the open, or no volume ground (no cell taken), the hill
/// isn't asked: a map without rock places its squad as before, and so does a leader at a hill's foot.
fn into_cave(a: &world::Arena, p: Vec3, at: Vec3, top: f32) -> Vec3 {
    // (the leader in a cave: over the rock's cells, its top over his `top` there)
    let cave = a.over_volume(at.x, at.z) && a.ground(at.x, at.z).is_some_and(|g| top < g);
    let buried = |q: Vec2| {
        let rock = a.over_volume(q.x, q.y);
        [top, top + STEP_UP].iter().all(|&y| match rock {
            true => a.in_rock(Vec3::new(q.x, y, q.y)),
            false => cave && a.ground(q.x, q.y).is_some_and(|g| y < g),
        })
    };
    let (from, to) = (p.xz(), at.xz());
    if !buried(from) || buried(to) {
        return p;
    }
    (1..=8).map(|k| from.lerp(to, k as f32 / 8.0)).find(|q| !buried(*q)).map_or(p, |q| Vec3::new(q.x, p.y, q.y))
}

/// How far over the head's height (`Player::head_height`, the follow camera's pivot) a body's top is
/// when a rise meets the rock of the map editor's volume ground (m, #714, `under_rock`): the hair over
/// the head's point. **A guess**, looked at on #714's frames of Tex jumping in a 2.6 m tunnel: his head
/// comes up to the ceiling and doesn't go into it.
const HEAD_ROOM: f32 = 0.1;

/// A body's rise in the air from height `was` (over its floor) held under the rock of the map editor's
/// volume ground (#714): its top (the head's height, or BODY_HEIGHT where that's more, and HEAD_ROOM over
/// it) kept under the lowest face of the rock over it (play_editor_volume.rs `ceiling_over`, at its axis
/// and round it, looked for from its middle), and its feet no lower than its floor. Its upward speed is
/// kept, as the game keeps it: its step sweeps the move and stops it before a face (FUN_00153810), and
/// nothing feeds that back to the speed (FUN_0012cd10: +0x474 changes by gravity alone until a landing
/// zeroes it; a step blocked in the air clears the fall only under -5 m/s), so a body that meets a
/// ceiling stays under it until its speed has run out, then falls. Without this a jump in a 2.6 m tunnel
/// put the body 0.6 m into the rock, the follow camera's pivot with it (the void on screen), and his
/// head into a test map thing over the hill, which took him out of it 1.1 m to the side
/// (`out_of_rocks`; #714's test). The heights and the levels have no face this meets (`ceiling_over`
/// is None with no volume ground): a rise there is as before.
fn under_rock(p: &Player, was: f32) -> f32 {
    let Some(a) = world::arena() else { return p.height };
    let (base, top) = (p.position.y + GROUND, p.head_height.max(BODY_HEIGHT) + HEAD_ROOM);
    let mid = base + was.max(0.0) + BODY_HEIGHT * 0.5;
    match editor_volume::ceiling_over(&a, p.position.xz(), BODY_RADIUS, mid, base + p.height + top - mid) {
        Some(c) => p.height.min(c - top - base).max(0.0),
        None => p.height,
    }
}

#[derive(Resource)]
struct GameData(Game);

/// One animation playing in the crossfade stack.
struct Layer {
    clip: usize,
    time: f32,
    weight: f32,
    /// one-shot: plays to its end instead of looping
    once: bool,
    /// how fast it plays (1 but for an enemy's walking clip driven at its type's walk speed,
    /// play_enemies.rs, and for the dash clip a player's deathmatch Hunter Lord runs on, 1.355:
    /// `speed::dash_run`, #935)
    rate: f32,
    /// how long (s) it takes to fade in over the others: FADE, or a ready time when it's the gun
    /// going up or down (#140, `ready_times`)
    fade: f32,
    /// a script's clip (a 104, play_script_body.rs): the fade-in is smoothstep-eased
    /// (`script_body::smoothstep`) and the clip is played in place (`in_place`)
    script: bool,
    /// played in place: the clip's root moves the body not at all. A 104's clip always is, and so are
    /// the clips a character is playing when a 119's hold cuts its 105 walk (play_script_walk.rs `cut`,
    /// #500): the game moves a brain-off character by zero (FUN_0012cb40), where the run fading out
    /// over FADE would carry the body on. It is not `script`'s easing, nor a 104's own clip.
    in_place: bool,
    /// the kind of gait it was last the newest layer for (`speed::gait_kind`: a run's, a dash's, a back run's or
    /// none; `arm_aim::aimed_side`): one of a clip that two gaits play goes on at its speed as it fades out (`speed::scale`, #935)
    kind: Option<speed::Kind>,
    /// the Hunter Lord's dash clip as a player goes on it (`speed::dash_run`): the pose keeps the sway of its root off the even
    /// pace (`speed::sway`), and this is the factor on its own ground speed it went at last. Handed to the AI he fades out of it
    /// as he went: with the sway gone at once his body jerked back by it, up to 0.18 m (#935). None for any other layer
    sway: Option<f32>,
}

impl Layer {
    /// The clip is asked for again as the top layer (`step_player` makes no new layer for it): a walk
    /// cut and let go in the same frame runs on with its root back, so only a 104's clip stays in place.
    fn wanted_again(&mut self) {
        self.in_place = self.script;
    }
}

#[derive(Default, Clone, Copy, PartialEq, Debug)]
enum Gait {
    #[default]
    Idle,
    Walk,
    Run,
    Sprint,
    WalkBack,
    RunBack,
    /// aiming, stepping sideways with the body to the crosshair: left or right, the forward or
    /// the back diagonal (the motion scripts' f_side_walk / b_side_walk)
    Side { left: bool, back: bool },
    /// an AI member's side step at a run or a dash (#363, play_avoid.rs `pick`), and a player's
    /// Shadoon's as he fires on the run (#952, play_arm_aim.rs `pick`): the running side
    /// motions MT_MOVE_LEFT / _RIGHT (26 / 30) and, backing off, MT_MOVE_*_BACK (27 / 31), whose
    /// clips (f_side_run / b_side_run) run along the body with the upper body turned to the view
    SideRun { left: bool, back: bool },
}

/// Aiming and moving: a side step when the way the character moves is off the crosshair's
/// heading by SIDE_FROM to BACK_FROM radians (`rel`: positive is to the left), the forward
/// diagonal up to SIDE_BACK_FROM, the back one past it, if the set has that clip. Within
/// SIDE_FROM it walks or runs forward, past BACK_FROM it backpedals, as before.
fn side_step(rel: f32, set: &[Option<usize>; 4], armed: bool) -> Option<Gait> {
    let a = rel.abs();
    if !armed || !(SIDE_FROM..BACK_FROM).contains(&a) {
        return None;
    }
    let (left, back) = (rel > 0.0, a > SIDE_BACK_FROM);
    set[side_index(left, back)].map(|_| Gait::Side { left, back })
}

/// See `side_step` (radians: 30, 100 and 150 degrees).
const SIDE_FROM: f32 = 0.52;
const SIDE_BACK_FROM: f32 = 1.75;
const BACK_FROM: f32 = 2.62;

/// The gait an AI route walker plays for FUN_001195c0's command `motion` (play_avoid.rs `pick`,
/// #363; and a player's Shadoon as he fires on the move, play_arm_aim.rs `pick`, #952), its gait so
/// far `was`, at a dash (`dash`), a walk (`walk`) or a run: CT_RUN runs, walks
/// or dashes by its pace (MT_RUN, MT_WALK, MT_DASH: a run's level runs); a side step at a run or a
/// dash is its set's running side clip (`runs`: f_side_run / b_side_run, MT 26 / 30 / 27 / 31,
/// `Gait::SideRun`), at a walk its side walk (`walks`: the _SLOW motions 29 / 33 / 28 / 32), each where
/// the set has it, else straight on; backing off, the back run at a run or a dash (MT_BACKPEDAL) and
/// the back walk at a walk (MT 4); no command, the gait it has. From a stand with no command
/// (`Motion::Keep` with `was` idle) the game issues none either (0x119e01 skips the command) and
/// the character stays standing; the demo plays the back gait there instead (the demo's, so the
/// route walker has a gait to move by: a guess, #363 review).
fn ai_gait(motion: avoid::Motion, was: Gait, dash: bool, walk: bool, walks: &[Option<usize>; 4], runs: &[Option<usize>; 4]) -> Gait {
    let ahead = if dash { Gait::Sprint } else if walk { Gait::Walk } else { Gait::Run };
    let backs = if walk { Gait::WalkBack } else { Gait::RunBack };
    let side = |left: bool, back: bool| {
        let i = side_index(left, back);
        if walk { walks[i].map(|_| Gait::Side { left, back }) } else { runs[i].map(|_| Gait::SideRun { left, back }) }
    };
    match motion {
        avoid::Motion::Run => ahead,
        avoid::Motion::Side { left } => side(left, false).unwrap_or(ahead),
        avoid::Motion::Back => backs,
        avoid::Motion::SideBack { left } => side(left, true).unwrap_or(backs),
        avoid::Motion::Keep if was == Gait::Idle => backs,
        avoid::Motion::Keep => was,
    }
}

/// BF_MOVE_LOG=1: the controlled character's position, facing, gait and clip every half second,
/// with the clip whose root motion moves it when that's a stand-in (`root_stand_ins`).
/// BF_MOVE_LOG=frame prints `frame_log`'s line every frame instead.
fn move_log(p: &Player, l: &Loaded, dt: f32) {
    if (p.sim_time * 2.0).floor() == ((p.sim_time - dt) * 2.0).floor() || std::env::var("BF_MOVE_LOG").map_or(true, |v| v == "frame") {
        return;
    }
    let top = p.layers.last().map(|x| x.clip);
    println!("t={:.2} pos ({:.2}, {:.2}) yaw {:.0} gait {:?} {:?} clip {:?} root from {:?}", p.sim_time, p.position.x, p.position.z,
             p.yaw.to_degrees(), p.gait, p.action, top, top.and_then(|t| l.clips.root_stand_in.get(&t)));
}

/// BF_GAIT_LOG=1 (test hook, #363): every frame, each AI squad member's (and follower's) motion
/// after its step: the gait and the action, whether it aims and fires, its view (the yaw its
/// motion is picked against, play_avoid.rs `View`; "-" with none: a stand, a hold), its body and
/// its commanded move (degrees, the demo's yaw: 0 down -z, positive to the left; "-" for no move),
/// the case (`back`: FUN_001195c0's backward one), the speed its step made, where it is, its
/// clip layers (clip:weight), to count its gait changes and see its layers stack, and its speed
/// factor char+0x720 (`Player::speed_boost`, #499) at the end of the line.
fn gait_log(u: &Player) {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if u.controlled || !routes::walks_routes(u) || !*ON.get_or_init(|| std::env::var("BF_GAIT_LOG").is_ok_and(|v| v != "0")) {
        return;
    }
    let deg = |a: Option<f32>| a.map_or("-".to_string(), |a| format!("{:.0}", a.to_degrees()));
    let view = u.router.avoid.view.filter(|v| v.turned);
    let moved = u.router.avoid.moved;
    let layers: Vec<String> = u.layers.iter().map(|x| format!("{}:{:.2}", x.clip, x.weight)).collect();
    println!("t={:.3} gait {}: {:?} {:?} aim {} fire {} view {} body {:.0} move {}{} step {:.2} m/s at ({:.2}, {:.2}) layers {} [{}] char+0x720 {:.2}", u.sim_time, unit_name(u),
             u.gait, u.action, u.aim, u.fire, deg(view.map(|v| v.yaw)), u.yaw.to_degrees(), deg((moved != Vec2::ZERO).then(|| avoid::yaw_of(moved))),
             if view.is_some_and(|v| v.backing) { " back" } else { "" }, Vec2::new(u.last_velocity.x, u.last_velocity.z).length(), u.position.x, u.position.z,
             u.layers.len(), layers.join(" "), u.speed_boost);
}

/// BF_MOVE_LOG=frame (#270): the controlled character every frame once the ground loop has put
/// its feet where they end the frame: the time, the feet, the vertical speed, the height over the
/// floor and the action, to time a jump or a fall against the takes' 20 Hz watch logs (their
/// `y` and `v` columns).
fn frame_log(u: &Player) {
    if std::env::var("BF_MOVE_LOG").is_ok_and(|v| v == "frame") {
        println!("t={:.3} feet ({:.2}, {:.3}, {:.2}) vy {:.2} height {:.3} {:?}{}", u.sim_time, u.position.x, u.position.y + GROUND + u.height.max(0.0),
                 u.position.z, u.vy, u.height, u.action, if u.face.is_some() { " on a face" } else { "" });
    }
}

/// A looping clip's root motion from `t` over `dt`; a side step without root motion of its own
/// takes its stand-in walk's (`root_stand_ins`), at the same point of the cycle, one walk cycle
/// per cycle of the side step.
fn clip_root_delta(model: &Character, game: &Game, clips: &Clips, clip: usize, t: f32, dt: f32) -> Vec3 {
    match clips.root_stand_in.get(&clip) {
        Some(&walk) => {
            let k = model.anims[walk].duration / model.anims[clip].duration.max(1e-3);
            locomotion::root_delta(model, game, walk, t * k, dt * k)
        }
        None => locomotion::root_delta(model, game, clip, t, dt),
    }
}

/// A side step's clip in a set of four (forward left, forward right, back left, back right).
fn side_index(left: bool, back: bool) -> usize {
    (back as usize) * 2 + (!left as usize)
}

#[derive(Default, Clone, Copy, PartialEq, Debug)]
enum Action {
    #[default]
    None,
    Dodge { left: bool },
    JumpCrouch,
    JumpLaunch,
    JumpFall,
    JumpLand,
    /// kneeling down (stand2crouch), kneeling (crouch idle, loops), getting up (crouch2stand)
    Crouching,
    Crouched,
    Rising,
    /// diving away (the motion script's dive)
    Dive,
}

impl Action {
    fn airborne(self) -> bool {
        matches!(self, Action::JumpLaunch | Action::JumpFall)
    }
}

/// Clips a character uses, by game name where the name is known.
#[derive(Default, Debug)]
struct Clips {
    loco: Locomotion,
    jump_crouch: Option<usize>,
    jump_launch: Option<usize>,
    jump_fall: Option<usize>,
    jump_land: Option<usize>,
    /// four-legged jump (Brutus sprints on all fours)
    leg4_launch: Option<usize>,
    leg4_fall: Option<usize>,
    leg4_land: Option<usize>,
    /// sliding down a slope too steep to stand on (motion "slide", script Sc_w1_slide_idle)
    slide: Option<usize>,
    /// per weapon slot (Sc_w1_* holds the first weapon, Sc_w2_* the second): carried and ready
    /// (rp_*, raised and pointing ahead, used while aiming or firing)
    slots: [SlotClips; 2],
    /// the general-idle and cautious-idle MOTIONs' clips of a type of its own, which its idle pick takes while it stands (#620,
    /// #932, play_idle_pick.rs; `enemies::table_clips`), per stance set as `slots` (#888: a cannon feral looks round in its
    /// `Sc_w2_` idles)
    idle: [idle_pick::Clips; 2],
    /// the motion set's special motions, where it has them (Tex's berserk set, Flint's sniper set;
    /// see `SpecialClips`)
    special: Option<SpecialClips>,
    /// side steps whose own root doesn't move, and the walk whose root motion moves them instead
    /// (`root_stand_ins`)
    root_stand_in: HashMap<usize, usize>,
    /// the run and dash clips of the slots' sets, each with its gait and its own ground speed
    /// (m/s), whose root step takes the game's ground speed (`speed::clip_speeds`, #345). Built from
    /// the clips the character will play: for a type of its own, its MOTION table's
    /// (`enemies::table_clips`, #935)
    ground: HashMap<usize, speed::GaitClip>,
    /// the dash's clip as the run of a character a player controls, its gun down, and how fast it plays there: the deathmatch
    /// Hunter Lord's alone, Reloaded's own (`speed::dash_run`, #935). The first-person view tells him by it for its rules that are his
    /// alone (play_first_person.rs `hunter_lord`, #977)
    dash_run: Option<(usize, f32)>,
}

/// The motions a motion set's MT_TOGGLE_SPECIAL (45) transitions lead to, which a skill's toggle
/// asks for (`Skill::special_motions`):
///  - Tex's berserk set (common/characters/ms_tex.xml). His toggle asks for motion type 45 at an
///    accepted press, on and off (FUN_0012eab0(type, 45, 1) at 0x13d6ca), and each of his stand,
///    walk, run, side step, back step and dash motions has a transition of that type to its
///    berserk motion, which has one back. The berserk motions are `Sc_w1_bz_*`, prefix-type 0: the
///    same for both stances, carried and aimed alike (script = ready-script). They have no
///    transition to a crouch, a dash, a dodge, a dive or a throw: in berserk he can't do those
///    (the dash stays the run). Their clips (BF_ANIM_PROBE): idle 9.97 s, walk 1.29 m/s, run 4.69
///    m/s.
///  - Flint's sniper set (ms_flint.xml), which her targeting's toggle asks for with a rifle in
///    hand (FUN_0013cad0 returns 2): her idles and crouch idle lead to `Sc_w1_sniper_idle`, the
///    walk, run, crouch walk and dash to `Sc_w1_sn_walk`, the side steps and runs to
///    `Sc_w1_sn_{f,b}_side_walk_{l,r}`, the back walk and run to `Sc_w1_sn_back_walk`, all
///    prefix-type 0, and each has a type 45 transition back. They lead on to nothing but each
///    other, the slide and the fall (types 35 and 21: the normal ones): no run, crouch, dash,
///    dodge, dive, throw or jump.
#[derive(Default, Debug)]
struct SpecialClips {
    /// idle, walk, run, back walk, back run (no sprint)
    loco: Locomotion,
    /// side steps: forward left, forward right, back left, back right (`side_index`)
    side: [Option<usize>; 4],
    jump_crouch: Option<usize>,
    jump_launch: Option<usize>,
    jump_fall: Option<usize>,
    jump_land: Option<usize>,
    slide: Option<usize>,
    /// a jump (motion types 20 / 24) can start from them: Tex's set has its own, Flint's sniper
    /// motions no transition to one
    jumps: bool,
}

/// Below this a clip's own speed (`AnimDef::move_speed`, m/s) counts as none: FUN_0012c6c0's
/// test before it divides by the speed (0x3a4fe4 = 0.001).
const NO_CLIP_SPEED: f32 = 0.001;

/// The game doesn't move a walking character by its clip: FUN_0012c6c0 sets the ground speed
/// from the type's `speeds` along the stick (the clip's root term is scaled by 0x4699e4, which
/// nothing writes: zero), and plays a clip without a speed of its own at rate 1. The demo moves by
/// root motion, so a side step whose root stays put (Tex's Sc_w1_rp_f_side_walk_l, speed 5.9e-05
/// and no root translation: #170) borrows the root motion of the walk in its direction, forward
/// (rp_walk, cr_walk) or back (rp_back_walk, cr_back_walk). Every other side step in the squad's
/// sets carries its walk's speed and length, or within 6% (Flint's and Hawk's crouched ones);
/// Tex's other three Sc_w1 side steps carry rp_walk's and rp_back_walk's exactly. His berserk
/// set's forward left side step (Sc_w1_bz_f_side_walk_l) has no root motion either: it borrows
/// Sc_w1_bz_walk's.
fn root_stand_ins(model: &Character, slots: &[SlotClips; 2], special: Option<&SpecialClips>) -> HashMap<usize, usize> {
    let speed = |c: usize| model.anims[c].move_speed.unwrap_or(f32::MAX);
    let mut out = HashMap::new();
    let special = special.map(|s| (&s.side, s.loco.walk, s.loco.walk_back));
    for (side, fwd, back) in slots.iter().flat_map(|s| [(&s.rp_side, s.rp.walk, s.rp.walk_back), (&s.cr_side, s.cr_walk, s.cr_back_walk)]).chain(special) {
        for (k, clip) in side.iter().enumerate() {
            let walk = if k < 2 { fwd } else { back };
            if let (Some(c), Some(w)) = (*clip, walk) {
                if speed(c) < NO_CLIP_SPEED && speed(w) >= NO_CLIP_SPEED {
                    out.insert(c, w);
                }
            }
        }
    }
    out
}

#[derive(Default, Debug)]
struct SlotClips {
    carry: Locomotion,
    rp: Locomotion,
    stand2crouch: Option<usize>,
    crouch_idle: Option<usize>,
    /// the crouch MOTION's own script, `crouch_idle`, which a calm enemy plays (the ready timer 0): `crouch_idle` above is the
    /// ready-script's `rp_crouch_idle` first, the gun held up at the chest (#620: FUN_0011a440's ready bit picks the ready-script only
    /// while char+0x7dc is not 0, and GOAL_IDLE_VARY's set-ups zero it)
    crouch_calm: Option<usize>,
    crouch2stand: Option<usize>,
    /// crouch walk forward / back (the motion scripts' cr_walk, cr_back_walk)
    cr_walk: Option<usize>,
    cr_back_walk: Option<usize>,
    /// side steps while aiming, standing (rp_) and crouched (cr_): forward left, forward right,
    /// back left, back right (`side_index`)
    rp_side: [Option<usize>; 4],
    cr_side: [Option<usize>; 4],
    /// the running side steps, carried and ready (the motion sets' MT 26 / 30 / 27 / 31: f_side_run_l,
    /// f_side_run_r, b_side_run_l, b_side_run_r, every squad set's), which an AI member plays at a run
    /// or a dash (`Gait::SideRun`, #363); same order. The Shadoon's by his MOTION table, `lev`s, for where
    /// his arm aims, walked too (#952, play_arm_aim.rs): the first-person view has his `rp_side`
    side_run: [Option<usize>; 4],
    rp_side_run: [Option<usize>; 4],
    dive: Option<usize>,
}

/// A weapon the character carries.
struct HeldWeapon {
    def: WeaponDef,
    /// the stance (motion set Sc_w1_* = 0, Sc_w2_* = 1) it's held in, by its class or its slot
    /// as the character's type has it: see `stance_for`
    stance: usize,
    /// weapon root (child of the hand or back joint)
    entity: Entity,
    /// spinning parts (minigun barrel): entity, axis, offset
    spinners: Vec<(Entity, Vec3, Vec3)>,
    light: Entity,
    /// its muzzle effect type has a light effect (light_muz_minigun, light_muz_laser and the
    /// like: each kind of gun names its own), which play_shots.rs plays with the effect out of
    /// the holder's scope and which stands in for `light`, the demo's own
    data_light: bool,
    flash: Entity,
    muzzle: Hardpoint,
    /// the shell-eject hardpoint (ShotData::shell_hardpoint), if the model has it
    shell: Option<Hardpoint>,
    /// fire direction in the weapon's frame
    fire_dir: Vec3,
    /// its TRIGGER_GRIP hardpoint's point in its own frame (the origin without one): where a hand
    /// holds it, the point Kingman's hand carries along its path to and from the holster (#410,
    /// play_reach.rs `Holstered`)
    grip: Vec3,
    /// its FOREGRIP hardpoint in its own frame (`off_hand_attach`, h_ea5e02f2), if the model has it: where the
    /// support hand goes (the item in hand's holder mounts an item by it on the character's SUPPORT_HAND,
    /// 0x13da00; the guns hang from the trigger hand, and the carry clips put the support hand on it,
    /// weapon.rs). Every squad gun has one: under a rifle's fore end (0.11 m off its barrel's line), at a
    /// pistol's grip, and 0.42 m left of a cannon's barrel (the Minigun's, the Sweepers', the Jax-iC's: the
    /// handle on its side). The first-person view's off hand holds it (play_first_person.rs `raise`, #465)
    foregrip: Option<Hardpoint>,
    /// **Demo-own (#410):** a gun of the left side, held and fired with the left hand: the second
    /// slot's of the type with the demo's holsters (Kingman's), which hangs on his left hip; its
    /// `in_hand` and `second_hand` are both the left hand's mount, the mirror of the trigger hand's,
    /// and his arms are exchanged while it is the gun in hand (`step_player`). False for every other
    /// gun: the right hand's
    left: bool,
    /// placement under a joint (bone, rotation, translation): in hand, and stowed at each of the
    /// character's stow hardpoints (`weapon::STOW`; its slot's place picks one, `StowPlaces`).
    /// **Demo-own (#409):** the Berserker-carrying type of a model with none of them (Kingman) hangs
    /// whichever gun isn't in his hand on his left hip, places 0 and 1 both (play_holster.rs
    /// `Holsters::mounts`)
    in_hand: Option<(usize, Quat, Vec3)>,
    stow: [Option<(usize, Quat, Vec3)>; 3],
    /// and in the second hand (Tex's berserk): its trigger grip at the character's SECOND_HAND
    /// hardpoint, as the gun in hand's at TRIGGER_HAND (weapon.rs). **Demo-own (#407, the product
    /// owner's choice):** a model without a SECOND_HAND (only Tex's has one) holds it at the
    /// mirror of the trigger hand's mount on its left hand, which its mirrored arm poses
    /// (play_mirror_arm.rs), or without the Biped's arm bones at its SUPPORT_HAND, so the demo's
    /// Edward Kingman class can run the Berserker; None for a model with none of the three, which
    /// can't draw a second gun (`skills::other_gun`)
    second_hand: Option<(usize, Quat, Vec3)>,
    /// no gun: the slot's stand-in from a weapon pickup's release_weapon to its grab_weapon
    /// (play_weapon_pickups.rs `release`), the game's hand holder empty then (FUN_0014dc50 finds
    /// the slot in hand there), or a saved slot's with no gun before one that has (`spawn_unit`).
    /// Its `def` stays the let-go gun's; what counts the slots' guns leaves it out (the walk-over's
    /// ammo types, FUN_00122ed0; the pickup's `stowed`), and no switch draws it (`start_switch`)
    empty: bool,
}

/// A squad member's state carried from the previous zone (play_flags.rs `restore_squad`): the
/// saved clips, current weapon slot, hit points and inventory selection pair, put on the member
/// by `spawn_unit` after its body is loaded (its saved weapons are set on `enemy.weapons` before
/// the load). The game saves these in the save-game slots at a zone's end (FUN_000816f0) and
/// restores them at the next zone's load (FUN_00129080); #231.
#[derive(Clone, Copy, Debug, Default)]
struct CarrySpawn {
    clips: [i64; 2],
    weapon: usize,
    health: f32,
    item: Option<(i64, i64)>,
}

/// A gun drawn into the second hand (Tex's berserk, play_skills.rs): the game's inventory
/// second-hand holder (+0x178), its gun at +0x198 (FUN_0014d310). It fires with the gun in hand
/// (play_shots.rs), as a weapon object of its own.
#[derive(Clone, Copy, Debug)]
pub struct SecondGun {
    /// its index in the character's weapons (the other weapon slot's gun, FUN_0014d090)
    pub weapon: usize,
    /// its fire cooldown (its weapon+0x218; the gun in hand's is `Player::cooldown`)
    pub cooldown: f32,
    /// its kick back along the barrel and its muzzle flash's time left, as the gun in hand's
    /// `Player::recoil` / `flash`
    pub recoil: f32,
    pub flash: f32,
}

impl SecondGun {
    /// The gun of weapon `weapon`, just drawn.
    pub fn new(weapon: usize) -> Self {
        SecondGun { weapon, cooldown: 0.0, recoil: 0.0, flash: 0.0 }
    }
}

/// A one-shot overlay clip (reload, grenade throw): played on its bones over the locomotion.
struct OverlayClip {
    clip: usize,
    duration: f32,
    events: Vec<(f32, u32)>,
    /// every bone the clip animates but the root (used standing still)
    mask: Vec<bool>,
    /// the same without the legs and pelvis (used on the move, so the legs keep running)
    upper: Vec<bool>,
    /// every bone the clip animates, its root bone too (used standing still for a clip laid over
    /// the whole body, `apply_overlay`'s `root`: the weapon pickups', #293)
    whole: Vec<bool>,
}

impl OverlayClip {
    fn event(&self, id: u32) -> Option<f32> {
        self.events.iter().find(|e| e.1 == id).map(|e| e.0)
    }
}

/// reload clip event: magazine in
/// use_item clip events (FUN_00117660, #361): the item reaches the hand is `EV_REACH` (1a6b4920:
/// the pending holder's item into the hand holder, the "use under way" flag cleared); this one is
/// the use itself (0a6e8f79, 0x1179e5: the held item's type set's use, 0x14b980 -> 0x146f40, the
/// medkit's heal and "healed" line, and the place state-2 sound), 0.13-0.27 s into the squad's
/// clips.
const EV_ITEM_USE: u32 = 0x0A6E_8F79;
/// use_item clip event: the used item let go into the world (19f8311b, 0x118227 -> FUN_001215e0:
/// the hand holder's +0x34), 0.77-0.90 s into the squad's clips. It heals nothing.
const EV_LET_GO: u32 = 0x19F8_311B;
/// bring2face clip events (the OrgSen put on, play_vision.rs): the item reaches the hand (the throw
/// clips' EV_REACH, 1a6b4920) and is attached to the face holder, `attach_item` (FUN_00117660 at
/// 0x11774c; the name recovered by hashing, as `pickup_item`)
const EV_ATTACH_ITEM: u32 = 0x0775_FCEB;
const EV_MAG_IN: u32 = 0x1B2E_C99E;
/// throw clip events: hand reaches the grenade (also in reloads), grenade leaves the hand
const EV_REACH: u32 = 0x1A6B_4920;
const EV_RELEASE: u32 = 0x1186_6F3A;
/// place_hi clip (Sc_w1/w2_place_hi: a placed grenade set down underhand) events: the hand
/// reaches it (EV_REACH, 0.23-0.47 s over the squad's clips: the recordings' "in hand
/// 0.38-0.47 s") and lets it go (19f8311b, the use_item clip's "used" event, 0.50-0.60 s); it drops from the hand to the
/// ground (the recordings: on the ground ~0.8 s (Sentry) / ~1.05 s (Roller) after the press)
const EV_PLACED: u32 = EV_LET_GO;
/// An inventory item, one stack of the squad's store: a grenade type (an index into
/// `grenade::GrenadeKits`, the same as into `Player::grenades`), the Medkit (the 80-point (5, 0)
/// stack), or another item of the store by its item type (`Player::others`: the OrgSen, the Hat,
/// the 60-point Medkit (5, 2); play_inventory.rs), or the controlled character's skill holder's
/// item (Hawk's Power Blade, the item box's special pair (10, -2) after the last stack:
/// play_power_blade.rs, #145). The item box's selection is one (`Player::item`, play_itembox.rs).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Item {
    Grenade(usize),
    Medkit,
    Other(u32),
    Blade,
}

/// The inventory items, in the store's (category, index) order, the item box's (FUN_0014c230's
/// walk): every grenade type (the kits are in that order, play_grenade.rs `load_kits`: categories
/// 2 and 3), then the Medkit (5, 0), then the other items the item box lists (their type's
/// h_1852ab6c: the OrgSen and the Hat, not "Alien Technology Acquired!"), kept in that order too
/// (play_inventory.rs: categories 5 and up). Each whether carried or not: the listable ones are
/// those with a count (play_itembox.rs `listable`). Last, the skill holder's item of the
/// character (Hawk's Power Blade: FUN_0014d960 offers the pair (10, -2) after the last listable
/// stack, #145 take06's B x5 Sonic, Energy, Medkit, OrgSen, PwrBld; play_power_blade.rs).
fn items(p: &Player) -> Vec<Item> {
    (0..p.grenades.len()).map(Item::Grenade).chain([Item::Medkit])
        .chain(p.others.iter().filter(|c| c.listed).map(|c| Item::Other(c.kind)))
        .chain(power_blade::carried(p).then_some(Item::Blade)).collect()
}

/// How many of an item the squad carries (the skill holder's item: 1 while its character has it,
/// the box showing no count for it, as for any stack of one).
fn item_count(p: &Player, item: Item) -> i64 {
    match item {
        Item::Grenade(k) => p.grenades.get(k).copied().unwrap_or(0),
        Item::Medkit => p.medkits,
        Item::Other(kind) => p.others.iter().find(|c| c.kind == kind).map_or(0, |c| c.count),
        Item::Blade => power_blade::carried(p) as i64,
    }
}

/// Whether the controlled character can use the item now: the item box's colour (its name and
/// count blue, else red with the icon grey; 0xac980 / FUN_000ace10 ask the item function's "can
/// use", +0x3c). A Medkit (either) only while hurt (the Medkit's own +0x3c 0x147070, "No need to heal":
/// #196 take01 6.95 and 8.45 s, take10 2.55 s); an item whose use type the character's skill
/// refuses (the skill's +0x1c, which the base set's "can use" 0x146c70 asks: Brutus and the OrgSen
/// or the Hat, red in take26; play_skills.rs `uses_item`). A dead member's box isn't red (take18:
/// "Energy 5" fades out blue).
fn item_usable(p: &Player, item: Item) -> bool {
    item_count(p, item) > 0 && match item {
        Item::Grenade(_) => true,
        Item::Medkit => p.health < p.max_health,
        Item::Other(kind) => p.others.iter().find(|c| c.kind == kind)
            .is_some_and(|c| skills::uses_item(p, c.use_type) && (!c.heals || p.health < p.max_health)),
        // (the Power Blade: blue in the box throughout #145's takes 06 and 16)
        Item::Blade => true,
    }
}
/// The highest ledge a character steps onto; a bigger drop is a fall.
const STEP_UP: f32 = 0.5;
/// Sliding, as the game does it (default.xbe FUN_0012c020 / FUN_0012bc60, see
/// decompiled/xbe/ghidra/README.md "Player movement"): only on collision triangles flagged as
/// slide surfaces. A slide amount (0-1) grows while the character moves on ground steeper than
/// 50 degrees (to full rate at 55), 8 per second; at 1 the slide starts. Sliding, it keeps
/// growing (at 1 per second) down to 45 degrees and drains below. Flagged ground counts at least
/// half rate. The slide velocity is pushed downhill by (1 - normal y) x 8 at the start and
/// eases toward that much more (3 per second) every second after, plus 5 m/s^2 down, up to
/// 40 m/s; the character moves by it times the amount. Under an amount of 0.2 the player's own
/// movement blends back in.
const SLIDE_COS: [f32; 3] = [0.707_106_8, 0.642_787_6, 0.573_576_4];   // cos 45, 50, 55
const SLIDE_RATE: [f32; 2] = [8.0, 1.0];
const SLIDE_PUSH: f32 = 8.0;
const SLIDE_DOWN: f32 = -5.0;
const SLIDE_EASE: f32 = 3.0;
const SLIDE_MAX_SPEED: f32 = 40.0;
const SLIDE_RELEASE: f32 = 0.2;
/// A slide that achieves less than this part of its move is blocked and stops.
const SLIDE_BLOCKED: f32 = 0.1;
/// The slide clip shows for this long past the slide (keeps it from flickering).
const SLIDE_HOLD: f32 = 0.25;
/// Falls (FUN_0012b740): past 5 m a landing hurts, 100 x ((drop - 5) / 25)^2 with no upper
/// clamp (5.0 at 0x3c0590, 30.0 at 0x3c0594, 100.0 at 0x3c0598): 100 at 30 m, 144 at 35 m, 164
/// at 37 m (m09_a's waste pit), so a long fall kills Brutus (105) and Tex (115) too (#157).
const FALL_HURT: (f32, f32, f32) = (5.0, 30.0, 100.0);
/// A fall's damage type: FUN_0012b740 puts 0 (DTYPE_NORMAL) in its record's +4 and sends it to
/// the character's own handler (char+0x48's vtable slot 0: 0x125600, the difficulty's step).
const FALL_DAMAGE_TYPE: i64 = 0;
/// Effect type of the dust kicked up sliding (objecttypes <effect>: slide_puff).
const SLIDE_EFFECT: u32 = 0x0151_3B0F;
/// Seconds to charge a throw fully: while the use button is held on a grenade (an item of group 2,
/// IG_GRENADE) the player controller's charge (+0x54) grows 1.6 a second (0x3a5088; 0x1347cf-0x1347e0),
/// held at 1.0 (FUN_000abf30's cap for group 2): full in 0.625 s. #119 take01 measures 0.600-0.617
/// s; the demo's 0.6 before #161 was fitted to it. The throw's power is `grenade::throw_power`
/// of the charge at the release.
const CHARGE_TIME: f32 = 1.0 / 1.6;
/// The throw meter's timer (`Player::meter_after`'s second value): the player controller sets
/// it to 1.0 with the level every frame the charge is above 0 (0x134823-0x13484e) and nothing
/// after, so the meter's update (0xad950) counts it down from the last charging frame and draws
/// the meter at clamp(2 x timer, 0, 1)^3 (play_hud.rs): full 0.5 s, gone at 1.0 s (#162).
pub const METER_TIME: f32 = 1.0;
/// Seconds from a member's selection to control passing to them: the squad select widget's
/// countdown, +0x78 set to its +0x7c, 0.5 (its constructor FUN_000c8760), as a selection is made
/// (FUN_000c8cc0) and counted down by FUN_000c90c0 to the hand-over FUN_000c8fa0 (#88). The
/// recordings agree: "BRUTUS" shows at 22.867 s and the cut is at 23.367 s in `Friendly Fire 2
/// + Death Cam.mp4`, "HAWK" at 31.847 s and 32.333 s. (It was 0.6, unmeasured.)
const SELECT_TIME: f32 = 0.5;
/// grenade landing this close makes a squadmate dive away (EVT_GRENADE_NEAR -> GOAL_DIVE)
pub const DIVE_RADIUS: f32 = 6.0;
/// characters' height for shots (m above the ground)
const BODY_HEIGHT: f32 = 1.9;
/// characters' collision radius (m)
const BODY_RADIUS: f32 = 0.4;
/// The squad's spawn places round a start (x right, z back, in the frame of the start's heading),
/// by member (`place_in_formation`): the demo's, once its follow's formation (the captures' squad
/// 4-12 m ahead of the leader, measured from character sizes on screen; the follow is the game's
/// since #331, play_follow.rs).
const FORMATION: [Vec2; 3] = [Vec2::new(-3.0, -6.5), Vec2::new(3.5, -8.0), Vec2::new(-1.6, -11.5)];
/// while the leader aims or fires, squadmates keep out of this wide a lane along the aim
/// (EVT_SHOT_BLOCKED_BY_FRIEND -> GOAL_REPOSITION: step aside rather than block the shot)
const FIRE_LANE: f32 = 1.8;
/// one stepping out of the leader's lane goes on until within this of its side (m): the demo's
/// (`squad_ai`'s 0.3 before #335)
const LANE_STOP: f32 = 0.3;

/// Test hook: BF_TEST_NO_LANE=1 keeps the squad in the leader's line of fire (no step out of the lane), as
/// Friendly Fire.mp4's Hawk stays under Tex's automatic fire for 15 s, so a real burst keeps hitting or passing a
/// member (#471: the dodge's cadence under real shots).
fn no_lane() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("BF_TEST_NO_LANE").is_ok_and(|v| v != "0"))
}
/// The move the follow asks while it walks (FUN_0004d970's mode 4, the dash, from the follow's
/// states 0 and 5: FUN_00022130 at 0x22377, FUN_00022790), held to the pace level
/// (play_routes.rs `pace`).
const FOLLOW_MOVE: i32 = 4;
/// standing still this long (+ up to 1.5 s) a squadmate kneels (crouch idle, weapon ready);
/// Brutus stays on his feet (both as in the captures)
const KNEEL_AFTER: f32 = 1.2;
/// The squad's idle pauses while holding position when its personality gives none (the draw is
/// its command mode's personality's EVT_IDLE_VARY_DATA entry, #318: `squad_ai`'s `pauses`): the
/// wingman personality h_ea20a17d's IDLE_VARY_DATA_PAUSE_CROUCH and _PAUSE_CAUTIOUS, equally
/// likely, lasting 15 and 12 s. The first pause is the crouch (the captures); then they're drawn.
/// A cautious pause: standing, weapon ready, looking left and right of the heading; a plain pause
/// (IDLE_VARY_DATA_PAUSE, FOLLOW's third): standing.
const IDLE_CROUCH_TIME: f32 = 15.0;
const IDLE_CAUTIOUS_TIME: f32 = 12.0;
const CAUTIOUS_LOOK: f32 = 0.6;
const CAUTIOUS_SWEEP: f32 = 0.35;
/// Shot at (EVT_SHOT_AT, pri 20.15): a squadmate the player's shot passes within this distance of
/// (without hitting) sidesteps with the table's odds, GOAL_DODGE x1 against GOAL_NOOP x7, under the
/// DODGE cooldown (play_squad_hit.rs `shot_at`). (The distance is not in the data; a near miss is taken
/// as 1.5 m.)
const SHOT_AT_RADIUS: f32 = 1.5;
const SHOT_AT_DODGE_ODDS: usize = 8;

/// A reload in progress: the clip is refilled at the clip's magazine-in event.
struct Reload {
    weapon: usize,
    time: f32,
    fill: i64,
    filled: bool,
}

/// A grenade throw in progress (or a placed one being set down).
struct Throw {
    /// charge when let go (0..1): how hard it is thrown
    power: f32,
    time: f32,
    slot: usize,
    grabbed: bool,
    released: bool,
    /// the grenade type (a `grenade::GrenadeKits` index)
    kind: usize,
    /// set down at the feet (IOU_PLACE_ON_GROUND): the stance's place_hi clip, not the throw
    place: bool,
}

/// Weapon-switch sounds, hard-coded in default.xbe (0xcbfda, the HUD weapon panel's row state
/// setter FUN_000cbec0, played through FUN_000bb220: heard for the controlled character's switch
/// only, `start_switch`): the
/// first when a switch starts, the second when it completes; in a capture of the game they play
/// 0.63-0.66 s apart.
const SWITCH_SOUNDS: [u32; 2] = [0xFF82_0FDA, 0xE1E9_7460];
const SWITCH_SOUND_GAP: f32 = 0.65;
/// Handing control to another squad member: one sound as the camera cuts to them (common bank,
/// 0.18 s; a capture has it at all five hand-overs, lined up with the cut).
const SQUAD_SWITCH_SOUND: u32 = 0x0794_9F0D;
/// seconds the HUD lists every weapon after a switch (as in the game capture)
const HUD_LIST_TIME: f32 = 2.5;
/// reload length when the definition has none (the capture shows ~0.7 s)
const RELOAD_TIME: f32 = 0.7;
/// the game's crosshair sits above the screen centre: y = 192 of 480 (play_hud.rs's CROSSHAIR_Y,
/// measured in every weapon's take01), i.e. this fraction of the half-height above the middle;
/// shots and aiming go through it
const CROSSHAIR_UP: f32 = (240.0 - 192.0) / 240.0;
/// FUN_0011aa20, which runs the scope's ramp (its zoom +0x7ac and its progress +0x7cc) and the
/// scope button's lockout (+0x7c8), is called twice a game frame for a character a player
/// controls: by the character's own tick (FUN_0011caa0, its vtable's +0x6c at 0x39de44; the call
/// at 0x11cf03) and by its follow camera's (FUN_000702a0, the camera's +0x6c, through
/// FUN_0011c0b0 at 0x70728 / 0x718c4). So game-options' 0.3 s zoom times (`ScopeOptions`) run
/// in 0.15 s, and the lockouts in half theirs: the takes measure 0.17 +- 0.03 s a level, and the
/// L-Shot-50's second level grew 2.0-2.3 zoom units a game frame (todo/61 take01) against 2.22 at
/// two calls (1.11 at one). Medium confidence on the double call (read from the code; the timing
/// from the takes).
const SCOPE_CALLS: f32 = 2.0;
/// CT_AIM_SNIPE (0x12241a): entering the scope sets its button's lockout (+0x7c8) to this, and a
/// press that would leave it waits for it to run out (0.425 s with SCOPE_CALLS). Medium
/// confidence: read from the code; no take presses that fast.
const SCOPE_IN_LOCK: f32 = 0.85;
/// FUN_001249b0 (0x124a1c): leaving the scope sets the lockout to this, and a press to enter it
/// again waits for it to run out (0.45 s). Medium confidence, as SCOPE_IN_LOCK.
const SCOPE_OUT_LOCK: f32 = 0.9;
/// A weapon that zooms (WeaponDef::zoom, h_efce7f77, above 0: its scope has levels) has a scope:
/// in it the camera moves in behind the character's head (play_camera.rs: 0.5 m behind a point
/// 0.5 m above its root node, by the scope's progress), the field of view narrows by the level's
/// zoom, the character's model is hidden, and its snipe-sound breathing plays in a loop
/// (BREATH_GAP between breaths) while it stays there.
const BREATH_GAP: f32 = 0.6;
const BREATH_VOLUME: f32 = 0.6;
const SCOPE_SOUND_VOLUME: f32 = 0.8;
/// Flint, the squad's sniper (a synthetic), holds her scope dead still (a capture); the others'
/// aim wanders while they look through one: a slow drift of up to SWAY radians. (Her scope's
/// second level is her skill's: play_skills.rs `scope_levels`, `scope_zoom`.)
const STILL_SNIPER: usize = 1;
const SWAY: f32 = 0.012;
/// The vertical field of view (rad): the game's follow camera's 70 degrees across its 4:3 picture
/// (the levels' follow-camera archetypes' fov, every one of the 54 levels' 70: the camera's
/// attach 0x6ba30 -> FUN_0006e450 halves it into the view's +0x14, the aspect held to 4:3), so
/// 2 atan(0.75 tan 35) = 55.413 degrees down. The takes' live read: fov 70, half vFOV 27.706
/// (todo/126 notes, the field-of-view table), and the barrel and Tex's feet project where the
/// picture shows them (`fov-check.png`). The demo keeps this vertical at any window's shape and
/// shows more at the sides (86.1 degrees across at 16:9, the takes' black bars), so the window's
/// central 4:3 is the game's picture; a window narrower than 4:3 shows less than the game's 70
/// across (the product owner's call, #269: kept vertical always).
const FOV_Y: f32 = 0.967_138;

/// A weapon-switch overlay clip (upper body) and its events.
struct SwitchClip {
    clip: usize,
    duration: f32,
    /// "drop_weapon": the held gun goes to its stow point
    drop: f32,
    /// the hand takes the other gun
    grab: f32,
    /// its events that move the stowed guns between their places (`StowPlaces::event`), with
    /// their times: Tex's four Sc_wc_* clips' ed585109 at 1.20 s and f18780b8 at 1.37-1.40 s (no
    /// other squad clip has one: BF_ANIM_PROBE over the four's clips)
    stow_events: Vec<(f32, u32)>,
    /// bones the overlay moves
    mask: Vec<bool>,
}

/// A switch in progress.
struct Switching {
    to: usize,
    time: f32,
    dropped: bool,
    grabbed: bool,
}

/// Where each weapon slot hangs its gun while it isn't in a hand (#297): the game's slot holders'
/// place index (their +0x40), which the holder's hardpoint getter (vtable 0x39b318 +0x68,
/// 0x14ba70) turns into one of the character's stow hardpoints, `weapon::STOW` (0 the inventory
/// front's +4, 1 its +0x48, 2 FUN_0014aa30's); and the front's +0x1c8 bit 1, set when the places
/// are laid out for slot 1 in hand. The front's constructor (0x14c5d0) puts slot 1 on place 0 and
/// slot 2 on place 1 (0x14c6d6, 0x14c705) with the bit clear (0x14c83c), and only Tex moves them:
/// the draw's check (`draw`) and his switch clips' events (`event`). So Brutus, Flint and Hawk
/// keep each slot on its own hardpoint, and Tex's stowed gun hangs at 0xff4c691b, his left
/// ramp, whichever slot it's from (#61 take04: the LZR-50 of his slot 2; #68 take02 21-23 s: the
/// LZR-23, then the Minigun after the switch), where the demo had hung slot 2's on his right one.
/// His switch clips swing the ramps across his back (Sc_wc_cannon2rifle in model space: the left
/// ramp to his right shoulder over 0.50-0.83 s with the gun to draw, the right ramp out and over
/// to his left side over 0.75-1.08 s, both back to rest between 1.25 and 1.33 s), so the gun let
/// go at drop_weapon goes on the right ramp (place 1) and rides it over to his left; ed585109
/// (1.20 s) hands it to Spine2's 0xe3307376 (place 2), which sits where the left ramp rests, for
/// the ramps' snap back, and f18780b8 (1.37-1.40 s) onto the left ramp (#68 take02: the Minigun on
/// his right ramp from 22.15 s, on his left one from 22.55 s).
#[derive(Clone, Copy, Debug, PartialEq)]
struct StowPlaces {
    /// each slot's place, an index into `weapon::STOW`
    place: [usize; 2],
    /// the front's +0x1c8 bit 1
    swapped: bool,
}

impl Default for StowPlaces {
    /// The front's constructor's (0x14c5d0): slot 1 on place 0, slot 2 on place 1, the bit clear.
    fn default() -> Self {
        StowPlaces { place: [0, 1], swapped: false }
    }
}

/// The clip events that move the stowed guns (FUN_00117660's switch): 1a4ed2bf (0x118213, its
/// handler 0x11828a: `swap`; no squad clip has it), ed585109 (0x118b96: `advance`) and f18780b8
/// (0x118bfd: `settle`).
const EV_STOW_SWAP: u32 = 0x1A4E_D2BF;
const EV_STOW_ADVANCE: u32 = 0xED58_5109;
const EV_STOW_SETTLE: u32 = 0xF187_80B8;

impl StowPlaces {
    /// FUN_0014d470: the bit toggled, and each slot on place 0 moved to 1 and on 1 to 0 (on 2 it
    /// stays).
    fn swap(&mut self) {
        self.swapped = !self.swapped;
        for p in &mut self.place {
            *p = match *p { 0 => 1, 1 => 0, k => k };
        }
    }

    /// FUN_0014d500: each slot one place on, 0 to 1 and 1 to 2 (2 stays).
    fn advance(&mut self) {
        for p in &mut self.place {
            *p = (*p + 1).min(2);
        }
    }

    /// FUN_0014d570: the bit toggled, and a slot on place 2 back to 0.
    fn settle(&mut self) {
        self.swapped = !self.swapped;
        for p in &mut self.place {
            if *p == 2 {
                *p = 0;
            }
        }
    }

    /// The draw's check (FUN_00123fa0 at 0x12415c-0x12418b, at the character's activation): for
    /// pickup mode 3 (the type's +0x15c: Tex) a swap when the bit isn't whether slot 1 (`in_hand`
    /// 0, the first) is the one in hand.
    fn draw(&mut self, mode: i64, in_hand: usize) {
        if mode == 3 && self.swapped != (in_hand == 0) {
            self.swap();
        }
    }

    /// A clip event (`EV_STOW_*`); whether it was one of them.
    fn event(&mut self, id: u32) -> bool {
        match id {
            EV_STOW_SWAP => self.swap(),
            EV_STOW_ADVANCE => self.advance(),
            EV_STOW_SETTLE => self.settle(),
            _ => return false,
        }
        true
    }

    /// The stow hardpoint (`weapon::STOW` index) weapon `slot` (0 the first) hangs at; None past
    /// the two slots.
    fn of(&self, slot: usize) -> Option<usize> {
        self.place.get(slot).copied()
    }
}

struct Loaded {
    index: usize,
    /// the character type it was built from (`Player::kind`)
    kind: u32,
    /// what it's made of: the world material of its parts' collision (`Game::flesh`: 21 FLESH_HUMAN,
    /// 24 SYNTHETIC for Flint, 23 SHRIKE ...; play_fx.rs picks its hit effects and blood by it)
    flesh: i64,
    root: Entity,
    joints: Vec<Entity>,
    model: Character,
    clips: Clips,
    aim_chain: Vec<usize>,
    /// spine bones carrying the trigger arm (not the head, not above the legs): turned to aim guns
    arm_chain: Vec<usize>,
    /// the arm that aims in their place, the spine left to the clip (the Shadoon's, #952, play_arm_aim.rs); None for everyone else
    arm_aim: Option<arm_aim::Arm>,
    /// the two arms, to pose the left as the mirror of the right while a second gun is held (the
    /// demo's own, #407, play_mirror_arm.rs); None for a model with a SECOND_HAND (Tex's, whose
    /// berserk has clips of its own) or without the Biped's arm bones
    mirror_arm: Option<mirror_arm::MirrorArm>,
    /// the two hip holsters (one on each side of the pelvis, #410), for the type that carries the Berserker on a model with no stow
    /// hardpoints of its own (the demo's own, #409, play_holster.rs: Edward Kingman's class); None
    /// for every other character
    holsters: Option<holster::Holsters>,
    /// the arms that reach to that holster to draw and holster its guns (the demo's own, #410,
    /// play_reach.rs); None for every character without `holsters`
    reach: Option<reach::Arms>,
    /// left / right lowest foot bones and their planted (resting) heights
    feet: [usize; 2],
    /// how far the model is raised so its soles stand on the floor: the floor is GROUND under
    /// the root, the idle pose's lowest skinned vertex is this much lower (see `sole_lift`)
    lift: f32,
    /// the weapon in hand has been let go (dead: see `update_weapons`)
    weapon_dropped: bool,
    /// the crouch clips' own lift (see `clip_lift`): a kneel's lowest point isn't the standing
    /// soles', so `lift` would leave it floating or sunk
    crouch_lift: HashMap<usize, Vec<f32>>,
    foot_rest: [f32; 2],
    /// per locomotion clip: lowest and highest height of each foot over the clip
    foot_range: HashMap<usize, [(f32, f32); 2]>,
    footstep_type: i64,
    jump_sound: u32,
    /// its motion set's `pc-transition-ready` and `npc-transition-ready` (in-time, out-time), in
    /// seconds (bf/character_type.rs `MotionSet`, #140): the gun's raise before a first shot and
    /// the ready pose's blend in and out (`ready_times`); READY_FALLBACK for a type without a set
    ready_pc: (f32, f32),
    ready_npc: (f32, f32),
    weapons: Vec<HeldWeapon>,
    /// switch clips by the slot being switched to (0: from the second weapon, 1: to it)
    switch_clips: [Option<SwitchClip>; 2],
    /// reload and grenade-throw clips by stance slot (Sc_w1_ / Sc_w2_)
    reload_clips: [Option<OverlayClip>; 2],
    /// the stance's use_item overlay (Sc_w1_/Sc_w2_use_item: a medkit used)
    use_clips: [Option<OverlayClip>; 2],
    /// the stance's bring2face overlay (Sc_w1_/Sc_w2_bring2face, motion type 10 OMT_BRING_TO_FACE: the
    /// OrgSen put on, play_vision.rs): the item reaches the hand at its 1a6b4920 event and is put
    /// on the face at its attach_item
    face_clips: [Option<OverlayClip>; 2],
    throw_clips: [Option<OverlayClip>; 2],
    /// the stance's place overlay (its type's OMT_PLACE_ITEM_HIGH, `place_names`: Sc_w1/w2_place_hi, the
    /// Supermutant's Sc_w1/w2_gutter_ball: a Roller or Sentry set down)
    place_clips: [Option<OverlayClip>; 2],
    /// the stance's alert overlay (its type's motion set's overlay of motion-type 1, OMT_ALERT, `alert_names`: the
    /// Ugly Mutant's Sc_w1_alert, 3.50 s), which GOAL_ALERT's alert motion plays (CT_ALERT, 0x122216; play_alert.rs,
    /// #389); None for a type whose set has none
    alert_clips: [Option<OverlayClip>; 2],
    /// the throwing hand: bone and the grip point in its frame (from the throw clip, else the place clip)
    throw_hand: Option<(usize, Vec3)>,
    /// the skill's toggle overlays, [on, off] by stance (its type's motion set's OMT_SPECIAL_ON / OFF,
    /// `Game::skill_overlays`; play_skills.rs): Tex's Sc_w1_bz_start / bz_stop (the deathmatch and
    /// sdm_bf Texes' too: they have `ms_tex`), Hawk's Sc_w1/w2_activate_stealth. (Brutus's
    /// Sc_w1/w2_spirit is loaded too, but his toggle never plays it: it returns 0, FUN_0013bfe0.)
    skill_clips: [[Option<OverlayClip>; 2]; 2],
    /// the clips of its type's MT_TOGGLE_SPECIAL MOTION (motion type 45) by stance: the whole-body
    /// motion a toggle that returns 2 asks for (play_skills.rs `Toggle::Motion`, `start_pose`).
    /// Only the Outcast Shaman's set has one, `spirit` (`Sc_w1_spirit` / `Sc_w2_spirit`: Brutus's
    /// clips, the ferals' animation set; the Wrath's pose, #208); the squad's sets have none
    pose_clips: [Option<OverlayClip>; 2],
    /// the corpse eater's three clips (#210), from its type's motion set's MOTIONs: MT 37
    /// `eat_start` (the kneel), MT 41 `eat_idle` (the 9.13 s loop whose events the gore is spawned
    /// at) and MT 40 `eat_stop` (the stand-up). The whole body's, played by play_corpse_eater.rs's
    /// `CorpseEater` through `SkillKind::feeding`
    eat_clips: [Option<OverlayClip>; 3],
    /// a special use's clips (#145, play_special_use.rs `clips`): by the start's variant (MT 37 and
    /// 38 the high, MT 39 the low) and the stance (w1, w2), the start, the loop (its next-motion, MT
    /// 41) and the end (the loop's transition for MT 40): Hawk's `bypass_start`, `bypass_idle_hi` /
    /// `bypass_idle_lo` and `bypass_stop`; Tex's `disarm_hi_*` (38) and `disarm_lo_*` (39); the
    /// deathmatch Seers' MT 38 `teleport_start`, `teleport_idle` and `teleport_stop`, their Phase's chain
    /// (#206, play_phase.rs `posed`). Empty for a type without special actions or the Phase
    special_clips: [[[Option<OverlayClip>; 3]; 2]; 3],
    /// its type's OMT_MELEE_ATTACK_A overlay (#145, play_power_blade.rs `Clips`): Hawk's
    /// `Sc_w1/w2_silent_kill`, the Power Blade's swing, with the weapon it strikes with and its blend.
    /// Empty for a type without one
    blade_clips: power_blade::Clips,
    /// its type's MOTION table resolved to its clips (#129, play_enemies.rs): an enemy's gait,
    /// reactions and the test hook's motions
    motions: enemies::Motions,
    /// how it is drawn in a hummer's passenger's seat (#668, play_vehicle_seated.rs `Body::new`): sat (its Biped legs bent),
    /// kneeling (the Shrikes' digitigrade legs) or hidden (the product owner's list, and a model with neither leg)
    seated: vehicle_seated::Body,
}

/// A shot for the effects system: from the muzzle along `dir`, `dist` metres to a hit (or range).
/// `hit`: it ends on the world (a spark there); a body hit gets the flesh effects instead.
/// A shot on its way to a squad member: it lands after `delay` s (blood at `local` from them),
/// its hit record made at the shot (the roll, the falloff, the hit part struck, the own side's
/// share: play_damage.rs), the victim's own factors taken as it lands.
#[derive(Clone, Copy)]
struct PendingHit {
    delay: f32,
    member: usize,
    hit: damage::Hit,
    dir: Vec3,
    local: Vec3,
    ammo: i64,
}

/// A hit to show on a character (`Player::blood`, play_fx.rs): where (world), the way it went (the
/// push's, world), the ammo type (-1: a blast), and what it did for the game's blood decals
/// (FUN_00124a70, #129): `a`, the amount over the victim type's damage-multiplier (0 for a shot
/// into a body on the ground), and the hit points left after it. `shielded`: a stamina shield
/// took it whole (play_enemies.rs: no blood, the shield's look). `record`: a shot's hit record
/// damage (`damage::Hit::record`), which sets the user parameter of the struck material's hit
/// effect (FUN_0022cd80, play_fx.rs `flesh_sp`); None for any other hit. `burn`: a liquid's hit
/// (`burn`): only the game's decals show it.
#[derive(Clone, Copy, Debug)]
struct Bleed {
    at: Vec3,
    dir: Vec3,
    ammo: i64,
    a: f32,
    hp_left: f32,
    shielded: bool,
    record: Option<f32>,
    burn: bool,
}

impl Bleed {
    /// A hit to show that did no damage (a shot into a body on the ground).
    fn shown(at: Vec3, dir: Vec3, ammo: i64) -> Self {
        Bleed { at, dir, ammo, a: 0.0, hp_left: 0.0, shielded: false, record: None, burn: false }
    }
}

#[derive(Clone, Copy)]
struct Shot {
    /// the gun that fired it (its `Game::weapons` key)
    weapon: u32,
    origin: Vec3,
    dir: Vec3,
    dist: f32,
    hit: bool,
    speed: f32,
    /// the weapon's effect types: in flight, and where the shot lands (0: none)
    flight: u32,
    hit_fx: u32,
    /// the weapon's Damage min..max and damage-type (play_scenery.rs: what it takes off an
    /// object it hits; `update_player`: the roll on a body), and its ammo-type (the hit's blood
    /// and sparks). Each shot carries its own gun's: with two guns firing (Tex's berserk) a frame's
    /// shots aren't all the gun in hand's
    damage: [f32; 2],
    damage_type: i64,
    ammo: i64,
    /// the bullet's hole or scorch (h_06a27365; 0 none) and the normal of the surface the shot
    /// meets (play_shots.rs)
    decal: u32,
    normal: Vec3,
    /// the breakable object the shot meets `dist` m out, if it's one (its list index,
    /// play_scenery.rs `struck_at`): found at the shot, as the game's hit record holds the
    /// object struck (FUN_0022c4a0); the hole lies on it and goes with it (play_fx.rs
    /// `tie_decals`, #301), though the hit may have broken it by the time the hole is laid
    breakable: Option<usize>,
    /// where that object stood at the shot, if it moves (#553, `Arena::breakable_place`): its
    /// hole, laid when the shot lands (an instant ray's a few frames on, `Projectile::wait`), is
    /// tied to this pose and taken on by the object's move since, so it lies on the face the shot
    /// met (play_fx.rs `tie_decals`)
    struck_pose: Option<Transform>,
    /// the Damage's falloff mode (h_fb124e6c) over the bullet's range (`Shot::falloff_at`)
    falloff: i64,
    range: f32,
    /// a bolt: bullet-type 0 or 3, the pooled object FUN_0022bac0 launches, which finds what it
    /// hits as it flies, on its sweeps (play_bolts.rs, #136): its `dist` and `hit` are only what
    /// the world held on its line at the shot (the AI's "shot at" reactions read them)
    bolt: bool,
    /// it stops on a body `dist` m out (`update_player`; `hit` is false then: the body's blood is
    /// play_fx.rs's)
    body: bool,
    /// an instant ray that passes through what it hits (bullet h_11caf57b with more than one hit
    /// to spend: the Rails, FUN_00230860), whose hits play_rays.rs finds at its shot, all along
    /// its line (#238); `dist` is then where it stops
    pass: bool,
    /// fired from the holder's scoped eye (`origin` the eye: the weapon's +0x225 bit 1), where an
    /// instant ray's beam starts off to the side (`beam_line`, FUN_002312e0)
    scoped: bool,
    /// an AI's shot aimed at a rider in the player's hummer (#561, play_vehicle_ai.rs `shot_passes`),
    /// so it meets the rider in its seat, or a rider's own shot from its seat (#679,
    /// play_vehicle_gunners.rs `past`), so a graze off the hull's edge goes on: it passes that hummer
    /// and its cargo, an instant ray at the shot (`step_player`) and a bolt on each of its sweeps
    /// (play_bolts.rs `fly_bolts`). The demo's own: the game has no riders
    past_ride: bool,
}

#[derive(Resource)]
struct Player {
    /// a deathmatch bot's own difficulty n (#809: its BOTS page row's or `BF_BOTS` entry's level, the n
    /// of game-options' `<difficulty-settings>` for it, put on by play_bots.rs `slot_bot` and kept by its
    /// respawn and a round's remake), which its accuracy takes in the match's n's place (`update_player`'s
    /// `brain::think`, play_brain.rs `accuracy_of`: FUN_00024ae0, the AI's only reader of the
    /// difficulty). Never the damage step's, which stays `damage::Difficulty`'s. None for every other
    /// character and for a bot no level was set for: the match's n
    bot_difficulty: Option<i64>,
    /// the state carried from the previous zone's save, applied at the first `spawn_unit`
    carry: Option<CarrySpawn>,
    /// the saved inventory selection pair (group, index) for `play_inventory.rs` `stock` to use
    carry_item: Option<(i64, i64)>,
    /// the squad slot (a CHARACTERS index): whose of the four places it holds, its portrait's place
    /// on the HUD, its key (1-4) and its identity for the hand-over (`Who::Squad`); a test map
    /// NPC's is its type's squad character, or OTHER
    character: usize,
    /// its character type (#128: a `Game::character_types` key, the hash of the type's `<base
    /// name>`): a squad member's is its slot's own (`squad_type`) in the main game, any on the test
    /// map (#302, play_testsquad.rs); a test map NPC's any. Its model, clips, HP, weapons, flesh
    /// and decals come from it, and its data from the squad's tables by `data_slot`
    kind: u32,
    /// its name for logs (`unit_name`), set by `spawn_unit`: its type's squad name ("brutus"), or
    /// for a type of its own its display name (`Game::type_label`); "" before it's spawned. Kept here
    /// rather than in `Loaded`, which the update systems take out of the Player while they step it
    name: String,
    /// the radius (m) of its ledge grace (`ledge_grace_of` its type's capsule radius, #870), set by
    /// `spawn_unit`
    ledge_grace: f32,
    loaded: Option<Loaded>,
    position: Vec3,
    /// facing angle about +Y; the model faces -Z at yaw 0
    yaw: f32,
    layers: Vec<Layer>,
    gait: Gait,
    action: Action,
    /// seconds left in the current one-shot action clip
    action_left: f32,
    on_all_fours: bool,
    // jump physics
    height: f32,
    vy: f32,
    air_velocity: Vec3,
    last_velocity: Vec3,
    /// its face controller (the game's char+0x5b8: the viseme weights, the face bones' pose, the
    /// line it says and its lip-sync, the blink's clock; play_faces.rs, #255, #325): made with the
    /// character (`spawn_unit`), ticked by its step while it lives. Not `face`, which is the steep
    /// terrain face it stands on (#264)
    facial: faces::Face,
    sim_time: f32,
    // input (filled by read_input)
    move_input: Vec2,
    sprint: bool,
    walk: bool,
    aim: bool,
    jump_pressed: bool,
    /// a jump pressed during another action fires when it ends (seconds left)
    jump_buffer: f32,
    dodge_pressed: bool,
    next_surface: bool,
    fire: bool,
    switch_pressed: bool,
    twist: f32,
    // weapons
    weapon: usize,
    weapon_dirty: bool,
    /// false between a switch's drop and grab: both guns are stowed
    holding: bool,
    switching: Option<Switching>,
    /// where each slot hangs its gun when it isn't in a hand (Tex's move, #297)
    stow: StowPlaces,
    /// the gun drawn into the second hand (Tex's berserk, play_skills.rs), fired with the gun in
    /// hand
    second: Option<SecondGun>,
    /// per weapon: rounds in the clip, and rounds taken from the squad's reserve for the reload
    /// under way (the game's weapon +0x1f8 and +0x1e8). The reserve itself is the squad's, per
    /// ammo-type (play_ammo.rs's `Reserve`).
    ammo: Vec<[i64; 2]>,
    /// per weapon: its recharge state (the game's weapon +0x220 timer and +0x218 cooldown; see
    /// play_ammo.rs's `recharge`)
    regen: Vec<ammo::Charge>,
    /// reload in progress: (weapon, seconds left, clip it fills to)
    reloading: Option<Reload>,
    /// grenades carried, by type (`grenade::GrenadeKits` order; filled by play_inventory.rs's
    /// `stock` once the kits are loaded: the squad placements' own, #281)
    grenades: Vec<i64>,
    /// medkits carried (shared by the squad, like the grenades; the placements' at the start,
    /// play_inventory.rs; pickups, play_pickups.rs)
    medkits: i64,
    /// the squad's other items (the OrgSen, the Hat, "Alien Technology Acquired!"), in the
    /// store's (category, index) order: play_inventory.rs. Shared, as the grenades are
    others: Vec<inventory::Carried>,
    /// the squad's items have been stocked from the start (play_inventory.rs `stock`): a respawn
    /// refills the grenades only
    stocked: bool,
    /// the item box's selection: the inventory front's wanted pair (inv+0x1c0), None the game's
    /// (10, -1); it goes with control, as the game's hand-over copies it (FUN_000c8fa0). And the
    /// use key (G) pressed this frame for an item that isn't a grenade, as the item controls
    /// decide it (play_itembox.rs `item_controls`)
    item: Option<Item>,
    item_use: bool,
    /// a medkit being used: time into the use_item clip; `item_in_hand` while the clip has it
    /// (its 1a6b4920 event to its 19f8311b), `item_used` set the frame it's used (its 0a6e8f79
    /// event: heal, sound, the "healed" line) and `item_let_go` the frame it's let go (19f8311b:
    /// the model drops); see play_pickups.rs
    using: Option<f32>,
    item_in_hand: bool,
    item_used: bool,
    item_let_go: bool,
    /// the use under way is the OrgSen's (IOU_ATTACH_TO_FACE: the stance's bring2face clip, its
    /// reach and attach_item events in place of the use_item clip's, play_vision.rs): `item_in_hand`
    /// then means the OrgSen in the hand, `item_used` the frame it's put on
    use_face: bool,
    /// the OrgSen is on: the face holder holds it (FUN_001479f0 set char+0x644 = 1 and its camera's
    /// +0xd8 = 1: vision mode 1, play_vision.rs, play_vengar.rs's view); it goes with the character
    vision_assist: bool,
    /// the inventory item they are (what using one heals)
    medkit_kind: u32,
    /// the Medkit stack the use under way takes from (the selected one as it started: the (5, 0)
    /// Medkit or the 60-point (5, 2) one, play_pickups.rs)
    use_stack: Item,
    test_medkit_used: bool,
    /// throw button held: charging (the HUD meter shows `charge`); for the controlled character
    /// as the item controls decide it (play_itembox.rs)
    throw_held: bool,
    charge: f32,
    /// the throw meter: its level and its timer (s; METER_TIME while charging, then counting
    /// down: the meter's +0x3c and +0x40, 0xad950)
    meter_after: (f32, f32),
    /// a place-on-ground type was set down on this press (wait for the button to come up)
    place_latch: bool,
    throwing: Option<Throw>,
    /// the AI's throw impulse is on (char+0x748 bit 2: set by GOAL_THROW_GRENADE's start, 0x353ce,
    /// cleared by the throw clip's release event, 0x117d01, and the goal's end): the grenade leaves
    /// at 12 + 18 p^2 over its mass along the body's facing (FUN_00122ea0, `grenade::ai_throw_velocity`),
    /// not the player's 16 + 7 p^2 along the camera's aim (play_throw.rs)
    ai_throw: bool,
    /// set at a throw's release: (power, type, placed); the grenade leaves the hand once the
    /// pose is known
    pending_release: Option<(f32, usize, bool)>,
    /// released grenades to spawn (play_grenade.rs)
    thrown: Vec<grenade::Thrown>,
    /// control is passing to this squad member (character index) in this many seconds
    select: Option<(usize, f32)>,
    /// the voice lines asked of the chatter gate this frame (play_chatter.rs `update` runs them)
    asks: Vec<chatter::Ask>,
    /// its chatter replay delays: tag -> seconds before it may say that tag again (the game's map
    /// at char+0x7f4: started when a line is said, FUN_00140cd0 -> FUN_00126460; counted down by
    /// FUN_0011c100 from the character update)
    replay: HashMap<u32, f32>,
    /// the sound its voice is saying (its face controller's, char+0x5b8: FUN_001435d0 starts one,
    /// FUN_00143570 stops it; play_chatter.rs `Chatter::voice_start`), None while it's quiet
    voice: Option<u32>,
    /// the priority of the line its voice is on (char+0x81c, set as a chatter sound starts,
    /// FUN_0013fab0; 0 while it's quiet, 0x11cc37)
    voice_priority: i64,
    /// seconds left of the voice line being said (the face controller's +0x50, the chatter's copy:
    /// the face runs its own, play_faces.rs; the HUD shows their speech icon)
    speaking: f32,
    /// hitpoints (the character's combat-target hitpoints at the start)
    health: f32,
    max_health: f32,
    /// the bio build-up (char+0x554, #419, play_bio.rs): what type-3 hits have taken after every
    /// factor, less FUN_00125210's fall, clamped to 0..max HP; a vaporise zeroes it, and the game's
    /// only reader is the corpse rule (a body already dead vaporises once it passes half max HP)
    bio: f32,
    /// stamina and its maximum (the game's char+0x490 / +0x494: both the type's max-stamina at
    /// spawn, 0x12f46e), and the special skill it pays for (play_skills.rs)
    stamina: f32,
    max_stamina: f32,
    skill: skills::Skill,
    /// how much of it is drawn while it fades out of the world and back in (char+0x734..+0x73c,
    /// FUN_0011bd00; play_char_fade.rs): the Phase's (#206), shown otherwise. Stepped by play_skills.rs
    /// `step`, drawn by play_stealth.rs `fade_bodies`
    fade: char_fade::CharFade,
    /// its power-ups (#15, play_powerups.rs): the modifiers BRUTE and FORCE POWER put on it (the
    /// game's list at char+0x55c) and the shells their material controllers draw it with
    powers: powerups::Powers,
    dead: bool,
    /// killed by a type-3 (BIOREACTIVE) hit: vaporised, not ragdolled (`take_hit`; #366): the
    /// death queues no ragdoll (the damage handler clears the byte 0x3c05f8 around such a record,
    /// 0x1257a7, so FUN_00115d50 skips FUN_000dfff0) and no shoves, the game takes the body out
    /// at once (FUN_001252b0: its removal timer -99, a squad member out of the world) and the
    /// demo hides it (`ragdoll::hide_vaporised`). The vaporise's effect, the carrier blast that
    /// chains and the bio build-up are #147's (#419 for the build-up). Set too for a body that fell
    /// far past the edge of a map that ends at its ground (#674, play_editor_edge.rs
    /// `take_out_fallen_body`): taken out the same way, its ragdoll dropped
    vaporised: bool,
    /// the bioreactive death's vaporise, for play_bio.rs to take (#147): where the body was, who
    /// killed it and its max HP (the blast's owner and its factor), and whether the killing record
    /// had the player's slot (FUN_001252b0 copies its +0x1c into the carrier's +0x1ec, 0x125424-
    /// 0x12546b: the chain's kills are the player's, #214), set with `vaporised`
    vaporise: Option<(Vec3, Option<Who>, f32, bool)>,
    /// the body once dead: the game's ragdoll (play_ragdoll.rs, #259)
    ragdoll: Option<ragdoll::Ragdoll>,
    /// shoves requested of its ragdoll (the world's queue entries for it, FUN_000e00b0
    /// `ragdoll::request`: a death by a hit's two, a blast on a corpse's, the Vengar's), walked
    /// from the update after it's built (`ragdoll::Ragdoll::walk`)
    shoves: Vec<ragdoll::Shove>,
    /// the push of what killed it (world, m/s): the demo's throw of its dropped guns (the
    /// ragdoll itself starts from the character's velocity, play_ragdoll.rs)
    death_push: Vec3,
    /// who dealt the hit that killed it, when a character did (`Cause::by`, the damage message's
    /// attacker +0x14 when its type is a character: FUN_00157070 reads it): which of the cash
    /// display's two colour sets the death's award shows in (play_flags.rs `deaths`,
    /// play_cash_display.rs), and who the deathmatch's kill line names and tells (#886,
    /// play_kill_message.rs). None for a death by the world (a fall, a liquid, a bare hit)
    killer: Option<Who>,
    /// whether the killing record carried the player's slot (`Cause::slot`, the record's +0x1c,
    /// which CBT_DEAD stores beside the attacker: the handles at char+0xd8 and +0xe0, FUN_00115f90
    /// at 0x115ff6 / 0x116008): the kill line names the player for it and the player sees the
    /// victim's name in green (#886)
    killer_slot: bool,
    /// whether the killing record's attacker was a turret (`Cause::object_attacker`, a bolt's):
    /// the kill line calls a turret's kill that carries no player's slot by the turret's type name
    /// (#886)
    killer_turret: bool,
    /// the last animated pose's bone matrices (model space): where the ragdoll starts, and what the
    /// hit parts are posed by (play_damage.rs). The game's pose: in the first-person view the arms
    /// are drawn moved up into the picture (play_first_person.rs `raise`), which this never has
    /// (#484: a death in the view left the corpse's arms beside its head); what is placed on the
    /// drawn body reads `first_person::drawn_world`
    last_world: Vec<Mat4>,
    /// drawn in a hummer's passenger's seat (#668, play_vehicle_seated.rs): its seat, set at each step while it rides there, and where
    /// the seat put its model's root
    seated: Option<vehicle_seated::Seated>,
    /// thrown out of a hummer that rolled over (#668, play_vehicle_seated.rs `Thrown`): limp a moment, then getting up
    thrown_out: Option<vehicle_seated::Thrown>,
    /// its radar-contact (the character's +0x7a, `character::H_RADAR_CONTACT`): 1,
    /// RCONTACT_ALIGNMENT, for everyone (the squad's set-up, FUN_0008b300 at 0x8b3ef; every
    /// character in e34 read 1 live in #141). The crosshair turns yellow on a 2 or a 4
    /// (play_reticle.rs): only a test hook sets one (BF_TEST_NPC_RADAR, play_testtools.rs)
    radar_contact: u8,
    /// AI stance and reactions: kneel wanted, seconds standing still (+ this member's extra
    /// delay), heading to face when idle, dodge (left?: a hit's, play_squad_hit.rs, or a near
    /// miss's) / dive away from a point
    crouch_wanted: bool,
    still_time: f32,
    kneel_jitter: f32,
    face_yaw: Option<f32>,
    dodge_request: Option<bool>,
    /// the side of the dodge `squad_ai` sends this frame (`dodge_request`'s, left?), for `step_player` to play as
    /// asked: the side its brain chose is the body's, as the feelers probed it (play_squad_hit.rs `start`), not
    /// the stick's push in the leader's camera frame, which flips it when the member's body faces away from where
    /// that camera looks (#471's review)
    dodge_side: Option<bool>,
    /// the stance set (`stance_of`: 0 `Sc_w1_`, 1 `Sc_w2_`) the dodge going began with, whose clips it plays to its
    /// end (#934). The game picks a MOTION's clip at its start from the stance of the gun in hand, char+0x5b0
    /// (FUN_00150670 at 0x15075b; the slot is kept in char+0x220), but picks it again when char+0x5b0 changes
    /// (FUN_0011a440 calls FUN_00150420 on the current MOTION, 0x11a742-0x11a79d, one-shot or not: the new stance's
    /// clip from the same time, over 0.11 s). Keeping the first clip through a switch is Reloaded's own for now.
    dodge_stance: usize,
    dive_from: Option<Vec3>,
    /// the idle pause going on while holding position (its GOAL_ number: IDLE_VARY_DATA_PAUSE 97,
    /// _PAUSE_CAUTIOUS 98, _PAUSE_CROUCH 99; 0 none yet) and how long it has left (see
    /// IDLE_CROUCH_TIME)
    idle_pause: i64,
    idle_left: f32,
    /// hits to show (blood, sparks, hit sound, decals: play_fx.rs)
    blood: Vec<Bleed>,
    /// the body has hit the ground (thud played) / where it lies
    thud: bool,
    body_at: Option<Vec3>,
    /// seconds since death; the memory chip (play_dna.rs) and the blood pool under the body are
    /// out
    dead_for: f32,
    dna_done: bool,
    /// where they stood last frame (x, z)
    prev_xz: Vec2,
    /// put on one of the map's start points and not seen standing clear of the walls since (#919): on from `player_at_start`
    /// (BF_TEST_GOTO's start only where it is a start point's), play_bots.rs `put` and `place`, and in a match's next rounds
    /// `stand`, for one the match's start put on a point (`Home::start_wall`), until the ground loop finds it clear
    /// (`leave_start_wall`), on its first frame at every start point of every map but mp4's start_point6, which is in a wall.
    /// The game stands a character on the point's own x and z, in a wall or not (0x1159c0 -> 0x1154b0: a ray down for the
    /// ground's height, nothing pushed out), and its sweep lets it walk out of what it's in (FUN_00152d20); so while this is
    /// on, a step up that takes it no deeper into a wall isn't refused (`steps_up`)
    start_wall: bool,
    /// seconds left of sliding down steep ground (set while the slope carries them downhill),
    /// the way down (yaw), whether the slide clip is on, and the slide puff at their feet
    sliding: f32,
    /// the game's slide state: amount (0-1), whether the slide is on, its velocity
    slide_amount: f32,
    slide_active: bool,
    slide_vel: Vec3,
    slide_yaw: f32,
    /// feet height (world) where the current jump or fall began, and whether they were in the
    /// air last frame
    fall_from: f32,
    was_air: bool,
    /// the steep terrain face they're sliding down (its normal), in contact with it (#264: the
    /// tutorial's lava pit wall; see `slide_on_face`); None off one
    face: Option<Vec3>,
    /// how far (m) their last move down a steep face brought them down (`face_move`): how far it
    /// may fall away under them and still hold them
    face_drop: f32,
    slide_on: bool,
    slide_fx: Option<Entity>,
    pool_done: bool,
    reload_pressed: bool,
    /// the use key (E: a gate's wall panel), held
    use_held: bool,
    /// a reload asked for while busy (switching, already reloading) starts when it can
    reload_wanted: bool,
    /// seconds the HUD keeps the full weapon list open (after a switch)
    hud_list: f32,
    /// (#938) a new character's weapon panel, due to open on the world's first step: at a match's start, the next
    /// round and a deathmatch's respawn (play_weapon_panel.rs `Start`)
    panel_due: Option<weapon_panel::Start>,
    /// (#938) seconds left of the held gun's name at a character's start, which the other guns' rows go a second
    /// sooner than (play_weapon_panel.rs `open`, `NAME_TIME`)
    panel_left: f32,
    /// the controls panel shows (H toggles it; the test map's, `update_hud`): the Help Line setting
    /// is its start state (`Settings::help_line`, #510: `spawn_test_map` takes it as a map starts,
    /// and a change of it sets this at once, `read_input`)
    show_help: bool,
    /// how far the model is raised this frame: its stance's lift (`Loaded::lift`), or the
    /// crouch clips' own, by their weights (see `clip_lift`)
    lift_now: f32,
    /// seconds until the switch's closing sound (SWITCH_SOUNDS[1]); negative when none is due
    switch_sound_in: f32,
    cooldown: f32,
    /// seconds the upper body keeps aiming after the last shot
    aim_hold: f32,
    /// model-space yaw of the held weapon's fire direction (from the animation), smoothed; in the first-person body view
    /// (#465) and through a weapon switch (#931) the stance's, before the upper-body clips (`yaw_from_stance`)
    muzzle_off: f32,
    /// 0..1 blend of gun aiming (turning the arm chain onto the crosshair)
    aim_weight: f32,
    /// 0..1 how far the arm without the gun in hand has been taken over by the mirror of the one
    /// with it while a second gun is held, ramping over `mirror_arm::BLEND_TIME` as it is drawn and
    /// stowed (the demo's own, #409, `step_player`); with `Loaded::reach`, while the second gun's own
    /// hand holds it (#410)
    mirror: f32,
    /// 0..1 how far the arms are exchanged for a gun in the left hand (the demo's own, #410,
    /// `step_player`, play_mirror_arm.rs `MirrorArm::swap`): 0 the clips' own arms, the right
    /// carrying and aiming; 1 the left carrying and aiming as the clips have the right do it, the
    /// right hanging as they have the left. It follows the side of the gun in hand
    /// (`HeldWeapon::left`) over `reach::LEG_TIME`; only with `Loaded::reach`
    hand: f32,
    /// the hands' reaches to their hip holsters and the gun in each hand (the demo's own, #410,
    /// play_reach.rs: only with `Loaded::reach`)
    reach: reach::Reaches,
    /// yaw the spine still has to turn to put the gun on the crosshair (last frame); standing,
    /// the feet take all but a little of it so the body doesn't stay twisted
    aim_residual: f32,
    /// the yaw the aim turned the spine bones that carry the trigger arm by in this step (rad, both
    /// passes, `step_player`'s aim; 0 without it): the first-person body view takes it back off the
    /// arms it draws as far as it carries them with the eyes and aims them itself
    /// (play_first_person.rs `raise`, `aim_taken`, #484's review), and leaves it in the game's pose
    aim_turned: f32,
    /// the arm on its aim and the feet under it, of a character whose arm aims (`Loaded::arm_aim`, #952, play_arm_aim.rs)
    arm_aim: arm_aim::State,
    recoil: f32,
    flash: f32,
    spin: f32,
    spin_angle: f32,
    shots: Vec<Shot>,
    /// this frame's shots of a mesh-projectile gun (bullet-type 2 steered at a steady speed: the
    /// Therm Sweeper, the Sweeper V), launched as missiles by play_missile.rs instead of flying
    /// as `shots`
    launches: Vec<missile::Launch>,
    /// the player's shots still flying toward squad members
    pending_hits: Vec<PendingHit>,
    shots_fired: u32,
    /// the fire loop: game frames, bursts, accuracy, tracers, casings (play_shots.rs)
    fire_state: shots::FireState,
    // sound
    surface: usize,
    foot_prev: [f32; 2],
    sound_queue: Vec<(u32, f32)>,
    rng: u32,
    /// seconds of no footsteps after a landing (its thud covers the feet touching down)
    step_mute: f32,
    // camera
    /// the aim (rad): its heading (0 down -z, + to the left) and pitch (+ up, held to
    /// +-camera::PITCH_LIMIT), the game's aim frame char+0x5bc, which the follow camera's view is
    /// (play_camera.rs). The pitch starts level (the takes' characters rest at -0.01..-0.02; the
    /// game's at spawn isn't recorded)
    cam_yaw: f32,
    cam_pitch: f32,
    /// the follow camera's state (play_camera.rs `Rig`): the controlled character's runs
    rig: camera::Rig,
    /// the height (m above the feet) of the head the follow camera pivots on (char+0x48c: its
    /// "Bip01 Head" bone at spawn, `camera::head_height`)
    head_height: f32,
    /// the scope: its progress, 0..1 (the game's char+0x7cc: the follow camera blends into the
    /// scope's camera by it, play_camera.rs) and the zoom it gives (+0x7ac: 1 none, the level's
    /// zoom in it), both ramped linearly (`follow_camera`)
    scope: f32,
    zoom: f32,
    /// the character's breathing in the scope (its snipe-sound, how long it lasts) and when it's
    /// next due
    snipe_sound: Option<(u32, f32)>,
    breath_in: f32,
    /// the scope's in / out sounds (the type's +0x260 / +0x264: the character's h_00dd1fe0 /
    /// h_02c94d34), and the level they were last played for (`follow_camera`)
    scope_sounds: (u32, u32),
    scope_heard: u8,
    /// the scope's level (char+0x7a8: 0 out; 1 in; 2 closer, for Flint's skill only), stepped by
    /// the scope button (right mouse, `press_scope`)
    scope_level: u8,
    /// the scope button's lockout (char+0x7c8, s): set as the scope is entered (SCOPE_IN_LOCK) and
    /// left (SCOPE_OUT_LOCK); the press that would leave or enter it again waits for it
    scope_lock: f32,
    /// (BF_TEST_SCOPE_PRESS presses done)
    test_scope_presses: usize,
    /// (BF_TEST_SELECT done)
    test_selected: bool,
    /// the scoped aim's wander (yaw, pitch; radians)
    sway: Vec2,
    /// the effects it starts this frame, each played once (where and how turned, the ALE effect,
    /// its user parameter): its liquids' splashes and rings (play_liquids.rs), a shield's look
    /// (play_enemies.rs); `spawn_splashes` spawns them
    splashes: Vec<(Transform, u32, f32)>,
    /// the effects it starts this frame to be drawn **without their rings** (`AleEffect::without_rings`), each played once as `splashes`' are
    /// (where and how turned, the ALE effect, its user parameter): a spray started above a liquid's surface, whose own ring would hang in the
    /// air (the hummer's bow wave, play_vehicle_liquid.rs, #650: play_liquids.rs `spray_above`); `spawn_splashes` spawns them
    sprays: Vec<(Transform, u32, f32)>,
    /// the sounds it made this frame with play parameters of their own (`WorldSound`: the liquids'
    /// splashes and wading steps, an instant ray through a surface; #5), which `play_sounds` hears
    /// from the listener
    world_sounds: Vec<WorldSound>,
    /// its hit parts in the liquids (play_liquids.rs: the game's wade entries and char+0x104)
    wading: liquids::Wading,
    /// the side the character is on, a row of the team table at 0x3ffd80 (play_damage.rs
    /// `TEAM_TABLE`): 0 the squad (the campaign's squad and the player's squad in a match); 1 the
    /// enemies (a level's characters of that team; the test map's enemy NPCs are on ENEMY_TEAM,
    /// play_testtools.rs: the squad AI fires at them); 3-5 a match's bot squads and a squad
    /// deathmatch's other team (`damage::BOT_TEAMS`, play_bots.rs); in a deathmatch of slots
    /// (#852) a player's join page colour + 3, Blue 3 to Yellow 6, or 7 for No Allegiance
    /// (`damage::deathmatch_side`); a level character's own team as the data gives it.
    /// BF_TEST_HOSTILE puts a squadmate on another (play_sentry.rs: the squad's mines go off for
    /// them)
    team: u8,
    /// held where a test hook puts it, without the squad AI (play_sentry.rs's BF_TEST_HOSTILE
    /// and BF_TEST_MINE_FRIEND)
    test_hold: bool,
    /// set by the squad loop each frame on a unit whose dodge is played (`squad_hit::plays_dodge`: an AI member, a
    /// brain unit following the leader) when no goal of the demo's AI runs on it (a cutscene's hold or walk, a test
    /// hook's hold in place: `test_hold`, BF_TEST_TARGET's first squadmate), so a dodge asked of it would never be
    /// played, or played late (play_squad_hit.rs `hit`, the near miss's draw). Never set on the others, an enemy's
    /// brain or a test map NPC, whose draws are main's
    held_in_place: bool,
    /// a character spawned by the test map's NPC tool (play_testtools.rs): not one of the squad
    /// (no formation, can't be taken control of), run by `testtools::npc_ai`
    npc: Option<testtools::Npc>,
    /// the AI's target point (a hostile's hips, see `ai_fire`): the gun is turned onto it and
    /// shots go to it, instead of to what the camera's crosshair is on. None for the player.
    ai_target: Option<Vec3>,
    /// the AI's target's hips as `ai_fire` took it, before the accuracy miss `ai_target` may carry
    /// (play_brain.rs `aim`, up to 1.2 m off): the point the attack check's distances are
    /// measured to (FUN_00024f80's refusal and FUN_00024c00's raise go node to node, before the
    /// miss: `missile::lob_holds`, `missile::aim_raise`). Meaningful only while `ai_target` is set
    ai_hips: Option<Vec3>,
    /// where an AI's gun stays while the attack check refuses its target for a blocked muzzle line (`brain::gun_stays`, #923): the
    /// target's hips, with `ai_target` None, which the rest reads as firing at nothing. None for the player
    ai_held: Option<Vec3>,
    /// the controlled character's aim point while the crosshair holds a lock (play_reticle.rs
    /// `Reticle::aim`, last frame's): the reticle puts its lock's point in char+0x804 (0xc5b90 ->
    /// FUN_0011e9d0), the character update aims its guns there (FUN_0011aa20 -> 0x22dc60), and
    /// each muzzle's shot goes to it (FUN_0022e5b0). None without a lock (the crosshair's own
    /// point) and for the AI
    lock_aim: Option<Vec3>,
    /// Some while the first-person view draws this character's body and gun (play_first_person.rs, #268, #465,
    /// **demo-own**), the distance along the crosshair's ray from the eye to another character's body when one is
    /// within reach of it (`INFINITY`: none): the shots then start at the eye, not at a muzzle 0.6-1.2 m ahead of it,
    /// when what the crosshair is on or that body is nearer than the muzzle (`first_person::shot_origin`, `step_player`).
    /// None in the third person and for every other character
    view_near: Option<f32>,
    /// the first-person view keeps this character in its aimed stance, the ready pose's
    /// whatever it does (play_first_person.rs, #268, #465, **demo-own**; only with BF_FIRST_PERSON_READY=1 since #468:
    /// the view's character otherwise carries its gun until it aims, fires or steps sideways, `fp_side`): standing, the body turns to the
    /// aim (`stand_aim_yaw`), and the arms the view moves into the picture are the ready pose's (the carried
    /// poses hang the hands by the hip). Set only on the controlled character while that view is up and
    /// no cutscene holds or walks it (`step_player`'s `upper_aim`)
    fp_ready: bool,
    /// the first-person view's state on this character (play_first_person.rs `Raise`, #465, #482,
    /// **demo-own**): while that view draws its body, its step moves the clips' arms and gun up into the
    /// picture as one piece and places the eyes at its head's `los`, smoothed (`first_person::raise`).
    /// None in the third person and for every other character
    fp_body: Option<first_person::Raise>,
    /// an enemy's own state (#129, play_enemies.rs: its personality, reactions, the test hook's
    /// drive, its stamina shield); the squad's stays at its default
    enemy: enemies::State,
    /// the map editor's stand-in for the controlled character while editing (`Player::stand_in`,
    /// play_editor.rs, #191): no body, never given one (`spawn_player`)
    stand_in: bool,
    /// its name as the level's triggers know it (play_triggers.rs): the name its spawn-trigger
    /// gives its copy (h_14f15a34: "tex_1", "TUTORIAL_terrorist_5"), or one the runtime makes up
    /// for a re-armable trigger's; 0 for a character no trigger spawned (the demo's own squad on a
    /// map without squad spawns, the test map's NPCs). Its death is a DESTROYED from that name
    trigger_name: u32,
    /// held by a cutscene (char+0x834 bit 0: FUN_00129470, its script's start or a 119;
    /// play_script.rs): its AI and its player's controls are off until the script releases it
    held: bool,
    /// a cutscene's walk order (code 105, play_script.rs): the world points it walks to in turn,
    /// the script moving it (char+0x834 bits 0 and 1) on the brain's route walk (#337,
    /// play_script_walk.rs); the controlled one's ends as the script lets it go, another's when it's
    /// there or stuck
    script_walk: script_walk::Walk,
    /// not in the world yet: a squad member whose spawn-trigger hasn't spawned it (the game takes
    /// the template out of the world as the trigger links, FUN_000dfe90, and the tutorial's Tex
    /// comes with the opening's farcast at 17.1 s). Not drawn, not seen, no controls; a member
    /// out of the world has no AI, step, sounds or hits and takes no hand-over (a leader steps:
    /// its step runs the game's clock), until play_triggers.rs `spawn_copy` brings it (#222)
    absent: bool,
    /// the brain of a character a spawn-trigger made (#227, play_brain.rs: its home, patrol,
    /// target, aim); a level character that joined the squad (`joined`, #265) keeps it, in `parked`
    /// while a player controls it. None for the squad's four, the test map's NPCs and a character
    /// a player controls
    brain: Option<Box<brain::Brain>>,
    /// the brain of a joined member (`joined`) while a player controls it: `orders::taken` puts it here and `orders::released`
    /// takes it back (#265). FUN_0008a720 passes control with 0x129430, which sets char+0x834 bit 3, and FUN_00129530 then
    /// turns the brain off and the player's controller on, so nothing of the brain acts on the character a player drives:
    /// the code keyed on `brain` (a hit's `brain::attacked`, the ai-triggers' pushes, the alarm lookups by label) finds none,
    /// as it finds none on the controlled member of the test map. The idle pick asks for no brain (#932) and the cautious timer
    /// stays with the character (`sensor`), so one taken over while it runs looks around under the player's hand
    /// (play_idle_pick.rs). None for everyone else
    parked: Option<Box<brain::Brain>>,
    /// a level character that joined the player's squad when its spawn-trigger made it (play_triggers.rs `spawn_copy`:
    /// FUN_00209900 -> the player manager's 0x8d430 -> FUN_0008b400, #265: the tutorial's V-squad marines): a squad member
    /// (`npc` None, its type's HUD place for its `character`) that keeps its level brain, in `brain` or in `parked`. The
    /// Squad Command menu's orders reach it as they reach the four (#643: FUN_000c1280 orders each selected member with a
    /// brain): its `command` is run as theirs is (play_orders.rs `update`, `gate`), and its brain holds and moves out by it
    joined: bool,
    /// its AI's sensor (char+0x1b4, play_brain.rs `Sensor`): its sight distance and field of view,
    /// from its type and the placement it came from (#197), and the hostiles it knows
    sensor: brain::Sensor,
    /// its brain's command mode, allow flags and Move To point (#318, play_brain.rs `Command`):
    /// what the squad's AI does (play_orders.rs); it goes with the character through the
    /// hand-over (kept while a player controls it)
    command: brain::Command,
    /// a human player controls it (FUN_00112800's test, through FUN_0010fce0): its motion set's
    /// `pc-transition-ready` times are its, else `npc-transition-ready` (#140, `ready_times`). Set
    /// each frame by `update_player`: the controlled character's only
    controlled: bool,
    /// it stood in its ready set last frame (the gun up: `step_player`), so a change of set is
    /// blended over the ready times (#140)
    ready_pose: bool,
    /// a weapon pickup under way (#17, play_weapon_pickups.rs: the game's use of a lying gun,
    /// char+0x640 and the use's state): the switch to the slot it goes to, then the drop-and-pickup
    /// clip
    gun_use: Option<weapon_pickups::GunUse>,
    /// char+0x720, the value of its brain's speed record (brain+0x8a0 while its flag +0x89d is set)
    /// as FUN_00048270 hands it on at its pace level: it multiplies the AI's run and dash
    /// (play_speed.rs `ground_speed`) and, in a cutscene, the clip's root step (`cutscene_factor`):
    /// 1.0, and `speed::FOLLOW_BOOST` while the squad's follow chases its leader at a run or a
    /// dash, or a 105's walk (mode 7, which leaves the follow's record as it was) runs. Set by the
    /// AI (`squad_ai`) and by a 105's walk (play_script_walk.rs `step`), and cleared before them
    /// each frame (`update_player`); 1.0 for the controlled character (FUN_00018150)
    speed_boost: f32,
    /// its own world point and its brain's route (#335, play_routes.rs `Router`: char+0x24c and
    /// brain+0x930 with the fields the route code reads): kept for the controlled character and
    /// the AI squad, walked by the squad's follow and Move To
    router: routes::Router,
    /// its follow goal's state (#331, play_follow.rs `Follow`: GOAL_WINGMAN_FOLLOW's fields on the
    /// brain, brain+0x6ac and the rest), its leader and the speed record; kept through the
    /// hand-over, started again by a mode change and by the player letting it go
    follow: follow::Follow,
    /// its goals on routes (#336, play_goals.rs `Goals`: a level character's walk home, its patrol's
    /// chain, its attack's approach, its pursuit, a stuck walk's ATTACK_GUARD; a test map NPC set to
    /// fight its approach)
    goals: goals::Goals,
    /// what a cutscene's events have it do (#391, play_script_body.rs `Body`): the clip a 104
    /// started, the look (113) and aim (115) targets, the held trigger of a 111 and the head's turn
    body: script_body::Body,
    /// a special use under way (#145, play_special_use.rs `SpecialUse`: char+0x640 on a special-use
    /// object, FUN_00120290's phase and the countdown char+0x584 / +0x590), from the use's start to
    /// its end clip's end. It goes with the character through a hand-over
    special: Option<special_use::SpecialUse>,
    /// an AI squad member's GOAL_SPECIAL (#145, play_special_use.rs `Goal`: the order's goal, 25, on
    /// its brain), until the use it starts ends or is given up; dropped when a player takes it
    special_goal: Option<special_use::Goal>,
    /// the trigger signals its special use sent this frame, each with its object's name (#145,
    /// play_special_use.rs `post`; `send` hands them to the triggers after the step): on the character, so
    /// a use that ends in the frame it sends one still sends it
    special_events: Vec<(u32, i64)>,
    /// the armed Sentries whose disarm its special use ended this frame (#145: the item's +0x138,
    /// 0x14a3e0, play_special_use.rs `step`), by their grenade entity; play_sentry.rs `disarm` takes
    /// them after the step
    disarmed: Vec<Entity>,
    /// a Power Blade swing under way (#145, play_power_blade.rs `Swing`: the OMT_MELEE_ATTACK_A
    /// overlay `silent_kill` and its events: the blade in the hand holder, its place state, the melee
    /// bit char+0x77c and the sweep timer char+0x774), from the use to the clip's end
    blade: Option<power_blade::Swing>,
}

/// The character type of squad slot `c`: the campaign squad's types are named after them in
/// common's objecttypes (`<base name="brutus">` ...; no other archive defines those names). 0
/// for OTHER.
fn squad_type(c: usize) -> u32 {
    CHARACTERS.get(c).filter(|n| !n.is_empty()).map_or(0, |n| bf_viewer::bf::hash::h(n))
}

/// The squad character whose data a character of type `kind` has (the CHARACTERS name its
/// name-keyed tables go by: chatter, skills, camera, loadout): the squad member's whose type it
/// is, else OTHER (a type of its own). In the main game a squad member's is its slot; on the test
/// map a slot may hold any type (#302, play_testsquad.rs), and a test map NPC's slot is this.
fn squad_of(kind: u32) -> usize {
    (0..SQUAD).find(|&c| squad_type(c) == kind).unwrap_or(OTHER)
}

/// A character's name for logs: as spawned (`Player::name`: its type's squad name, "brutus", or
/// another type's display name), before that its type's squad name or its key.
fn unit_name(u: &Player) -> String {
    if !u.name.is_empty() {
        u.name.clone()
    } else if u.own_type() {
        format!("h_{:08x}", u.kind)
    } else {
        u.data_name().to_string()
    }
}

/// `unit_name` by character type alone: a squad type's name ("flint"), any other type's display
/// name (`Game::type_label`).
fn kind_name(kind: u32, game: &Game) -> String {
    match squad_of(kind) {
        OTHER => game.type_label(kind),
        c => CHARACTERS[c].to_string(),
    }
}

/// `p`'s camera block (`CameraOffsets`: its follow camera's boom, play_camera.rs `boom_of`): a squad type's by its name
/// (`Game::character_camera`, which a squad deathmatch map's library sets), a type of its own's
/// the player camera its type gets (`Game::player_camera`, #795: its own block where it is a
/// player's, FUN_0012eca0 reading the type's; else a player type's of the same character or body,
/// else Reloaded's own guess from its head's height; #302, a test map squad member may be any
/// type). None without one.
fn camera_offsets(game: &Game, p: &Player) -> Option<bf_viewer::bf::character::CameraOffsets> {
    if p.own_type() {
        Some(game.player_camera(p.kind, p.head_height).0)
    } else {
        game.character_camera.get(p.data_name()).copied()
    }
}

/// A character's name as the screen shows it: a squad type's capitalised ("Flint"), any other
/// type's display name ("Shrike Soldier"). The test map's menus and messages, the squad switch's
/// label (play_hud.rs) and the refusal of a medkit (play_pickups.rs).
fn display_name(u: &Player, game: &Game) -> String {
    if u.own_type() {
        return game.type_label(u.kind);
    }
    let mut c = u.data_name().chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// A character's name for logs by its identity alone (a shooter, a gas cloud's or a damage
/// area's victim): a squad member's by the type its slot holds (`kind_name`: the slot's own name
/// in the main game), or a test map NPC's type and number.
fn who_name(who: Who, game: &Game) -> String {
    match who {
        // (by the type its slot holds: on the test map any, #302, play_testsquad.rs `slot_kind`)
        Who::Squad(c) => testsquad::slot_kind(c).map_or_else(|| CHARACTERS[c].to_string(), |k| kind_name(k, game)),
        Who::Npc(n, kind) => format!("{} (NPC {n})", kind_name(kind, game)),
    }
}

impl Player {
    fn new(character: usize) -> Self {
        Self {
            bot_difficulty: None, character, kind: squad_type(character), name: String::new(), loaded: None, position: Vec3::ZERO, yaw: 0.0, layers: vec![], gait: Gait::Idle,
            action: Action::None, action_left: 0.0, on_all_fours: false,
            height: 0.0, vy: 0.0, air_velocity: Vec3::ZERO, last_velocity: Vec3::ZERO, facial: Default::default(), sim_time: 0.0,
            move_input: Vec2::ZERO, sprint: false, walk: false, aim: false, jump_pressed: false, jump_buffer: 0.0, dodge_pressed: false,
            next_surface: false, fire: false, switch_pressed: false, twist: 0.0,
            weapon: 0, weapon_dirty: true, holding: true, switching: None, stow: StowPlaces::default(), second: None, ammo: vec![], regen: vec![], reloading: None, grenades: vec![], medkits: 0, others: vec![], stocked: false, item: None, carry: None, carry_item: None, item_use: false, using: None, item_in_hand: false, item_used: false, item_let_go: false, use_face: false, vision_assist: false, medkit_kind: 0, use_stack: Item::Medkit, test_medkit_used: false, throw_held: false, charge: 0.0, meter_after: (0.0, 0.0), place_latch: false, throwing: None, ai_throw: false, pending_release: None, thrown: vec![], select: None, asks: vec![], replay: HashMap::new(), voice: None, voice_priority: 0, speaking: 0.0, health: 100.0, max_health: 100.0, bio: 0.0, stamina: 100.0, max_stamina: 100.0, skill: Default::default(), powers: Default::default(), dead: false, vaporised: false, vaporise: None, ragdoll: None, shoves: vec![], death_push: Vec3::ZERO, killer: None, killer_slot: false, killer_turret: false, last_world: vec![], seated: None, thrown_out: None, radar_contact: 1, crouch_wanted: false, still_time: 0.0, kneel_jitter: 0.0, face_yaw: None, dodge_request: None, dodge_side: None, dodge_stance: 0, dive_from: None, idle_pause: 0, idle_left: 0.0, blood: vec![], thud: false, body_at: None, dead_for: 0.0, dna_done: false, prev_xz: Vec2::ZERO, sliding: 0.0, slide_amount: 0.0, slide_active: false, slide_vel: Vec3::ZERO, slide_yaw: 0.0, fall_from: 0.0, was_air: false, face: None, face_drop: 0.0, slide_on: false, slide_fx: None, pool_done: false, reload_pressed: false, use_held: false, reload_wanted: false, hud_list: 0.0, panel_due: None, panel_left: 0.0, show_help: false, switch_sound_in: -1.0, cooldown: 0.0, aim_hold: 0.0, muzzle_off: 0.0, aim_weight: 0.0, mirror: 0.0, hand: 0.0, reach: Default::default(), aim_residual: 0.0, aim_turned: 0.0, arm_aim: Default::default(), recoil: 0.0, flash: 0.0, lift_now: 0.0,
            spin: 0.0, spin_angle: 0.0, shots: vec![], launches: vec![], pending_hits: vec![], shots_fired: 0, fire_state: Default::default(),
            surface: usize::MAX, foot_prev: [1.0; 2], sound_queue: vec![], rng: 0x1234_5678, step_mute: 0.0,
            cam_yaw: 0.0, cam_pitch: 0.0, rig: Default::default(), head_height: 2.0,
            scope: 0.0, zoom: 1.0, snipe_sound: None, breath_in: 0.0, scope_sounds: (0, 0), scope_heard: 0, scope_level: 0, scope_lock: 0.0, test_scope_presses: 0, test_selected: false, sway: Vec2::ZERO,
            splashes: vec![], sprays: vec![], world_sounds: vec![], wading: Default::default(), team: 0, test_hold: false, held_in_place: false, npc: None, ai_target: None, ai_hips: None, ai_held: None,
            lock_aim: None,
            view_near: None,
            fp_ready: false,
            fp_body: None,
            enemy: Default::default(),
            stand_in: false,
            trigger_name: 0,
            held: false,
            script_walk: Default::default(),
            absent: false,
            brain: None,
            parked: None,
            joined: false,
            sensor: Default::default(),
            command: Default::default(),
            controlled: false,
            ready_pose: false,
            gun_use: None,
            speed_boost: 1.0,
            router: Default::default(),
            follow: Default::default(),
            goals: Default::default(),
            body: Default::default(),
            fade: Default::default(),
            special: None,
            special_goal: None,
            special_events: vec![],
            disarmed: vec![],
            blade: None,
            start_wall: false,
            ledge_grace: ledge_grace_of(None),
        }
    }

    /// The map editor's stand-in for the controlled character while editing (play_editor.rs,
    /// #191). In edit mode no character is in the world, but every system takes `Player` as the
    /// one in control, so this takes its place: it has no body (`loaded` stays None, and
    /// `spawn_player` gives it none) and counts as dead, so everything that acts on characters
    /// passes it over (sight and the AI's targets, shots, blasts, gas, Sentries, pickups, doors,
    /// the death camera's hand-over, the squad's AI); the marks of a death are counted as made
    /// (`dead_for` past the death's frame, the blood pool, the memory chip). `character`: the
    /// squad member who leads when play starts again; `sim_time`: the clock the test hooks run
    /// on, carried on (the editor counts it on, as `step_player` counts a living one's); `at`:
    /// where it stands in (the edit camera: the squad's and NPCs' sounds are heard from there,
    /// `play_sounds`, and the NPC menu puts its NPCs facing it).
    fn stand_in(character: usize, sim_time: f32, at: Vec3) -> Self {
        let mut p = Player::new(character);
        p.stand_in = true;
        p.dead = true;
        p.health = 0.0;
        p.dead_for = 1.0;
        p.thud = true;
        p.pool_done = true;
        p.dna_done = true;
        p.sim_time = sim_time;
        p.position = at;
        p.prev_xz = at.xz();
        p
    }

    /// A weapon switch cut short - by a hit reaction (play_enemies.rs), or control handed over: between its
    /// `drop_weapon` and its grab the gun in hand had been let go (`holding` false) and the other not
    /// yet taken, and the grab that would have taken it never comes, which left both guns stowed
    /// for good (found in #409's review: the squad's own switch clips had the hole, and Kingman's
    /// timed switch inherits it); the gun let go is back in the hand (`weapon` still names it: the
    /// grab sets it). The demo's choice: the game's own behaviour after a cut switch isn't traced.
    fn cancel_switch(&mut self) {
        if self.switching.take().is_some_and(|s| s.dropped && !s.grabbed) {
            self.holding = true;
            self.weapon_dirty = true;
        }
    }

    /// The weapon list opens for `HUD_LIST_TIME`: at a switch, a second gun drawn or stowed, and a special use's stow
    /// and grab. In the game each of these changes a row of the panel, and a change to a gun sets both the panel's
    /// timers anew (FUN_000cbec0), so a character's start's list and name end here too (#938, `panel_left`).
    fn open_list(&mut self) {
        (self.hud_list, self.panel_left) = (HUD_LIST_TIME, 0.0);
    }

    /// A grenade throw (or set-down) cut short - by a hit reaction, or control handed over - before
    /// the grenade left the hand: it goes back into the inventory (the count dropped at the
    /// button).
    fn cancel_throw(&mut self) {
        let mut back = self.throwing.take().filter(|t| !t.released).map(|t| t.kind);
        back = back.or(self.pending_release.take().map(|(_, k, _)| k));
        if let Some(n) = back.and_then(|k| self.grenades.get_mut(k)) {
            *n += 1;
            if std::env::var("BF_GRENADE_LOG").is_ok() {
                println!("t {:.2}: throw cut short, grenade back ({n} now)", self.sim_time);
            }
        }
        // (`thrown` is kept: a grenade already released this frame still flies)
        self.pending_release = None;
        self.charge = 0.0;
        self.meter_after = (0.0, 0.0);
    }

    /// One of the squad (Brutus, Flint, Hawk, Tex as the game has them; on the test map any type
    /// in their slots, #302; a level character that joined it, `joined`, #265: the tutorial's
    /// V-squad marines), not a test map NPC or a level character outside the squad: the one control
    /// can pass to, shown on the HUD's portraits.
    fn in_squad(&self) -> bool {
        self.npc.is_none()
    }

    /// Takes `amount` off the hit points, to 0 at the lowest, unless the map editor's invincibility
    /// switch holds them (play_invincible.rs, #618: the demo's own; a squad member only) or they are
    /// the driver parked in a hummer (`vehicles::safe_inside`, #649, the demo's own). The one
    /// place a hit point is lost: `take_hit` and the three partial ticks (a damage plate's, an
    /// area's, a gas cloud's) call it.
    fn lose_health(&mut self, amount: f32) {
        if !invincible::protects(self) && !vehicles::safe_inside(self) {
            self.health = (self.health - amount).max(0.0);
        }
    }

    /// A test map NPC set to follow the controlled character (`testtools::Npc::follow`, #364): it
    /// runs the squad's follow (play_follow.rs `npc_follows` says whether it acts), as a squad
    /// brain in FOLLOW does. A level character's brain follows by `Brain::follows` instead.
    fn follow_set(&self) -> bool {
        self.brain.is_none() && self.npc.is_some_and(|n| n.follow)
    }

    /// The squad character whose data it has (`squad_of` its type): its slot in the main game,
    /// OTHER for a type of its own. What the tables keyed by the squad's names are read by,
    /// where `character` is the slot (its HUD place, its key, the hand-over).
    fn data_slot(&self) -> usize {
        squad_of(self.kind)
    }

    /// Its type's squad name ("brutus"), the key of the name-keyed tables (`Game::chatter`,
    /// `character_skills`, `character_camera` ...); "" for a type of its own, which finds none.
    fn data_name(&self) -> &'static str {
        CHARACTERS[self.data_slot()]
    }

    /// A type of its own (none of the squad's four): its data is its type's (`spawn_unit`), its
    /// behaviour play_enemies.rs's, and it has no skill but the classes of play_effect_skills.rs
    /// `own_type_skill` that its type carries: the Orbital Beam (#200: the Confed Marine, the
    /// campaign's Confed allies; the demo's Red Hand and Subversive, #407), the Air Strike (#203), the
    /// ferals' spirits (#202, #209), the Outcast Shaman's Wrath of Garner (#208: play_wrath.rs),
    /// Gunthar Ghent's Cloak (#205: play_cloak.rs; the demo's Terrorist class has it too) and
    /// Tex's Berserker on the demo's Kingman class (#407). Its chatter is its type's library: a
    /// member of the squad says every line it's asked, a test map NPC only its hurt lines and its
    /// death cry (play_chatter.rs `speaks`, #357).
    fn own_type(&self) -> bool {
        self.data_slot() == OTHER
    }

    /// Who this is, for effects that reach a character later (Energy bolts, Sonic rings): a
    /// squad member by character (control passing between them swaps their places), a test map
    /// NPC by its number (several can share a squad character).
    fn who(&self) -> Who {
        match self.npc {
            Some(n) => Who::Npc(n.id, self.kind),
            None => Who::Squad(self.character),
        }
    }

    fn random(&mut self, n: usize) -> usize {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng as usize) % n.max(1)
    }

    /// A draw in [0, 1) of its random state (`random`): the demo's stand-in for the game's
    /// FUN_00233b90 (a unit draw of the one LCG every system shares), for a sound's pitch jitter
    /// (play_liquids.rs).
    fn unit(&mut self) -> f32 {
        self.random(1 << 24) as f32 / (1 << 24) as f32
    }

    fn queue_any(&mut self, ids: &[u32], volume: f32) {
        if !ids.is_empty() {
            let id = ids[self.random(ids.len())];
            self.sound_queue.push((id, volume));
        }
    }
}

/// The squad members not under control: AI that follows in formation and fights alongside.
#[derive(Resource, Default)]
struct Squad(Vec<Player>);

/// A character's identity (`Player::who`): a squad member's character, or a test map NPC's
/// number, with its character type (fixed for the NPC: for naming it, `who_name`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Who {
    Squad(usize),
    Npc(u32, u32),
}

impl Who {
    /// A number for seeding an effect: the character, or 100 + the NPC's number.
    fn seed(self) -> u32 {
        match self {
            Who::Squad(c) => c as u32,
            Who::Npc(n, _) => 100 + n,
        }
    }
}

/// The character `who` is: the controlled one or one of `squad`, and whether it's the
/// controlled one.
fn unit_mut<'a>(player: &'a mut Player, squad: &'a mut Squad, who: Who) -> Option<(&'a mut Player, bool)> {
    if player.who() == who {
        return Some((player, true));
    }
    squad.0.iter_mut().find(|m| m.who() == who).map(|m| (m, false))
}

/// Squad AI: the follow of the command modes FOLLOW and WINGMAN (#318, play_orders.rs), the game's
/// GOAL_WINGMAN_FOLLOW (#331, play_follow.rs `update`): after its leader `lead` (the controlled
/// character, or for the formation's third entry its first), it holds near him and chases a route
/// to his own point over the level's world points (#335, play_routes.rs; without them, the test
/// map's floor, a straight walk), FOLLOW taking a cover point near him when he stops; steered
/// through the AI's avoidance (#344, play_avoid.rs `steer`); and standing still, the idle pauses
/// `pauses` (goal, weight, length) of the mode's personality, facing the squad's heading `heading`
/// (the controlled character's, smoothed). Standing it looks where the controlled character
/// `leader` looks; walking, its own view turns toward its way and its motion is picked against
/// that (#363, play_avoid.rs `view_turn`, `pick`). It steps out of his line of fire. It shoots only
/// at an enemy it can see (`target`, from its sight: play_brain.rs `glance`, a brain's `sense`), on
/// the move with the upper body. Reloads happen by themselves (empty clip).
#[allow(clippy::too_many_arguments)]
fn squad_ai(m: &mut Player, leader: &Player, lead: &follow::Lead, mates: &[follow::Mate], slot: usize, heading: f32, dt: f32, target: Option<Vec3>,
            toward: Option<Vec3>, pauses: &[(i64, f32, f32)], graph: Option<&mut bf_viewer::bf::nav::Graph>) {
    // out of the leader's line of fire: one standing in the lane steps out of it, sideways to
    // FIRE_LANE + 1.2 off the line (the demo's GOAL_REPOSITION on EVT_SHOT_BLOCKED_BY_FRIEND),
    // and goes on until within LANE_STOP of that
    let mut lane_to = None;
    if (leader.aim || leader.aim_hold > 0.0) && !no_lane() {
        let lf = Vec3::new(-leader.cam_yaw.sin(), 0.0, -leader.cam_yaw.cos());
        let lr = Vec3::new(leader.cam_yaw.cos(), 0.0, -leader.cam_yaw.sin());
        let r = m.position - leader.position;
        let (ma, ms) = (r.dot(lf), r.dot(lr));
        let off = FIRE_LANE + 1.2;
        if ma > 0.0 && (ms.abs() < FIRE_LANE || (m.follow.lane && ms.abs() < off - LANE_STOP)) {
            let side = if ms.abs() > 0.2 { ms.signum() } else { 1.0 };
            lane_to = Some(m.position + lr * (side * off - ms));
        }
    }
    m.follow.lane = lane_to.is_some();
    // its "camera", its aim (the frame the step reads its move in, `step_player`): where the leader
    // looks while it stands (the demo's look about), its own view while it walks (below), a
    // target's or a contact's when it has one (`ai_fire`, `face_toward`). Its move and its motion
    // never key on the leader's camera: the game's AI reads no other character's view (#363)
    m.cam_yaw = leader.cam_yaw;
    m.cam_pitch = leader.cam_pitch;
    m.jump_pressed = false;
    m.dodge_pressed = false;
    m.dodge_side = None;
    // a dodge asked of it (a hit's: EVT_DAMAGED_BY_PC or EVT_DAMAGED -> GOAL_DODGE, play_squad_hit.rs; or a near
    // miss's): played to the side asked, the body's (`dodge_side`); the stick's push alongside it only moves it
    if let Some(left) = m.dodge_request.take() {
        m.dodge_pressed = true;
        m.dodge_side = Some(left);
        m.move_input = Vec2::new(if left { -1.0 } else { 1.0 }, 0.0);
        m.crouch_wanted = false;
        return;
    }
    // the follow's state machine (play_follow.rs, FUN_00020b10): the route's steering target and
    // the dash its states 0 and 5 ask (FUN_0004d970 mode 4), or a stand; a stand in the leader's
    // lane is the step out of it (a walk, a run for over 2.5 m: the demo's). Over both, a hummer
    // coming at it: a run to the spot beside its path (#558, play_vehicle_ai.rs `aside`: the
    // demo's own, as the lane step; the dive, when it comes on fast, is the step's)
    let way = follow::update(m, lead, mates, graph);
    let (way_to, asked, follows) = match (vehicle_ai::aside(m.who()), way, lane_to) {
        (Some(t), _, _) => (Some(t), 3, false),
        (None, routes::Way::Go { target, .. }, _) => (Some(target), FOLLOW_MOVE, true),
        (None, _, Some(t)) => (Some(t), if t.xz().distance(m.position.xz()) < 2.5 { 2 } else { 3 }, false),
        _ => (None, 1, false),
    };
    // the way it goes: the steering target through the AI's avoidance (#344, play_avoid.rs
    // `steer`, FUN_000255d0: its feelers, the push from the characters near it, the side-step, else
    // straight at the target)
    let steered = way_to.map(|t| avoid::steer(m, t).0);
    // not on into a liquid that burns (#1, play_liquids.rs `burning_ahead`): the routes' safety
    // net, as no world point lies in one (it waits at the shore; BF_LIQUID_LOG)
    let go = steered.is_some_and(|d| !routes::shore(m, d, dt));
    // (the move this frame, in the world; put in its camera's frame at the end, once the fire has
    // turned it)
    let mut moves = None;
    if let (true, Some(d)) = (go, steered) {
        // (the move this frame: its heading, the last frame's move, turned toward the steering
        // direction at most 200 degrees a second, FUN_00019af0, play_avoid.rs `move_turn`, at the
        // lower of the move asked and its pace level, which follows it up and down and which a
        // route's detour, a hold, the feelers, a hard turn and a door (#346) set down for a while,
        // play_routes.rs `pace`; and its view turned toward the steering direction at 200 degrees
        // a second, FUN_00019ed0, `view_turn`: its aim while it walks, and what its motion is
        // picked against, #363)
        let size = avoid::move_size(asked.min(m.router.cap));
        avoid::view_turn(m, d, size, dt);
        let d = avoid::move_turn(m, d, size, dt);
        if routes::pace(m, asked) {
            moves = Some(d);
        }
        if let Some(v) = m.router.avoid.view {
            (m.cam_yaw, m.cam_pitch) = (v.yaw, 0.0);
        }
        // (the follow's speed record, as its states left it: 1.25 every update, 1.0 within d1 of
        // the leader and on the way to a cover point; FUN_00048270 hands it to the character at a
        // run or a dash with its timer run out (a feeler's hit at a dash starts it, #344):
        // play_speed.rs `record_boost`)
        if follows {
            m.speed_boost = speed::record_boost(m.router.cap, m.follow.record, m.router.avoid.boost_off);
        }
        m.still_time = 0.0;
        m.crouch_wanted = false;
        m.idle_pause = 0;
        m.idle_left = 0.0;
    } else {
        m.router.avoid.stand();
        m.sprint = false;
        m.walk = false;
        m.router.asked = 1;
        m.still_time += dt;
        // after a moment, the idle pauses: a crouch first, then drawn from the personality's
        // table (Brutus doesn't kneel: his crouch pause stands)
        if m.still_time > KNEEL_AFTER + m.kneel_jitter {
            if m.idle_left <= 0.0 {
                // (exactly 0: the first pause since moving)
                let first = m.idle_left == 0.0;
                let (pause, left) = draw_pause(m, pauses, first);
                (m.idle_pause, m.idle_left) = (pause, left.max(0.1));
                if std::env::var("BF_AI_LOG").is_ok() {
                    let name = match pause { personality::GOAL_PAUSE_CAUTIOUS => "cautious", personality::GOAL_PAUSE => "pause", _ => "crouch" };
                    println!("{} idles: {name} for {} s", unit_name(m), m.idle_left);
                }
            }
            m.idle_left -= dt;
        }
        m.crouch_wanted = m.data_slot() != 0 && m.still_time > KNEEL_AFTER + m.kneel_jitter && m.idle_pause == personality::GOAL_PAUSE_CROUCH;
    }
    m.face_yaw = Some(heading);
    let cautious = m.idle_pause == personality::GOAL_PAUSE_CAUTIOUS && moves.is_none();
    if cautious {
        // look about: the ready weapon sweeps across the heading
        let sweep = CAUTIOUS_LOOK * (m.still_time * CAUTIOUS_SWEEP * std::f32::consts::TAU + slot as f32).sin();
        m.cam_yaw = leader.cam_yaw + sweep;
        m.face_yaw = Some(heading + sweep);
    }
    // squadmates only aim and shoot at an enemy they can see (play_brain.rs `glance`) - never just
    // because the player fires. The main game has no enemies yet, so they hold fire; the test
    // map's enemy NPCs (play_testtools.rs) are the only targets. (Nor while their skill says hold
    // fire: `update_player` leaves the target out then)
    // a known enemy it doesn't see (it shot from behind, or went behind cover): turned to its last
    // place with the gun up (`toward`: the demo's turn toward a known contact, no function of the
    // game's cited for it: FUN_0002f960, once named here, is ATTACK_COVER's flank test, the code
    // map's ai.md), so its field of view finds it
    let turned = target.is_none() && toward.is_some_and(|p| face_toward(m, p));
    m.aim = target.is_some() || cautious || turned;
    ai_fire(m, target);
    // the move in its camera's frame as the fire left it: the step turns it back into the world by
    // the same (`step_player`), whatever it aims at. (Until #363 it was put in the leader's camera's
    // frame before the fire turned the camera onto a target, so a member with a target moved off
    // its way by the angle between the two)
    m.move_input = moves.map_or(Vec2::ZERO, |d| camera_input(m.cam_yaw, d));
    m.switch_pressed = false;
    m.reload_pressed = false;
    m.throw_held = false;
    m.next_surface = false;
}

/// A move across the world `d` (x, z) as the stick in the frame of a camera at `yaw` (x right, y
/// forward: `Player::move_input`, which `step_player` turns back into the world by the camera).
fn camera_input(yaw: f32, d: Vec2) -> Vec2 {
    let (fwd, right) = (Vec2::new(-yaw.sin(), -yaw.cos()), Vec2::new(yaw.cos(), -yaw.sin()));
    Vec2::new(d.dot(right), d.dot(fwd))
}

/// A squad member's next idle pause and its length (s) from `pauses` (the mode's personality's
/// EVT_IDLE_VARY_DATA goals: goal, weight, length): `first`, the crouch (the captures: the first
/// pause since moving kneels); else drawn as FUN_00054c40 draws a goal (`EventEntry::draw`: the
/// weights summed by goal id, upward). Without a table, the wingman's (IDLE_CROUCH_TIME,
/// IDLE_CAUTIOUS_TIME, equally likely).
fn draw_pause(m: &mut Player, pauses: &[(i64, f32, f32)], first: bool) -> (i64, f32) {
    let fallback = [(personality::GOAL_PAUSE_CROUCH, 1.0, IDLE_CROUCH_TIME), (personality::GOAL_PAUSE_CAUTIOUS, 1.0, IDLE_CAUTIOUS_TIME)];
    let pauses = if pauses.is_empty() { &fallback[..] } else { pauses };
    let length = |g: i64| pauses.iter().find(|p| p.0 == g).map(|p| p.2).filter(|&l| l > 0.0);
    if first {
        return (personality::GOAL_PAUSE_CROUCH, length(personality::GOAL_PAUSE_CROUCH).unwrap_or(IDLE_CROUCH_TIME));
    }
    let mut goals: Vec<(i64, f32)> = vec![];
    for &(g, w, _) in pauses {
        match goals.iter_mut().find(|x| x.0 == g) {
            Some(x) => x.1 += w.max(0.0),
            None => goals.push((g, w.max(0.0))),
        }
    }
    goals.sort_by_key(|x| x.0);
    let sum: f32 = goals.iter().map(|g| g.1).sum();
    let x = m.random(1_000_000) as f32 / 1_000_000.0 * sum;
    let mut run = 0.0;
    let pick = goals.iter().find(|&&(_, w)| { run += w; x < run }).or(goals.last()).map_or(personality::GOAL_PAUSE_CROUCH, |g| g.0);
    (pick, length(pick).unwrap_or(IDLE_CROUCH_TIME))
}

/// An AI character's fire at `target` (a hostile's hips, from its sight: play_brain.rs `glance`
/// or `sense`, once the attack check's refusals have let it through: the skill's hold and the
/// muzzle corridor in `update_player`, allow_combat in play_orders.rs `gate`, and the burst gate
/// FUN_00024950 in the goal that runs or the squad's stand-in, play_vary.rs `fires`): it faces it,
/// the gun is turned onto it (`ai_target`) and, once the gun is up, it fires, its gun's own cadence
/// deciding the rounds (the fire command each frame, the cooldown between rounds); its trigger is
/// this frame's answer alone, never a press kept from the raise (play_shots.rs `pull`). Without a
/// target it holds fire. The aim is exact: Reloaded's own choice, no spread is read. (#569: until
/// then it fired in random bursts of its own, 0.4-1.3 s on and 0.25-0.95 s off after a random
/// 0.2-0.8 s opening delay, which the game has nowhere: the gate's windows and pauses are the
/// game's only rhythm.)
fn ai_fire(m: &mut Player, target: Option<Vec3>) {
    // a target with the gun down (its ready timer out: none started by a raise or a shot in the
    // last 4 s, or the gate's refusal lowered it): the attack check raises it (FUN_00024f80 ->
    // FUN_00123ea0 at 0x2509c), and its shots go through the fire command (FUN_0004dfb0:
    // CT_FIRE_WEAPON, 0x1225d7), which fires nothing until the timer is down to 4: so its first
    // round waits its npc in-time (#140, `raise`), and nothing more. **Not while the motion lowers
    // the gun or an overlay can't aim** (`can_aim`: a reload, a crouch's transition, a switch ...):
    // FUN_00123ea0 writes 0 there instead of starting the timer (0x123ec7-0x123ee0), and the brains'
    // loop runs before the characters' (FUN_000d9770 at 0xd9b4f, FUN_000d9840 at 0xd9d0b), so the
    // raise starts on the first step after the motion ends and counts up once. Until #924 it was
    // started every frame and lowered again by the step (the log's "raises the gun" on each frame of
    // a reload). (A dash is the one motion the game raises out of: the dash MOTIONs' h_03e7a725 is
    // MT_DASH, which FUN_00123ea0 asks of them at 0x123eea, the dash ending; not modelled, the
    // member's raise waits for the dash to end.) **No opening delay** (#569,
    // the product owner's decision of 2026-12-20, from the game: todo/569-ai-burst-gate spec §3.8,
    // a clean window's first round 0.0-0.45 gt after the gate opens, the type's npc in-time: 0.2 s
    // for the squad, 0.3 s for Brutus, 0.4 s for the Shrike Heavy). (No target before its model is
    // in: it can't raise, step or fire yet)
    let up = m.loaded.as_ref().map(|l| ready_times(m, l).0);
    let target = target.filter(|_| up.is_some());
    if let (Some(_), Some(in_time)) = (target, up) {
        if !m.fire_state.raised() && can_aim(m) {
            raise(m, in_time);
        }
    }
    m.ai_target = target;
    m.ai_hips = target;
    let Some(t) = target else {
        m.fire = false;
        return;
    };
    // its "camera" looks at the target (the upper body and the feet turn to it)
    let to = t - (m.position + Vec3::Y * (GROUND + m.height + AI_EYE));
    m.cam_yaw = (-to.x).atan2(-to.z);
    m.cam_pitch = (to.y / to.length().max(1e-3)).clamp(-1.0, 1.0).asin().clamp(-camera::PITCH_LIMIT, camera::PITCH_LIMIT);
    m.face_yaw = Some(m.cam_yaw);
    // (no trigger while the raise runs, #569's review: the fire command fires nothing until the ready timer is down to 4,
    // 0x1225d7, and the muzzle corridor reads clear untested meanwhile, FUN_00057360 at 0x57395-0x573b8, play_brain.rs
    // `muzzle_line`; so a round leaves only on a frame whose check tested the corridor. The first round's time is the same:
    // the cooldown `raise` holds runs out as the raise ends. Nor with the gun down and no raise started (`can_aim`): at a
    // timer of 0 the command only asks the raise (0x1225d7-0x1225f1), which writes 0 there, and it fires only with the
    // may-aim bit set (0x122614), so nothing fires)
    m.fire = m.fire_state.raised() && !m.fire_state.raising();
}

/// An AI character with a target it holds fire at (the muzzle corridor to it is blocked,
/// `brain::fire_gate`) has the gun raised, or kept raised, all the same: the attack check calls
/// FUN_00123ea0 at 0x2509c, before it reads the corridor's bit at 0x250a1, so the refusal leaves
/// the gun up: no raise is needed when the line opens, and the first round goes as the gun's
/// cooldown lets it (`ai_fire` has no delay of its own, #569). `raise` for a gun that was down (the
/// motion set's in-time, as `ai_fire`'s), `keep_raised` for one that is up; none while the motion or
/// an overlay can't aim (`can_aim`: FUN_00123ea0 writes 0 there, #924). Where the gun points
/// meanwhile is `brain::gun_stays`'s.
fn hold_up(m: &mut Player) {
    let Some(in_time) = m.loaded.as_ref().map(|l| ready_times(m, l).0) else { return };
    if m.fire_state.raised() {
        m.fire_state.keep_raised();
    } else if can_aim(m) {
        raise(m, in_time);
    }
}

/// An AI character with nothing to fire at turns to `p` (a known contact's last place, play_brain.rs
/// `Sensor::toward`): its "camera" and feet onto it, as `ai_fire` does onto a target. True once
/// set (false for a point on top of it).
fn face_toward(m: &mut Player, p: Vec3) -> bool {
    let to = p - (m.position + Vec3::Y * (GROUND + m.height + AI_EYE));
    if to.xz().length_squared() < 1e-4 {
        return false;
    }
    m.cam_yaw = (-to.x).atan2(-to.z);
    m.cam_pitch = (to.y / to.length().max(1e-3)).clamp(-1.0, 1.0).asin().clamp(-camera::PITCH_LIMIT, camera::PITCH_LIMIT);
    m.face_yaw = Some(m.cam_yaw);
    true
}

/// Where an AI character looks from (m above the feet) and where the test hooks' aim helper
/// (`aim_hostile`) aims on a hostile (its chest: m above the feet). The demo's choices, inside
/// BODY_HEIGHT's standing cylinder. The eye sets an AI's turn onto a target, its field of view and
/// reach; not the sight ray, whose ends are the game's (`brain::ray_point`, #244). What an AI aims
/// at is the target's hips since #244 (`Seen::hips`, the game's vtable +0x40 point), not a chest.
const AI_EYE: f32 = 1.6;
const AI_AIM_HEIGHT: f32 = 1.1;
/// How far (m) an AI character engages a hostile without a weapon range to go by (the shots'
/// own floor, `step_player`'s `range.max(20)`).
const AI_MIN_RANGE: f32 = 20.0;

/// How a character can be seen, for the AI's sight (play_brain.rs `Sensor::scan`; `sight_list`).
#[derive(Clone, Debug)]
struct Seen {
    /// who it is (a level character's brain keeps its contacts by it: play_brain.rs)
    who: Who,
    /// its team
    team: u8,
    /// its hips: the root node's place (the target's vtable +0x40 position, `missile::root_point`,
    /// about 1 m over the feet), where the AI aims (FUN_00024f80 gives the gun this point,
    /// 0x25391) and what its reach, field of view and the distances of its attack check go to
    /// (FUN_0004d140, 0x3d300, FUN_00024f80's reason 10); the demo's old chest, 1.1 m up, was
    /// its own
    hips: Vec3,
    /// its point for the world's sight ray (FUN_0004cea0: its head node's place as it's posed,
    /// `brain::ray_point`), where the ray from an AI's own point ends
    head: Vec3,
    /// where its feet stand (the foot of the cylinder `ray_body` uses): a third character in an
    /// AI's muzzle corridor is this cylinder and its hit parts (play_brain.rs `corridor`)
    feet: Vec3,
    /// its hit parts as its last step posed them, which the game's ray for that corridor tests of a
    /// character (0x1148f0, #923: play_damage.rs `HeldParts`). Empty in the lists no corridor is
    /// cast in (the chatter's, the radar's)
    parts: damage::HeldParts,
    /// a body in the world for a corridor to meet: alive and in the world (a living character is
    /// always on its feet or in a clip: nothing knocks one down, #471). Unlike `target` it holds
    /// for a test map dummy, which is a character all the same
    solid: bool,
    /// its brain is in a goal that shortens FUN_0002e330's T for whoever has it as a target
    /// (FUN_0002e2e0: ATTACK_COVER, DEBUG1's cover half, a stun, a knock-down, a dodge:
    /// `brain::quick`)
    quick: bool,
    /// its own gun is being raised: its ready timer char+0x7dc is over 4.0 (`FireState::raising`). FUN_00054920,
    /// which the target pick's EVT_SHOT_BLOCKAGE test reads of the target (FUN_0002e330 at 0x2e3ca, #547): no post
    /// while it is
    raising: bool,
    /// a target for the AI at all: alive, not held by a test hook, in the world (a
    /// squad member waiting for its spawn-trigger isn't: `Player::absent`), and not a test map
    /// dummy (play_testtools.rs: a dummy is the player's target; one set to fight is everyone's)
    target: bool,
    /// alive and in the world: a brain keeps it as a contact while it is (the scan drops a contact
    /// only when it's dead, FUN_00044140; play_brain.rs)
    alive: bool,
    /// how visible it is (the skill's +0xe4, which the stamina update pushes into its combat
    /// target each frame, 0x11a934-0x11a94a: `skills::visibility`): 1, or a stealthed Hawk's
    /// near 0
    visibility: f32,
    /// its stealth score (FUN_00054ec0, `brain::stealth`: its type's h_09c1a3e9, its posture, its own point's
    /// flag), what an enemy brain's identification compares with its perception beyond 15 m (#389)
    stealth: f32,
}

/// How each character can be seen (`Seen`), in the order the AI's sight counts its `me`: the
/// player, then the squad. The driver of the player's hummer is seen in his seat (#558,
/// play_vehicle_ai.rs `seat_of`: the demo's own), his hips, head and feet there, and is a target
/// as any character is; his body, parked beside the hummer and hidden, is no body for a corridor
/// to meet (the hull is the seat's). So is each rider in its own seat (#561,
/// play_vehicle_riders.rs). The rays to the seats pass the hummer (play_brain.rs `world_clear`).
/// `game`: for the list the AI's muzzle corridors are cast in, each body's hit parts (`Seen::parts`).
fn sight_list<'a>(units: impl Iterator<Item = &'a Player>, game: Option<&Game>) -> Vec<Seen> {
    units.map(|u| {
        let seat = vehicle_ai::seat_of(u);
        // (nor one lying limp, thrown out of a hummer, #668: play_vehicle_seated.rs `lying`, a moment before it gets up)
        let solid = !u.dead && !u.absent && seat.is_none() && !vehicle_seated::lying(u);
        Seen {
            who: u.who(),
            team: u.team,
            hips: seat.map_or_else(|| missile::root_point(u), |s| s.hips),
            head: seat.map_or_else(|| brain::ray_point(u), |s| s.head),
            feet: seat.map_or_else(|| u.position + Vec3::Y * (GROUND + u.height), |s| s.feet),
            parts: game.filter(|_| solid).map_or_else(Default::default, |g| damage::held_parts(u, g)),
            solid,
            quick: brain::quick(u),
            raising: u.fire_state.raising(),
            // (the player's body parked in a hummer, #554, is hidden and no target where it stands; the driver in his seat is one,
            // #558: play_vehicles.rs, play_vehicle_ai.rs; and each rider in its seat, #561, none before the AI has its seat; nor one
            // lying limp, thrown out of a hummer, #668)
            target: !u.dead && !u.test_hold && !u.absent && u.npc.is_none_or(|n| n.fight) && (seat.is_some() || !vehicle_riders::aboard(u))
                && !vehicle_seated::lying(u),
            alive: !u.dead && !u.absent,
            visibility: skills::visibility(u),
            stealth: brain::stealth(u),
        }
    }).collect()
}

/// The nearest hostile `m` (unit `me` of `sight`: 0 the player, then the squad's order) sees now,
/// its place in `sight` and its distance, when it's within the held gun's reach (`ai_range`): by
/// its sensor (play_brain.rs `Sensor::scan`, #197: its sight distance x 1.15 for a contact x
/// the target's visibility, its field of view, the ray), without changing what it knows. The
/// chatter's "fighting" condition counts the same scan's hostiles (play_chatter.rs `condition`);
/// the AI itself sees by `brain::glance` or `brain::sense`. Never anyone in the main game but the
/// level's characters on a hostile side (the team table); BF_TEST_HOSTILE's held squadmate isn't a target either.
fn nearest_hostile(m: &Player, me: usize, sight: &[Seen]) -> Option<(usize, f32)> {
    brain::nearest_within(&m.sensor.scan(m, me, sight), ai_range(m))
}

/// How far (m) `m`'s AI fires: its held weapon's range, at least AI_MIN_RANGE. The shot's own
/// test, not sight's (FUN_00024f80 doesn't compare the distance with the gun's range;
/// todo/197-ai-sight/answer.md §2); a type with no vision-range sees this far too (the demo's).
fn ai_range(m: &Player) -> f32 {
    m.loaded.as_ref().and_then(|l| l.weapons.get(m.weapon)).map_or(AI_MIN_RANGE, |w| w.def.range.max(AI_MIN_RANGE))
}

/// Hand control to another squad member: their name shows over them for SELECT_TIME (as in the
/// game), then they become the player and the camera cuts behind them; the previous character
/// joins the squad AI.
fn squad_control(time: Res<Time>, mut player: ResMut<Player>, mut squad: ResMut<Squad>, game: Res<GameData>, mut test_died: ResMut<TestDied>,
                 view: Res<first_person::FirstPerson>, mut bodies: Query<&mut Visibility>) {
    let dt = frame_dt(&time);
    // (the voice lines, their speech icon's time and a death's reply are the chatter's:
    // play_chatter.rs)
    // test hook: BF_TEST_KILL=<character> - from 1 s, turn to that squad member and keep firing
    if let Some(c) = std::env::var("BF_TEST_KILL").ok().and_then(|v| v.parse::<usize>().ok()) {
        if let Some(m) = squad.0.iter().find(|m| m.character == c && m.in_squad()) {
            if player.sim_time > 1.0 && !player.dead {
                let d = m.position - player.position;
                player.cam_yaw = (-d.x).atan2(-d.z);
                player.cam_pitch = -0.12;
                player.fire = !m.dead;
                player.aim = !m.dead;
            }
        }
    }
    // test hook: BF_TEST_DIE=<s> - the player drops dead at that time (BF_TEST_DIE=1: at 1 s),
    // shoved sideways. Once: the member who takes over lives on. (The hurt is `enemies::lethal`,
    // so a type with a stamina shield in the player's slot dies too: #302's test map)
    let die_at = std::env::var("BF_TEST_DIE").ok().map(|v| v.parse::<f32>().unwrap_or(1.0));
    if die_at.is_some_and(|at| player.sim_time > at) && !player.dead && !test_died.0 {
        test_died.0 = true;
        let (at, side) = (player.position + Vec3::Y, Vec3::new(player.yaw.cos(), 0.0, -player.yaw.sin()));
        let all = enemies::lethal(&player);
        // (a deliberate kill: the editor's invincibility switch doesn't hold it, play_invincible.rs)
        invincible::deliberately(|| hurt(&mut player, &game.0, all, chatter::Cause::bare(0), side * 5.0 + Vec3::Y * 2.0, at, -1));
    }
    // dead: the death camera (play_deathcam) picks the next living member near its end
    let Some((c, left)) = player.select else { return };
    // (not to one out of the world yet, waiting for its spawn-trigger: the keys 1-4, BF_TEST_SELECT
    // and the autopilot's pick all come here)
    let Some(i) = squad.0.iter().position(|m| m.character == c && m.in_squad() && m.loaded.is_some() && !m.dead && !m.absent) else {
        player.select = None;
        return;
    };
    // (#800) a dead player's hand-over waits while the world's cutscene bit is set: a squad deathmatch's round banner
    // hands nobody over after a death. The select widget's death countdown holds under it (FUN_000c9170 at 0xc91ac,
    // play_deathcam.rs); that its hand-over countdown (FUN_000c90c0) holds too is the #800 spec's reading ("must not
    // hand over during the banner"), not traced. A living player's hand-over (the keys, BF_TEST_SELECT, the autopilot,
    // a campaign's last-played marine joining at its spawn-trigger, play_triggers.rs) goes ahead as before
    if player.dead && script::in_cutscene() {
        return;
    }
    if left - dt > 0.0 {
        player.select = Some((c, left - dt));
        return;
    }
    let (pitch, help) = (player.cam_pitch, player.show_help);
    // the squad shares one inventory: the grenades and medkits go with control (a throw under
    // way is called off, its grenade back in the inventory)
    player.cancel_throw();
    // (the scope ends with control: the character left behind isn't left looking through it, its
    // shots from the eye at the scoped rate, nor its button locked out for a hand-back soon after;
    // the demo's choice, the game's hand-over isn't traced)
    player.leave_scope();
    (player.scope, player.zoom, player.scope_heard, player.scope_lock) = (0.0, 1.0, 0, 0.0);
    // (the selection too: the game's hand-over copies the old character's wanted pair into the
    // new one's front, FUN_000c8fa0; #196 take17 / take29: every member's box reads the item)
    let inventory = (player.grenades.clone(), player.medkits, player.medkit_kind, player.others.clone(), player.stocked, player.item);
    // (#318) the hand-over's re-order (FUN_0005cc20, play_orders.rs): over 50 m from the one taken,
    // the one left stands its ground and its followers hold or move out to it
    let handed = orders::hand_over(&mut player, &mut squad.0, i);
    std::mem::swap(&mut *player, &mut squad.0[i]);
    // (the character left behind is drawn again: the follow camera hides the controlled one's body in the
    // scope and in the first-person view, #268, and only ever writes the controlled one's, so a hand-over
    // made scoped left it undrawn until it was controlled again. Not one out of the world or vaporised,
    // whose bodies other systems keep hidden)
    if let Some(l) = squad.0[i].loaded.as_ref().filter(|_| !squad.0[i].absent && !squad.0[i].vaporised) {
        if let Ok(mut v) = bodies.get_mut(l.root) {
            *v = Visibility::Inherited;
        }
    }
    // (the first-person body view's aimed stance is the controlled character's alone; its raised arms and its eyes go
    // to the new character, a new state started from its own pose: play_first_person.rs `Raise`, #465)
    (player.fp_ready, squad.0[i].fp_ready) = (false, false);
    player.fp_body = squad.0[i].fp_body.take().map(|_| first_person::Raise::default());
    (player.grenades, player.medkits, player.medkit_kind, player.others, player.stocked, player.item) = inventory;
    // (the one taken stops moving out: FUN_000c8e80; the one left has its allow flags set by its
    // mode again: FUN_00018230)
    orders::taken(&mut player);
    orders::released(&mut squad.0[i]);
    // (a script's walk was its brain's goal: under the player's control it has none)
    script_walk::stop(&mut player);
    // (nor a dodge its AI had asked just before: nothing plays it under a player, and it would come late, #471)
    (player.dodge_request, player.dodge_side) = (None, None);
    // the switch sound, at the cut (a capture: the same sound at every hand-over)
    player.sound_queue.push((SQUAD_SWITCH_SOUND, 0.8));
    squad.0[i].select = None;
    player.select = None;
    player.cam_pitch = pitch;
    // the cut lands behind them, clear of walls (the reference recording's cut to Hawk: from
    // straight behind, the whole body in view), the camera put there at once (take21: the
    // picture jumps to Brutus's camera, no ease)
    // (not in the first-person view: the cut is to its eyes, which no wall behind it is in the way of)
    player.cam_yaw = if view.is_on() { player.yaw } else { clear_follow_yaw(&player, &game.0, player.yaw) };
    player.rig.cut = true;
    // the squad AI's aim, fire, walking and idling don't carry over: the cut is to the plain
    // follow camera (no aim shift: its timer is 0 for a character no player controls), and they
    // stand where they face instead
    // of walking on, turning to the old leader's heading (face_yaw) or kneeling on (the demo's
    // choice: the recording's Hawk stands at the cut, but whether a kneeling member stands up is
    // a guess)
    player.move_input = Vec2::ZERO;
    player.aim = false;
    player.fire = false;
    player.aim_hold = 0.0;
    player.face_yaw = None;
    // (nor the target it was firing at: the gun and the body would stay on it)
    (player.ai_target, player.ai_held) = (None, None);
    // (#569: nor the squad's stand-in attack goal, for the one taken and the one left: the next fight starts it afresh,
    // its window drawn again; the burst gate's timers are the brain's and stay, play_vary.rs `Vary::fight_over`)
    player.goals.vary.fight_over();
    squad.0[i].goals.vary.fight_over();
    player.crouch_wanted = false;
    player.idle_pause = 0;
    player.show_help = help;
    player.weapon_dirty = true;
    player.hud_list = 0.0;
    // (#938) a start's list and name end here too: Reloaded's own. In the game each squad member's HUD entry has a
    // panel of its own, its timers running from the round's start; Reloaded keeps the one panel
    (player.panel_left, player.panel_due) = (0.0, None);
    player.fire_state.drop_pull();
    for m in squad.0.iter_mut() {
        m.move_input = Vec2::ZERO;
        m.aim = false;
        m.fire = false;
        // (a press riding out the raise doesn't go on firing for the one handed over from)
        m.fire_state.drop_pull();
    }
    // the character handed over from drops back with the line of its command mode ("I'm right
    // behind you" in Cover Me, "Following at a distance", ...: unless it's dead), and the members
    // the far case re-ordered answer it, through the chatter gate (FUN_0005cc20, #320;
    // play_chatter.rs `hand_over`)
    chatter::hand_over(&mut squad.0[i], handed.far, handed.held, handed.moved);
}

#[derive(Resource, Default)]
struct SoundCache(HashMap<u32, Option<Handle<AudioSource>>>);

#[derive(Component)]
struct Hud;

#[derive(Component)]
struct MainCamera;


#[derive(Component)]
struct Tracer {
    dir: Vec3,
    origin: Vec3,
    travelled: f32,
    dist: f32,
    speed: f32,
    len: f32,
    hit: bool,
}

#[derive(Component)]
struct Impact(f32);

/// Shared meshes / materials for shot effects.
#[derive(Resource)]
struct Fx {
    tracer: Handle<Mesh>,
    tracer_mat: Handle<StandardMaterial>,
    spark: Handle<Mesh>,
    spark_mat: Handle<StandardMaterial>,
}

/// Whether the flat test floor is bare (#309, the product owner's call): a map the front end's CREATE
/// LEVEL made, or a map file saved from one (its `bare` member, play_editor_maps.rs), is the floor and
/// the map editor's ground on it alone, without the test map's things: its pillars (`test_floor`,
/// `pillars`), its weapon rack and pickups (play_testmap.rs `spawn_test_map`) and its music
/// (play_testworld.rs `start_map`). Set where a map is asked for, before it starts: the front end's
/// CREATE LEVEL (bare), LOAD LEVEL (as its file says), TEST LEVEL and IMPORT LEVEL (not:
/// play_editor_menu.rs), BF_TEST_MAP_FILE (as its file says, play_editor_maps.rs `start_file`) and a
/// level switch (as the map file a load puts on the next map says, else not: play_testworld.rs
/// `start_switch`). Not by a system of its own as the map starts: bevy sorts a schedule from its whole
/// graph, and one added there can move unrelated ones (play_editor_select.rs `SelectUpdate`, #187). Off
/// the test map nothing reads it. Kept outside the world because `pillars`, which the shots, bolts and
/// grenades ask, has none to look in (as the arena it reads hasn't).
static BARE_FLOOR: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether the flat test floor is bare (see BARE_FLOOR).
pub fn bare_floor() -> bool {
    BARE_FLOOR.load(std::sync::atomic::Ordering::Relaxed)
}

/// Make the next map's test floor bare or not (see BARE_FLOOR).
pub fn set_bare_floor(on: bool) {
    BARE_FLOOR.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Pillars of the test ground (centres); they stop shots. Only on the flat test floor (no arena, or
/// the one the test tools' scenery gave it: #185, `world::Arena::flat`, its ground and the pieces put
/// on it), and none where the map editor's ground is (#194, play_editor_ground.rs: it takes the
/// floor's place there, and hides their drawn boxes, `FloorParts`), nor on a bare floor (#309,
/// `bare_floor`: `test_floor` draws none).
fn pillars() -> impl Iterator<Item = Vec3> {
    let arena = world::arena();
    let flat = arena.as_ref().is_none_or(|a| a.is_flat()) && !bare_floor();
    let ground = arena.and_then(|a| a.ground_grid());
    (-3..=3).flat_map(|i| (-3..=3).map(move |j| (i, j))).filter(move |_| flat)
        .filter(|&(i, j): &(i32, i32)| (i + j) % 2 == 0 && (i, j) != (0, 0))
        .map(|(i, j)| Vec3::new(i as f32 * 9.0, GROUND + 1.5, j as f32 * 9.0))
        .filter(move |c| ground.is_none_or(|g| !g.covers(c.x, c.z)))
}

/// The flat test floor's checkered plane's size (m a side, centred on the map's middle): `test_floor`'s;
/// the map editor's ground (#194, play_editor_ground.rs) lays its texture on as the plane's.
pub const FLOOR_SIZE: f32 = 200.0;

/// The flat test floor's checkered plane and its pillars (`test_floor`, `pillars`), and the plane's
/// material: the map editor's ground (#194, play_editor_ground.rs) draws the plane with a hole where
/// it is, hides the pillars it covers and draws itself in the plane's material. Kept by entity, not
/// marked: a marker on them would change their archetype, and with it the order the renderer takes
/// the meshes in, with the editor off (testtools/captures.md).
#[derive(Resource)]
pub struct FloorParts {
    pub plane: Entity,
    pub material: Handle<StandardMaterial>,
    pub pillars: Vec<Entity>,
}

/// Distance along a ray to the ground, a pillar or a breakable object the test map's tools put
/// down (flat floor; with the scenery put on it, #185, its arena's ground and pieces), or the
/// map's collision, if within `max`.
fn ray_hit(origin: Vec3, dir: Vec3, max: f32) -> Option<f32> {
    ray_hit_past(origin, dir, max, &[])
}

/// `ray_hit` with the arena's triangles of the placed objects `own` (`Tri::object`) left out and
/// everything else kept, the level's blockers among it: the use check of a turret the map editor
/// placed casts it from inside the turret's own collision (#538's review, play_usables.rs `sees`), and
/// from inside its stand's too when it stands on one (#614). With no object it is `ray_hit`.
fn ray_hit_past(origin: Vec3, dir: Vec3, max: f32, own: &[u32]) -> Option<f32> {
    let arena = world::arena();
    let cast = |a: &world::Arena| match own {
        [] => a.ray(origin, dir, max),
        objects => a.ray_past_objects(origin, dir, max, objects),
    };
    if let Some(a) = arena.as_ref().filter(|a| !a.is_flat()) {
        return cast(a);
    }
    let best = match &arena {
        Some(a) => cast(a),
        None => if dir.y < -1e-4 { Some((GROUND - origin.y) / dir.y).filter(|t| *t > 0.0) } else { None },
    };
    floor_things(origin, dir, max, best)
}

/// `ray_hit`'s flat floor's own things: the nearer of `best` (what the ray met of the floor's ground
/// and its arena already, if it met any) and the first pillar or breakable object the test map's
/// tools put down without collision it meets, if within `max`. The turrets' sight asks for the
/// things alone (`best` None) where the arena holds the editor's placed turrets (#538,
/// play_turret_ai.rs `sight`).
fn floor_things(origin: Vec3, dir: Vec3, max: f32, mut best: Option<f32>) -> Option<f32> {
    for c in pillars() {
        let (lo, hi) = (c - Vec3::new(0.3, 1.5, 0.3), c + Vec3::new(0.3, 1.5, 0.3));
        let (mut t0, mut t1) = (0.0f32, f32::MAX);
        let mut ok = true;
        for k in 0..3 {
            if dir[k].abs() < 1e-6 {
                ok &= origin[k] >= lo[k] && origin[k] <= hi[k];
            } else {
                let (a, b) = ((lo[k] - origin[k]) / dir[k], (hi[k] - origin[k]) / dir[k]);
                t0 = t0.max(a.min(b));
                t1 = t1.min(a.max(b));
            }
        }
        if ok && t0 <= t1 && t0 > 0.0 && best.is_none_or(|b| t0 < b) {
            best = Some(t0);
        }
    }
    // (the breakable objects the test map's tools put down: play_scenery.rs)
    if let Some(t) = scenery::ray_placed(origin, dir, max).filter(|&t| best.is_none_or(|b| t < b)) {
        best = Some(t);
    }
    best.filter(|t| *t <= max)
}

/// Headings tried either side of straight behind when the cut to a squad member finds a wall
/// there: this step, up to half a turn (the demo's choice: the game's hand-over puts the camera
/// behind the new character's aim, no search found in its code, and take21 has no wall behind).
const HANDOVER_YAW_STEP: f32 = 10.0 * std::f32::consts::PI / 180.0;

/// The heading for a cut to `p`, facing `facing`: straight behind them if the follow camera's wall
/// test leaves its whole boom there (`camera::room_at`); otherwise the nearest heading either side
/// that does (else the wall's steps would put the camera at the body, see-through); with none, the
/// one with the most room. The demo's choice (see HANDOVER_YAW_STEP).
fn clear_follow_yaw(p: &Player, game: &Game, facing: f32) -> f32 {
    let (room, full) = camera::room_at(p, game, facing);
    if room >= full {
        return facing;
    }
    let mut best = (facing, room);
    for k in 1..=18 {
        for side in [1.0, -1.0] {
            let yaw = wrap_angle(facing + side * k as f32 * HANDOVER_YAW_STEP);
            let (r, full) = camera::room_at(p, game, yaw);
            if r >= full {
                return yaw;
            }
            if r > best.1 {
                best = (yaw, r);
            }
        }
    }
    best.0
}

/// The vertical field of view at a zoom: FUN_0006c720's 2 atan(tan(FOV / 2) / zoom) from FOV_Y,
/// the game's follow camera's (#269): the L-Shot-75's zoom 10 and 25 give 6.01 and 2.41 degrees
/// down, 8.01 and 3.21 across (take15 / take16's zfov).
fn fov_at(zoom: f32) -> f32 {
    2.0 * ((FOV_Y * 0.5).tan() / zoom.max(1.0)).atan()
}

/// FUN_00124840: how many levels `p`'s scope has: none without a gun in hand, with one whose zoom
/// (its data +0x16c, h_efce7f77) isn't above 0, or with a gun in the second hand (Tex's
/// berserk); else its skill's count for 1 (+0x28: one, or two for Flint's skill). None either for
/// the player in a hummer's front passenger's seat (#679, the demo's own: play_vehicle_gunners.rs
/// `scopes`).
fn scope_levels(p: &Player) -> u8 {
    let zoom = p.loaded.as_ref().and_then(|l| l.weapons.get(p.weapon)).map_or(0.0, |w| w.def.zoom);
    if zoom <= 0.0 || p.second.is_some() || !vehicle_gunners::scopes(p) {
        return 0;
    }
    skills::scope_levels(p, 1).clamp(0, u8::MAX as i64) as u8
}

/// FUN_00124920: the zoom at scope level `level` of `p`'s gun: 1 at level 0 (and with no gun in
/// hand, or one in the second hand), else the gun's zoom through the skill (+0x2c: the zoom, or
/// for Flint's second level `z + max(10, z + 5)`: the L-Shot-75's 10 then 25, the L-Shot-50's 5
/// then 15).
fn level_zoom(p: &Player, level: u8) -> f32 {
    match p.loaded.as_ref().and_then(|l| l.weapons.get(p.weapon)) {
        Some(w) if level > 0 && p.second.is_none() => skills::scope_zoom(p, w.def.zoom, level as i64),
        _ => 1.0,
    }
}

/// CT_AIM_SNIPE, the scope button (0x122399-0x122479): out of the scope, into its first level if
/// it has levels (`scope_levels`) and the button's lockout (+0x7c8) is out, which entering sets to
/// SCOPE_IN_LOCK; in it below the top level, up one, with no lockout test; at the top, out of it
/// (`leave_scope`) once the lockout is out. The in sound with each level gone up (FUN_00124340)
/// plays in `follow_camera`.
fn press_scope(p: &mut Player) {
    let levels = scope_levels(p);
    if p.scope_level == 0 {
        if levels > 0 && p.scope_lock <= 0.0 {
            p.scope_level = 1;
            p.scope_lock = SCOPE_IN_LOCK;
        }
    } else if p.scope_level < levels {
        p.scope_level += 1;
    } else if p.scope_lock <= 0.0 {
        p.leave_scope();
    }
}

impl Player {
    /// FUN_001249b0: out of the scope (char+0x7a8 to 0) if in it, its button's lockout set to
    /// SCOPE_OUT_LOCK (for a character with a camera: the player's); the out sound plays in
    /// `follow_camera`. A reload (FUN_00120d40) and an item's use (FUN_00121170) call it first;
    /// the demo's switch, death and Tex's berserk too (`follow_camera`).
    fn leave_scope(&mut self) {
        if self.scope_level != 0 {
            self.scope_level = 0;
            self.scope_lock = SCOPE_OUT_LOCK;
        }
    }
}

/// The scope's input this frame: the scope button (`pressed`, the right mouse in play;
/// `press_scope`), then the test hooks', under BF_TEST_GOTO's autopilot too:
/// BF_TEST_SCOPE_PRESS=<s>[,<s>...] presses the button at those times (with its lockouts;
/// BF_SCOPE_LOG=1 prints each); BF_TEST_SCOPE=<level>[,<from s>] holds that level (at most the
/// scope's top; from that time on, from the start by default); without either, an aim a hook
/// holds (`p.aim` coming in: BF_TEST_AIM, BF_TEST_FIRE; never the scope's own) with a gun that
/// has a scope is its first level, as it was before the levels. With a scope, `aim` is then
/// whether the character is in it.
fn scope_input(p: &mut Player, pressed: bool) {
    if pressed {
        press_scope(p);
    }
    let presses: Option<Vec<f32>> = std::env::var("BF_TEST_SCOPE_PRESS").ok().map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect());
    if let Some(times) = &presses {
        while times.get(p.test_scope_presses).is_some_and(|&s| p.sim_time >= s) {
            p.test_scope_presses += 1;
            press_scope(p);
            if std::env::var("BF_SCOPE_LOG").is_ok() {
                println!("t={:.2} scope press: level {} (lockout {:.3} s)", p.sim_time, p.scope_level, p.scope_lock);
            }
        }
    }
    let levels = scope_levels(p);
    let held = std::env::var("BF_TEST_SCOPE").ok().and_then(|v| {
        let mut it = v.split(',').map(str::trim);
        let level = it.next().and_then(|x| x.parse::<u8>().ok())?;
        let from = it.next().and_then(|x| x.parse::<f32>().ok()).unwrap_or(0.0);
        Some((level, from))
    });
    if let Some((level, from)) = held {
        if p.sim_time >= from {
            p.scope_level = level.min(levels);
        }
    } else if presses.is_none() && p.aim && levels > 0 && p.scope_level == 0 {
        p.scope_level = 1;
    }
    if levels > 0 {
        p.aim = p.scope_level > 0;
    }
}

/// The crosshair's ray: the follow camera's place and the direction through the crosshair
/// (play_camera.rs `view`, `crosshair_local`: CROSSHAIR_UP of the half-height above the centre,
/// in the middle in the scope). What the reticle, the guns and the throws aim by.
fn aim_ray(p: &Player) -> (Vec3, Vec3) {
    let (eye, turn) = camera::view(p);
    (eye, turn * camera::crosshair_local(p))
}

/// What `p`'s gun is to be on: the AI's target, which it aims at itself (`ai_fire`) or holds its fire at (`ai_held`), the crosshair's
/// lock (`lock_aim`), else what the crosshair is on (80 m out with nothing met in 150): past the hummer it rides in a passenger's seat, #679,
/// play_vehicle_gunners.rs `ride_past`.
fn aim_point(p: &Player) -> Vec3 {
    let (cam, ray) = aim_ray(p);
    let own = vehicle_gunners::ride_past(p);
    p.ai_target.or(p.ai_held).or(p.lock_aim).unwrap_or_else(|| cam + ray * ray_hit_past(cam, ray, 150.0, &own).unwrap_or(80.0))
}

/// The flat test floor's key light's colour (sRGB, 0-1; `test_floor`'s first light, a key in the levels'
/// manner): also the lava's key colour on the floor, the map editor's pools' (play_editor_pools.rs,
/// #186), as BF_LavaMaterial takes the world's key light's (level.rs `objects_key`).
const FLOOR_KEY: [f32; 3] = [0.85, 0.82, 0.76];
/// The flat test floor's fill light's colour (sRGB, 0-1), where its key and its fill shine from (each
/// looks at the origin from there) and its ambient (sRGB): `test_floor`'s, the demo's. The map editor's
/// map lighting puts them back for "this map's own" on the test map and copies them for its Day preset
/// (play_editor_lighting.rs, #704).
const FLOOR_FILL: [f32; 3] = [0.2, 0.24, 0.3];
const FLOOR_KEY_FROM: Vec3 = Vec3::new(4.0, 8.0, -5.0);
const FLOOR_FILL_FROM: Vec3 = Vec3::new(-3.0, 2.0, 3.0);
const FLOOR_AMBIENT: [f32; 3] = [0.2, 0.22, 0.26];

/// The flat test floor: checkered ground, pillars (none on a bare floor, #309: `bare_floor`), camera
/// (with the floor's own fog, play_editor_fog.rs TEST_FOG, which the map editor can change: #699) and
/// lights (BF_MAP=flat).
fn test_floor(commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>,
              images: &mut Assets<Image>) {
    commands.spawn((MainCamera, Camera3d::default(), Transform::from_xyz(0.0, 1.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
                    bf_viewer::level_scene::console_look(), editor_fog::TEST_FOG.distance_fog()));
    // a key and a fill light in the levels' manner (see level_scene::spawn_lighting), each marked for the
    // map editor's map lighting (#704)
    commands.spawn((
        DirectionalLight { illuminance: std::f32::consts::PI, color: Color::srgb(FLOOR_KEY[0], FLOOR_KEY[1], FLOOR_KEY[2]), shadows_enabled: true, ..default() },
        Transform::from_translation(FLOOR_KEY_FROM).looking_at(Vec3::ZERO, Vec3::Y),
        editor_lighting::FloorLight::Key,
    ));
    commands.spawn((
        DirectionalLight { illuminance: std::f32::consts::PI, color: Color::srgb(FLOOR_FILL[0], FLOOR_FILL[1], FLOOR_FILL[2]), ..default() },
        Transform::from_translation(FLOOR_FILL_FROM).looking_at(Vec3::ZERO, Vec3::Y),
        editor_lighting::FloorLight::Fill,
    ));
    commands.insert_resource(AmbientLight { color: Color::srgb(FLOOR_AMBIENT[0], FLOOR_AMBIENT[1], FLOOR_AMBIENT[2]), brightness: 1.0, ..default() });

    // checkered ground so movement is easy to read
    let n = 64u32;
    let mut px = Vec::with_capacity((n * n * 4) as usize);
    for y in 0..n {
        for x in 0..n {
            let c: u8 = if ((x / 32) + (y / 32)) % 2 == 0 { 120 } else { 96 };
            let c = if x % 32 == 0 || y % 32 == 0 { 70 } else { c };
            px.extend_from_slice(&[c, c + 6, c + 4, 255]);
        }
    }
    let mut img = Image::new(bevy::render::render_resource::Extent3d { width: n, height: n, depth_or_array_layers: 1 },
                             bevy::render::render_resource::TextureDimension::D2, px,
                             bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
                             bevy::asset::RenderAssetUsages::default());
    img.sampler = bevy::image::ImageSampler::Descriptor(bevy::image::ImageSamplerDescriptor {
        address_mode_u: bevy::image::ImageAddressMode::Repeat,
        address_mode_v: bevy::image::ImageAddressMode::Repeat,
        ..bevy::image::ImageSamplerDescriptor::linear()
    });
    let material = materials.add(StandardMaterial {
        base_color_texture: Some(images.add(img)),
        uv_transform: Affine2::from_scale(Vec2::splat(100.0)),   // 2 m squares
        perceptual_roughness: 0.95,
        ..default()
    });
    let plane = commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(FLOOR_SIZE, FLOOR_SIZE))),
        MeshMaterial3d(material.clone()),
        Transform::from_xyz(0.0, GROUND, 0.0),
    )).id();
    let pillar = meshes.add(Cuboid::new(0.6, 3.0, 0.6));
    let stone = materials.add(StandardMaterial { base_color: Color::srgb(0.55, 0.5, 0.45), perceptual_roughness: 0.9, ..default() });
    let mut pillars = vec![];
    let bare = bare_floor();
    for i in -3..=3 {
        for j in -3..=3 {
            if (i + j) % 2 == 0 && (i, j) != (0, 0) && !bare {
                pillars.push(commands.spawn((Mesh3d(pillar.clone()), MeshMaterial3d(stone.clone()),
                                             Transform::from_xyz(i as f32 * 9.0, GROUND + 1.5, j as f32 * 9.0))).id());
            }
        }
    }
    commands.insert_resource(FloorParts { plane, material, pillars });
}

/// A level's music or ambience bed playing (`setup`, or the test tools' music picker,
/// play_testworld.rs, which stops these to play another bank).
#[derive(Component)]
pub struct LevelMusic;

/// A level's music bank (`Game::load_music_mix`) as the game mixes it, by the Types of the sound
/// entries that play the tracks (`MixTrack::kind`, found by each wave's place in the bank file
/// through the file records: #398): (track, WAV, "music" or "ambience", its share of the music
/// volume). A bank holds its music and its ambience bed (sdm_e13: amb_singe_02, then
/// tmp_full-on1a-f): the first of each, the bed under the music at AMBIENCE_VOLUME. **Only a track
/// no sound entry plays is told by its name** (an "amb" prefix is ambience): the test tools' fallback
/// for a bank without a sound bank, or a wave of one the entries don't reach; the game's levels
/// don't use this at all, their sound-triggers play the tracks (play_sound_triggers.rs). A bank
/// without music plays all its beds.
pub fn music_mix(tracks: Vec<bf_viewer::bf::audio::MixTrack>) -> Vec<(String, Vec<u8>, &'static str, f32)> {
    let (beds, music): (Vec<_>, Vec<_>) = tracks.into_iter().partition(|t| is_bed(t.kind, &t.name));
    let bed_count = if music.is_empty() { beds.len() } else { 1 };
    music.into_iter().take(1).map(|t| (t.name, t.wav, "music", 1.0))
        .chain(beds.into_iter().take(bed_count).map(|t| (t.name, t.wav, "ambience", AMBIENCE_VOLUME))).collect()
}

/// Whether a track of a music bank is an ambience bed rather than the level's music: by the Type of
/// the sound entry that plays it (`kind`: anything but `MUSIC_TYPE` is a bed, "ambient"), else, for
/// a track no entry plays, by its name, an "amb" prefix. That name rule is the test tools' fallback
/// only (#398): the entries say it for every wave of the game's 38 banks, and the names mislead
/// (ambience19-2ch and ambiencehellish-2ch are music; caspian_amb_mux_temp too).
pub fn is_bed(kind: Option<u32>, name: &str) -> bool {
    match kind {
        Some(kind) => kind != bf_viewer::bf::audio::MUSIC_TYPE,
        None => name.to_ascii_lowercase().starts_with("amb"),
    }
}

/// The class a `music_mix` track plays in (#508): its label says it, "music" the music class (class 1,
/// under Music) and "ambience" a bed, which is ambience, the ambient class (2, under Sound Effects:
/// the sound entries of the beds have the `ambient` Type, the level's music the `music` one).
pub fn mix_class(label: &str) -> sound_classes::SoundClass {
    if label == "ambience" { sound_classes::SoundClass::Ambient } else { sound_classes::SoundClass::Music }
}

/// Plays a level's track (`music_mix`) looping, in its class (`mix_class`) at `k` times its own: its
/// volume is that times the class's slider times Master (play_sound_classes.rs, live, #508).
pub fn spawn_music(commands: &mut Commands, sources: &mut Assets<AudioSource>, class: sound_classes::SoundClass, wav: Vec<u8>, label: &'static str, k: f32) -> Entity {
    let source = sources.add(AudioSource { bytes: Arc::from(wav.into_boxed_slice()) });
    commands.spawn((AudioPlayer::new(source), PlaybackSettings::LOOP, sound_classes::Voice::new(class, k), Name::new(label), LevelMusic)).id()
}

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>,
         mut images: ResMut<Assets<Image>>, mut game: ResMut<GameData>, map: Res<MapLevel>,
         mut sources: ResMut<Assets<AudioSource>>, mode: Res<Mode>, current: Res<CurrentMap>, settings: Res<Settings>,
         mut level_materials: ResMut<Assets<bf_viewer::level_scene::LevelMaterial>>,
         mut liquids: ResMut<Assets<bf_viewer::level_scene::LiquidMaterial>>,
         mut buffers: ResMut<Assets<bevy::render::storage::ShaderStorageBuffer>>) {
    let mut ale = bf_viewer::ale_fx::AleAssets::new(&mut meshes);
    info!("ALE library: {} effects, {} nodes", game.0.effects.effects.len(), game.0.effects.nodes.len());
    // a new world: a new chatter manager (world+0xbe8, FUN_00140870 as the world is made): no line
    // playing or waiting, no mute, the variant history empty (play_chatter.rs)
    commands.insert_resource(chatter::Chatter::default());
    // (and the Phase's draws start over, its copy of the game's random state: play_phase.rs `new_world`)
    phase::new_world();
    // the slide dust, ready before anyone slides
    if let Some(&fx) = game.0.effect_types.get(&SLIDE_EFFECT).and_then(|l| l.first()) {
        ale.load(&mut game.0, &mut images, &mut materials, fx);
    }
    if let Some(level) = &map.0 {
        // the map: its terrain, objects and sky, fog, background and light
        let doors = bf_viewer::level_scene::spawn_level(&mut commands, &mut game.0, level, &mut meshes, &mut level_materials, &mut liquids, &mut buffers, &mut images);
        for d in doors.iter().filter(|_| std::env::var("BF_LEVEL_DUMP").is_ok()) {
            // (a leaf on a transform joint or a hinge: how far it ends from its closed place, m)
            println!("door at {:.1}: {:.2} s, leaves slide {:?} m", d.centre, d.duration,
                     d.leaves.iter().map(|l| match l.motion {
                         bf_viewer::level_scene::LeafMotion::Slide { .. } => l.slide(d.duration, d.duration),
                         bf_viewer::level_scene::LeafMotion::Animated(_) => l.moved(d.duration, d.duration).0,
                     }).collect::<Vec<_>>());
        }
        // the doors, closed until their anim-triggers play them (play_triggers.rs)
        let list: Vec<DoorState> = doors.into_iter().map(DoorState::new).collect();
        // the wall panels and consoles (play_usables.rs): where each one's button is, and the
        // doors their signal reaches unchanged, for the prompt
        commands.insert_resource(usables::Usables::new(level, &game.0, &list));
        commands.insert_resource(Doors { list });
        commands.insert_resource(UsePanel::default());
        // the power-ups' icons (their idle effects); a spawn-trigger's template's start with its
        // copies (play_pickup_spawns.rs, #278)
        let n = if std::env::var("BF_NO_IDLE_FX").is_ok() { 0 } else {
            bf_viewer::ale_fx::spawn_idle_effects(&mut commands, &mut game.0, level, &mut ale, &mut images, &mut materials, false)
        };
        println!("{n} idle effects (power-up icons)");
        // the level's placed effect objects: its flies, embers, fires, dust (#258,
        // play_placed_fx.rs)
        let placed = placed_fx::spawn(&mut commands, &mut game.0, level, &mut ale, &mut images, &mut materials);
        println!("{} placed effect objects ({} ALE effects; {} of the level's {} are spawn-trigger templates)", placed.0.len(),
                 placed.0.iter().map(|p| p.entities.len()).sum::<usize>(), level.spawn_templates().iter()
                     .filter(|t| level.effect_objects.iter().any(|o| o.name == **t)).count(), level.effect_objects.len());
        commands.insert_resource(placed);
        let fog = level.fog.map(|(c, start, end)| DistanceFog { color: Color::srgb(c[0], c[1], c[2]), falloff: FogFalloff::Linear { start, end }, ..default() });
        let mut cam = commands.spawn((MainCamera, Camera3d::default(), Projection::Perspective(PerspectiveProjection { far: 5000.0, ..default() }),
                                      Transform::default(), bf_viewer::level_scene::console_look()));
        if let Some(f) = fog {
            cam.insert(f);
        }
        let bg = level.background;
        commands.insert_resource(ClearColor(Color::srgb(bg[0], bg[1], bg[2])));
        // the level's own lights (key, fill, ambient) as the console used them
        bf_viewer::level_scene::spawn_lighting(&mut commands, level);
    } else {
        test_floor(&mut commands, &mut meshes, &mut materials, &mut images);
        // (no doors: none of a level played before, after the test tools' level switch; nor its
        // placed effects)
        commands.remove_resource::<Doors>();
        commands.remove_resource::<usables::Usables>();
        commands.insert_resource(UsePanel::default());
        commands.insert_resource(placed_fx::PlacedEffects::default());
    }
    commands.insert_resource(ale);
    // the level's music, looping (BF_MUTE: none; BF_NO_MUSIC and deathmatch: no music, the beds still play,
    // #508's decision; the music and Sound Effects settings' volumes, live: play_sound_classes.rs); deathmatch
    // plays without music (but for sdm_e40's and sdm_m07's own tracks, the product owner's choice,
    // play_demo_music.rs). A level whose sound-triggers play its music bank's tracks (every level with a
    // bank does) has them play it, cue by cue, and its ambience beds, as the player stands outdoors or in
    // (play_sound_triggers.rs, #223). BF_SOUND_LOG: each track's line has its class and how its gain is
    // made, and the fallback runs under BF_MUTE to print them (nothing plays)
    let by_triggers = map.0.as_ref().is_some_and(|l| triggers::sounds::plays_music(l, &game.0.sounds));
    if by_triggers {
        println!("music: the level's sound-triggers play it");
    }
    let (mute, sound_log) = (std::env::var("BF_MUTE").is_ok(), std::env::var("BF_SOUND_LOG").is_ok());
    if map.0.is_some() && !by_triggers && (!mute || sound_log) {
        let name = current.0.clone();
        let no_music = mode.deathmatch || std::env::var("BF_NO_MUSIC").is_ok();
        let sliders = sound_classes::Mix::from_settings(&settings);
        match Game::load_music_mix(&data_dir(), &name, &game.0.sounds) {
            Ok(tracks) => {
                for (track, wav, label, k) in music_mix(tracks) {
                    let class = mix_class(label);
                    let how = if sound_log { format!(" [{}]", sound_classes::describe(sliders, class, k)) } else { String::new() };
                    if no_music && class == sound_classes::SoundClass::Music {
                        println!("{label}: {track}{how} (not played: no music here)");
                        continue;
                    }
                    if mute {
                        println!("{label}: {track}{how} (not played: BF_MUTE)");
                        continue;
                    }
                    println!("{label}: {track}{how}");
                    spawn_music(&mut commands, &mut sources, class, wav, label, k);
                }
            }
            Err(e) => eprintln!("no music for {name}: {e}"),
        }
    }
    commands.insert_resource(Fx {
        tracer: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        tracer_mat: materials.add(StandardMaterial { base_color: Color::srgb(1.0, 0.85, 0.4), emissive: LinearRgba::rgb(12.0, 8.0, 2.5), unlit: true, ..default() }),
        spark: meshes.add(Sphere::new(1.0).mesh().ico(2).unwrap()),
        spark_mat: materials.add(StandardMaterial { base_color: Color::srgb(1.0, 0.7, 0.3), emissive: LinearRgba::rgb(8.0, 4.0, 1.0), unlit: true, ..default() }),
    });
    // debug / controls text (H), bottom centre, clear of the game HUD
    commands.spawn((
        Hud,
        Text::new(""),
        TextFont { font_size: 14.0, ..default() },
        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.85)),
        TextLayout::new_with_justify(JustifyText::Center),
        Node { position_type: PositionType::Absolute, bottom: Val::Px(6.0), left: Val::Px(0.0), right: Val::Px(0.0), ..default() },
    ));
}

/// Locomotion and jump clips, preferring the game's own names.
fn pick_clips(model: &Character, game: &Game) -> Clips {
    let mut loco = locomotion::pick(&locomotion::stats(model, game));
    let named = |n: &str| model.anim_by_name(n);
    loco.idle = named("Sc_w1_idle_general").or(loco.idle);
    loco.walk = named("Sc_w1_walk").or(loco.walk);
    loco.run = named("Sc_w1_run").or(loco.run);
    loco.walk_back = named("Sc_w1_back_walk").or(loco.walk_back);
    loco.run_back = named("Sc_w1_back_run").or(loco.run_back);
    // a slot's set, by the motion scripts' names (prefix + motion), falling back to the first
    // set; Brutus's sprint stays the four-legged run picked from the data
    let four_legged = named("Sc_4leg_w1_jump_launch").is_some();
    let slot = |pre: &str| {
        let n = |m: &str| named(&format!("{pre}{m}"));
        SlotClips {
            carry: Locomotion {
                idle: n("idle_general").or(loco.idle),
                walk: n("walk").or(loco.walk),
                run: n("run").or(loco.run),
                sprint: if four_legged { loco.sprint } else { n("dash").or(loco.sprint) },
                walk_back: n("back_walk").or(loco.walk_back),
                run_back: n("back_run").or(loco.run_back),
                // the dodge of the stance, the MOTION's `dodge_l` / `dodge_r` in it (FUN_00150670 at 0x15075b, #934): the
                // data pick's (`loco`'s) is one set's clip for both stances, and for Brutus the short `dodge_short_l`, which
                // no MOTION of his own set names (the full one, MT_DODGE_LEFT, is what CT_DODGE_LEFT plays)
                dodge_left: n("dodge_l").or(loco.dodge_left),
                dodge_right: n("dodge_r").or(loco.dodge_right),
            },
            rp: Locomotion {
                idle: n("rp_idle"),
                walk: n("rp_walk"),
                run: n("rp_run"),
                walk_back: n("rp_back_walk"),
                run_back: n("rp_back_run"),
                ..default()
            },
            stand2crouch: n("stand2crouch"),
            crouch_idle: n("rp_crouch_idle").or(n("crouch_idle")),
            crouch_calm: n("crouch_idle"),
            crouch2stand: n("crouch2stand"),
            cr_walk: n("cr_walk"),
            cr_back_walk: n("cr_back_walk"),
            rp_side: ["rp_f_side_walk_l", "rp_f_side_walk_r", "rp_b_side_walk_l", "rp_b_side_walk_r"].map(n),
            cr_side: ["cr_f_side_walk_l", "cr_f_side_walk_r", "cr_b_side_walk_l", "cr_b_side_walk_r"].map(n),
            side_run: ["f_side_run_l", "f_side_run_r", "b_side_run_l", "b_side_run_r"].map(n),
            rp_side_run: ["rp_f_side_run_l", "rp_f_side_run_r", "rp_b_side_run_l", "rp_b_side_run_r"].map(n),
            dive: n("dive"),
        }
    };
    let slots = [slot("Sc_w1_"), slot("Sc_w2_")];
    // the special motions (SpecialClips): the berserk set, for a set that has its idle (Tex's),
    // else the sniper set, for one that has the sniper idle (Flint's: the run and the back run
    // lead to the walks, ms_flint.xml)
    let bz = |m: &str| named(&format!("Sc_w1_bz_{m}"));
    let sn = |m: &str| named(&format!("Sc_w1_sn_{m}"));
    let special = bz("idle").map(|idle| SpecialClips {
        loco: Locomotion { idle: Some(idle), walk: bz("walk"), run: bz("run"), walk_back: bz("back_walk"), run_back: bz("back_run"), ..default() },
        side: ["f_side_walk_l", "f_side_walk_r", "b_side_walk_l", "b_side_walk_r"].map(bz),
        jump_crouch: bz("jump_crouch"),
        jump_launch: bz("jump_launch"),
        jump_fall: bz("jump_fall"),
        jump_land: bz("jump_land"),
        slide: bz("slide_idle"),
        jumps: true,
    }).or_else(|| named("Sc_w1_sniper_idle").map(|idle| SpecialClips {
        loco: Locomotion { idle: Some(idle), walk: sn("walk"), run: sn("walk"), walk_back: sn("back_walk"), run_back: sn("back_walk"), ..default() },
        side: ["f_side_walk_l", "f_side_walk_r", "b_side_walk_l", "b_side_walk_r"].map(sn),
        // (the fall and the slide are the normal ones)
        jump_crouch: None,
        jump_launch: None,
        jump_fall: None,
        jump_land: None,
        slide: None,
        jumps: false,
    }));
    Clips {
        root_stand_in: root_stand_ins(model, &slots, special.as_ref()),
        ground: speed::clip_speeds(model, game, &slots),
        dash_run: None,
        slots,
        special,
        loco,
        jump_crouch: named("Sc_w1_jump_crouch"),
        jump_launch: named("Sc_w1_jump_launch"),
        jump_fall: named("Sc_w1_jump_fall"),
        jump_land: named("Sc_w1_jump_land"),
        leg4_launch: named("Sc_4leg_w1_jump_launch"),
        leg4_fall: named("Sc_4leg_w1_jump_fall"),
        leg4_land: named("Sc_4leg_w1_jump_land"),
        slide: named("Sc_w1_slide_idle"),
        idle: default(),
    }
}

/// The lowest bone on each side (toes / feet) and how high it sits when planted.
fn find_feet(model: &Character, game: &Game, idle: Option<usize>) -> ([usize; 2], [f32; 2]) {
    let bind = model.world(&model.bind_local());
    let lowest = |side: f32| -> usize {
        (0..bind.len()).filter(|&i| bind[i].w_axis.x * side > 0.02)
            .min_by(|&a, &b| bind[a].w_axis.y.total_cmp(&bind[b].w_axis.y)).unwrap_or(0)
    };
    let feet = [lowest(-1.0), lowest(1.0)];
    let pose = model.world(&match idle {
        Some(i) => model.pose(game, i, 0.0, None, 0.0),
        None => model.bind_local(),
    });
    (feet, [pose[feet[0]].w_axis.y, pose[feet[1]].w_axis.y])
}

/// How far to raise a character so the soles of its idle pose stand on the floor (GROUND under
/// the root): GROUND minus its lowest skinned vertex in that pose (each vertex skinned by its
/// joints' idle world matrices and inverse binds, as the GPU does). GROUND is one height for
/// everyone; Tex's idle soles are about 0.14 m lower, so his feet went through the floor.
/// Limited to MAX_SOLE_LIFT either way, in case a model's lowest vertex isn't a sole.
fn sole_lift(model: &Character, game: &Game, idle: Option<usize>) -> f32 {
    let world = model.world(&match idle {
        Some(i) => model.pose(game, i, 0.0, None, 0.0),
        None => model.bind_local(),
    });
    let lowest = lowest_vertex(model, &world);
    if lowest == f32::MAX { 0.0 } else { (GROUND - lowest).clamp(-MAX_SOLE_LIFT, MAX_SOLE_LIFT) }
}

/// A clip's lift through its length, like `sole_lift` (GROUND minus the pose's lowest skinned
/// vertex), at LIFT_SAMPLES even times. A loop gets one value, the most (its lowest point over
/// the cycle on the floor: a walk always has a foot down, a kneel its knee). Without these, a
/// kneel was lifted by the standing soles' amount: Hawk and Flint knelt in the air.
/// A clip's own lift (`clip_lift`) at `time`, s into it: the crouch clips' and the corpse eater's
/// kneel's, whose lowest point is a knee rather than a sole (a body lifted by the standing soles'
/// amount kneels in the air). None for a clip of no table (the stance's own `lift`).
fn clip_lift_at(l: &Loaded, clip: usize, time: f32) -> Option<f32> {
    let t = l.crouch_lift.get(&clip)?;
    if t.len() <= 1 {
        return Some(t[0]);
    }
    let d = l.model.anims[clip].duration.max(1e-3);
    let x = (time / d).clamp(0.0, 1.0) * (t.len() - 1) as f32;
    let (i, f) = (x.floor() as usize, x.fract());
    Some(t[i] + (t[(i + 1).min(t.len() - 1)] - t[i]) * f)
}

fn clip_lift(model: &Character, game: &Game, clip: usize, looping: bool) -> Vec<f32> {
    let d = model.anims[clip].duration.max(1e-3);
    let lifts: Vec<f32> = (0..LIFT_SAMPLES).map(|k| {
        let mut pose = model.pose(game, clip, d * k as f32 / (LIFT_SAMPLES - 1) as f32, None, 0.0);
        pose[0].1.x = 0.0;
        pose[0].1.z = 0.0;
        let lowest = lowest_vertex(model, &model.world(&pose));
        if lowest == f32::MAX { 0.0 } else { (GROUND - lowest).clamp(-MAX_CLIP_LIFT, MAX_CLIP_LIFT) }
    }).collect();
    if looping { vec![lifts.iter().copied().fold(f32::MIN, f32::max)] } else { lifts }
}

/// `clip_lift`'s samples, and the most a clip's lift may move a character (m): a kneel drops the
/// body further than a standing correction.
const LIFT_SAMPLES: usize = 16;
const MAX_CLIP_LIFT: f32 = 0.6;

/// The lowest skinned vertex (model space) in a pose given as world matrices, f32::MAX if none.
fn lowest_vertex(model: &Character, world: &[Mat4]) -> f32 {
    let skin: Vec<Mat4> = world.iter().zip(&model.inverse_bind).map(|(w, ib)| *w * *ib).collect();
    let mut lowest = f32::MAX;
    for g in &model.geosets {
        for (k, v) in g.positions.iter().enumerate() {
            let (j, w) = (g.joints.get(k), g.weights.get(k));
            let at = match (j, w) {
                (Some(j), Some(w)) => (0..4).filter(|&n| w[n] > 0.0)
                    .filter_map(|n| skin.get(j[n] as usize).map(|m| m.transform_point3(Vec3::from(*v)) * w[n]))
                    .sum::<Vec3>(),
                _ => Vec3::from(*v),
            };
            lowest = lowest.min(at.y);
        }
    }
    lowest
}

/// The most `sole_lift` moves a character (m).
const MAX_SOLE_LIFT: f32 = 0.3;

/// Each foot's height range over the locomotion clips. A run is carried higher than the idle
/// stance (the toes never come back down to it), so contact is judged per clip.
fn foot_ranges(model: &Character, game: &Game, clips: &Clips, feet: [usize; 2]) -> HashMap<usize, [(f32, f32); 2]> {
    let lo = &clips.loco;
    let mut out = HashMap::new();
    let sets = clips.slots.iter().flat_map(|s| [&s.carry, &s.rp]);
    for c in [lo.walk, lo.run, lo.sprint, lo.walk_back, lo.run_back, lo.dodge_left, lo.dodge_right].into_iter()
        .chain(sets.flat_map(|l| [l.walk, l.run, l.sprint, l.walk_back, l.run_back]))
        .chain(clips.slots.iter().flat_map(|s| [s.carry.dodge_left, s.carry.dodge_right]))
        .chain(clips.slots.iter().flat_map(|s| [s.cr_walk, s.cr_back_walk]))
        .chain(clips.slots.iter().flat_map(|s| s.rp_side.into_iter().chain(s.cr_side).chain(s.side_run).chain(s.rp_side_run))).flatten() {
        let d = model.anims[c].duration;
        let mut r = [(f32::MAX, f32::MIN); 2];
        for k in 0..24 {
            let w = model.world(&model.pose(game, c, d * k as f32 / 24.0, None, 0.0));
            for f in 0..2 {
                let y = w[feet[f]].w_axis.y;
                r[f] = (r[f].0.min(y), r[f].1.max(y));
            }
        }
        out.insert(c, r);
    }
    out
}

/// The stance a gun of `class` (its WTYPE) in weapon slot `slot` (0 the first) is held in: the
/// motion set, Sc_w1_* 0 and Sc_w2_* 1, the game's char+0x5b0 less one, which it sets every frame
/// from the gun in hand (FUN_0011aa20 at 0x11ab6f-0x11abee; the draw FUN_00123fa0 at
/// 0x124106-0x124133 and the switch clips' grab events the same) by the character type's pickup
/// `mode` (+0x15c, `limit-weapon` h_fb08d4c6): 1 (Flint, Hawk) the slot's; 2 and 3 (Brutus, Tex)
/// its class's, the second for a cannon (WTYPE 2) and the first for any other; any other mode the
/// first. So Brutus holds his Bower 20, a rifle, in his rifle stance though it's his second
/// weapon, and a rifle Tex picks up into his cannon's slot is held as a rifle (#297: the demo had
/// keyed Tex's by the slot, his two `limit-weapon` slots both reading "2 1").
fn stance_for(mode: i64, class: i64, slot: usize) -> usize {
    match mode {
        1 => slot.min(1),
        2 | 3 => usize::from(class == 2),
        _ => 0,
    }
}

/// The held weapon's stance (0 when unarmed).
fn stance_of(l: &Loaded, weapon: usize) -> usize {
    l.weapons.get(weapon).map_or(0, |w| w.stance)
}

const EV_DROP_WEAPON: u32 = 0xE2A3_FFF9;
/// events where the hand takes the new gun: to slot 2, to slot 1, Tex's weapon change
const EV_GRAB: [u32; 3] = [0xE141_F815, 0xFA48_A9AF, 0xFBC0_1DF5];

/// The overlay that switches to weapon slot `to`, by its motion-script name: Flint and Hawk
/// Sc_w1_2_w2 / Sc_w2_2_w1, Brutus Sc_w1_2_w2rifle|cannon / Sc_w2rifle|cannon_2_w1, Tex
/// Sc_wc_<from>2<to> (rifle / cannon by weapon type). Drop and grab times come from the clip's
/// events (drop_weapon, then the grab event); in the original clips the trigger hand is then at
/// the old and the new weapon's stow point.
fn switch_clip(model: &Character, game: &Game, weapons: &[HeldWeapon], to: usize) -> Option<SwitchClip> {
    let class = |i: usize| if weapons.get(i).is_some_and(|w| w.def.weapon_type == 2) { "cannon" } else { "rifle" };
    let names = if to == 1 {
        [format!("Sc_w1_2_w2"), format!("Sc_w1_2_w2{}", class(1)), format!("Sc_wc_{}2{}", class(0), class(1))]
    } else {
        [format!("Sc_w2_2_w1"), format!("Sc_w2{}_2_w1", class(1)), format!("Sc_wc_{}2{}", class(1), class(0))]
    };
    let clip = names.iter().find_map(|n| model.anim_by_name(n))?;
    let a = &model.anims[clip];
    let ev = game.events(a.event_channel);
    let drop = ev.iter().find(|e| e.1 == EV_DROP_WEAPON).map(|e| e.0).unwrap_or(a.duration * 0.3);
    let grab = ev.iter().find(|e| EV_GRAB.contains(&e.1) && e.0 > drop).map(|e| e.0).unwrap_or(a.duration * 0.65);
    let stow_events = ev.iter().copied().filter(|e| [EV_STOW_SWAP, EV_STOW_ADVANCE, EV_STOW_SETTLE].contains(&e.1)).collect();
    let mut mask = vec![false; model.bones.len()];
    for (bone, _) in &a.targets {
        if let Some(i) = model.bones.iter().position(|b| b == bone) {
            mask[i] = model.parent[i].is_some();
        }
    }
    Some(SwitchClip { clip, duration: a.duration, drop, grab, stow_events, mask })
}

/// A character's two switch clips (`switch_clip`, to weapon slot 1 and 2). **Demo-own (#409):** a
/// model with the demo's holsters (`holsters`) and no switch clip of its own, Edward Kingman's, gets
/// a timed switch of the demo's, with the squad's machinery (`start_switch`, `Switching`) and a clip
/// that animates no bone (`idle`, any clip of the model, with an empty mask). Its events drive the
/// hands (#410, play_reach.rs): the drop at `SWAP_DROP` sends the hand in use to its own hip with
/// its gun, the grab at `SWAP_GRAB` the other hand to the other hip for the other gun, which it has
/// up by `SWAP_TIME`, and nothing aims or fires until then (play_holster.rs).
fn switch_clips_of(model: &Character, game: &Game, weapons: &[HeldWeapon], holsters: bool, idle: Option<usize>) -> [Option<SwitchClip>; 2] {
    let mut clips = [switch_clip(model, game, weapons, 0), switch_clip(model, game, weapons, 1)];
    if holsters {
        for c in &mut clips {
            c.get_or_insert_with(|| SwitchClip {
                clip: idle.unwrap_or(0), duration: holster::SWAP_TIME, drop: holster::SWAP_DROP, grab: holster::SWAP_GRAB,
                stow_events: vec![], mask: vec![false; model.bones.len()],
            });
        }
    }
    clips
}

/// OMT_PLACE_ITEM_HIGH (35: the OMT_ name table's `0x407d44 "OMT_PLACE_ITEM_HIGH", 35` at 0x3bfc88): the overlay
/// an IOU_PLACE_ON_GROUND item's use plays (FUN_00121170: the Roller, the Sentry).
const OMT_PLACE_ITEM_HIGH: i64 = 35;

/// The place overlay's clip names of a character of type `ty`, for its two stances (FUN_001314c0: `Sc_` + the
/// stance + the script when the overlay's prefix-type isn't 0, else the script itself): its motion set's
/// OMT_PLACE_ITEM_HIGH overlay, `place_hi` in the squad's sets and most others, `gutter_ball` in ms_mutant (the
/// Supermutant's: e23, e01, m03_a, m03_b); the squad's `Sc_w1_place_hi` / `Sc_w2_place_hi` without one (#428).
fn place_names(game: &Game, ty: Option<&bf_viewer::bf::character_type::CharacterType>) -> [String; 2] {
    let o = ty.and_then(|t| game.motion_sets.get(&t.motion_set))
        .and_then(|ms| ms.overlays.iter().find(|o| o.motion_type == OMT_PLACE_ITEM_HIGH && !o.script.trim().is_empty()));
    [1, 2].map(|stance| match o {
        Some(o) if o.prefix != 0 => format!("Sc_w{stance}_{}", o.script.trim()),
        Some(o) => o.script.trim().to_string(),
        None => format!("Sc_w{stance}_place_hi"),
    })
}

/// The alert overlay's clip names of a character of type `ty`, for its two stances (FUN_001314c0: `Sc_` + the stance +
/// the script when the overlay's prefix-type isn't 0, else the script itself): its motion set's overlay of motion-type 1
/// (OMT_ALERT, `alert` in ms_mutant, ms_militia and ten other sets: todo/389-alert answers §3.6); None without one (#389).
fn alert_names(game: &Game, ty: Option<&bf_viewer::bf::character_type::CharacterType>) -> [Option<String>; 2] {
    let o = ty.and_then(|t| game.motion_sets.get(&t.motion_set))
        .and_then(|ms| ms.overlays.iter().find(|o| o.motion_type == alert::OMT_ALERT && !o.script.trim().is_empty()));
    [1, 2].map(|stance| o.map(|o| if o.prefix != 0 { format!("Sc_w{stance}_{}", o.script.trim()) } else { o.script.trim().to_string() }))
}

/// A reload / throw clip by name with its events, and its bone masks (all animated bones but the
/// root; without the legs and pelvis too: everything from the feet up to where the two legs
/// meet; and all animated bones, the root among them).
fn overlay_clip(model: &Character, game: &Game, name: &str, feet: [usize; 2]) -> Option<OverlayClip> {
    let clip = model.anim_by_name(name)?;
    let a = &model.anims[clip];
    let ancestors = |mut b: usize| { let mut v = vec![b]; while let Some(p) = model.parent[b] { v.push(p); b = p; } v };
    let (l, r) = (ancestors(feet[0]), ancestors(feet[1]));
    let hips: Vec<usize> = l.iter().copied().filter(|b| r.contains(b)).collect();
    let legs: Vec<usize> = l.iter().chain(&r).copied().filter(|b| !hips.contains(b)).collect();
    let mut mask = vec![false; model.bones.len()];
    let mut upper = vec![false; model.bones.len()];
    let mut whole = vec![false; model.bones.len()];
    for (bone, _) in &a.targets {
        if let Some(i) = model.bones.iter().position(|b| b == bone) {
            mask[i] = model.parent[i].is_some();
            upper[i] = mask[i] && !hips.contains(&i) && !ancestors(i).iter().any(|b| legs.contains(b));
            whole[i] = true;
        }
    }
    Some(OverlayClip { clip, duration: a.duration, events: game.events(a.event_channel), mask, upper, whole })
}

/// Blend an overlay clip at time `t` onto `pose`, fading in and out over FADE: standing still
/// (`full`) every bone it animates, else its upper body. With `root` too, standing, its root
/// bone as well, the clip's own (its height and its offset over the feet, which the locomotion's
/// root keeps at 0 across: root motion moves the entity instead): a clip laid over the whole
/// body. The weapon pickups' (#293): their clips animate 51-68 bones of the squad's skeletons,
/// the legs and the root among them, where a reload or a use_item animates 36-44 and no root; and
/// in the takes the whole body follows them, bending down to the gun with the feet on the ground
/// (#61 take04 6.6-7.1 s, #52 take04, take11 300.6-301.1 s; how the game's animation player
/// mixes an overlay channel isn't traced). Their root drops 0.42-0.64 m and moves up to 0.3 m
/// across, which keeps one foot planted to the millimetre (Tex's left steps out 0.38 m and back);
/// without it the legs folded under a body left standing, the soles up to 0.64 m off the ground
/// (the clips posed at 17 times each over the idle; with it they stay within 3 cm of it in play,
/// BF_FEET_LOG).
fn apply_overlay(pose: &mut [(Quat, Vec3)], model: &Character, game: &Game, c: &OverlayClip, t: f32, full: bool, root: bool) {
    apply_overlay_blend(pose, model, game, c, t, full, root, (FADE, FADE));
}

/// The weight `apply_overlay_blend` lays an overlay's clip over the body at `t`: faded in over the
/// first `blend.0` seconds, out over the last `blend.1` (0: not at all, the clip whole from its first
/// frame, or played to its end), its last millisecond left to the pose under it. The corpse eater's
/// lift takes the same weight (#210: a body lifted by the clip's own soles under a half-blended pose
/// had its feet through the floor at each of the chain's fades). (#145: a fade-in of 0 used to give
/// the clip's first frame no weight, so a chain's clip that starts at 0, the special use's loop and end
/// clip, stood the body up in its stance for that frame: Tex up off his kneel for a frame at both, run
/// D's 6.73 and 11.80 s.)
fn overlay_weight(c: &OverlayClip, t: f32, blend: (f32, f32)) -> f32 {
    let t = t.min(c.duration - 1e-3);
    let into = if blend.0 > 0.0 { t / blend.0 } else { 1.0 };
    let out = if blend.1 > 0.0 { (c.duration - t) / blend.1 } else { 1.0 };
    into.min(out).clamp(0.0, 1.0)
}

/// `apply_overlay` with the clip blending in over `blend.0` seconds and out over `blend.1` (0: not before
/// its end): a toggle's pose (`Toggling::pose`) takes its MOTION's `transition` in, the `molotov` lunge's
/// 0.1 s, and the Molotov Mutant's, which ends in a death, none out (`SkillKind::pose_blend`, #211);
/// the corpse eater's chain ties its clips together by them (the start from his stance, the stand-up
/// back to it, the loop and the stand-up starting where the clip before ended).
#[allow(clippy::too_many_arguments)]
fn apply_overlay_blend(pose: &mut [(Quat, Vec3)], model: &Character, game: &Game, c: &OverlayClip, t: f32, full: bool, root: bool, blend: (f32, f32)) {
    let k = overlay_weight(c, t, blend);
    let t = t.min(c.duration - 1e-3);
    let over = model.pose(game, c.clip, t, None, 0.0);
    for (b, m) in (match (full, root) { (true, true) => &c.whole, (true, false) => &c.mask, _ => &c.upper }).iter().enumerate() {
        if *m {
            let (q0, t0) = pose[b];
            let q1 = if q0.dot(over[b].0) < 0.0 { -over[b].0 } else { over[b].0 };
            pose[b] = (q0.lerp(q1, k).normalize(), t0.lerp(over[b].1, k));
        }
    }
}

fn spawn_player(
    mut commands: Commands,
    mut player: ResMut<Player>,
    mut squad: ResMut<Squad>,
    mut game: ResMut<GameData>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut bindposes: ResMut<Assets<SkinnedMeshInverseBindposes>>,
) {
    let mut assets = ModelAssets { meshes: &mut meshes, materials: &mut materials, images: &mut images, bindposes: &mut bindposes };
    for p in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
        // (the editor's stand-in has no body: play_editor.rs)
        if p.stand_in || p.loaded.as_ref().is_some_and(|l| l.index == p.character && l.kind == p.kind) {
            continue;
        }
        if let Some(old) = p.loaded.take() {
            commands.entity(old.root).despawn();
        }
        spawn_unit(&mut commands, p, &mut game.0, &mut assets);
    }
    // (the controlled character's first load: BF_TEST_FALL starts it in the air; a BF_TEST_LEVEL
    // switch makes a new Player with sim_time 0, so it drops again on each map)
    if player.sim_time == 0.0 && !player.stand_in {
        test_fall(&mut player);
    }
}

/// One gun of a character's inventory, for weapon slot `slot` (0 the first): its model under the
/// character's `root` (hidden until `weapon_fx` places it), its muzzle flash and light, where it
/// hangs in the hand and the second hand and at each stow hardpoint (`model`'s hardpoints and the
/// gun's), and its stance in that slot for the character type's pickup `mode` (`stance_for`).
/// None when its model doesn't load. `spawn_unit`'s for the starting inventory;
/// play_weapon_pickups.rs's for the gun a pickup puts in a slot (#17). `holsters`: the character's
/// own holster, on the left hip, where its model has no stow hardpoints (the demo's, #409,
/// `Loaded::holsters`), which the gun hangs at in place of them.
#[allow(clippy::too_many_arguments)]
fn build_weapon(commands: &mut Commands, game: &mut Game, assets: &mut ModelAssets, model: &Character, root: Entity, def: WeaponDef, slot: usize,
                mode: i64, holsters: Option<&holster::Holsters>) -> Option<HeldWeapon> {
    let wm = match WeaponModel::load(game, def.archetype) {
        Ok(m) => m,
        Err(e) => {
            warn!("{}: {e}", def.label);
            return None;
        }
    };
    let entity = commands.spawn((Transform::default(), Visibility::Hidden, Name::new(def.label.clone()), ChildOf(root))).id();
    let mut spinners = vec![];
    for part in &wm.parts {
        let pe = commands.spawn((Transform::from_translation(part.offset).with_rotation(part.rotation), Visibility::Inherited, ChildOf(entity))).id();
        spawn_static(commands, game, &part.geosets, assets, pe, true);
        if let Some(axis) = part.spin_axis {
            spinners.push((pe, axis, part.offset));
        }
    }
    let muzzle = wm.hardpoints.get(&def.muzzle()).copied().unwrap_or(Hardpoint { point: Vec3::ZERO, rot: Quat::IDENTITY });
    let fire_dir = muzzle.rot * Vec3::NEG_Z;
    let flash_mesh = assets.meshes.add(Sphere::new(1.0).mesh().ico(2).unwrap());
    let flash_mat = assets.materials.add(StandardMaterial { base_color: Color::srgb(1.0, 0.8, 0.4),
        emissive: LinearRgba::rgb(30.0, 18.0, 5.0), unlit: true, ..default() });
    let flash = commands.spawn((
        Mesh3d(flash_mesh), MeshMaterial3d(flash_mat), NotShadowCaster,
        Transform::from_translation(muzzle.point + fire_dir * 0.07).looking_to(fire_dir, Vec3::Y)
            .with_scale(Vec3::new(0.045, 0.045, 0.11)),
        Visibility::Hidden, ChildOf(entity))).id();
    let light = commands.spawn((
        PointLight { intensity: 0.0, range: 6.0, color: Color::srgb(1.0, 0.75, 0.4), ..default() },
        Transform::from_translation(muzzle.point + fire_dir * 0.1), ChildOf(entity))).id();
    let held_at = |hand: u32| model.hardpoints.get(&hand).zip(wm.hardpoints.get(&weapon::TRIGGER_GRIP))
        .map(|(&(bone, hand), grip)| { let (r, t) = hand.mount(grip); (bone, r, t) });
    let in_hand = held_at(weapon::TRIGGER_HAND);
    // (the demo's own mount of a second gun on a model without a SECOND_HAND: the mirror of the
    // trigger hand's, on the left hand the mirrored arm poses; else its SUPPORT_HAND)
    let grip = wm.hardpoints.get(&weapon::TRIGGER_GRIP).map_or(Vec3::ZERO, |g| g.point);
    let mirrored_mount = || if model.hardpoints.contains_key(&weapon::SECOND_HAND) { None } else {
        in_hand.and_then(|m| mirror_arm::MirrorArm::new(model).and_then(|a| a.mount(m, fire_dir, muzzle.point - grip)))
    };
    let stance = stance_for(mode, def.weapon_type, slot);
    // (the demo's own holsters, one on each hip, of a model without stow hardpoints, #409, #410: the
    // gun's HOLSTER hardpoint on them; else on the model's own)
    let stow = match (holsters, wm.hardpoints.get(&weapon::HOLSTER)) {
        (Some(hips), Some(holster)) => hips.mounts(holster, fire_dir, muzzle.point - grip),
        _ => weapon::STOW.map(|k| model.hardpoints.get(&k).zip(wm.hardpoints.get(&weapon::HOLSTER))
            .map(|(&(bone, stow), h)| { let (r, t) = stow.mount(h); (bone, r, t) })),
    };
    // (the demo's own, #410: with the holsters each gun belongs to a side and a hand, the first slot's
    // the right and the second's the left, in its own hand whether it is the gun in hand or the
    // berserk's second gun)
    let left = holsters.is_some() && slot == 1;
    let (in_hand, second_hand) = match (holsters.is_some(), left) {
        (true, true) => (mirrored_mount(), mirrored_mount()),
        (true, false) => (in_hand, in_hand),
        _ => (in_hand, held_at(weapon::SECOND_HAND).or_else(mirrored_mount).or_else(|| held_at(weapon::SUPPORT_HAND))),
    };
    Some(HeldWeapon {
        stance,
        in_hand,
        second_hand,
        stow,
        shell: wm.hardpoints.get(&def.shots.shell_hardpoint).copied(),
        data_light: game.effect_type_defs.get(&def.shots.muzzle_effect).is_some_and(|t| t.light != 0),
        empty: false,
        foregrip: wm.hardpoints.get(&weapon::FOREGRIP).copied(),
        def, entity, spinners, light, flash, muzzle, fire_dir, grip, left,
    })
}

/// The weapons (`Game::weapons` keys) a character starts with, slot by slot: a character from a
/// placement holds the placement's (an enemy spawned from one, play_enemies.rs, or a squad member
/// started at its spawn, play_triggers.rs `SquadSpawn::dress`), else the test hook's list for its
/// squad name (`Game::character_weapons`: BF_TEST_WEAPON), else its type's. With `chosen`, the map
/// editor's gun choice for it (#629, `enemies::State::gun`, play_gun_choice.rs) goes into its slot
/// on top of that: in place of the slot's gun, or after the last when the slot is past them.
/// `spawn_unit`'s inventory; without `chosen`, what a character's own guns are (the gun list's "the
/// type's own", `gun_choice`).
fn inventory_of(p: &Player, game: &Game, chosen: bool) -> Vec<u32> {
    let ty = game.character_types.get(&p.kind);
    let mut inventory = p.enemy.weapons.clone().or(game.character_weapons.get(p.data_name()).cloned())
        .or(ty.map(|t| t.weapons.clone())).unwrap_or_default();
    if let (true, Some((slot, gun))) = (chosen, p.enemy.gun) {
        if slot < inventory.len() {
            inventory[slot] = gun;
        } else {
            inventory.push(gun);
        }
    }
    inventory
}

/// The slot a new body has in hand (0 the first): the first that holds a gun (FUN_00123fa0: slot 1 when its
/// holder has one, else slot 2), so not the stand-in of an empty slot before it (`HeldWeapon::empty`, #930);
/// the first with no gun in any.
fn first_drawn(weapons: &[HeldWeapon]) -> usize {
    weapons.iter().position(|w| !w.empty).unwrap_or(0)
}

/// Load a character and spawn it with its weapons and clips into `p`: its type's model (#128),
/// and its data from the tables keyed by its type's squad name where they have it (the squad's:
/// a squad deathmatch map's skills), else from its type (a type of its own's, whatever slot it
/// holds: #302).
fn spawn_unit(commands: &mut Commands, p: &mut Player, game: &mut Game, assets: &mut ModelAssets) {
    let name = p.data_name();
    let ty = game.character_types.get(&p.kind).cloned();
    // (its ledge grace by its own type's capsule radius, #870)
    p.ledge_grace = ledge_grace_of(ty.as_ref().map(|t| t.capsule.radius));
    let label = if p.own_type() { game.type_label(p.kind) } else { name.to_string() };
    // (the squad's by type is its model by name: BF_DUMP_TYPES compares the two)
    let mut model = match ty.as_ref().map_or_else(|| Character::load(game, name, 0), |t| Character::load_type(game, t, 0)) {
        Ok(m) => m,
        Err(e) => {
            error!("{label}: {e}");
            return;
        }
    };
    // (the side step missing from the Shadoon's clips, #952)
    if let Some(ms) = ty.as_ref().and_then(|t| game.motion_sets.get(&t.motion_set)) {
        arm_aim::fill_in(&mut model, ms);
    }
    // its left arm as the mirror of its right while a second gun is held (the demo's own, #407,
    // play_mirror_arm.rs): a model without a SECOND_HAND (Tex's has berserk clips of its own) and
    // with the Biped's arm bones
    let mirror_arm = if model.hardpoints.contains_key(&weapon::SECOND_HAND) { None } else { mirror_arm::MirrorArm::new(&model) };
    // its face controller (the game's, made with the character: play_faces.rs)
    faces::spawned(p, &label, &model, game);
    let mut clips = pick_clips(&model, game);
    // its type's MOTION table resolved to its clips; an enemy's gait clips come from it (#129,
    // play_enemies.rs), the squad keeps the clips by name. A bot of a squad type (#936) has the table
    // too, for its drive's walk, run and dodge clips (`enemies::driven`): its brain is given before its
    // body (play_bots.rs `give_squad_brains`), and it keeps the squad's clips for the rest
    let mut motions = enemies::Motions::default();
    if let (true, Some(t)) = (enemies::driven(p), ty.as_ref()) {
        motions = enemies::motions(&model, game, t);
    }
    if let (true, Some(t)) = (p.own_type(), ty.as_ref()) {
        enemies::table_clips(&mut clips, &model, &motions, game, t);
        clips.root_stand_in = root_stand_ins(&model, &clips.slots, clips.special.as_ref());
    }
    // the two hip holsters (one each side, #410) the type that carries the Berserker has on such a
    // model with no stow hardpoints (the demo's own, #409, play_holster.rs), with the arms that reach
    // to them (#410, play_reach.rs)
    let rest = || model.world(&clips.loco.idle.map_or_else(|| model.bind_local(), |c| model.pose(game, c, 0.0, None, 0.0)));
    let holsters = mirror_arm.as_ref().and_then(|arm| holster::Holsters::new(&model, arm, ty.as_ref().and_then(|t| t.skill.as_ref()).map(|s| s.skill_set), rest));
    let reach = holsters.as_ref().and(mirror_arm.as_ref()).and_then(|arm| reach::Arms::new(&model, arm));
    info!("{label} clips: {clips:?}");
    // the head the follow camera pivots on (char+0x48c, measured at spawn: play_camera.rs)
    p.head_height = camera::head_height(&model, game, clips.loco.idle);
    if std::env::var("BF_CAMERA_LOG").is_ok() {
        println!("camera: {label}: head height {:.3} m (its idle's root-height {:?}), the model's bounding sphere {:?} (in its frame)",
                 p.head_height, clips.loco.idle.and_then(|c| model.anims.get(c)).and_then(|a| a.root_height), model.bounds);
        // (the player camera a type of its own gets on this body, #795)
        if p.own_type() {
            let (c, _) = game.player_camera(p.kind, p.head_height);
            println!("camera: {label}: a player's offset-walk {:?} ({})", c.walk, game.camera_fit_words(p.kind));
        }
    }
    let (feet, foot_rest) = find_feet(&model, game, clips.loco.idle);
    let (footstep_type, jump_sound) = game.character_audio.get(name).copied()
        .or(ty.as_ref().map(|t| (t.footstep_type, t.jump_sound))).unwrap_or((-1, 0));
    // what it's made of: its parts' world material (Flint's 24 SYNTHETIC, the rest of the
    // squad's 21 FLESH_HUMAN), FLESH_HUMAN when its collision isn't loaded
    let flesh = ty.as_ref().and_then(|t| game.flesh(t.mesh)).map_or(fx::FLESH, |f| f as i64);
    let root = commands.spawn((Transform::from_translation(p.position), Visibility::default(), Name::new(label.clone()))).id();
    let joints = spawn_model(commands, game, &model, assets, root, true);
    p.layers.clear();
    p.gait = Gait::Idle;
    p.action = Action::None;
    p.height = 0.0;
    p.arm_aim = Default::default();
    let index = p.character;
    let aim_chain = locomotion::aim_chain(&model);
    // pick a surface that has footsteps for this character's footstep type
    let has = |s: &bf_viewer::bf::audio::Surface| s.footsteps.get(&footstep_type).is_some_and(|v| v.iter().any(|&i| game.sounds.has(i)));
    if p.surface >= game.surfaces.len() || !has(&game.surfaces[p.surface]) {
        p.surface = game.surfaces.iter().position(has).unwrap_or(0);
    }
    let foot_range = foot_ranges(&model, game, &clips, feet);

    // weapons: the starting inventory, joined to the hand / back hardpoints
    let model_bones = model.bones.clone();
    let arm_chain: Vec<usize> = match model.hardpoints.get(&weapon::TRIGGER_HAND) {
        Some(&(hand, _)) => {
            let ancestors = |mut b: usize| { let mut v = vec![]; while let Some(p) = model.parent[b] { v.push(p); b = p; } v };
            let (arm, legs) = (ancestors(hand), [ancestors(feet[0]), ancestors(feet[1])].concat());
            aim_chain.iter().copied().filter(|b| arm.contains(b) && !legs.contains(b)).collect()
        }
        None => vec![],
    };
    let mut weapons = vec![];
    let inventory = inventory_of(p, game, true);
    // its type's pickup mode (`limit-weapon` h_fb08d4c6, type+0x15c): how its guns choose their
    // stance (`stance_for`) and, for Tex's, where his stowed gun hangs (`StowPlaces::draw`)
    let mode = ty.as_ref().map_or(0, |t| t.pickup_mode);
    // (and its slots' classes: a one-gun Flint or Hawk who took the other kind of gun holds it in its class's stance in a later
    // zone too, #946, `weapon_pickups::stance_slot`)
    let classes = ty.as_ref().map_or([[-1; 2]; 2], |t| t.slot_classes);
    let last_gun = inventory.iter().rposition(|&w| w != 0);
    for (slot, &w) in inventory.iter().enumerate() {
        // (a carried slot left empty before a gun later: an empty stand-in as `release` leaves,
        // the slot's gun restored by `play_flags.rs` `restore_squad`; held in slot 2 while slot 1
        // is empty)
        if w == 0 {
            let Some(next) = last_gun.filter(|&last| slot < last).and_then(|_| inventory[slot + 1..].iter().copied().find(|&w| w != 0)) else { continue };
            let Some(def) = game.weapons.get(&next).cloned() else { continue };
            let Some(mut held) = build_weapon(commands, game, assets, &model, root, def, slot, mode, holsters.as_ref()) else { continue };
            commands.entity(held.entity).despawn();
            let empty = commands.spawn((Transform::default(), Visibility::Hidden, ChildOf(root))).id();
            (held.entity, held.flash, held.light) = (empty, empty, empty);
            held.spinners.clear();
            (held.in_hand, held.stow, held.second_hand) = (None, [None; 3], None);
            held.empty = true;
            weapons.push(held);
            continue;
        }
        let Some(def) = game.weapons.get(&w).cloned() else { continue };
        let slot = weapon_pickups::stance_slot(mode, classes, def.weapon_type, slot);
        if let Some(held) = build_weapon(commands, game, assets, &model, root, def, slot, mode, holsters.as_ref()) {
            weapons.push(held);
        }
    }
    info!("{label} weapons: {:?}", weapons.iter().map(|w| format!("{} (class {}, stance w{}) held by bone {}", w.def.label, w.def.weapon_type,
        w.stance + 1, w.in_hand.map(|(b, ..)| format!("{:08x}", model_bones[b])).unwrap_or("-".into()))).collect::<Vec<_>>());
    // (a gun in a hand no spine bone carries, the hounds' on the head: standing, its feet turn to the aim all along,
    // `stand_aim_yaw`, #655)
    if arm_chain.is_empty() && weapons.iter().any(|w| w.in_hand.is_some()) {
        info!("{label}: no spine bone carries its trigger hand: standing, its feet turn to its aim (stand_aim_yaw)");
    }
    for (k, set) in clips.slots.iter().enumerate() {
        info!("{label} slot {} clips: carry {:?} / ready {:?}", k + 1, set.carry, set.rp);
    }
    // the first slot in hand: a placement leaves none in hand (FUN_0014dd50: +0x1cc = 0), and the
    // character's activation (vtable +0xa4, FUN_00112ab0: a spawn copy's, FUN_000dfd90) draws one
    // through FUN_00123fa0, the first slot that has a gun (the second without one). A zone's opening
    // script may switch it after (play_script.rs's code 100: CT_TOGGLE_WEAPON, e34's Tex and Flint,
    // e40's Tex, Hawk and Brutus). Test hook: BF_START_WEAPON=1 starts with the second in hand
    p.weapon = std::env::var("BF_START_WEAPON").ok().and_then(|v| v.parse().ok()).unwrap_or(first_drawn(&weapons)).min(weapons.len().saturating_sub(1));
    p.weapon_dirty = true;
    p.holding = true;
    p.switching = None;
    // a new inventory front's stow places, then the draw's check (#297: Tex's stowed gun on his
    // left ramp)
    p.stow = StowPlaces::default();
    p.stow.draw(mode, p.weapon);
    p.second = None;
    // (a new body has no mirrored arm and no hand on its way to the hip yet, #409, #410; its gun in
    // hand is in that gun's own hand, below)
    p.mirror = 0.0;
    p.reach = Default::default();
    p.hand = 0.0;
    p.reloading = None;
    // new weapon objects: their accuracy, tracer counters, burst and casings start afresh
    // (play_shots.rs), as a new gun's do
    p.fire_state = Default::default();
    // a full clip each (the reserve is the squad's: play_ammo.rs)
    p.ammo = weapons.iter().map(|w| [w.def.ammo.max(1), 0]).collect();
    p.regen = vec![ammo::Charge::default(); weapons.len()];
    let switch_clips = switch_clips_of(&model, game, &weapons, holsters.is_some(), clips.loco.idle);
    let reload_clips = ["Sc_w1_reload", "Sc_w2_reload"].map(|n| overlay_clip(&model, game, n, feet));
    let use_clips = ["Sc_w1_use_item", "Sc_w2_use_item"].map(|n| overlay_clip(&model, game, n, feet));
    let face_clips = ["Sc_w1_bring2face", "Sc_w2_bring2face"].map(|n| overlay_clip(&model, game, n, feet));
    let throw_clips = ["Sc_w1_throw_grenade", "Sc_w2_throw_grenade"].map(|n| overlay_clip(&model, game, n, feet));
    // the place overlay: its type's motion set's OMT_PLACE_ITEM_HIGH (35, the OMT_ name table at 0x3bfc88), which
    // an IOU_PLACE_ON_GROUND item's use plays (FUN_00121170): the squad's and most sets' `place_hi`, ms_mutant's
    // (the Supermutant's) `gutter_ball` (#428); a set without one has the squad's name
    let place_clips = place_names(game, ty.as_ref()).map(|n| overlay_clip(&model, game, &n, feet));
    // the alert overlay (#389): its type's motion set's overlay of motion-type 1, OMT_ALERT (FUN_001314c0 sets the
    // type's +0x1a8 bit 1 for a set that has one, 0x1315c1, which GOAL_ALERT_MOTION's start tests)
    let alert_clips = alert_names(game, ty.as_ref()).map(|n| n.and_then(|n| overlay_clip(&model, game, &n, feet)));
    // the skill's toggle overlays, per stance: a prefixed script is Sc_w1_ / Sc_w2_ + script,
    // otherwise the clip's whole name (Tex's bz_start serves both his stances). Looked up where the
    // game's command handler does, in the character's TYPE (0x122500-0x122587 reads type+0x2cc, its
    // motion set's overlays), so a type of its own that has the squad Tex's `ms_tex`, the deathmatch
    // library's Tex h_e00f4e1d and sdm_bf's h_fa6ca831, draws and stows his second gun with
    // Sc_w1_bz_start / _stop as the campaign Tex does. Before, the lookup went by the squad name
    // (`data_name`, "" for a type of its own), so those two Texes, which have had the Berserker since
    // #407, switched it on in the press's frame with no clip. A squad member whose type isn't loaded
    // goes by its name's motion set
    let overlays = match ty.as_ref() {
        Some(t) => game.type_skill_overlays(t),
        None => game.skill_overlays.get(&bf_viewer::bf::hash::h(&format!("ms_{name}"))).cloned().unwrap_or_default(),
    };
    let skill_clips = overlays.map(|o| [0, 1].map(|stance| {
        o.as_ref().and_then(|(script, prefixed)| {
            let clip = if *prefixed { format!("Sc_w{}_{script}", stance + 1) } else { script.clone() };
            overlay_clip(&model, game, &clip, feet)
        })
    }));
    // the clips of its MT_TOGGLE_SPECIAL MOTION (motion type 45), per stance: the motion set's
    // MOTION of that type names its script and prefix as any MOTION's (`Motion::clip`), so the
    // Shaman's `spirit` is `Sc_w1_spirit` / `Sc_w2_spirit` in the model's animation set (Brutus's)
    let pose_clips = [1, 2].map(|stance| {
        let has = |c: u32| model.anims.iter().any(|a| a.name == c);
        ty.as_ref().and_then(|t| game.motion_sets.get(&t.motion_set))
            .and_then(|ms| ms.motions.iter().find(|m| m.motion_type == skills::MT_TOGGLE_SPECIAL))
            .and_then(|m| m.clip(0, false, stance, 0, has))
            .and_then(|n| overlay_clip(&model, game, &n, feet))
    });
    // the corpse eater's chain (#210): its motion set's MT 37 `eat_start`, MT 41 `eat_idle` (the
    // loop) and MT 40 `eat_stop`, each resolved as any MOTION is (`Motion::clip`: its script and
    // prefix, the first stance the model has a clip for)
    let eat_clips = [37, 41, 40].map(|mt| {
        let has = |c: u32| model.anims.iter().any(|a| a.name == c);
        let m = ty.as_ref().and_then(|t| game.motion_sets.get(&t.motion_set)).and_then(|ms| ms.motions.iter().find(|m| m.motion_type == mt));
        [1, 2].into_iter().find_map(|stance| m.and_then(|m| m.clip(0, false, stance, 0, has)).and_then(|n| overlay_clip(&model, game, &n, feet)))
    });
    // the throwing hand: whichever hand moves further between reaching for the grenade and letting go (in
    // the place overlay, between its reach and its let-go, for a type with no throw overlay: the
    // Supermutant's `gutter_ball`, #428)
    let hand_clip = throw_clips[0].as_ref().map(|c| (c, EV_RELEASE)).or(place_clips[0].as_ref().map(|c| (c, EV_PLACED)));
    let throw_hand = hand_clip.and_then(|(c, let_go)| {
        let at = |t: f32| model.world(&model.pose(game, c.clip, t, None, 0.0));
        let (reach, release) = (c.event(EV_REACH).unwrap_or(0.2), c.event(let_go).unwrap_or(c.duration * 0.55));
        let (a, b) = (at(reach), at(release));
        [weapon::TRIGGER_HAND, weapon::SUPPORT_HAND].iter().filter_map(|k| model.hardpoints.get(k))
            .map(|&(bone, hp)| (a[bone].transform_point3(hp.point).distance(b[bone].transform_point3(hp.point)), bone, hp.point))
            .max_by(|x, y| x.0.total_cmp(&y.0)).map(|(_, bone, point)| (bone, point))
    });
    info!("{label} reload {:?} / throw {:?} / place {:?} clips, throwing hand {:?}",
          reload_clips.iter().map(|c| c.as_ref().map(|c| c.duration)).collect::<Vec<_>>(),
          throw_clips.iter().map(|c| c.as_ref().map(|c| c.duration)).collect::<Vec<_>>(),
          place_clips.iter().map(|c| c.as_ref().map(|c| (c.duration, c.event(EV_REACH), c.event(EV_PLACED)))).collect::<Vec<_>>(), throw_hand.map(|h| h.0));
    p.throwing = None;
    // (and no special use or its order's goal, nor a Power Blade swing, #145)
    p.special = None;
    p.special_goal = None;
    p.blade = None;
    // (a new character has no item in use and nothing on its face: the OrgSen's mode 1 is gone, #21)
    p.using = None;
    p.use_face = false;
    p.vision_assist = false;
    // (play_inventory.rs's `stock` fills it again: a respawn starts with the start's grenades)
    p.grenades.clear();
    p.max_health = game.character_hitpoints.get(name).copied().or(ty.as_ref().map(|t| t.hitpoints)).unwrap_or(100.0);
    p.health = p.max_health;
    // (a later zone's carried member: its saved clips, weapon slot, hit points and selection,
    // FUN_00129080; play_flags.rs `restore_squad` set them before the load)
    if let Some(c) = p.carry.take() {
        for (i, slot) in p.ammo.iter_mut().enumerate() {
            if let Some(&clip) = c.clips.get(i) {
                slot[0] = clip.max(0);
            }
        }
        if !p.ammo.is_empty() {
            p.weapon = c.weapon.min(p.ammo.len() - 1);
            p.weapon_dirty = true;
            p.stow.draw(mode, p.weapon);
        }
        p.health = c.health.clamp(1.0, p.max_health);
        p.carry_item = c.item;
        if std::env::var("BF_FLAG_LOG").is_ok() {
            let slot = if p.ammo.is_empty() { 0 } else { p.weapon + 1 };
            println!("flags: {name}'s body from the save: weapon slot {slot}, clips {:?}, hit points {:.0} of {:.0}, selection {:?} (FUN_00129080)",
                     p.ammo.iter().map(|a| a[0]).collect::<Vec<_>>(), p.health, p.max_health, p.carry_item);
        }
    }
    // stamina, full at spawn (0x12f46e), and the skill, off (play_skills.rs): the squad's by name;
    // a type of its own's from its type, the classes it may have (the effect skills' and the ferals'
    // spirits: the Orbital Beam, the Air Strike, the Outcast Shaman's Wrath of Garner, Gunthar Ghent's
    // Cloak ..., and the demo's Kingman class's Berserker, #407: play_effect_skills.rs `own_type_skill`)
    let own_skill = if p.own_type() { effect_skills::own_type_skill(ty.as_ref().and_then(|t| t.skill.as_ref())) } else { None };
    p.skill = skills::Skill::new(game.character_skills.get(name).or(own_skill), &game.combat_skills);
    p.max_stamina = p.skill.data.as_ref().map_or(ty.as_ref().map_or(100.0, |t| t.max_stamina.max(1.0)), |d| d.max_stamina.max(1.0));
    p.stamina = p.max_stamina;
    // (drawn whole: the character's reset, FUN_00110d30 at 0x111c3f, play_char_fade.rs; a Seer killed
    // in his Phase's fade comes back seen)
    p.fade = Default::default();
    p.scope_sounds = game.character_scope_sounds.get(name).copied().unwrap_or((0, 0));
    p.snipe_sound = game.character_snipe_sound.get(name).and_then(|&id| game.sounds.pcm(id).map(|(r, pcm)| (id, pcm.len() as f32 / r as f32)));
    p.kneel_jitter = 1.5 * p.random(1000) as f32 / 1000.0;
    for (to, s) in switch_clips.iter().enumerate() {
        if let Some(s) = s {
            info!("{label} switch to weapon {}: clip {} ({:.2}s), drop {:.2}s, grab {:.2}s", to + 1, s.clip, s.duration, s.drop, s.grab);
        }
    }
    let lift = sole_lift(&model, game, clips.loco.idle);
    let mut crouch_lift = HashMap::new();
    for set in &clips.slots {
        let sides = set.cr_side.map(|c| (c, true));
        for (clip, looping) in [(set.stand2crouch, false), (set.crouch2stand, false), (set.crouch_idle, true), (set.crouch_calm, true), (set.cr_walk, true), (set.cr_back_walk, true)].into_iter().chain(sides) {
            if let Some(c) = clip {
                crouch_lift.entry(c).or_insert_with(|| clip_lift(&model, game, c, looping));
            }
        }
    }
    // the corpse eater's chain's own lifts (#210): the kneel, the loop and the stand-up, each its
    // clip's lowest point over its length (a kneeling body's is its knee; `clip_lift`'s note).
    // `play.rs`'s pose sets it while he feeds; the loop gets its most, as a loop's does
    for (i, c) in eat_clips.iter().enumerate() {
        if let Some(c) = c {
            crouch_lift.entry(c.clip).or_insert_with(|| clip_lift(&model, game, c.clip, i == 1));
        }
    }
    if eat_clips.iter().any(|c| c.is_some()) {
        let span = |c: &OverlayClip| crouch_lift.get(&c.clip).map(|t| (t.iter().copied().fold(f32::MAX, f32::min), t.iter().copied().fold(f32::MIN, f32::max)));
        let lifts: Vec<Option<(f32, f32)>> = eat_clips.iter().map(|c| c.as_ref().and_then(|c| span(c))).collect();
        info!("{label}: the corpse eater's clips' lifts {lifts:?} (his stance's {lift:.3} m)");
    }
    // a special use's clips (#145: Hawk's bypass, Tex's disarm, the low variants' kneel) and their
    // lifts, as the corpse eater's: each its clip's lowest point over its length, the loop's as a loop's
    let special_clips = special_use::clips(&model, game, ty.as_ref(), feet);
    for c in special_clips.iter().flatten() {
        for (i, c) in c.iter().enumerate() {
            if let Some(c) = c {
                crouch_lift.entry(c.clip).or_insert_with(|| clip_lift(&model, game, c.clip, i == 1));
            }
        }
    }
    if special_clips.iter().flatten().flatten().any(|c| c.is_some()) {
        let durations: Vec<Option<f32>> = special_clips.iter().flatten().flatten().map(|c| c.as_ref().map(|c| c.duration)).collect();
        info!("{label}: special use clips (MT 37 w1, w2, MT 38 w1, w2, MT 39 w1, w2: start, loop, end) {durations:?}");
    }
    // the Power Blade's swing (#145): its type's OMT_MELEE_ATTACK_A overlay
    let blade_clips = power_blade::clips(&model, game, ty.as_ref(), feet);
    if blade_clips.clips.iter().any(|c| c.is_some()) {
        info!("{label}: melee overlay clips (w1, w2) {:?}, weapon h_{:08x}, blend {} s", blade_clips.clips.iter().map(|c| c.as_ref().map(|c| c.duration)).collect::<Vec<_>>(),
              blade_clips.weapon, blade_clips.blend);
    }
    p.lift_now = lift;
    info!("{label}: soles {lift:.3} m below the floor, raised by that; flesh {flesh}");
    // test hook: BF_LIFT_LOG=1 (#548) prints, as each character spawns, how high the demo draws its pelvis over its soles in
    // the stance's idle (GROUND's 1.05 m + the lift) beside the game's own number for the pose, the clip's `root-height`
    // (FUN_0023d4f0: where the game puts the root node over the feet), and the same two for each crouch clip (`clip_lift`: the
    // least and the most of its samples; a clip with no root-height of its own says none)
    if std::env::var("BF_LIFT_LOG").is_ok() {
        let rows = |clip: usize| {
            let game_root = model.anims.get(clip).and_then(|a| a.root_height).map_or("none".to_string(), |r| format!("{r:.3}"));
            let own = crouch_lift.get(&clip).map_or(lift, |t| t.iter().copied().fold(f32::MAX, f32::min));
            let most = crouch_lift.get(&clip).map_or(lift, |t| t.iter().copied().fold(f32::MIN, f32::max));
            format!("h_{:08x} root-height {game_root} against the demo's {:.3}..{:.3}", model.anims.get(clip).map_or(0, |a| a.name), -GROUND + own, -GROUND + most)
        };
        let mut crouch: Vec<(&str, usize)> = vec![];
        for set in &clips.slots {
            for (what, clip) in [("stand2crouch", set.stand2crouch), ("crouch_idle", set.crouch_idle), ("crouch2stand", set.crouch2stand), ("cr_walk", set.cr_walk), ("cr_back_walk", set.cr_back_walk)]
                .into_iter().chain(set.cr_side.iter().map(|&c| ("cr_side", c)))
            {
                if let Some(c) = clip.filter(|c| !crouch.iter().any(|&(_, k)| k == *c)) {
                    crouch.push((what, c));
                }
            }
        }
        println!("lift: {label}: stance idle {}; crouch clips: {}", clips.loco.idle.map_or("none".into(), rows),
                 crouch.iter().map(|&(what, c)| format!("{what} {}", rows(c))).collect::<Vec<_>>().join("; "));
    }
    // an enemy's personality, stamina refill and shield (play_enemies.rs)
    enemies::spawned(p, ty.as_ref());
    p.name = label;
    // its AI's sensor: the sight distance and field of view of its type and the placement it came
    // from (#197, play_brain.rs `Sensor`)
    p.sensor.set(ty.as_ref(), p.enemy.ai.as_ref());
    // the gun's raise and the ready pose's blend (#140): its motion set's ready times
    let set = ty.as_ref().and_then(|t| game.motion_sets.get(&t.motion_set));
    let (ready_pc, ready_npc) = set.map_or((READY_FALLBACK, READY_FALLBACK), |s| (s.pc_ready, s.npc_ready));
    let arm_aim = set.and_then(|s| arm_aim::Arm::new(&model, s));
    info!("{}: sight {} m, field of view {} deg; ready times pc {ready_pc:?}, npc {ready_npc:?}", p.name, p.sensor.vision, p.sensor.fov);
    // how it is drawn in a hummer's passenger's seat (#668, play_vehicle_seated.rs): by its motion set's name, its legs and (where it
    // sits in the cab) the animation set its clips come from
    let seated = vehicle_seated::Body::new(&model, game, clips.loco.idle, clips.slots[0].crouch_idle, set.map(|s| s.name), set.map(|s| s.anim_set));
    p.loaded = Some(Loaded { index, kind: p.kind, flesh, root, joints, model, clips, aim_chain, arm_chain, arm_aim, mirror_arm, holsters, reach, feet, lift, weapon_dropped: false, crouch_lift, foot_rest, foot_range, footstep_type, jump_sound,
                                  ready_pc, ready_npc, weapons, switch_clips, reload_clips, use_clips, face_clips, throw_clips, place_clips, alert_clips, throw_hand, skill_clips, pose_clips, eat_clips, special_clips, blade_clips, motions, seated });
    // (Kingman starts with the gun in hand in its own side's hand, and his arms exchanged for a
    // left-side one, with no reach and no ramp: #410)
    if let Some(l) = p.loaded.take() {
        if l.reach.is_some() {
            (p.reach.right.held, p.reach.left.held) = (hand_gun(p, &l, false), hand_gun(p, &l, true));
            p.hand = if l.weapons.get(p.weapon).is_some_and(|w| w.left) { 1.0 } else { 0.0 };
        }
        p.loaded = Some(l);
    }
}

fn read_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut player: ResMut<Player>,
    tools: Res<testtools::Tools>,
    settings: Res<Settings>,
    mut test_look: ResMut<pause_menu::TestLook>,
    mut help_setting: Local<Option<bool>>,
    mut use_key: usables::UseKey,
) {
    // (E held as the use key, a hold the OS's key repeat began left out, #835: read first, every frame, so its key
    // events are read where an early return below skips the rest)
    let use_key_held = use_key.held();
    // the Help Line setting (OPTIONS' Gameplay tab, #510) is H's start state: a map's start takes it
    // (play_testmap.rs `spawn_test_map`, the panel being the test map's) and a change of it sets
    // the panel at once, here (first, so a cutscene's or the autopilot's early return below doesn't
    // hold it back). The first frame only notes it
    let help = settings.help_line;
    if help_setting.replace(help).is_some_and(|was| was != help) {
        player.show_help = help;
    }
    // under a menu (the game's clock stopped, `paused`; the menu takes the frame's presses,
    // play_objectives.rs) or the item list (its pause: the controller's movement, look and item
    // sections are off while it's up, 0x13417b-0x13418c) the controls go to them: no press reaches
    // the character, it stops firing and aiming; the rest held stays as it was (nothing moves
    // meanwhile) and is read again once the menu has closed. (The item keys are play_itembox.rs's)
    // The LOADING cover's hold on the clock isn't a menu: the input is read behind it as it was
    // before the cover (the test hooks' steering, the first turn), so a capture's first frames
    // aren't the character still turning (#311: 7 frames differed, mean luma 11 down to 0).
    if paused_by_other(PAUSE_LOADING) {
        (player.jump_pressed, player.dodge_pressed, player.switch_pressed, player.reload_pressed) = (false, false, false, false);
        (player.item_use, player.next_surface, player.fire, player.aim) = (false, false, false, false);
        // (the map editor's freeze alone, #192, is no menu to take the presses: the mouse's capture
        // isn't a control, so Escape frees it and a click takes it again, as in a cutscene below)
        if editor_freeze::on() && !paused_by_other(PAUSE_EDITOR) {
            mouse_capture(&mut windows, &keys, &mouse, player.sim_time);
        }
        return;
    }
    // a cutscene has the world (its cutscene bit), a script holds the character, or it isn't in
    // the world yet (play_script.rs, #222): no press reaches it, nor the test hooks' input (take03:
    // the stick, A and START pushed through the opening moved nothing); a script's walk moves it
    if script::blocks_input(&player) {
        // (the mouse's capture isn't a control: Escape frees it here too, #256, and a click
        // takes it again by the same rule as in play; no pause menu opens here, the cutscene bit
        // is set, #40)
        let captured = mouse_capture(&mut windows, &keys, &mouse, player.sim_time);
        script::held_step(&mut player);
        // (#679) the player in a hummer's passenger's seat looks, aims, fires, switches and reloads from it, the rest still off
        // (play_vehicle_gunners.rs `read`)
        if vehicle_gunners::gunner(&player) {
            let px = std::mem::take(&mut test_look.0);
            vehicle_gunners::read(&mut player, &keys, &mouse, &motion, captured, &settings, px, &tools);
        }
        return;
    }
    // (1-4, the d-pad, are play_squad_menu.rs's: a tap hands control to that squad member, after
    // their name shows, see squad_control; held 0.25 s they select the member for the Squad
    // Command menu, #319)
    // (the AI's target is the AI's: whoever is controlled aims at the crosshair)
    (player.ai_target, player.ai_held) = (None, None);
    player.next_surface = keys.just_pressed(KeyCode::KeyM);
    // test hook: BF_TEST_USE=<s>[,<hold s>][;<s>[,<hold s>]...] holds use (E) from each time for its
    // hold, a second without one (the takes of #262: a 0.2 s tap, then a 1.2 s hold; three holds)
    player.use_held = std::env::var("BF_TEST_USE").ok().is_some_and(|v| {
        v.split(';').filter_map(|e| {
            let mut it = e.split(',').map(|x| x.trim().parse::<f32>().ok());
            Some((it.next()??, it.next().flatten().unwrap_or(1.0)))
        }).any(|(at, hold)| player.sim_time >= at && player.sim_time - at < hold)
    });
    // test hook: BF_TEST_SELECT=<character>[,<s>] picks that member at 1 s (or s): control
    // passes SELECT_TIME later. Also under BF_TEST_GOTO's autopilot
    if let Some(v) = std::env::var("BF_TEST_SELECT").ok() {
        let mut it = v.split(',').map(|x| x.trim());
        let c = it.next().and_then(|x| x.parse::<usize>().ok());
        let at = it.next().and_then(|x| x.parse::<f32>().ok()).unwrap_or(1.0);
        if let Some(c) = c {
            if player.sim_time > at && player.select.is_none() && c != player.character && !player.test_selected {
                player.select = Some((c, SELECT_TIME));
                player.test_selected = true;
            }
        }
    }
    if autopilot(&mut player) {
        // (the scope's test hooks; the autopilot's aim with a gun that has a scope is its first
        // level)
        scope_input(&mut player, false);
        return;
    }
    let (was_captured, captured) = mouse_capture(&mut windows, &keys, &mouse, player.sim_time);
    let mut mv = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) { mv.y += 1.0; }
    if keys.pressed(KeyCode::KeyS) { mv.y -= 1.0; }
    if keys.pressed(KeyCode::KeyD) { mv.x += 1.0; }
    if keys.pressed(KeyCode::KeyA) { mv.x -= 1.0; }
    // (finer in the scope: the turn is divided by the zoom)
    // (BF_TEST_PAUSE's `look`: mouse movement down, as the mouse's own)
    // (the radians a pixel: 0.004 times the Mouse Sensitivity setting, which OPTIONS' Gameplay tab
    // sets, #510: read every frame, so a change acts at the next mouse move)
    let test_px = std::mem::take(&mut test_look.0);
    let turn = settings.mouse_turn();
    let look = if captured { motion.delta * turn / player.zoom.max(1.0) } else { Vec2::ZERO } + Vec2::new(0.0, test_px * turn / player.zoom.max(1.0));
    let sprint = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let walk = keys.pressed(KeyCode::ControlLeft);
    // right mouse: with a gun whose scope has levels it's the scope button (`press_scope`: in,
    // up a level for Flint's skill, out), applied with the aim below; with any other, aim while
    // held
    let zoomable = scope_levels(&player) > 0;
    // (the right press that takes the mouse back counts at once: it scopes, as it aims below;
    // only the left click's shot is dropped). Not in the test tools' free camera: there the
    // character takes no input (`testtools::gate_input`) and the right button is the camera tool's
    // (a click that recaptures a freed mouse included), so it must not step the gun's scope
    let scope_pressed = zoomable && captured && tools.freecam.is_none() && mouse.just_pressed(MouseButton::Right);
    let aim = !zoomable && mouse.pressed(MouseButton::Right);
    let jump = keys.just_pressed(KeyCode::Space);
    let dodge = keys.just_pressed(KeyCode::KeyC);
    // the click that captures the mouse doesn't fire
    let fire = was_captured && mouse.pressed(MouseButton::Left);
    let switch = keys.just_pressed(KeyCode::KeyQ);
    let reload = keys.just_pressed(KeyCode::KeyR);
    // (E's hold, not one the OS's key repeat began: the Move To cursor's accept held on is no use, #835)
    let use_key = use_key_held || player.use_held;
    // (the item box's keys, Tab, G and B, are play_itembox.rs's: the game's B, LT and Black, which
    // the player controller's item section reads)
    if keys.just_pressed(KeyCode::KeyH) {
        player.show_help = !player.show_help;
    }
    // Z: crouch (kneel standing, crouch walk on the move) or stand; jumping, dodging or
    // sprinting stands up. The press is lost while the character isn't free to act: the player
    // controller sends the crouch command (VB 11 -> CT_TOGGLE_CROUCH) only if FUN_00117210 says so
    // at 0x134df6, whose last word is the skill's +0x14 (`skills::lets_act`: the Wrath of Garner on,
    // Flint's targeting), so it is the key that is gated, and a crouch already asked for is left
    // to the skill's own start (`start_pose`, the `special` motions: #208)
    if keys.just_pressed(KeyCode::KeyZ) && skills::lets_act(&player) {
        player.crouch_wanted = !player.crouch_wanted;
    }
    if jump || dodge || sprint {
        player.crouch_wanted = false;
    }
    player.move_input = if mv.length() > 1.0 { mv.normalize() } else { mv };
    player.sprint = sprint;
    player.walk = walk;
    // test hook: BF_TEST_AIM=1 holds aim (with a scope, its first level: `scope_input`)
    player.aim = aim || std::env::var("BF_TEST_AIM").is_ok();
    scope_input(&mut player, scope_pressed);
    // in the scope one can still move, slowly: a walk, no sprint
    if player.scope > 0.5 {
        player.sprint = false;
        player.walk = true;
    }
    player.jump_pressed = jump;
    player.dodge_pressed = dodge;
    player.fire = fire;
    player.switch_pressed = switch;
    player.reload_pressed = reload;
    player.use_held = use_key;
    // the mouse turns the aim, which the follow camera's view is (the game's right stick; no
    // zoom wheel: the boom is each character's own, play_camera.rs), the pitch held to +-60 degrees
    // (FUN_0011e7c0; further down in the first-person body view, `camera::pitch_limits`, #465)
    // (AIMING: INVERTED turns the vertical look the other way, the profile's option in force, #744: the
    // settings screen's GAMEPLAY choice, #510, PROFILE OPTIONS and the profile chosen; the pause menu's own
    // AIMING row, #40, went with #760)
    player.cam_yaw -= look.x;
    let (down, up) = camera::pitch_limits(&player);
    let aim = pause_menu::AimInvert(settings.profile.aim_invert);
    player.cam_pitch = pause_menu::pitched(player.cam_pitch, look.y, aim).clamp(down, up);
    // (BF_PAUSE_LOG's look line: the pitch, AIMING and the factors, the mouse's as the view just
    // turned by it and the pad's look factor the Look Sensitivity slider gives, which nothing turns
    // by until #154)
    if test_px != 0.0 && std::env::var("BF_PAUSE_LOG").is_ok() {
        println!("t {:.2}: look {test_px} px down: pitch {:.3}, AIMING {}, mouse x{} ({turn:.5} rad a pixel), pad look x{:.2}", player.sim_time, player.cam_pitch,
                 if aim.0 { "INVERTED" } else { "STANDARD" }, settings.mouse_sensitivity, settings.pad_look());
    }
}

/// The mouse's capture, the demo's own (the game has no mouse): a left or right click captures it
/// (never under BF_BACKGROUND, play_background.rs, whose mouse events are dropped too), Escape
/// frees it (in play that Escape opens the pause menu, which frees the mouse itself and captures
/// it again as it closes, play_pause_menu.rs, #40; here it is the press that opens it, read in the
/// frame before the game's clock is held, and the free mouse of a cutscene, where no menu
/// opens, and of a test session), and a lost window focus does until it is back (play_focus.rs). The right button
/// takes it back too, so aiming after Escape or an alt-tab needs no click first (the product
/// owner's report, 2026-11-01). The menus that use the buttons for themselves (the Squad Command
/// menu and its Move To cursor) have taken their presses before this reads them
/// (play_squad_menu.rs `read_buttons`), the editor has its own (play_editor.rs).
/// Read in play and while the controls are off (a cutscene, a script's hold, out of the world:
/// #256), not under a menu. Returns whether it was captured before this frame and is now. With
/// BF_SCRIPT_LOG=1 Escape's press is logged (under BF_BACKGROUND, where the mouse is never
/// captured, the only sign the key was read).
fn mouse_capture(windows: &mut Query<&mut Window, With<PrimaryWindow>>, keys: &ButtonInput<KeyCode>,
                 mouse: &ButtonInput<MouseButton>, t: f32) -> (bool, bool) {
    let Ok(mut win) = windows.single_mut() else { return (false, false) };
    let was = win.cursor_options.grab_mode != CursorGrabMode::None;
    if (mouse.just_pressed(MouseButton::Left) || mouse.just_pressed(MouseButton::Right)) && !background::on() {
        win.cursor_options.grab_mode = CursorGrabMode::Locked;
        win.cursor_options.visible = false;
    }
    if keys.just_pressed(KeyCode::Escape) {
        win.cursor_options.grab_mode = CursorGrabMode::None;
        win.cursor_options.visible = true;
        if std::env::var("BF_SCRIPT_LOG").is_ok() {
            println!("t {t:.2}: Escape: the mouse freed (it was {})", if was { "captured" } else { "free" });
        }
    }
    (was, win.cursor_options.grab_mode != CursorGrabMode::None)
}

/// BF_AUTOPILOT's grenade: the use button held over these sim times (s), a 0.5 s charge.
const AUTOPILOT_THROW: std::ops::Range<f32> = 29.0..29.5;

/// BF_AUTOPILOT=1: scripted input for automated captures. Returns true while it is driving.
fn autopilot(player: &mut Player) -> bool {
    // test hook: BF_TEST_GOTO=x,z,x2,z2 - start at (x, z) and run toward (x2, z2), the camera
    // behind (also starts there; see main); x2,z2 = x,z stands still; a 5th value is the start
    // height (the floor below it). BF_TEST_FIRE=1 (or 2: the second weapon) fires as well.
    if let Some(g) = test_goto() {
        let to = Vec2::new(g[2] - player.position.x, g[3] - player.position.z);
        // (BF_CAMERA_PITCH: another pitch, e.g. to fire down at something; with the turn a scope's
        // re-aim has given the aim, which the mouse would keep: play_camera.rs `Rig::hook_turn`)
        let turn = player.rig.hook_turn;
        // (BF_TEST_GOTO_LOOK_UNTIL=<s> (#265): turn the camera toward the goal only until that time
        // and leave it after, so a hand-over's cut, which lands behind the new character along its
        // facing, isn't turned away a frame later: the new character then runs along its facing
        // (the stick is the camera's), not toward the goal)
        let looking = std::env::var("BF_TEST_GOTO_LOOK_UNTIL").ok().and_then(|v| v.parse::<f32>().ok()).map_or(true, |t| player.sim_time <= t);
        if looking {
            player.cam_yaw = (-to.x).atan2(-to.y) + turn.x;
        }
        let pitch: f32 = std::env::var("BF_CAMERA_PITCH").ok().and_then(|v| v.parse().ok()).unwrap_or(-0.2);
        let (down, up) = camera::pitch_limits(player);
        player.cam_pitch = (pitch + turn.y).clamp(down, up);
        player.aim = std::env::var("BF_TEST_AIM").is_ok();
        // a goal on the start itself: stand there (and look down -z)
        let stay = g[0] == g[2] && g[1] == g[3];
        if stay && looking {
            player.cam_yaw = turn.x;
        }
        // (BF_TEST_GO_AT=<s>: set off at that time instead of after 1 s, as #35 take08's dash at
        // 4.0 s after standing; play_vengar.rs)
        let go_at = std::env::var("BF_TEST_GO_AT").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(1.0);
        player.move_input = if player.sim_time > go_at && to.length() > 0.8 && !stay { Vec2::new(0.0, 1.0) } else { Vec2::ZERO };
        // BF_TEST_STRAFE=<x>[,<y>]: move that way instead (camera-relative: -1,0 left, 1,0
        // right, 1,-1 back right), from 1 s on; the camera keeps facing the goal
        if let Some(v) = std::env::var("BF_TEST_STRAFE").ok().map(|v| v.split(',').filter_map(|x| x.trim().parse::<f32>().ok()).collect::<Vec<f32>>()) {
            if player.sim_time > 1.0 && !v.is_empty() {
                player.move_input = Vec2::new(v[0], v.get(1).copied().unwrap_or(0.0)).normalize_or_zero();
            }
        }
        // BF_TEST_STOP_AT=<s> (#172): let go of the stick from that time on, to see a move
        // stop (an aimed side step into the standing ready pose)
        if std::env::var("BF_TEST_STOP_AT").ok().and_then(|v| v.parse::<f32>().ok()).is_some_and(|at| player.sim_time >= at) {
            player.move_input = Vec2::ZERO;
        }
        // BF_TEST_FIRE=1: aim and fire (after a second); =2 with the second weapon; =hip fires
        // without aiming (no scope on a gun that zooms)
        if let Ok(w) = std::env::var("BF_TEST_FIRE") {
            player.aim = player.sim_time > 0.8 && w != "hip";
            player.fire = player.sim_time > 1.0;
            player.switch_pressed = w == "2" && (0.3..0.4).contains(&player.sim_time);
        }
        // BF_TEST_AIM_FOR=<from>,<to> (#172): aim from the first time until the second (the
        // gun raised, then let go), to see the raise and the lower; with BF_TEST_GOTO only
        if let Some(v) = std::env::var("BF_TEST_AIM_FOR").ok().map(|v| v.split(',').filter_map(|x| x.trim().parse::<f32>().ok()).collect::<Vec<f32>>()) {
            if let [from, to] = v[..] {
                player.aim = player.sim_time >= from && player.sim_time < to;
            }
        }
        // BF_TEST_SPRINT=<s>: sprint (the game's dash) toward the goal from that time on
        player.sprint = std::env::var("BF_TEST_SPRINT").ok().and_then(|v| v.parse::<f32>().ok()).is_some_and(|at| player.sim_time >= at);
        // BF_TEST_WALK=1: walk toward it (Ctrl), as #146's takes' half-stick (motion 47, 2.15 m/s;
        // play_liquids.rs)
        player.walk = std::env::var("BF_TEST_WALK").is_ok();
        // BF_TEST_CROUCH=<s>: crouch from that time on (the crouch key held, so as Z's press it
        // asks nothing while the character isn't free to act, `skills::lets_act`, #208: it takes
        // up again at the skill's end)
        if let Some(at) = std::env::var("BF_TEST_CROUCH").ok().and_then(|v| v.parse::<f32>().ok()) {
            if skills::lets_act(player) {
                player.crouch_wanted = player.sim_time >= at;
            }
        }
        // (#285) BF_TEST_DODGE=<s>[,<s>...]: the dodge pressed at those times (to the side the move
        // goes, or to the right standing: `step_player`); BF_TEST_DIVE=<s>: a dive at that time
        // toward the goal, as from a grenade landing behind (`Player::dive_from`). Each once, on
        // the frame its time falls in (the capture's fixed step, as BF_AUTOPILOT's presses)
        let (t, was) = (player.sim_time, player.sim_time - capture_step());
        let due = |key: &str| std::env::var(key).ok().is_some_and(|v| v.split(',').filter_map(|x| x.trim().parse::<f32>().ok()).any(|s| was < s && t >= s));
        player.dodge_pressed = due("BF_TEST_DODGE");
        // (#270) BF_TEST_JUMP=<s>[,<s>...]: the jump pressed at those times (standing: the crouch,
        // then the launch; on the move: the launch at once), as #126 take07's A presses
        player.jump_pressed = due("BF_TEST_JUMP");
        if due("BF_TEST_DIVE") {
            let away = Vec3::new(g[2] - player.position.x, 0.0, g[3] - player.position.z).normalize_or(Vec3::NEG_Z);
            player.dive_from = Some(player.position - away);
        }
        // (BF_TEST_THROW, the grenade button held, and BF_TEST_NEXT_GRENADE, Tab taps, are the item
        // controls' hooks: play_itembox.rs `item_input`)
        return true;
    }
    if std::env::var("BF_AUTOPILOT").is_err() {
        return false;
    }
    let t = player.sim_time;
    let (mv, sprint, aim) = match t {
        t if t < 1.5 => (Vec2::ZERO, false, false),
        t if t < 4.0 => (Vec2::new(0.0, 1.0), false, false),       // run
        t if t < 6.0 => (Vec2::new(0.8, 0.6), false, false),       // turn
        t if t < 7.5 => (Vec2::new(-0.6, 0.8), true, false),       // sprint
        t if t < 9.0 => (Vec2::ZERO, false, false),                // stop
        t if t < 11.0 => (Vec2::new(1.0, 0.0), false, true),       // aimed: run right, torso to camera
        t if t < 12.5 => (Vec2::new(0.0, -1.0), false, true),      // aimed backpedal
        t if t < 13.5 => (Vec2::new(-1.0, 0.0), false, false),     // dodge left (pressed at 13.0)
        t if t < 15.8 => (Vec2::ZERO, false, false),               // standing jump at 14.6
        t if t < 19.5 => (Vec2::new(0.0, 1.0), false, false),     // running jump at 17.0
        t if t < 21.5 => (Vec2::ZERO, false, true),                // aim and fire standing
        t if t < 23.6 => (Vec2::ZERO, false, false),               // switch weapon at 21.8 (standing)
        t if t < 26.2 => (Vec2::new(0.0, 1.0), false, false),     // fire from the hip while running; switch back at 25.5
        _ => (Vec2::ZERO, false, false),
    };
    player.move_input = mv;
    player.sprint = sprint;
    player.walk = false;
    player.aim = aim;
    let was = t - capture_step();
    let at = |s: f32| was < s && t >= s;
    player.dodge_pressed = at(13.0);
    player.jump_pressed = at(14.6) || at(17.0);
    player.fire = (19.8..21.5).contains(&t) || (23.8..25.4).contains(&t);
    // BF_AUTOPILOT_SPIN=<rad/s>: during the standing fire, look down and turn the camera
    if let Some(spin) = std::env::var("BF_AUTOPILOT_SPIN").ok().and_then(|s| s.parse::<f32>().ok()) {
        if (19.5..21.5).contains(&t) {
            player.cam_pitch = -1.0;
            player.cam_yaw = wrap_angle(player.cam_yaw + spin / 15.0);
        }
    }
    player.switch_pressed = at(21.8) || at(25.5);
    player.reload_pressed = at(26.5);
    // (the throw at AUTOPILOT_THROW: the item controls' input, play_itembox.rs)
    if at(31.0) {
        player.select = Some((1, SELECT_TIME));                // hand over to Flint
    }
    true
}

/// The heading a character standing without aiming settles to by itself (`step_player`): an AI
/// one's `face_yaw` (a squadmate the leader's way, a cautious pause's sweep, an enemy where its
/// motion left it, `ai_fire`'s target). None for the one a player controls (#294): its heading
/// turns only by the stick's move and turn request or the aim, and with the stick no longer than
/// 0.1 ([0x3a4ff0], `moving`'s) FUN_001195c0 makes none (0x119854-0x119863, on to 0x119efb), so
/// it keeps its heading. A script's walk (play_script.rs `held_step`), a warp (play_triggers.rs
/// `warp`) and a hit reaction's end (play_enemies.rs) leave a `face_yaw` on the controlled
/// character too, which nothing cleared but a hand-over: it turned back to that heading at
/// TURN_RATE x 0.35 whenever it stood still (e34's opening walk, the tutorial's warps of Tex:
/// trigger_warp_tex_patrol, trigger_warp_tex_to_vsquad).
fn settle_heading(p: &Player) -> Option<f32> {
    p.face_yaw.filter(|_| !p.controlled)
}

/// The view `step_player`'s gait picks an AI walker's motion against and turns its standing body to (#363):
/// FUN_00019ed0's view as the stick's walks turn it this frame (play_avoid.rs `view_turn`: the squad's, a brain
/// follower's and a following NPC's `squad_ai`, a 105's of a squad type). None for the one a player controls,
/// and for a view a brain goal's walk turned (`View::driven`, #444): that walk picks its motion and turns its body
/// by its drive (play_goals.rs `walk`, play_enemies.rs `steer`), and its stands keep their body. Keyed on whose
/// walk turned the view, not on the character's type: an own-type character the squad's follow walks (a level
/// character following, #364's test map NPC, #302's squad member of another type) keeps #363's pick.
fn stick_view(p: &Player) -> Option<avoid::View> {
    if p.controlled {
        return None;
    }
    p.router.avoid.view.filter(|v| v.turned && !v.driven)
}

/// Whether the held gun's yaw (`Player::muzzle_off`, which `step_player` turns the body against the aim by) is read in the stance's
/// pose, before the overlays, and not in the drawn one: in the first-person body view (#465), and in every view through a weapon
/// switch (#931). A switch's clip takes the gun to the back and brings the other one round, and the standing body turned after it,
/// once round on itself at every switch (Hawk 372 degrees, Tex 319, the player's aimed Tex 542 to and fro: `BF_GAIT_LOG`,
/// `BF_HEADING_LOG`). The game's body keeps its facing and the clip moves the upper body alone (the player's switches,
/// todo/51-confed-lzr-23 take02 22.0-27.5 s and todo/49-bower-20 take02 24.1-28.4 s): it turns to the view (FUN_00119fa0), by no
/// gun's yaw, which is Reloaded's own way to put the gun on the crosshair. The other overlays keep the drawn pose outside the view: a
/// reload sways the aimed body by the same path (with a Minigun the player's Tex up to 33 degrees off, a standing bot up to 70).
fn yaw_from_stance(p: &Player) -> bool {
    p.fp_body.is_some() || p.switching.is_some()
}

/// Where the feet face while standing and aiming: toward the camera heading (less the held gun's
/// yaw) until the gun is up, then wherever the gun is actually aimed. Looking down, the crosshair
/// lands near the character and the gun's direction drifts from the camera heading as the view
/// turns; the spine keeps only a small share (AIM_SPINE_YAW) and the feet turn for the rest.
///
/// `spine`: a spine bone carries the gun's hand (`Loaded::arm_chain` not empty). A body with none
/// (the hounds': their TRIGGER_HAND hardpoint is the head bone, and the spine under it carries the
/// front legs too) has no residual for the feet to take up once the gun is up, so its feet keep
/// turning to the camera heading: the game's standing body follows its view (FUN_00119fa0, for an
/// AI at the type's turn rate outside a 10-degree dead zone; here at TURN_RATE, as the rise's turn
/// is). Before #655 such a body stopped turning once the gun was up, about 70 degrees into the
/// turn: e13's Fire Hounds stood off their target and never fired.
///
/// Through a weapon switch (#931, `yaw_from_stance`) they face the camera heading from its first frame on: the aim takes a few frames
/// to go down, and its residual is measured in the drawn pose, where the clip has the gun already (Tex's feet jerked 21 degrees after
/// it and back). Not in the first-person body view, whose turn is its own.
fn stand_aim_yaw(p: &Player, camera_goal: f32, spine: bool) -> f32 {
    let switching = p.switching.is_some() && p.fp_body.is_none();
    if p.aim_weight < 0.5 || switching || !spine {
        return wrap_angle(camera_goal);
    }
    let excess = p.aim_residual - p.aim_residual.clamp(-AIM_SPINE_YAW, AIM_SPINE_YAW);
    wrap_angle(p.yaw + excess)
}

fn wrap_angle(a: f32) -> f32 {
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

/// A shot's damage roll on a body: its gun's Damage min..max (`Shot::damage`; the shot also
/// carries the gun's damage-type, for the target's factor, play_damage.rs `vulnerability`, and its
/// ammo type, for the hit's effects), 8-10 for a gun without one. Each shot's own gun's: Tex's
/// berserk fires two at once.
fn shot_rolls(shot: &Shot) -> (f32, f32) {
    if shot.damage[1] > 0.0 { (shot.damage[0], shot.damage[1]) } else { (8.0, 10.0) }
}

/// The AI's shots on their way to a body (see `update_player`): `member` is the unit hit, 0 the
/// player, then the squad's order (the test map's NPC tool clears them when it removes one).
#[derive(Resource, Default)]
struct AiHits(Vec<PendingHit>);

/// A shot of an AI character's landing on `u` (`AiHits`, and a bolt's hit, play_bolts.rs): the
/// victim's step and damage-type factor taken as it lands (play_damage.rs), the hurt and its blood
/// where the shot meets them (`h.local` from their feet), the record's damage for the struck
/// material's hit effect (play_fx.rs `flesh_sp`), and a level character hit by another side knows
/// its shooter (play_brain.rs; a friend's hit posts no EVT_DAMAGED_NO_ENEMIES, 0x3e8fc).
fn land_ai_shot(u: &mut Player, h: &PendingHit, game: &Game, difficulty: &damage::Difficulty, now: f32) {
    let at = u.position + h.local;
    let mut hit = h.hit;
    let amount = hit.land(u, game, difficulty, now);
    let bled = u.blood.len();
    let alive = !u.dead;
    hurt(u, game, amount, chatter::Cause::hit(&hit), Vec3::new(h.dir.x, 0.0, h.dir.z).normalize_or(Vec3::Z) * 4.0 + Vec3::Y * 1.5, at, h.ammo);
    // (a kill's own shoves on the body: the CBT_DEAD handler's, play_ragdoll.rs `death_shoves`)
    if alive && u.dead {
        ragdoll::death_shoves(u, hit.bone().into(), at, h.dir, amount, hit.damage_type, hit.push);
    }
    if let Some(b) = u.blood.get_mut(bled) {
        b.record = Some(hit.record());
    }
    if let Some(by) = h.hit.by.filter(|_| h.hit.friendly >= 1.0 && !vehicles::safe_inside(u)) {
        brain::attacked(u, by, true);
    }
}

/// A shot of the controlled character's landing on squad member (or NPC) `m`
/// (`Player::pending_hits`, and a bolt's hit, play_bolts.rs): as `land_ai_shot` (a squadmate's
/// hurt line the friendly fire one, e2d9fb13, by FUN_00125ad0's table: play_chatter.rs); the test
/// map's instant kill makes one hit enough (a stamina shield's share too). A member that survives
/// it sidesteps by its command mode's personality (EVT_DAMAGED_BY_PC -> GOAL_DODGE: `hurt`'s
/// play_squad_hit.rs).
fn land_player_shot(m: &mut Player, h: &PendingHit, game: &Game, difficulty: &damage::Difficulty, now: f32, instant_kill: bool) {
    let at = m.position + h.local;
    let mut hit = h.hit;
    let amount = hit.land(m, game, difficulty, now);
    let amount = if instant_kill { enemies::lethal(m).max(amount) } else { amount };
    let bled = m.blood.len();
    let alive = !m.dead;
    hurt(m, game, amount, chatter::Cause::hit(&hit), Vec3::new(h.dir.x, 0.0, h.dir.z).normalize_or(Vec3::Z) * 4.0 + Vec3::Y * 1.5, at, h.ammo);
    // (a kill's own shoves on the body: the CBT_DEAD handler's, play_ragdoll.rs `death_shoves`)
    if alive && m.dead {
        ragdoll::death_shoves(m, hit.bone().into(), at, h.dir, amount, hit.damage_type, hit.push);
    }
    if let Some(b) = m.blood.get_mut(bled) {
        b.record = Some(hit.record());
    }
    if let Some(by) = h.hit.by.filter(|_| h.hit.friendly >= 1.0) {
        brain::attacked(m, by, true);
    }
}

#[allow(clippy::too_many_arguments)]
fn update_player(time: Res<Time>, mut player: ResMut<Player>, mut squad: ResMut<Squad>, game: Res<GameData>,
                 mut transforms: Query<&mut Transform>, (mut heading, mut seals): (Local<Option<f32>>, Local<u32>),
                 (mut saw, mut pairs, reserve): (Local<HashMap<Who, bool>>, ResMut<pair_table::PairTable>, Res<ammo::Reserve>),
                 test: Option<Res<testmap::TestMap>>,
                 kits: Option<Res<grenade::GrenadeKits>>, mut mines: ResMut<sentry::MineTargets>, mut ai_hits: ResMut<AiHits>,
                 difficulty: Res<damage::Difficulty>, reticle: Res<reticle::Reticle>, map: Res<MapLevel>, mut nav: ResMut<nav::Nav>,
                 turret_list: Res<turret_contacts::TurretList>) {
    let dt = frame_dt(&time);
    // (#388) BF_TEST_ALARM's calls for help, posted before the characters step (play_alarm.rs)
    alarm::test_hook(&player, &mut squad.0);
    // (#387) BF_TEST_HEARING's and BF_TEST_VISION's sensor values (play_hearing.rs)
    hearing::test_hooks(&mut squad.0);
    // (#453) BF_TEST_REACH's gun reach (play_hide.rs)
    hide::test_hooks(&mut squad.0);
    // (#547) BF_TEST_MUZZLE_CUT's muzzle lines cut (play_brain.rs)
    brain::test_hooks(&mut squad.0);
    // (#329) BF_TEST_SQUAD_HP's hit points, set with no hit (play_heal.rs)
    heal::test_hooks(&mut player, &mut squad.0);
    // (#419) the bio build-up's fall (FUN_00125210, from the character update at 0x11cf11)
    let bio_log = std::env::var("BF_BIO_LOG").is_ok();
    bio::tick(&mut player, dt, bio_log);
    for m in squad.0.iter_mut() {
        bio::tick(m, dt, bio_log);
    }
    let kits: &[grenade::GrenadeKit] = kits.as_ref().map_or(&[], |k| &k.0);
    // the controlled character's guns aim at the crosshair's lock (play_reticle.rs, last
    // frame's); the AI's at its own target
    player.lock_aim = reticle.aim;
    // the squad's heading: the leader's facing, smoothed (the members face it standing still)
    let h = heading.get_or_insert(player.yaw);
    *h = wrap_angle(*h + wrap_angle(player.yaw - *h) * (1.0 - (-1.5 * dt).exp()));
    let heading = *h;
    // a player sees for the controlled character, so its sensor knows no one (#197: it starts
    // afresh under the AI when control passes on); its ready times are the pc ones, the rest's
    // the npc ones (#140)
    player.sensor.clear();
    player.controlled = true;
    // (its brain's steering doesn't run under a player: when the AI takes it back it starts afresh,
    // from a stand, its view its facing; play_avoid.rs, #363. The demo's: the game's AI would find
    // the player's last stick in char+0x5e8; a script's 105 walk is the exception: its brain is on for the
    // script, so its steering runs and keeps its state across frames, #337)
    if player.script_walk.is_empty() {
        player.router.avoid = avoid::Avoid::default();
    }
    for m in squad.0.iter_mut() {
        m.controlled = false;
    }
    // (its brain idles under a player: the events posted to it go nowhere, #318)
    player.command.events = 0;
    // (#329: its off update ticks the brain's timers: the low-health poll's runs down, play_heal.rs)
    heal::off_update(&mut player, dt);
    // take the loaded character out so the step can borrow it and mutate the player freely (one
    // out of the world yet, `Player::absent`, steps too: its step runs the game's clock, and no
    // input reaches it, play_script.rs `blocks_input`). One lying limp, thrown out of a hummer that
    // rolled over (#668, play_vehicle_seated.rs), doesn't: its ragdoll has the body (the bodies'
    // loop below), and its clock runs on
    if vehicle_seated::lying(&player) {
        player.sim_time += dt;
    } else if !player.dead {
        if let Some(l) = player.loaded.take() {
            // (#337) a script's 105 walk: the route walk the AI update gives a brain in mode 7, its move set
            // before the step (`read_input` zeroed the controls: play_script.rs `held_step`)
            if !player.script_walk.is_empty() {
                let walkers = routes::mates(&player, &squad.0);
                script_walk::step(&mut player, nav.graph.as_mut(), &walkers, dt);
            }
            // (#679) in a hummer's passenger's seat its trigger is held off while its gun's line meets the hummer or another body in it
            // (play_vehicle_gunners.rs `gate`)
            vehicle_gunners::gate(&mut player, reticle.point);
            step_player(&mut player, &l, &game.0, kits, dt, &mut transforms);
            move_log(&player, &l, dt);
            player.loaded = Some(l);
            // (#387) its movement noise: the brain's off-update for the character a player drives
            // (0x1a30a -> FUN_0001aeb0), by the motion this step gave it (play_hearing.rs)
            hearing::movement(&mut player, dt);
        }
    }
    // who can see whom (the squad AI and the test map's NPCs fire only at a hostile in sight)
    let sight = sight_list(std::iter::once(&*player).chain(squad.0.iter()), Some(&game.0));
    let sight_log = std::env::var("BF_SIGHT_LOG").is_ok();
    // (the log's clock: the controlled character's, as the skills' log uses)
    let clock = player.sim_time;
    // the level's patrol points, for the brains' patrols (#227, play_brain.rs)
    let patrols = map.0.as_ref().map_or(&[][..], |l| &l.patrols[..]);
    // a follower's slot comes after the squad's own members' (play_brain.rs: its cautious look's
    // phase). A joined member (#265) is counted as a follower, once, as it was before it joined
    let mut follower = squad.0.iter().filter(|m| m.in_squad() && !m.joined).count();
    // (#335) the own world points (FUN_0014f860, kept by the character update) of the controlled
    // character and of the AI squad and its followers, and the friends the AI update's route
    // round one in the way looks through (FUN_00041870, play_routes.rs)
    if let Some(g) = nav.graph.as_ref() {
        routes::keep_point(&mut player, g, dt);
        for m in squad.0.iter_mut().filter(|m| routes::walks_routes(m)) {
            routes::keep_point(m, g, dt);
        }
    }
    let mates = routes::mates(&player, &squad.0);
    // (#331) the follow's leaders, each character as one at the frame's start, and the squad as
    // its state 4 looks through it (play_follow.rs; a member's leader is its formation's, set by
    // `follow::sync` before this system: the controlled character, the first of the list for its
    // third entry)
    let leads: Vec<follow::Lead> = std::iter::once(&*player).chain(squad.0.iter()).map(follow::Lead::of).collect();
    // (#384) the same characters as the cover goals' threat score reads them (play_cover.rs:
    // FUN_0004a3a0's gun, accuracy and target), their hips the sight list's (#244); each brain's
    // target brought up to its pick by its sense step in the loop below (#868: `brain::sense`,
    // `cover::retarget`)
    let mut profiles = cover::profiles(&player, &squad.0, &game.0, difficulty.n, &sight);
    let follow_mates = follow::mates(&player, &squad.0);
    // each one's target this frame, for the squad's broadcast (play_brain.rs `broadcast`): the
    // controlled character's the nearest hostile it sees
    let mut held = vec![(0, (!player.dead).then(|| nearest_hostile(&player, 0, &sight)).flatten().map(|(i, _)| sight[i].who))];
    let frozen = editor_freeze::on();
    // (#928) the world's pair table's pass on its 30 Hz ticks, before the brains, as the world update runs it
    // (FUN_00057a30 at 0xd9b37) ahead of the characters' AI: the deathmatch bots' rays and muzzle lines are its
    // entries' bits (play_pair_table.rs; it holds nothing on a map with no bot, and stands with the editor's freeze)
    if !frozen {
        let units: Vec<&Player> = std::iter::once(&*player).chain(squad.0.iter()).collect();
        pairs.run(&units, &sight, dt, clock);
    }
    // (#855) the friends this step's squad deathmatch throws have told so far, for the brains stepped after the
    // throwers (play_throw.rs `step_told`)
    let mut throws_told = vec![];
    for (slot, m) in squad.0.iter_mut().enumerate() {
        // (#192) the map editor's freeze: no character's AI runs while the world stands (no sight, goal or aim, and none of
        // their random draws, which ran on at dt 0 and left an NPC with no target a different run of numbers after it), so
        // the world goes on from where it stood; a body in the world is only posed where it is, at dt 0, so one placed or
        // moved meanwhile shows in its pose (play_editor_freeze.rs)
        if frozen {
            if !m.dead && !m.absent && !vehicle_seated::lying(m) {
                if let Some(l) = m.loaded.take() {
                    step_player(m, &l, &game.0, kits, dt, &mut transforms);
                    m.loaded = Some(l);
                }
            }
            continue;
        }
        // (the crosshair's lock is the controlled character's alone: one handed over drops it)
        m.lock_aim = None;
        // (#471) set below where no goal of the demo's AI runs on it: a hit's dodge isn't asked of it then
        m.held_in_place = false;
        // (its brain's speed record: the follow sets it again below, any other goal leaves it 1.0;
        // what the last frame left in char+0x720 is the feelers', #344)
        m.router.avoid.factor = m.speed_boost;
        m.speed_boost = 1.0;
        if m.dead {
            // (#384: a brain stopped by death lets its cover point go, play_cover.rs `dead`)
            cover::dead(m, nav.graph.as_mut());
            // (#453: GOAL_HIDE's end lets its point go too)
            hide::dead(m, nav.graph.as_mut());
            // (#914: a deathmatch bot's close-in ends, logged, its route stopped, play_bot_close.rs `dead`)
            bot_close::dead(m, nav.graph.as_mut());
            // (#329: the set dead cuts a medkit's use, play_heal.rs `dead`)
            heal::dead(m);
            continue;
        }
        // one out of the world yet, waiting for its spawn-trigger (#222): no AI and no step, its
        // clock kept with the game's (control may pass to it once it's come)
        if m.absent {
            m.sim_time += dt;
            continue;
        }
        // (#668) lying limp, thrown out of a hummer that rolled over (play_vehicle_seated.rs): no AI and no step, its ragdoll has the
        // body (the bodies' loop below), its clock kept with the game's; held in place, so no dodge or dive is asked of it meanwhile
        // (play_squad_hit.rs `hit`, play_vehicle_ai.rs `reacts`: the review of #668)
        if vehicle_seated::lying(m) {
            (m.held_in_place, m.dodge_request) = (true, None);
            m.sim_time += dt;
            continue;
        }
        // (its sensor, play_brain.rs: its sight distance, field of view and contacts, #197; a
        // level character's brain keeps its target among them, the rest fire at the nearest seen)
        // (`toward`: with nothing to fire at, where a brainless AI turns to, a contact's last place)
        // (#868) a brain's sense step puts its pick in its profile at once (`brain::sense`, play_cover.rs `retarget`), so the
        // brains after it in this loop read it in their threat scores and those before it have read the old, as the game's
        // brains run one after another (FUN_000d9770 calls each one's AI update at 0xd97b5, the pick inside it, FUN_000377b0
        // at 0x37833; FUN_0004a3a0 reads the target as it stands, FUN_00049ca0). This loop's order is Reloaded's own, the
        // squad list's (a deathmatch's bots by slot): the game's list is in the order its brains were set up (FUN_000de540
        // puts each at the end), not traced for these characters. A brainless character's profile has no target to bring up
        let (seen, toward) = if m.brain.is_some() { (brain::sense(m, slot + 1, &sight, &mut profiles, &game.0, &pairs, dt), None) } else { brain::glance(m, slot + 1, &sight, dt, clock) };
        // (#540) the sense step's turret pass after its sight scan (FUN_00044480 -> FUN_00044030): a hostile turret within
        // 50 m whose ray is clear is a contact, allows combat and posts EVT_TURRET (play_turret_contacts.rs; the list is the
        // turrets' schedule's, the last frame's)
        turret_contacts::sense(m, &turret_list, dt);
        let target = seen.map(|(i, _)| sight[i].hips);
        held.push((slot + 1, if m.brain.is_some() { brain::target(m) } else { seen.map(|(i, _)| sight[i].who) }));
        // BF_SIGHT_LOG: an AI character finding or losing its target
        if sight_log && saw.insert(m.who(), seen.is_some()).is_none_or(|was| was != seen.is_some()) {
            let reach = m.sensor.reach(ai_range(m));
            let what = match seen {
                Some((i, d)) => format!("sees unit {i} at {d:.1} m (its visibility {:.2}, reach {reach:.1} x it, x1.15 a contact; field of view {} deg)",
                                        sight[i].visibility, m.sensor.fov),
                None => format!("sees no hostile in its gun's reach {:.1} (sight {reach:.1} x their visibility, x1.15 a contact)", ai_range(m)),
            };
            println!("t={clock:.2} {}: {what}", unit_name(m));
        }
        // no target while the character's skill says hold fire: the AI's attack check
        // FUN_00024f80 refuses at 0x2507a while the attacker's skill's +0x108 is true, a stealthed
        // Hawk's (0x13d3f0), before it raises the gun (0x2509c)
        let target = target.filter(|_| !skills::holds_fire(m));
        // the attack check's next refusal, reason 4 (FUN_00024f80 at 0x250a1, after the gun is
        // raised): the muzzle corridor to the target is blocked, so it turns to it and holds fire
        // (play_brain.rs `fire_gate`, #244); a scripted goal whose update runs no attack check raises no
        // gun (an ai-trigger's IDLE, INVESTIGATE ...: play_ai_triggers.rs `Stack::checks_no_attack`,
        // #655), the target filtered all the same for a goal that takes over if it pops this step; the
        // stuck handling's ATTACK_GUARD over such a record runs the check (play_goals.rs `stuck_guarding`)
        let raise = goals::stuck_guarding(m) || !m.goals.script.checks_no_attack();
        let (at, on) = (target, m.ai_target.or(m.ai_held).is_some());
        let (target, toward) = brain::fire_gate(m, seen, target, toward, &sight, raise);
        // (#923) the target a blocked line took from a gun that was on one: the gun stays there (`brain::gun_stays`, below)
        let refused = at.filter(|_| on && raise && target.is_none());
        // (#318) an AI squad member's command mode (play_orders.rs): the events posted to it through
        // its mode's personality (a grant of combat), its grant's clock; and without allow_combat
        // the attack check refuses (FUN_00024f80 at 0x250c5): it turns to the target, gun up, and
        // holds fire
        if m.in_squad() && m.brain.is_none() {
            // (#329) the medkit heal (play_heal.rs): the low-health poll, the hook that uses an armed medkit and
            // EVT_HEALTH_LOW's draw, in the AI update's order, before the other events; the squad's store is the
            // controlled character's. A script's hold runs no goal machine, so no draw (the brain's mode 7)
            heal::frame(m, &mut player, &game.0, dt, !(m.held || !m.script_walk.is_empty()));
            orders::update(m, &game.0, dt, clock);
            // (#471) its DODGE cooldown, as the brain's timer list ticks it, and (#569) the burst gate's pause, which the AI
            // update counts down every frame whatever the goal, its end starting the fire timer again (FUN_000126f0 at
            // 0x1b258): play_vary.rs `ai_step`, as the brains run it. Not through a script's hold with no walk: a 119's
            // hold (FUN_00129470: char+0x834 bit 0 without bit 1) switches the brain off (FUN_00129530), so no AI update
            // runs; a 105's walk (bits 0 and 1, FUN_001294a0) keeps it on, in mode 7, and the update runs (#569's review)
            // Reloaded's `held` is wider than a 119's hold (a script naming but not holding a character, a 119 with v0/v1,
            // the stand after a 105's arrival), where the game's brain stays on: those wait here too, until #517.
            if !(m.held && m.script_walk.is_empty()) {
                vary::ai_step(m, &game.0, &unit_name(m), dt);
            }
        } else if m.joined {
            // (#643) a joined member's command beside its level brain: the same events and grant clock (its grant runs out
            // as the four's do, FUN_0001afe0 at 0x1b1f7-0x1b235 for any squad brain, brain+0x3c4 bit 8). Its heal and its
            // dodge cooldown aren't the four's: play_heal.rs and play_squad_hit.rs run for the brainless members only
            orders::update(m, &game.0, dt, clock);
        }
        let (target, toward) = orders::gate(m, target, toward);
        // (BF_TEST_TARGET's squadmate stands still in the line of fire; play_sentry.rs's test
        // hooks hold theirs where they put them; the test map's NPCs have their own; a cutscene's
        // hold or walk has its own too, play_script.rs; a level character's its brain,
        // play_brain.rs)
        let place = follower;
        if m.brain.as_ref().is_some_and(|b| b.follows()) || follow::npc_follows(m, &player) {
            follower += 1;
        }
        // (#335) the AI update's route steps before its goal (FUN_0001afe0, 0x1b17f-0x1b18b: the
        // route round a friend in its way, the catch-up to its own point, the stuck handling), for
        // whatever goal walks the route (none for one in a hummer's seat, #561)
        let free = !(m.held || !m.script_walk.is_empty() || vehicle_riders::aboard(m))
            && (m.brain.is_some() || ((slot != 0 || std::env::var("BF_TEST_TARGET").is_err()) && !m.test_hold));
        // (#931) the squad's weapon poll (FUN_0001a910, the AI update at 0x1b179, before the route steps), a 105's walk among
        // them, whose brain stays on (play_gun_poll.rs)
        if free || !m.script_walk.is_empty() {
            gun_poll::frame(m, &sight, &game.0, &reserve, dt);
        }
        // (#344) before them, with a level's points or not: the pace ramp (FUN_00058670 at
        // 0x1b119), the avoidance's timers (brain+0x924, 0x1b2d7; the speed record's, FUN_00048270)
        // and the characters near it for the push (play_avoid.rs)
        if free && routes::walks_routes(m) {
            routes::pace_ramp(m, dt);
            m.router.avoid.tick(dt);
            m.router.avoid.near = routes::near(m, &mates);
        }
        if let (true, true, Some(g)) = (free, routes::walks_routes(m), nav.graph.as_mut()) {
            // (#678: for a mate on its way to a door of the player's hummer, with the points under the hull avoided, so the stuck
            // handling's detour and re-route don't send it under; play_vehicle_boarding.rs `kept_off_hull`)
            vehicle_boarding::kept_off_hull(m, g, |m, g| routes::ai_update(m, &mates, g, dt));
        }
        // (its follow's leader: the formation's, else the controlled character, `leads[0]`)
        let lead = m.follow.leader.and_then(|w| leads.iter().find(|l| l.who == w)).unwrap_or(&leads[0]);
        if vehicle_riders::aboard(m) {
            // (#561, play_vehicle_riders.rs) in the player's hummer: the driver at the wheel after a hand-over to a rider, or a rider
            // in its seat. No goal of the AI runs on it, nothing moves or turns it (a rider's seat is where play_vehicle_riders.rs
            // `seat` puts it after the drive), a dodge asked of it is never played, and its follow is let go (its route dropped and its
            // cover point given up: the follow starts again from its hold once it is out). The demo's own. A rider drawn in its seat
            // fires at what it sees along a clear line from its gun (#679, play_vehicle_gunners.rs `think`); the driver doesn't
            (m.held_in_place, m.dodge_request) = (true, None);
            m.router.avoid.stand();
            follow::let_go(m, nav.graph.as_mut());
            brain::held(m);
            // (#569: its burst gate's pause counts on as the AI update's does; the four's ran above, a joined member's brain
            // and a test map NPC run no `think` aboard)
            if !(m.in_squad() && m.brain.is_none()) {
                vary::ai_step(m, &game.0, &unit_name(m), dt);
            }
            vehicle_gunners::think(m, slot + 1, &sight, target, toward, &game.0, dt);
        } else if m.held || !m.script_walk.is_empty() {
            // (a script moves it, not its steering: no view of its own, #363; nor does a dodge asked of one whose
            // dodge is played wait for the release, #471: an enemy's or an NPC's request is as main left it)
            if squad_hit::plays_dodge(m) {
                (m.held_in_place, m.dodge_request) = (true, None);
            }
            // (#337: a 105's walk is the AI update's route walk, whose steering and drive go on from frame to
            // frame, play_script_walk.rs; a hold with no walk stands)
            if m.script_walk.is_empty() {
                m.router.avoid.stand();
                brain::held(m);
            } else if !(m.in_squad() && m.brain.is_none()) {
                // (#569's review: the walk's AI update, mode 7, ticks the burst gate's pause as every update does,
                // FUN_000126f0 at 0x1b258, for a brain or an NPC too; the four's ran above)
                vary::ai_step(m, &game.0, &unit_name(m), dt);
            }
            script::held_step(m);
            script_walk::step(m, nav.graph.as_mut(), &mates, dt);
        } else if m.brain.is_some() {
            // (a deathmatch bot's own difficulty in the match's place, #809: `think` takes the n for the
            // accuracy alone, FUN_00024ae0)
            let accuracy_n = m.bot_difficulty.unwrap_or(difficulty.n);
            throw::step_told(m, &mut throws_told, |m| {
                brain::think(m, &player, lead, &follow_mates, place, heading, dt, target, patrols, &game.0, accuracy_n, nav.graph.as_mut(), &leads, &profiles, kits);
            });
            // (#265: a joined member's brain drives the body by `testtools::npc_ai` in the goals that aren't the follow's, and that
            // takes the character's NPC state, which the brain makes where it finds none: the member goes on being one of the squad)
            if m.joined {
                m.npc = None;
            }
        } else if follow::npc_follows(m, &player) {
            // (#364) a test map NPC set to follow a friend: the squad's own FOLLOW goal, the code a
            // squad member runs (`orders::think` in the mode the NPC starts in, FOLLOW), after the
            // controlled character (`lead`: the formation never lists it); it fires at a hostile
            // it sees only if it's set to fight, as a standing NPC does (`npc_ai`); a dummy answers
            // no EVT_TURRET either (#619, play_orders.rs `turret_personality`)
            let fights = m.npc.is_some_and(|n| n.fight);
            // (#569: the burst gate's pause, every frame, as the four's: play_vary.rs `ai_step`; `orders::think` asks the gate
            // by the squad's stand-in)
            vary::ai_step(m, &game.0, &unit_name(m), dt);
            orders::think(m, &player, lead, &follow_mates, place, heading, dt, target.filter(|_| fights), toward.filter(|_| fights), &game.0, nav.graph.as_mut());
        } else if m.npc.is_some() {
            // (an NPC that followed and doesn't now stands where it is: `follow::let_go`; one of a type of its own
            // that never followed keeps the routes its fight plans from frame to frame, a squad type's are
            // let go every frame as before, #854)
            follow::let_go_followed(m, nav.graph.as_mut());
            // (#336) one set to fight closes in on its enemy as the attack goals' approach does
            // (play_goals.rs `npc_fight`), holding fire meanwhile; else it stands and fires; a hostile
            // turret's EVT_TURRET goal runs for it as for a brain (#619). (#569's review: a dummy, one not set to fight,
            // asks the burst gate nothing, as it fires at nothing, `npc_ai`)
            let fights = m.npc.is_some_and(|n| n.fight);
            match goals::npc_fight(m, &game.0, &leads, nav.graph.as_mut(), target.is_some(), dt) {
                goals::NpcMove::Walks => {
                    testtools::npc_ai(m, None, None);
                    // (not while a skill's motion holds it: a body that follows the gun's aim turns with the
                    // pose's arms, the GOAL_ATTACK_MOLOTOV lunge's and the pound's, #374)
                    m.aim = !skills::holds_still(m);
                }
                // (ATTACK_FALLBACK, #383: it fires at what it sees as it backs away; #569: its attack check asks the burst
                // gate, whose timer branch fires, the update holding the fire timer at 1 s and the pause stopped,
                // play_vary.rs `falling_back`; FUN_00024950)
                goals::NpcMove::Falls => {
                    let ask = vary::Ask::goal(m.goals.fallback.walk.map_or(fallback::GOAL_ATTACK_FALLBACK, |w| w.goal));
                    let (fire, _) = vary::gated(m, &game.0, ask, target.filter(|_| fights), dt, &unit_name(m));
                    testtools::npc_ai(m, fire, None);
                    m.aim = true;
                }
                // (ATTACK_VARY's moves, #385: it fires as it goes while its fire timer runs, the
                // target within the attack check's angle of its look, play_vary.rs)
                goals::NpcMove::WalksFiring(w) => {
                    let at = target.filter(|t| w.fire && vary::within(w.look, m.position, *t, w.angle));
                    testtools::npc_ai(m, at, None);
                    m.aim = true;
                }
                // (#569: a goal that stands asks the burst gate with its id, FUN_00024950: GOAL_ATTACK, ATTACK_GUARD and
                // GUARD_CROUCH fire always within 60 m, the stuck handling's ATTACK_GUARD too; a target it refuses is turned
                // to, not fired at; play_vary.rs `gated`)
                goals::NpcMove::Stands => {
                    let stands = if goals::stuck_guarding(m) { goals::GOAL_ATTACK_GUARD } else { m.goals.attack.unwrap_or(0) };
                    let (fire, refused) = vary::gated(m, &game.0, vary::Ask::goal(stands), target.filter(|_| fights), dt, &unit_name(m));
                    testtools::npc_ai(m, fire, refused.or(toward));
                }
                // (ATTACK_VARY's stand, crouch and dodges, #385: its fire held through a pause, its
                // crouch asked, a dodge played unless a hit reaction plays)
                goals::NpcMove::Frame(f) => {
                    testtools::npc_ai(m, target.filter(|_| f.fire), toward);
                    m.aim = true;
                    m.crouch_wanted = f.crouch;
                    if let Some(mt) = f.dodge.filter(|_| !enemies::reacting(m)) {
                        enemies::drive(m, mt, None, true);
                    }
                }
                // (#619: EVT_TURRET's GOAL_ATTACK_GUARD on a hostile turret, play_turret_contacts.rs: it stands turned to the
                // turret and fires at its middle when the attack check passes, not at what the glance sees; a dodge a goal
                // over it asks is played unless a hit reaction plays, as ATTACK_VARY's is)
                goals::NpcMove::Turret { fire, aim, dodge } => {
                    testtools::npc_ai(m, fire, None);
                    m.aim = aim;
                    if let Some(mt) = dodge.filter(|_| !enemies::reacting(m)) {
                        enemies::drive(m, mt, None, true);
                    }
                }
            }
        } else if (slot != 0 || std::env::var("BF_TEST_TARGET").is_err()) && !m.test_hold {
            // (its goal by its command mode: the follow, GUARD's hold, MOVE_OUT's walk)
            orders::think(m, &player, lead, &follow_mates, slot, heading, dt, target, toward, &game.0, nav.graph.as_mut());
        } else {
            // (held where it is by a test hook: a Toggle Ability goal's command still goes, as
            // BF_TEST_HOSTILE's stealthed Hawk needs, #333; no view of its own, #363)
            (m.held_in_place, m.dodge_request) = (true, None);
            m.router.avoid.stand();
            orders::toggle_goal(m);
        }
        m.ai_held = brain::gun_stays(m, refused);
        let Some(l) = m.loaded.take() else { continue };
        step_player(m, &l, &game.0, kits, dt, &mut transforms);
        gait_log(m);
        // (only the player's grenades and an AI thrower's are launched: play_grenade.rs `launch_grenades`)
        m.thrown.retain(|t| t.team.is_some());
        m.loaded = Some(l);
        // (#387) its movement noise (the AI update's FUN_0001aeb0 at 0x1b199), by the motion this step gave
        // it; not while a script holds it, its brain off (play_hearing.rs)
        if !m.held && m.script_walk.is_empty() {
            hearing::movement(m, dt);
        }
    }
    // the squad tells each other of its targets (FUN_00045090, after the sense step)
    brain::broadcast(&mut player, &mut squad.0, &held, &sight, dt, clock);
    // (#318) a squad member's rounds fired this frame: EVT_SQUAD_MATE_FIRING to the others near it
    // (FUN_00045530), its own grant of combat renewed (play_orders.rs); and one a hostile brain has
    // as its target gets EVT_SQUAD_IMA_TARGET (its EVT_ENEMY_SEEN case, play_brain.rs)
    orders::mate_firing(&mut player, &mut squad.0, &game.0);
    brain::tell_targets(&mut player, &mut squad.0);
    // friendly fire: the player's shots this frame stop at the first teammate in their way
    let (shooter, team) = (player.who(), player.team);
    // (made by the player's slot: the controlled character's, not the map editor's stand-in's; #214)
    let by_slot = player.controlled && !player.stand_in;
    let now = player.sim_time;
    // the squadmates' shots stop at a Sentry on their line (play_sentry.rs: 1 hitpoint), going
    // off when the shot lands (`Shot::delay`, handed over as the distance at 1 m/s). (A bolt finds
    // what it hits as it flies, play_bolts.rs: here and below its hits aren't looked for)
    for m in squad.0.iter_mut() {
        for shot in m.shots.iter_mut().filter(|s| !s.swept()) {
            if let Some((e, t)) = mines.first_on(shot.origin, shot.dir, shot.dist) {
                shot.dist = t;
                shot.hit = true;
                mines.strike(e, shot.delay(t), 1.0, now);
            }
        }
    }
    let mut shots = std::mem::take(&mut player.shots);
    // (fired from a hummer's passenger's seat, it strikes no one in the hummer: #679, play_vehicle_gunners.rs `spares`)
    let spared = vehicle_gunners::spares(Some(shooter));
    for shot in shots.iter_mut() {
        // a Sentry on the line stops the shot, unless a teammate is in the way before it
        let mine = if shot.swept() { None } else { mines.first_on(shot.origin, shot.dir, shot.dist) };
        if let Some((_, t)) = mine {
            shot.dist = t;
            shot.hit = true;
        }
        let hit = if shot.swept() { None } else {
            squad.0.iter().enumerate().filter(|(_, m)| !m.dead && !m.absent && !spared(m))
                .filter_map(|(i, m)| ray_body(shot.origin, shot.dir, m, shot.dist).map(|t| (i, t)))
                .min_by(|a, b| a.1.total_cmp(&b.1))
        };
        if let Some((i, t)) = hit {
            shot.dist = t;
            shot.hit = false;
            shot.body = true;
            // it lands when the shot gets there (`Shot::delay`): a roll x the shooter's skill's
            // factor (Flint's doubled and scoped rolls) and its power-ups' (BRUTE's x2) x the
            // falloff over the range (play_shots.rs) x the hit part struck, x0.7 on the own side
            // (play_damage.rs)
            let (lo, hi) = shot_rolls(shot);
            let factor = skills::roll_factor(&mut player);
            let power = powerups::roll_factor(&player);
            let m = &mut squad.0[i];
            // the stats' shots-hit: the character the player's ray meets first, alive and not the
            // shooter, a friend too, at its trace before the hit lands (FUN_00230860, 0x230c2b-0x230caf;
            // #214, play_stats.rs)
            if by_slot {
                stats::hit(stats::Shooter::Character(shooter), m.who(), "FUN_00230860 ray, 0x230c2b", now);
            }
            let roll = lo + (hi - lo) * m.random(1000) as f32 / 1000.0;
            let bone = damage::struck_bone(m, &game.0, shot.origin, shot.dir, t);
            let hit = damage::Hit::new(roll, "roll", shot.damage_type).skill(factor).power(power).by(shooter, team, m).falloff(shot.falloff_at(t))
                .struck(m, &game.0, bone).push(game.0.weapons.get(&shot.weapon).map_or(0.0, |w| w.push)).from_slot(by_slot);
            let local = shot.origin + shot.dir * t - m.position;
            player.pending_hits.push(PendingHit { delay: shot.delay(t), member: i, hit, dir: shot.dir, local, ammo: shot.ammo });
        } else if let Some((e, t)) = mine {
            mines.strike(e, shot.delay(t), 1.0, now);
        }
        // shot at: the others it passes close to may sidestep (see SHOT_AT_RADIUS)
        for (j, m) in squad.0.iter_mut().enumerate() {
            if m.dead || hit.is_some_and(|(i, _)| i == j) {
                continue;
            }
            let chest = m.position + Vec3::Y * (GROUND + m.height + 1.0);
            let t = (chest - shot.origin).dot(shot.dir).clamp(0.0, shot.dist);
            if (shot.origin + shot.dir * t).distance(chest) >= SHOT_AT_RADIUS {
                continue;
            }
            // (a level character shot at by another side knows its shooter if it knows no enemy:
            // EVT_SHOT_AT_NO_ENEMIES, play_brain.rs; two No Allegiance players are of no one side,
            // #852: `damage::same_side`)
            if !damage::same_side(m.team, team) {
                brain::attacked(m, shooter, false);
            }
            // (under the game's one DODGE cooldown, play_squad_hit.rs `shot_at`, #471's review)
            if squad_hit::shot_at(m, SHOT_AT_DODGE_ODDS).is_some() {
                if std::env::var("BF_AI_LOG").is_ok() {
                    println!("t={:.2} {} shot at: dodges", m.sim_time, unit_name(m));
                }
            }
        }
    }
    player.shots = shots;
    // the AI's shots (the squad's and the test map's NPCs', only ever fired at a hostile in
    // sight: none in the main game) stop at the first body on their line but the shooter's own,
    // anyone's - a teammate in the way takes it - and land when the shot gets there. The body
    // parked in the player's hummer isn't on any line: it is in the hummer, whose hull the shot
    // meets (#558, play_vehicle_ai.rs)
    for k in 0..squad.0.len() {
        if squad.0[k].shots.is_empty() {
            continue;
        }
        let mut shots = std::mem::take(&mut squad.0[k].shots);
        // (one fired from a hummer's passenger's seat strikes no one in the hummer: #679, play_vehicle_gunners.rs `spares`)
        let spared = vehicle_gunners::spares(Some(squad.0[k].who()));
        for shot in shots.iter_mut() {
            let ((lo, hi), ammo, damage_type) = (shot_rolls(shot), shot.ammo, shot.damage_type);
            let hit = if shot.swept() { None } else {
                std::iter::once(&*player).chain(squad.0.iter()).enumerate()
                    .filter(|&(i, u)| i != k + 1 && !u.dead && !u.absent && !vehicles::parks(u) && !spared(u))
                    .filter_map(|(i, u)| ray_body(shot.origin, shot.dir, u, shot.dist).map(|t| (i, t, u.character, u.position)))
                    .min_by(|a, b| a.1.total_cmp(&b.1))
            };
            if let Some((i, t, _, at)) = hit {
                shot.dist = t;
                shot.hit = false;
                shot.body = true;
                // a roll x the shooter's skill's factor and its power-ups' x the falloff x the hit
                // part struck, x0.7 on the own side (play_damage.rs)
                let roll = lo + (hi - lo) * squad.0[k].random(1000) as f32 / 1000.0;
                let factor = skills::roll_factor(&mut squad.0[k]);
                let power = powerups::roll_factor(&squad.0[k]);
                let (shooter, team) = (squad.0[k].who(), squad.0[k].team);
                // (a deathmatch bot's shots-hit for the results' Accuracy, as the player's ray counts, #217)
                results::hit(shooter);
                let victim = if i == 0 { &*player } else { &squad.0[i - 1] };
                let bone = damage::struck_bone(victim, &game.0, shot.origin, shot.dir, t);
                let hit = damage::Hit::new(roll, "roll", damage_type).skill(factor).power(power).by(shooter, team, victim).falloff(shot.falloff_at(t))
                    .struck(victim, &game.0, bone).push(game.0.weapons.get(&shot.weapon).map_or(0.0, |w| w.push));
                let local = shot.origin + shot.dir * t - at;
                if std::env::var("BF_COMBAT_LOG").is_ok() {
                    let name = |u: &Player| format!("{}{}", unit_name(u), u.npc.map_or(String::new(), |n| format!(" (NPC {})", n.id)));
                    println!("{} shoots {} ({t:.1} m)", name(&squad.0[k]), name(victim));
                }
                ai_hits.0.push(PendingHit { delay: shot.delay(t), member: i, hit, dir: shot.dir, local, ammo });
            }
            // a level character of another side the shot passes close to knows its shooter if it
            // knows no enemy, as with the player's shots (EVT_SHOT_AT_NO_ENEMIES, play_brain.rs); a
            // squad member's AI gets EVT_SHOT_AT (#318: its mode's personality may grant combat)
            let (by, by_team, struck) = (squad.0[k].who(), squad.0[k].team, hit.map(|h| h.0));
            for (j, m) in squad.0.iter_mut().enumerate() {
                if j == k || struck == Some(j + 1) || m.dead || (m.brain.is_none() && !m.in_squad()) || damage::same_side(m.team, by_team) {
                    continue;
                }
                let chest = m.position + Vec3::Y * (GROUND + m.height + 1.0);
                let t = (chest - shot.origin).dot(shot.dir).clamp(0.0, shot.dist);
                if (shot.origin + shot.dir * t).distance(chest) < SHOT_AT_RADIUS {
                    brain::attacked(m, by, false);
                }
            }
        }
        squad.0[k].shots = shots;
    }
    let mut due = vec![];
    ai_hits.0.retain_mut(|h| {
        h.delay -= dt;
        if h.delay <= 0.0 {
            due.push(*h);
        }
        h.delay > 0.0
    });
    for h in due {
        let u = if h.member == 0 { Some(&mut *player) } else { squad.0.get_mut(h.member - 1) };
        let Some(u) = u else { continue };
        land_ai_shot(u, &h, &game.0, &difficulty, now);
    }
    // shots arriving: the hit lands on the member (blood where the shot meets them)
    let mut due = vec![];
    player.pending_hits.retain_mut(|h| {
        h.delay -= dt;
        if h.delay <= 0.0 {
            due.push(*h);
        }
        h.delay > 0.0
    });
    let instant_kill = test.as_ref().is_some_and(|t| t.instant_kill);
    for h in due {
        let Some(m) = squad.0.get_mut(h.member) else { continue };
        land_player_shot(m, &h, &game.0, &difficulty, now, instant_kill);
    }
    // shots hitting a body on the ground push it (anyone's: the dead; a bolt's on its sweep,
    // play_bolts.rs): the demo's placeholder (play_ragdoll.rs `Ragdoll::shot`)
    let shots: Vec<(Vec3, Vec3, f32)> = std::iter::once(&*player).chain(squad.0.iter())
        .flat_map(|u| u.shots.iter().filter(|s| !s.swept()).map(|s| (s.origin, s.dir, s.dist))).collect();
    for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
        // (its name for the log, taken before its body is borrowed)
        let name = if std::env::var("BF_RAGDOLL_LOG").is_ok() { unit_name(u) } else { String::new() };
        let Some(body) = u.ragdoll.as_mut() else { continue };
        for &(origin, dir, dist) in &shots {
            if let Some(at) = body.shot(origin, dir, dist) {
                // it bleeds where it's hit, as the living do (a bullet's hit: ammo type 1)
                u.blood.push(Bleed::shown(at, dir, 1));
                if !name.is_empty() {
                    println!("shot {name}'s body at {at:.2}");
                }
            }
        }
    }
    // bodies: the dead fall limp (the game's ragdoll, play_ragdoll.rs). Nothing living does: the game
    // never knocks one of the squad down (#471, play_squad_hit.rs)
    // (the latest of the squad's clocks, for the edge's log: a dead one's own stops at its death, the controlled
    // character's too while the hand-over is waited for, #674. Its own name: `now`, the controlled character's
    // clock, goes on to the fall damage's log line below)
    let edge_clock = squad.0.iter().map(|m| m.sim_time).fold(player.sim_time, f32::max);
    // (#692) the map editor's ground has lost its last hole: one still falling where it fell through, or its body, is taken out, not
    // put back up on the ground with nothing to end its fall (play_editor_edge.rs `seal`, `take_out_buried`)
    if editor_edge::sealed(&mut seals) {
        if let Some(a) = world::arena() {
            for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
                editor_edge::take_out_buried(&a, u, &game.0, edge_clock);
            }
        }
    }
    for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
        let Some(l) = u.loaded.take() else { continue };
        let surface_land = game.0.surfaces.get(u.surface).map(|s| s.jump_land.clone()).unwrap_or_default();
        // (#674) one killed in a fall past the edge of a map that ends at its ground: its place where its body is, not at the
        // void's floor 1000 m down (play_editor_edge.rs `settle_body`)
        editor_edge::settle_body(u);
        // (the model is drawn raised by its sole lift: the ragdoll starts where it's drawn; where
        // the level has no collision, its floor is the feet's)
        let frame = Mat4::from_rotation_translation(Quat::from_rotation_y(u.yaw), u.position + Vec3::Y * (u.height + u.lift_now));
        let floor = u.position.y + GROUND;
        if u.dead {
            // (one that died thrown out of a hummer, #668, lying limp: its ragdoll goes on as the corpse's, or is built where it was thrown
            // down, play_vehicle_seated.rs `corpse`)
            if u.ragdoll.is_none() && !u.vaporised {
                u.ragdoll = vehicle_seated::corpse(u, &l, &game.0, &mut transforms);
            }
            // (a vaporised body is never built: `Player::vaporised`; nor one still in a hummer's seat, #561: it is set down at a door in the
            // ride's schedule, play_vehicle_riders.rs, and built there the next frame)
            if u.ragdoll.is_none() && !u.vaporised && !u.last_world.is_empty() && !vehicle_riders::rides(u) {
                // (the body's root is put where the ragdoll's frame is: its joints are written under the root below (`apply_pose`), and a
                // dead body's root is where its last living step left it (`step_player`). They are the same place unless the body was
                // moved since: a rider dead in a hummer's seat, set down at a door (#561: its ragdoll fell at the door and was drawn at the
                // seat, turned as it sat), or a body a hummer ran over, pushed on in the frame it died (drawn that push from its ragdoll
                // before). BF_RAGDOLL_LOG says how far the root was moved)
                if let Ok(mut tr) = transforms.get_mut(l.root) {
                    let (at, turn) = (frame.w_axis.truncate(), Quat::from_rotation_y(u.yaw));
                    if tr.translation != at || tr.rotation != turn {
                        if std::env::var("BF_RAGDOLL_LOG").is_ok() {
                            println!("ragdoll {}: its root was at {:.2}, {:.2} m and {:.1} degrees from its body's frame at {at:.2}: put there",
                                     unit_name(u), tr.translation, tr.translation.distance(at), tr.rotation.angle_between(turn).to_degrees());
                        }
                        (tr.translation, tr.rotation) = (at, turn);
                    }
                }
                let start = ragdoll::Start::Death { velocity: death_velocity(u) };
                u.ragdoll = Some(ragdoll::Ragdoll::new(&l.model, &u.last_world, frame, &ragdoll::parts(&game.0, u), start, floor));
            }
            // (its name for the log, taken before its ragdoll is borrowed)
            let name = if std::env::var("BF_RAGDOLL_LOG").is_ok() { unit_name(u) } else { String::new() };
            if let Some(r) = u.ragdoll.as_mut() {
                r.step(dt);
                // the shoves asked of it, a world update at a time from the second after the one
                // that built it (FUN_000d9a20's walk of the queue: `Ragdoll::walk`)
                r.walk(&mut u.shoves, dt);
                // (BF_RAGDOLL_LOG=all: a line every frame, not the first 3 s and then each half second)
                if !name.is_empty() && (r.age <= 3.0 || (r.age * 2.0).fract() < dt * 2.0 || std::env::var("BF_RAGDOLL_LOG").is_ok_and(|v| v == "all")) {
                    println!("{}", r.log_line(&name, r.age));
                }
                apply_pose(&l, &r.local_pose(), &mut transforms);
                body_thud(r, &mut u.thud, &mut u.body_at, &surface_land, &mut u.sound_queue, &mut u.rng);
            }
            // (#674) a body fallen far past the edge of a map that ends at its ground: taken out (play_editor_edge.rs)
            editor_edge::take_out_fallen_body(u, edge_clock);
        } else {
            // (#668) a rider thrown out of a hummer that rolled over, alive: limp, then getting up (play_vehicle_seated.rs `tumble`)
            vehicle_seated::tumble(u, &l, &game.0, dt, &mut transforms, &surface_land);
        }
        u.loaded = Some(l);
    }
    // (a rider in a hummer's seat, #561, is left out of the bodies that meet, stand on a floor and are placed here: its seat holds it,
    // play_vehicle_riders.rs `seat`, the controlled character too after a hand-over to a rider; and so is one lying limp, thrown out of
    // a hummer, #668: its ragdoll has it, play_vehicle_seated.rs `lying`)
    let player_first = !player.dead && !vehicle_riders::rides(&player) && !vehicle_seated::lying(&player);
    let mut units: Vec<&mut Player> = std::iter::once(&mut *player).chain(squad.0.iter_mut())
        .filter(|u| !u.dead && !vehicle_riders::rides(u) && !vehicle_seated::lying(u)).collect();
    collide(&mut units, player_first);
    // on the map: stand on the floor under the feet (terrain, or an object's floor within a
    // step; the game's collision surfaces, floors up to 65 degrees), fall off ledges, slide down
    // slide surfaces as the game does, and don't walk off the map
    if let Some(a) = world::arena() {
        for (i, u) in units.iter_mut().enumerate() {
            // (#674) one gone over the edge of a map that ends at its ground dies DEATH_DEPTH under the floor
            // (play_editor_edge.rs); its body falls on
            if editor_edge::fell_to_death(&a, u, &game.0) {
                continue;
            }
            let air = u.action.airborne();
            // (where they stood: a step into a rock goes back there, below)
            let y0 = u.position.y;
            let feet = u.position.y + GROUND + u.height.max(0.0);
            u.sliding -= dt;
            // a character the AI steers (a follower, an enemy, a cutscene's walk; not one a fall or a
            // slide is carrying) keeps to ground with a floor under its middle or within its ledge
            // grace (since #854), as before #264 (a steep face is as the edge of the map), and stops at a drop ahead
            // (`ledge_ahead`), where the game's routes keep its AI off a drop (#264: m09_a's
            // followers walked off the start's platform down a 72-degree face, ~30 m into the
            // liquid). The demo's stand-in for the routes; the game's AI has no refusal of its own.
            // The stop takes back only the part of the move that goes over the edge (#539,
            // `ledge_slide`, when LEDGE_SLIDE_MIN of the move is along it): a character pushed to
            // the edge of e05's ramp by the one ahead of it (the game's push, 0x521c0) was held
            // there move after move. Still the demo's stand-in
            // and not the game's rule (the game's AI would walk off, and the demo has that fall,
            // `Action::JumpFall` below): without the stop #264's followers walk off m09_a's start
            // platform again.
            // The probe leaves alone one on a slide-flagged floor or building up a slide there,
            // which the game's slide should take down it (e40's Shrikes at (-12.9, 56.7))
            let who = world::Mover::of(u.controlled);
            if !air {
                leave_start_wall(&a, u, feet);
            }
            let steered = !(player_first && i == 0) && !air && !u.slide_active;
            // (#915) a deathmatch bot with no floor within a step of its feet where its move ends: its feet climbed along
            // the move (`bot_climb`: one frame's test held a dash up mp6's 60-degree hill with "no floor under it"); anyone
            // else's, and a bot's with a floor there, where they stood
            let bot = steered && u.brain.as_ref().is_some_and(|b| b.is_bot());
            let climbed = if bot && a.floor_at(u.position.x, u.position.z, feet + STEP_UP, who).is_none() { bot_climb(&a, u, feet) } else { feet };
            // (with the ledge grace, as the floor below gives it to everyone: FUN_0012b950 probes its capsule for every
            // character, so one the AI steers over a seam of the collision stands on the floor round its middle instead
            // of being held with "no floor under it", #854: a bot on a link the route test passed, which walks with the
            // grace, play_nav.rs `grace`. A crack isn't such a place: `floor_at` finds its bottom; for a deathmatch bot it
            // is, #915, `bot_ground`: the grace before the fall)
            let ground = |feet: f32| if bot { bot_ground(&a, u.position.x, u.position.z, feet, u.ledge_grace, who) } else {
                a.floor_at(u.position.x, u.position.z, feet + STEP_UP, who)
                    .or_else(|| steered.then(|| a.floor_around(u.position.x, u.position.z, u.ledge_grace, feet - GRACE_DROP, feet + STEP_UP, who)).flatten())
            };
            // (#915) a deathmatch bot with a floor in its body's lower part where its move ends, over a step and within two
            // over its feet, or with no floor within a step of them even round its middle: lifted onto it (`bot_lift`: mp2's
            // overlapping layers of ground, where it walked on under the upper one, and its ramp foot, where the grace had
            // stood bots under the floor of a step a little too high)
            let mut walked = if bot { bot_lift(&a, u, climbed, ground(climbed).is_some_and(|f| climbed - f.0 <= STEP_UP)).unwrap_or(climbed) } else { climbed };
            let here = ground(walked);
            // (#915: for a deathmatch bot only where it stands on a slide surface that takes it down, play_nav.rs `on_slide`: a
            // flat slide-flagged rim, mp1's platform's, or one a step down, mp6's deck edge's, let bots dodge, back off and run
            // off them, 5 to 8 m down, with no probe; #942: where it stood, not where its move takes it, so a move onto such a
            // surface is the stop's to look at)
            let probe = if bot { !a.floor_at(u.prev_xz.x, u.prev_xz.y, feet + STEP_UP, who).is_some_and(|f| nav::on_slide(f, feet)) }
                else { steered && u.slide_amount <= 0.0 && !here.is_some_and(|f| world::Arena::slides(f.2)) };
            let moved = Vec2::new(u.position.x, u.position.z) - u.prev_xz;
            // (#692) one standing where a hole was cut in the map editor's ground, with no floor where it stood, falls through
            // it: none of the holds below keeps it over nothing (play_editor_edge.rs `falls_through`)
            let through = steered && here.is_none() && editor_edge::falls_through(&a, u);
            let off = steered && here.is_none() && !through;
            // nor into a liquid that burns it (#1, play_liquids.rs `steps_into_burning`: the
            // game's routes have no world point in one), unless it's in one already
            // (#942: a deathmatch bot's longer moves too, `BOT_MOVE_MOST`)
            let tested = moved.length() > 1e-4 && moved.length() < if bot { BOT_MOVE_MOST } else { 1.0 };
            let burns = steered && !through && tested && liquids::steps_into_burning(&a, u.prev_xz, feet, Vec2::new(u.position.x, u.position.z));
            // (#942: a deathmatch bot's edges have the slide surfaces that take it down one too, `bot_edge`)
            let stood = u.prev_xz;
            let edge = |dir: Vec2| if bot { bot_edge(&a, stood, dir, moved.length(), feet, who) } else { ledge_ahead(&a, stood, dir, feet) };
            let drop = !off && !through && !burns && probe && tested && edge(moved.normalize());
            // (#944) nor, a deathmatch bot, onto the plate of a teleporter pad its route doesn't take: an edge to it too (play_routes.rs `plate_ahead`)
            let pads = nav.graph.as_ref().filter(|g| bot && !g.pads.is_empty());
            let warps = |u: &Player, to: Vec2| pads.is_some_and(|g| routes::plate_ahead(u, g, stood, to, feet));
            let plate = !off && !through && !burns && !drop && tested && warps(u, Vec2::new(u.position.x, u.position.z));
            // (#674) one found standing past the edge of a map that ends at its ground, beyond the ledge grace where it stood
            // too (a squad put in formation before a map file's ground came), is put on the ground inside it: the hold below
            // would keep it standing on nothing (play_editor_edge.rs `put_on_ground`)
            if off && editor_edge::put_on_ground(&a, u) {
                continue;
            }
            if off || burns || drop || plate {
                // a drop is a wall to slide along, as a real wall is (`walls`: the game's sweep leaves
                // a body pressed into one moving along it, FUN_00153810): only the part of the move
                // that goes over the edge is undone (#539, `ledge_slide`, which sweeps the slid step
                // and keeps it only where the other two holds would, and only for a move with
                // LEDGE_SLIDE_MIN of it along the edge). An `off` or a `burns` hold is the whole
                // move back
                // (#943: a deathmatch bot's kept to the floor it's on, `keeps_floor`)
                let held = |dir: Vec2| probe && edge(dir) || warps(u, stood + dir * moved.length());
                let slid = if drop || plate { ledge_slide(&a, u.prev_xz, moved, feet, who, held).filter(|&to| !bot || keeps_floor(&a, u, to, feet)) } else { None };
                stop_log(u, if off { "no floor under it" } else if burns { "a liquid that burns ahead" } else if drop { "a drop ahead" } else { "a teleporter pad's plate ahead" },
                         moved, slid);
                match slid {
                    Some(to) => {
                        u.position.x = to.x;
                        u.position.z = to.y;
                        // (#915: the slid step was swept, and its floor found, from the feet where they stood, not from
                        // where a bot's climbed or were lifted at the end of the move it didn't make)
                        walked = feet;
                    }
                    None => {
                        u.position.x = u.prev_xz.x;
                        u.position.z = u.prev_xz.y;
                        if bot {
                            // (#943) counted for its way on to be tested again (play_routes.rs `leave_edge`); one held in the
                            // side of a floor over its feet is stood on that, but not at a liquid that burns, whose curb it is
                            u.router.at_edge = true;
                            if !burns && !plate {
                                stand_on_side(&a, u, feet);
                            }
                        }
                        continue;
                    }
                }
            }
            // on the ground, followed along the way they came in steps of at most GROUND_STEP, so
            // where they leave it doesn't hang on the frame rate (`ground_walk`)
            // (not one the AI steers: it keeps to the frame's own test, as before #264; a deathmatch bot's feet may have
            // climbed along its move above or been lifted, #915, `bot_climb`, `bot_lift`, where the stop hasn't slid it, and
            // are carried down a slope they'd leave in one frame's test, #942, `bot_descend`)
            let feet = if air { if u.face.is_some() { face_walk(&a, u, feet) } else { feet } }
                else if bot { bot_descend(&a, u, walked) } else if steered { walked } else { ground_walk(&a, u, feet) };
            // the floor under the feet; else one under the body's middle part (a rim it's half
            // over, a sliver of steep ground beside a floor: FUN_0012b950's ledge grace, LEDGE_GRACE,
            // #264); else terrain too steep to stand on, which they fall onto and slide down
            // (`slide_on_face`, #264); neither: the edge of the map, so back where they were (a
            // hole in the level's collision, which the game would let them fall through: #292,
            // maps/holes.md "Holes", not applied pending #296). A rock's steep flank under the
            // body's middle more than a step over that floor is ground too steep to stand on as
            // well (#285, `Arena::flank_below`; not for one the AI steers, which keeps to floors).
            // The grace holds one the AI steers too since #854 (`here` above)
            // (#915: a deathmatch bot's with the grace before a fall too, `bot_ground`)
            let top = feet + STEP_UP;
            let floor = if bot { bot_ground(&a, u.position.x, u.position.z, feet, u.ledge_grace, who) } else {
                a.floor_at(u.position.x, u.position.z, top, who)
                    .or_else(|| a.floor_around(u.position.x, u.position.z, u.ledge_grace, feet - GRACE_DROP, top, who))
            };
            let flank = if steered { None } else {
                a.flank_below(u.position.x, u.position.z, top, who).filter(|f| floor.is_none_or(|g| f.0 > g.0 + STEP_UP))
            };
            let slope = if floor.is_none() { a.slope_below(u.position.x, u.position.z, top) } else { None };
            // (past the edge of a map that ends at its ground, #674, or over a hole in its ground, #692, none of them: the void's floor
            // far down, so they walk off a ledge there, or fall on, play_editor_edge.rs VOID_FLOOR; and one falling in a hole that its
            // move takes under the ground round it, below the rim, falls on there, `void_under_rim`)
            let void = || editor_edge::void_at(&a, u.position.x, u.position.z).or_else(|| editor_edge::void_under_rim(&a, air, y0 + GROUND))
                .map(|g| (g, Vec3::Y, 0, false));
            let Some((g, n, material, steep)) = flank.map(|(g, n)| (g, n, 0, true)).or(floor.map(|(g, n, m)| (g, n, m, false)))
                .or(slope.map(|(g, n)| (g, n, 0, true))).or_else(void) else {
                held_log(u, "no floor, face or flank under it: the edge of the map, or a hole (#292)");
                u.position.x = u.prev_xz.x;
                u.position.z = u.prev_xz.y;
                continue;
            };
            // a step up that would raise the body into a wall (a rock overhanging the slope it's
            // going up) isn't taken: back where they were (#285, `Arena::clear`). The game's sweep
            // moves the body up the slope with its move, and the overhang stops it (FUN_0012cd10,
            // FUN_00153810); here the move is swept level and the feet raised after
            if !steep && !air && g > feet + 1e-3
                && !steps_up(&a, u, Vec3::new(u.prev_xz.x, y0 + GROUND, u.prev_xz.y), Vec3::new(u.position.x, g, u.position.z)) {
                held_log(u, &format!("a step up {:.2} m into a wall (Arena::clear)", g - feet));
                u.position.x = u.prev_xz.x;
                u.position.z = u.prev_xz.y;
                continue;
            }
            // (on their feet on a floor: off any face, whatever ended the fall)
            if !steep && !air && u.face.take().is_some() && std::env::var("BF_SLIDE_LOG").is_ok() {
                println!("t {:.2}: {} off the face on its feet at {:.2}", u.sim_time, unit_name(u), u.position);
            }
            if steep {
                slide_on_face(u, g, n, feet, air);
            } else if air {
                // in the air: keep the height above the world, over whatever floor is below (off
                // a face onto a floor: falling the rest, the free fall's `vy` going on)
                if u.face.take().is_some() && std::env::var("BF_SLIDE_LOG").is_ok() {
                    println!("t {:.2}: {} off the face onto a floor at {:.2}, falling {:.1} m/s", u.sim_time, unit_name(u), u.position, -u.vy);
                }
                u.height = feet - g;
                u.position.y = g - GROUND;
                u.was_air = true;
            } else if feet - g > STEP_UP {
                // walked off a ledge: fall from here
                u.action = Action::JumpFall;
                u.vy = 0.0;
                u.height = feet - g;
                u.air_velocity = Vec3::new(u.last_velocity.x, 0.0, u.last_velocity.z);
                u.fall_from = feet;
                u.position.y = g - GROUND;
                u.was_air = true;
                if std::env::var("BF_SLIDE_LOG").is_ok() {
                    println!("{} walks off a ledge at {:.1}: {:.1} m to the floor", unit_name(u), u.position, feet - g);
                }
            } else {
                u.position.y = g - GROUND;
                if u.was_air {
                    // landed: a long drop hurts
                    u.was_air = false;
                    let drop = u.fall_from - g;
                    if std::env::var("BF_SLIDE_LOG").is_ok() {
                        println!("{} lands at {:.1} after a {drop:.1} m drop", unit_name(u), u.position);
                    }
                    let (lo, hi, most) = FALL_HURT;
                    // (into a liquid too: the drop to its bed, FUN_0012b740 has no liquid check;
                    // #152)
                    if drop > lo {
                        // (no clamp: FUN_0012b740)
                        let k = (drop - lo) / (hi - lo);
                        let at = u.position + Vec3::Y * 0.2;
                        // (DTYPE_NORMAL, through the character's handler: the step, play_damage.rs)
                        let amount = damage::Hit::new(most * k * k, "fall", FALL_DAMAGE_TYPE).land(u, &game.0, &difficulty, now);
                        // (no attacker, +0x5c bit 2: the hurt line ef32191d, a death ed35ffae)
                        hurt(u, &game.0, amount, chatter::Cause::fall(FALL_DAMAGE_TYPE), Vec3::Y * 2.0, at, -1);
                    }
                    u.fall_from = g;
                }
                slide(u, &a, g, y0 + GROUND, n, material, dt);
            }
            // a body on its feet that the floor has carried into a rock's solid (#285: a floor
            // under the step that a level move took it onto, where the rock's surface rises above
            // the step within the move; the game's sweep moves the body up the floor and the rock
            // holds it, FUN_00153810) goes back where it stood
            let feet = u.position.y + GROUND + u.height.max(0.0);
            if !u.action.airborne()
                && a.inside_span(Vec2::new(u.position.x, u.position.z), feet + STEP_UP, feet + BODY_HEIGHT).is_some()
                && a.inside_span(u.prev_xz, y0 + GROUND + STEP_UP, y0 + GROUND + BODY_HEIGHT).is_none() {
                held_log(u, "the floor carried it into a rock's solid");
                u.position = Vec3::new(u.prev_xz.x, y0, u.prev_xz.y);
            }
            // (in a liquid: what it does to them, their splashes and rings are play_liquids.rs's)
            inside_log(&a, u);
            if player_first && i == 0 {
                frame_log(u);
            }
            u.prev_xz = Vec2::new(u.position.x, u.position.z);
        }
        // on their feet on a placed object that moved this frame (#553, play_moving.rs): carried
        // by its move in x and z, with no turn and no change of height, and taken along with it
        // (where they stood, `prev_xz`, too: the move is the object's, not theirs). The game's
        // carry on a platform (FUN_0011caa0 after its physics step, `Arena::carry`); the moves
        // are brought up to date first, once a frame, as its platform's update is (FUN_00156290)
        if a.has_moving() {
            a.settle_moves();
            for u in units.iter_mut().filter(|u| !u.action.airborne()) {
                let feet = u.position.y + GROUND + u.height.max(0.0);
                if let Some(d) = a.carry(u.position.x, u.position.z, feet + STEP_UP, world::Mover::of(u.controlled)) {
                    u.position.x += d.x;
                    u.position.z += d.y;
                    u.prev_xz += d;
                }
            }
        }
        // (#869, #933) a deathmatch bot whose own walk gets it nowhere is put on along its route after a while, whatever
        // holds it: the drop stop above, a liquid's shore, a wall or an object (play_routes.rs `walk_held`)
        for u in units.iter_mut().filter(|u| u.brain.as_ref().is_some_and(|b| b.is_bot())) {
            routes::walk_held(u, nav.graph.as_ref(), dt);
        }
    }
    for u in &units {
        if let Some(tr) = u.loaded.as_ref().and_then(|l| transforms.get_mut(l.root).ok()).as_mut() {
            tr.translation = u.position + Vec3::Y * (u.height + u.lift_now);
        }
    }
    // (#388) the calls the brains posted this frame, taken to the friends within their radius (play_alarm.rs `deliver`):
    // inside this system, not a system of its own after it, so the schedule keeps the order it had without the module
    alarm::deliver(&mut squad.0, nav.graph.as_ref());
    // (#387) the noises of the frame (the rounds, the moves, a grenade's re-posts) taken to whoever hears them
    // (play_hearing.rs `deliver`), the same way
    hearing::deliver(&mut player, &mut squad.0);
}

/// The liquids' clock (level_scene::LiquidClock: their scroll and the water's shimmer) on the
/// game's (`frame_dt`): stopped under a menu, as the game's material and texture updates are
/// skipped while it's paused (0x1ea830), and in BF_CAPTURE's fixed steps.
fn run_liquid_clock(time: Res<Time>, mut clock: ResMut<bf_viewer::level_scene::LiquidClock>) {
    let dt = frame_dt(&time);
    if dt > 0.0 {
        clock.0 += dt;
    }
}

/// BF_INSIDE_LOG=1 (#285): each frame a character ends with its body in a rock's solid
/// (`Arena::inside` at the bottom, middle and top of what its wall test spans: STEP_UP over the
/// feet to its head), which body and placed object, and where.
fn inside_log(a: &world::Arena, u: &Player) {
    if std::env::var("BF_INSIDE_LOG").is_err() {
        return;
    }
    let feet = u.position.y + GROUND + u.height.max(0.0);
    let (lo, hi) = (feet + STEP_UP, feet + BODY_HEIGHT);
    let found = [lo, (lo + hi) * 0.5, hi].into_iter().find_map(|y| a.inside(Vec3::new(u.position.x, y, u.position.z)).map(|b| (b, y)));
    if let Some((body, y)) = found {
        println!("t {:.2}: {} inside body {body} (object {:?}) at {:.2}, {:.2} m over its feet", u.sim_time, unit_name(u),
                 a.body_object(body), Vec3::new(u.position.x, feet, u.position.z), y - feet);
    }
}

/// How far short (m) of where its move was going a swept body must stop for BF_HELD_LOG to print
/// it (`walls`): the demo's, over the sweep's own skin (`Arena::move_body`'s 2 mm).
const HELD_SHORT: f32 = 0.01;

/// BF_HELD_LOG=1 (#292): the controlled character put back where it stood this frame by the
/// ground loop, and why (no floor, face or flank under it; a step up into a wall; a rock's
/// solid). `walls` prints its sweep's stops and what held them (`Arena::holding`).
fn held_log(u: &Player, why: &str) {
    if u.controlled && std::env::var("BF_HELD_LOG").is_ok() {
        let feet = u.position.y + GROUND + u.height.max(0.0);
        println!("t {:.2}: {} back where it stood, ({:.2}, {:.2}, {:.2}), from ({:.2}, {:.2}): {why}", u.sim_time, unit_name(u),
                 u.prev_xz.x, feet, u.prev_xz.y, u.position.x, u.position.z);
    }
}

/// A collision body for the logs (BF_HELD_LOG): its number and what it is (`Arena::body_kind`;
/// an object by its index in the level's objects, as BF_FIND_BODIES lists them).
fn body_name(a: &world::Arena, body: u32) -> String {
    let of = |o: Option<u32>| o.map_or(String::new(), |o| format!(" of object {o}"));
    match a.body_kind(body) {
        world::BodyKind::Terrain => format!("body {body} (terrain)"),
        world::BodyKind::Blocker(o) => format!("body {body} (blocker{})", of(o)),
        world::BodyKind::Hinter(o) => format!("body {body} (hinter{})", of(o)),
        world::BodyKind::Object(o) => format!("body {body} (object {o})"),
        world::BodyKind::Other => format!("body {body}"),
    }
}

/// The effects the characters started this frame (`Player::splashes`: their liquids' splashes
/// and rings, play_liquids.rs; a shield's look, play_enemies.rs), each once where it was started,
/// and the sprays without their rings (`Player::sprays`: a hummer's bow wave, play_vehicle_liquid.rs).
#[allow(clippy::too_many_arguments)]
fn spawn_splashes(mut commands: Commands, mut game: ResMut<GameData>, ale: Option<ResMut<bf_viewer::ale_fx::AleAssets>>,
                  mut images: ResMut<Assets<Image>>, mut materials: ResMut<Assets<StandardMaterial>>,
                  mut player: ResMut<Player>, mut squad: ResMut<Squad>) {
    let Some(mut ale) = ale else { return };
    for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
        for (at, effect, sp) in u.splashes.drain(..) {
            spawn_once(&mut commands, &mut game.0, &mut ale, &mut images, &mut materials, effect, at, sp);
        }
        for (at, effect, sp) in u.sprays.drain(..) {
            spawn_effect(&mut commands, &mut game.0, &mut ale, &mut images, &mut materials, effect, at, sp, false);
        }
    }
}

/// An ALE effect run once at `at` with user parameter `sp` (removed when it's done); nothing if
/// the library lacks it.
#[allow(clippy::too_many_arguments)]
fn spawn_once(commands: &mut Commands, game: &mut Game, ale: &mut bf_viewer::ale_fx::AleAssets, images: &mut Assets<Image>,
              materials: &mut Assets<StandardMaterial>, effect: u32, at: Transform, sp: f32) {
    spawn_effect(commands, game, ale, images, materials, effect, at, sp, true);
}

/// `spawn_once`, with the effect's rings (`rings`) or without them (`AleEffect::without_rings`: a spray started above a liquid's surface,
/// `Player::sprays`).
#[allow(clippy::too_many_arguments)]
fn spawn_effect(commands: &mut Commands, game: &mut Game, ale: &mut bf_viewer::ale_fx::AleAssets, images: &mut Assets<Image>,
                materials: &mut Assets<StandardMaterial>, effect: u32, at: Transform, sp: f32, rings: bool) {
    if let Some(fx) = ale.load(game, images, materials, effect) {
        let life = fx.duration();
        let seed = (at.translation.x * 977.0 + at.translation.z * 131.0) as u32;
        let run = bf_viewer::ale_fx::AleEffect::once(fx, sp, seed);
        commands.spawn((at, Visibility::default(), if rings { run } else { run.without_rings() }, AleExpire(life)));
    }
}

/// A character on terrain too steep to stand on, its surface at `g` under them with normal `n`
/// (#264; `Arena::slope_below`), their feet at `feet`, `air` if they were already in the air. On
/// a face steeper than 65 degrees the game's character is in the fall state, never a slide state
/// (todo/264-steep-slopes/answer.md): no contact steeper than cos 65 counts as ground
/// (FUN_00153410), so stepping onto one starts a fall (FUN_0012b950: the take-off height
/// char+0x6e8 kept, mode 3, MT_JUMP_FALL 21: take08's Tex runs off the tutorial's lava pit rim in
/// MT 21), carrying their speed. Once their feet reach it they're on it (`Player::face`): its
/// surface keeps them (no landing), and `step_player` moves them by the free fall's move with its
/// part into the face taken off (`face_move`). They stay on it while it falls away no faster than
/// that move brought them down (FACE_TOUCH more); faster (a cliff past it), they leave it,
/// falling on. Off it onto a floor they fall the rest and land, the drop counted from where they
/// took off (FUN_0012b740).
fn slide_on_face(u: &mut Player, g: f32, n: Vec3, feet: f32, air: bool) {
    let log = std::env::var("BF_SLIDE_LOG").is_ok();
    if !air {
        u.action = Action::JumpFall;
        u.vy = 0.0;
        u.air_velocity = Vec3::new(u.last_velocity.x, 0.0, u.last_velocity.z);
        u.fall_from = feet;
        if log {
            println!("{} steps onto a steep face at {:.1} ({:.0} deg)", unit_name(u), u.position, n.y.clamp(-1.0, 1.0).acos().to_degrees());
        }
    }
    u.was_air = true;
    u.position.y = g - GROUND;
    let gap = feet - g;
    let reach = if u.face.is_some() { FACE_TOUCH + u.face_drop } else { FACE_TOUCH };
    if gap > reach {
        // above it (falling onto it, or off it where it drops away)
        if log && u.face.is_some() {
            println!("t {:.2}: {} leaves the face at {:.2} ({gap:.2} m over it), falling {:.1} m/s", u.sim_time, unit_name(u), u.position, -u.vy);
        }
        u.face = None;
        u.height = gap;
        return;
    }
    if log && u.face.is_none() {
        println!("t {:.2}: {} on the face at {:.2} ({:.0} deg)", u.sim_time, unit_name(u), u.position, n.y.clamp(-1.0, 1.0).acos().to_degrees());
    }
    u.face = Some(n);
    u.height = 0.0;
}

/// The move `m` (m: this frame's velocity x dt) against a steep face of normal `n`: its part
/// into the face taken off, none along it (the game's sweep, FUN_00150f90 / FUN_00168950 /
/// FUN_00151170, adds impulses along the contact normals only: no friction). The velocity
/// itself isn't changed (FUN_0012cd10 never feeds the sweep's result back into char+0x470), so
/// from rest the speed along a face grows at g sin(theta): 16.4 m/s^2 at 66 degrees.
fn face_move(m: Vec3, n: Vec3) -> Vec3 {
    let into = m.dot(n);
    if into < 0.0 { m - n * into } else { m }
}

/// The ledge grace (FUN_0012b950): before a fall starts the game probes a capsule of 0.8 x the
/// character's radius (1.4 m tall, at the feet, FUN_00153780 at 0x12ba02), and any walkable
/// triangle in it (normal y above cos 65, 0x12ba23) keeps them standing, slide-flagged or not: the
/// flag (header bit 29, 0x12ba58) only decides whether a slide ends there (one without it ends the
/// slide of a character whose +0x261 bit 6 is set, FUN_0012bf40). Here: a floor within this share
/// of the character's own capsule radius round their middle (`Player::ledge_grace`, #870), no more
/// than GRACE_DROP under the feet (`Arena::floor_around`).
const LEDGE_GRACE: f32 = 0.8;
/// The radius (m) of a character's ledge grace (#870): LEDGE_GRACE of its type's capsule radius
/// (type+0x1d4, the type's `<h_0f7a74c1 radius ...>` in objecttypes-common.xml: Brutus 0.5 m, Tex
/// 0.4, Flint and Hawk 0.3), so Hawk's is 0.24 m and Brutus's 0.4; of BODY_RADIUS where its type
/// gives none. The other tests of a body (walls, step-ups, shots) stay at BODY_RADIUS.
fn ledge_grace_of(radius: Option<f32>) -> f32 {
    LEDGE_GRACE * radius.filter(|&r| r > 0.0).unwrap_or(BODY_RADIUS)
}
/// How far under the feet (m) a floor round their middle may lie and still hold them in the
/// ledge grace: Reloaded's own bound, of the same 0.1 m as the game's ground contact, which is an
/// upper bound, not this one: the contact counts when it lies under feet + 0.1 m (FUN_00153410,
/// 0x153530-0x153540). A grace that took floors a whole step down let a character walk down a
/// bumpy face from patch to patch, further the more often it was tested (#264: e40's s3 route).
const GRACE_DROP: f32 = 0.1;

/// The AI's drop probe, FUN_00115b00's numbers (todo/264-steep-slopes/answer.md): the ground
/// within LEDGE_PROBE_DOWN m below points LEDGE_PROBE m ahead along the way they're going (here
/// a ray down from LEDGE_PROBE_DROP m over their feet, so ground rising ahead, up a ramp, is met
/// from above and counts: from a step over the feet a ray started under a ramp steeper than ~32
/// degrees and met nothing, which held enemies at the foot of e34's ramps); none at the first,
/// or a change of more than
/// LEDGE_PROBE_DROP m at both the second and the third, is a drop. The game computes that verdict
/// and throws it away (its only caller, the feelers FUN_00018c40, reads only the height): its AI
/// has no ledge refusal, and what keeps it off cliffs is its route over the level's world points,
/// which the demo's brains don't walk yet. So the refusal is the demo's stand-in for those routes.
const LEDGE_PROBE: [f32; 3] = [0.4, 0.8, 1.2];
const LEDGE_PROBE_DOWN: f32 = 5.0;
const LEDGE_PROBE_DROP: f32 = 2.75;

/// Whether a character at `at` with its feet at `feet`, going `dir`, is at a drop (see
/// LEDGE_PROBE).
fn ledge_ahead(a: &world::Arena, at: Vec2, dir: Vec2, feet: f32) -> bool {
    let ground = |d: f32| {
        let p = at + dir * d;
        a.ray(Vec3::new(p.x, feet + LEDGE_PROBE_DROP, p.y), Vec3::NEG_Y, LEDGE_PROBE_DROP + LEDGE_PROBE_DOWN).map(|t| feet + LEDGE_PROBE_DROP - t)
    };
    let off = |d: f32| ground(d).is_none_or(|g| (g - feet).abs() > LEDGE_PROBE_DROP);
    ground(LEDGE_PROBE[0]).is_none() || (off(LEDGE_PROBE[1]) && off(LEDGE_PROBE[2]))
}

/// The longest move (m in a frame) the stop looks ahead of for a deathmatch bot (#942), and that `bot_descend` follows down; for anyone else
/// the AI steers the stop's is 1 m. A held bot's dodge (GOAL_DODGE) goes 1.0 to 1.36 m in a frame of 15 a second, the captures' rate, which went
/// by with no look at a drop or a liquid that burns (at 60 a second none is over 0.34 m). What puts a character elsewhere (a warp, a put-back, a
/// start) sets where it stood too, so no move of a bot is one of those. Reloaded's own: one and a half times the longest.
const BOT_MOVE_MOST: f32 = 2.0;
/// How far (m) at a time a deathmatch bot's slide off a slide surface is followed down it (`slides_off`): half LEDGE_PROBE's first, as
/// the walk tests follow the ground (play_nav.rs `follow`). Reloaded's own...
const SLIDE_TRACE: f32 = 0.2;
/// ...and how many times at most: 8 m across, where the least steep surface that takes a body down (some 22 degrees, play_nav.rs `slides_down`)
/// is LEDGE_PROBE_DROP down after 6.8. Reloaded's own.
const SLIDE_TRACES: u32 = 40;

/// Whether a deathmatch bot at `at` with its feet at `feet`, going `dir`, is at an edge (#942, Reloaded's own): a drop, as the stop has
/// it for everyone the AI steers (`ledge_ahead`), or a slide surface that takes it down one (`slides_off`), LEDGE_PROBE's first (0.4 m)
/// ahead, half as far (at its very rim the ground 0.4 m on is over a step down) or where its move of `length` m ends, if that's further. The probe
/// alone reads a 59-degree slide surface as a slope: the ground is 1.3 and 2.0 m lower 0.8 and 1.2 m on, under LEDGE_PROBE_DROP. So mp6's bots
/// dodged, dashed and turned wide onto the one off the deck by h_1092c3cb and slid 6.6 m down it, into a pit with no way out: in 12 matches of
/// db880acb (`BF_BOTS_SEED` 1 to 12) 8 times, for 3 to 25 s.
fn bot_edge(a: &world::Arena, at: Vec2, dir: Vec2, length: f32, feet: f32, who: world::Mover) -> bool {
    let ahead = [Some(SLIDE_TRACE), Some(LEDGE_PROBE[0]), Some(length).filter(|&l| l > LEDGE_PROBE[0])];
    ledge_ahead(a, at, dir, feet) || ahead.into_iter().flatten().any(|d| slides_off(a, at + dir * d, feet, who))
}

/// Whether the ground at `at`, from feet at `feet` beside it, is a slide surface that takes a body down a drop (#942, `bot_edge`): one that slides it
/// (a slide-flagged one steep enough, play_nav.rs `slides_down`), its top at the feet or some way under them, followed the way it falls SLIDE_TRACE m at a time to its
/// foot, over faces too steep to stand on as well. A drop is one of over LEDGE_PROBE_DROP from the feet to there, the stop's own number, or what the stop would hold a
/// body at the foot from (`ledge_ahead`): it comes there with the slide's speed. A liquid that burns on the way is one too (play_liquids.rs `steps_into_burning`). A
/// shorter slide to ground it can stand on is a hop, as for the stop's probe, and a slide surface that rises from the feet leads back to them. The game's slide
/// (FUN_0012c020) takes the character's move over, so past the top the stop has no say.
fn slides_off(a: &world::Arena, at: Vec2, feet: f32, who: world::Mover) -> bool {
    let low = feet - LEDGE_PROBE_DROP;
    let slides = |(g, n, material): (f32, Vec3, u8)| g >= low && world::Arena::slides(material) && nav::slides_down(n);
    let Some((mut g, mut n, _)) = a.floor_at(at.x, at.y, feet + STEP_UP, who).filter(|&f| slides(f)) else { return false };
    let mut p = at;
    for _ in 0..SLIDE_TRACES {
        let down = Vec2::new(n.x, n.z).normalize_or_zero();
        let (was, top) = (p, g + STEP_UP);
        p += down * SLIDE_TRACE;
        let floor = a.floor_at(p.x, p.y, top, who);
        let ground = floor.map(|f| f.0).or_else(|| a.ray(Vec3::new(p.x, top, p.y), Vec3::NEG_Y, top - low).map(|t| top - t));
        let Some(under) = ground.filter(|&under| under >= low) else { return true };
        if liquids::steps_into_burning(a, was, g, p) {
            return true;
        }
        g = under;
        match floor {
            Some(f) if slides(f) => n = f.1,
            Some(_) => return ledge_ahead(a, p, down, g),
            None => {}
        }
    }
    false
}

/// `ledge_slide`'s search of the arc of directions the drop probe refuses round the move: the
/// move is turned this many degrees at a time (a guess: the probe it costs is three rays, and a
/// drop's arc is tens of degrees wide)...
const LEDGE_SLIDE_STEP: f32 = 10.0;
/// ...up to this many turns each way (170 degrees: an arc with no end by then is a body on a
/// point of ground with a drop all round, which is held as before)...
const LEDGE_SLIDE_TURNS: u32 = 17;
/// ...and the last turn refused and the first open one are halved on this many times, so each end
/// of the arc is found to 10 / 2^4 = 0.6 degrees (a guess; each probe is three rays, and only a
/// stop that slides pays them). The edge's normal is the middle of the arc, and a normal off by
/// the 10-degree turns' 5 degrees leaves a 45-degree move heading over the edge by about 7% of
/// itself every frame, a creep that in time reaches the face; at 0.6 degrees it's under 1%.
const LEDGE_SLIDE_HALVINGS: u32 = 4;
/// The least share of a move that must be along the edge for `ledge_slide` to let it through
/// (a guess: 0.3, a move 17.5 degrees or more off the edge's normal, asin 0.3). A move nearer the
/// normal is held whole, as the stop always did. Without a limit a character walking at an edge
/// toward the point of it nearest a target it can't reach slides a share of its move that closes
/// every frame (the sine of its angle off the normal), and each tiny step is a new best for the
/// stuck rule (FUN_000426b0, no margin), which then fires only after 4 to 50 s (the #539 review's
/// model of a straight edge, not run in the demo). With the limit the slide ends at 17.5 degrees
/// and the rule fires 2 s on (after 2 to 11 s in the same model). 0.3 is the value tried on e05's
/// ascent: the same 4.73 s to the upper point's latitude as with no limit, its slides to 4.8 s
/// keeping about 0.40 or more of the move (the three moves of the turn back, 5.33-5.47 s, are held). The
/// first version's 0.5 hung that ascent on one slide's share of 0.500, a rounding, and was taken out.
const LEDGE_SLIDE_MIN: f32 = 0.3;

/// What of a move `moved` (a step on the ground plane, from the place `at`, with the feet at
/// `feet`) the AI's drop stop lets a character `who` make when the move itself goes over a drop
/// (#539): the part along the edge, as the place it ends at, as the game's sweep leaves a body
/// pressed into a wall (FUN_00153810's response, FUN_00151170: the part into it taken out, no
/// friction). `ledge_ahead` refuses a whole arc of directions round the move, since its probes
/// reach 1.2 m ahead; `slide_along` finds the arc's two ends, takes its middle for the edge's
/// normal and leaves the move's part across that, when it is at least `LEDGE_SLIDE_MIN` of the
/// move: none for a move straight at the edge or within 17.5 degrees of its normal, or an edge all
/// round, which hold the character where it stands, as the stop always did. A move along the edge
/// is not refused at all, so this is only asked for one the stop would undo.
///
/// The slid step is not the one `walls` swept, so it is swept against the walls as the
/// character's own move is (`Arena::move_body`, #285: the game's sweep, FUN_00153810), and kept
/// only where the stop's other holds would let it be: a floor under it (`Arena::floor_at`: a
/// step onto the face beyond the rim has none, and the ground loop would have the character fall
/// and slide down it, #264), no liquid that burns (`liquids::steps_into_burning`) and not a drop
/// itself (`edge`, asked again when a wall turned the step toward the edge). None when
/// nothing of it is left: the whole move is held. `edge`: whether a direction from there goes over
/// one, `ledge_ahead`'s test or a deathmatch bot's (#942, `bot_edge`).
fn ledge_slide(a: &world::Arena, at: Vec2, moved: Vec2, feet: f32, who: world::Mover, edge: impl Fn(Vec2) -> bool) -> Option<Vec2> {
    let slide = slide_along(moved, &edge)?;
    let to = a.move_body(at, at + slide, BODY_RADIUS, feet, feet + BODY_HEIGHT, STEP_UP, None, who);
    let step = to - at;
    let turned = step.distance(slide) > 1e-4;
    (step.length() > 1e-4
        && a.floor_at(to.x, to.y, feet + STEP_UP, who).is_some()
        && !liquids::steps_into_burning(a, at, feet, to)
        && !(turned && edge(step.normalize())))
        .then_some(to)
}

/// Whether the step to `to` that the stop at an edge leaves a deathmatch bot `u` (`ledge_slide`) keeps it on the floor it's
/// on, its feet at `feet` (#943, Reloaded's own): a floor within a step of them there, under its middle or the ledge grace's
/// round it (`bot_ground`). `ledge_slide` asks for any floor under the step, however far down, which let a slide along an edge
/// go off it: on #915's build mp6's Red Hand (`BF_BOTS_SEED=3`, 30.53 s), sliding along the deck's edge, stepped so onto a lip 0.6
/// m under the deck, where the walls' push held it (`stand_on_side`). Everyone else keeps `ledge_slide`'s own test.
fn keeps_floor(a: &world::Arena, u: &Player, to: Vec2, feet: f32) -> bool {
    bot_ground(a, to.x, to.y, feet, u.ledge_grace, world::Mover::of(u.controlled)).is_some_and(|f| feet - f.0 <= STEP_UP)
}

/// A deathmatch bot `u` that the stop at an edge holds where it stood (`prev_xz`), its feet at `feet`, with its body in the
/// side of a floor over them (#943, Reloaded's own): stood on that floor there. A side more than a step high is a wall to a
/// body beside it, and `Arena::move_body` pushes one out of a wall it's in each frame (Reloaded's own: the game's sweep, FUN_00153810,
/// pushes nothing out); beside a drop the stop took that push back each frame, and with it whatever move the bot made. On #915's build
/// mp6's Red Hand was held so on the lip 0.6 m under the deck's edge at (-27.0, 17.7) from 30.53 s, a dodge and a dash with it, till
/// #869's rule put it on at 34.13 s. The floor looked for is `bot_lift`'s, over a step and within two of the feet, here in the
/// ledge grace's ring round where it stood (the push has moved its middle too far off for `bot_lift` to find it), taken where the body stands
/// clear of the walls up there (`Arena::clear`) and no slide surface takes it down again (play_nav.rs `on_slide`). Not asked where a liquid
/// that burns holds it: on a build that asked it there mp6's Seer Follower (`BF_BOTS_SEED=8`, 123.40 s) was stood on the curb in front of
/// the liquid, 0.73 m up, and the dodge it was in took it over that. The game's body doesn't come to stand in a floor's side: its cylinder meets
/// a floor's triangles with its whole height (FUN_00152d20), and the ledge grace holds it on the edge (FUN_0012b950).
fn stand_on_side(a: &world::Arena, u: &mut Player, feet: f32) {
    let (at, who) = (u.prev_xz, world::Mover::of(u.controlled));
    let Some((g, _, _)) = a.floor_around(at.x, at.y, u.ledge_grace, feet + STEP_UP, feet + 2.0 * STEP_UP, who)
        .filter(|&f| !nav::on_slide(f, f.0) && a.clear(at, BODY_RADIUS, f.0, f.0 + BODY_HEIGHT, STEP_UP, who)) else { return };
    if std::env::var("BF_AI_STOP_LOG").is_ok() {
        println!("t {:.2}: {} in the side of a floor {:.2} m over its feet at an edge, at ({:.2}, {:.2}): stood on it (#943)", u.sim_time, unit_name(u), g - feet, at.x, at.y);
    }
    u.position.y = g - GROUND;
    u.fall_from = g;
}

/// `ledge_slide`'s geometry, for any test of a direction (`blocked`: whether a step that way goes
/// over the drop): the move less its part toward the middle of the blocked arc round it, when what
/// is left is at least `LEDGE_SLIDE_MIN` of the move.
fn slide_along(moved: Vec2, blocked: impl Fn(Vec2) -> bool) -> Option<Vec2> {
    let dir = moved.try_normalize()?;
    let step = LEDGE_SLIDE_STEP.to_radians();
    let turned = |angle: f32| Vec2::from_angle(angle).rotate(dir);
    // (how far the blocked arc goes from the move's own direction, turning one way: the end lies
    // between the last turn refused and the first one open, halved on and taken in the middle;
    // none when the turns end with it still blocked)
    let reach = |sign: f32| -> Option<f32> {
        let open = (1..=LEDGE_SLIDE_TURNS).find(|&k| !blocked(turned(sign * k as f32 * step)))?;
        let (mut refused, mut free) = ((open - 1) as f32 * step, open as f32 * step);
        for _ in 0..LEDGE_SLIDE_HALVINGS {
            let mid = (refused + free) * 0.5;
            if blocked(turned(sign * mid)) { refused = mid } else { free = mid }
        }
        Some((refused + free) * 0.5)
    };
    let (left, right) = (reach(1.0)?, reach(-1.0)?);
    let normal = Vec2::from_angle((left - right) * 0.5).rotate(dir);
    let slide = moved - normal * moved.dot(normal).max(0.0);
    (slide.length() > 1e-4 && slide.length() >= LEDGE_SLIDE_MIN * moved.length() && !blocked(slide.normalize())).then_some(slide)
}

/// BF_AI_STOP_LOG=1 (#539): each frame the demo's AI stop (`ledge_ahead`, `liquids::steps_into_burning`,
/// no floor under it) undoes a steered character's move: who, where, the move it made, why, and
/// the step it was left (`ledge_slide`: the part along the edge) or none.
fn stop_log(u: &Player, why: &str, moved: Vec2, slid: Option<Vec2>) {
    if std::env::var("BF_AI_STOP_LOG").is_ok() {
        let left = slid.map_or(String::from("held"), |s| format!("slid to ({:.2}, {:.2})", s.x, s.y));
        println!("t {:.2}: {} AI stop ({why}) at ({:.2}, {:.2}): move ({:.3}, {:.3}), {left}", u.sim_time, unit_name(u), u.prev_xz.x, u.prev_xz.y, moved.x, moved.y);
    }
}

/// A character on its feet, standing where the last frame left it (`prev_xz`) with them at `feet`: out of the wall its start
/// point put it in, if it was in one, once no wall is in its body's way there (`Arena::clear`), and held by the walls as
/// anyone is from then on (`Player::start_wall`, #919).
fn leave_start_wall(a: &world::Arena, u: &mut Player, feet: f32) {
    if u.start_wall && a.clear(u.prev_xz, BODY_RADIUS, feet, feet + BODY_HEIGHT, STEP_UP, world::Mover::of(u.controlled)) {
        u.start_wall = false;
    }
}

/// Whether the walls let character `u` step up from `from` to `to` (its middle across and its feet's height, in both): none
/// is in its body's way there (`Arena::clear`, #285), or, for one still in the wall its start point put it in
/// (`Player::start_wall`), the step takes it no deeper into any (`Arena::no_deeper`, #919). mp4's start_point6 is under a
/// leaning tube with a standing body's head in it, and `clear` put whoever started there back on it every frame, each way he
/// went, though the step led out of the tube. BF_HELD_LOG=1 prints each step taken so, anyone's.
fn steps_up(a: &world::Arena, u: &Player, from: Vec3, to: Vec3) -> bool {
    let who = world::Mover::of(u.controlled);
    if a.clear(Vec2::new(to.x, to.z), BODY_RADIUS, to.y, to.y + BODY_HEIGHT, STEP_UP, who) {
        return true;
    }
    let out = u.start_wall && a.no_deeper(from, to, BODY_RADIUS, BODY_HEIGHT, STEP_UP, who);
    if out && std::env::var("BF_HELD_LOG").is_ok() {
        println!("t {:.2}: {} steps up {:.2} m in the wall its start point is in, from ({:.2}, {:.2}, {:.2}) to ({:.2}, {:.2}): no deeper into it (Arena::no_deeper)",
                 u.sim_time, unit_name(u), to.y - from.y, from.x, from.y, from.z, to.x, to.z);
    }
    out
}

/// The longest step (m) a grounded character's move this frame is followed along the ground in
/// (`ground_walk`): about a sprint's move at 60 fps. Reloaded's own: the game's physics step
/// (FUN_0012cd10) runs once an update too, but its sweep (FUN_00153810) takes the move in passes,
/// each going on along the ground from where the one before met it, where Reloaded sweeps it level.
const GROUND_STEP: f32 = 0.12;

/// A grounded character's move this frame (from `prev_xz` to where it is), followed along the
/// ground in steps of at most GROUND_STEP: at each step the floor within a step of the feet (as
/// the frame's own test, the ledge grace's too) carries them on; the first point where it doesn't (a ledge, a steep
/// face, nothing) is where they stop this frame, so the ground loop starts their fall or slide
/// from there. With one test a frame, a 15 fps frame's 0.5 m sprint stepped over the floor
/// patches of e40's cliff tops that a 60 fps one walked down, and the take-off (and so the fall's
/// damage) hung on the frame rate (#264). A floor that would raise them into a wall (a rock's
/// overhang, `steps_up`, #285) stops them at the step before it. Their feet's height where
/// they stop.
fn ground_walk(a: &world::Arena, u: &mut Player, feet: f32) -> f32 {
    let from = u.prev_xz;
    let stood = Vec3::new(from.x, feet, from.y);
    let to = Vec2::new(u.position.x, u.position.z);
    let length = from.distance(to);
    if !(GROUND_STEP..1.0).contains(&length) {
        return feet;
    }
    let steps = (length / GROUND_STEP).ceil() as usize;
    let mut feet = feet;
    for k in 1..steps {
        let p = from.lerp(to, k as f32 / steps as f32);
        let who = world::Mover::of(u.controlled);
        let floor = a.floor_at(p.x, p.y, feet + STEP_UP, who)
            .or_else(|| a.floor_around(p.x, p.y, u.ledge_grace, feet - GRACE_DROP, feet + STEP_UP, who));
        match floor {
            // (a step up into a wall, under a rock's overhang, isn't taken: they stop before it,
            // #285, `Arena::clear`)
            Some((g, _, _)) if g > feet + 1e-3 && !steps_up(a, u, stood, Vec3::new(p.x, g, p.y)) => {
                held_log(u, &format!("a step up {:.2} m into a wall on its way (ground_walk, Arena::clear)", g - feet));
                let back = from.lerp(to, (k - 1) as f32 / steps as f32);
                u.position.x = back.x;
                u.position.z = back.y;
                break;
            }
            Some((g, _, _)) if feet - g <= STEP_UP => feet = g,
            _ => {
                u.position.x = p.x;
                u.position.z = p.y;
                break;
            }
        }
    }
    u.position.y = feet - GROUND;
    feet
}

/// A deathmatch bot's feet climbed along its move this frame (from `prev_xz` to where it is) where the frame's own test
/// finds no floor within a step of them at the end (#915, Reloaded's own; the ground loop's drop stop and floor then test
/// the end from these feet): the move followed in steps of at most GROUND_STEP, as `ground_walk` follows the player's,
/// each step's floor within a step over the feet (`Arena::floor_at`) raising them where the body stands clear of the walls
/// there (`Arena::clear`, the ground loop's step-up rule, #285). A lower floor or none leaves them as they are: a first
/// version that followed the ground down too took the bottom of a seam in mp2's ground at (-20.9, 23.9) for the floor and
/// sank bots into it, under the ground, where "no floor under it" held them. It doesn't move the bot. One test a frame
/// took a 15 fps dash's 0.45 m up mp6's hill as a rise of 0.8 m, over a step: on main (546043a4) the Seer Slave was held
/// there with "no floor under it" from 91.93 s at (19.6, -34.2), on a 60-degree face (normal y 0.50, walkable: under 65),
/// until #869's rule put it on 2.6 s later; the ledge grace had stood it on the lowest floor round it, its feet 0.55 m
/// into the face. The game's body follows a walkable slope at any pace: its step (FUN_0012cd10, once an update) turns the
/// move along the ground it stands on and sweeps it (FUN_00153810) in up to 3 passes (3/3/2 for a character no player
/// controls, 0x12d183), each going on along what the one before met. The campaign's characters keep the frame's test (as
/// before #264).
fn bot_climb(a: &world::Arena, u: &Player, feet: f32) -> f32 {
    let from = u.prev_xz;
    let to = Vec2::new(u.position.x, u.position.z);
    let length = from.distance(to);
    if !(GROUND_STEP..1.0).contains(&length) {
        return feet;
    }
    let steps = (length / GROUND_STEP).ceil() as usize;
    let who = world::Mover::of(u.controlled);
    let mut feet = feet;
    for k in 1..steps {
        let p = from.lerp(to, k as f32 / steps as f32);
        if let Some((g, _, _)) = a.floor_at(p.x, p.y, feet + STEP_UP, who).filter(|f| f.0 > feet) {
            if !a.clear(p, BODY_RADIUS, g, g + BODY_HEIGHT, STEP_UP, who) {
                break;
            }
            feet = g;
        }
    }
    feet
}

/// A deathmatch bot's feet carried down along its move this frame (from `prev_xz` to where it is) where the floor at its end is more
/// than a step under them, which the ground loop takes for a ledge walked off (#942, Reloaded's own): the move followed in steps of at
/// most GROUND_STEP, as `ground_walk` follows the player's, each step's floor (`bot_ground`) within a step of the feet carrying them on.
/// Where a step finds none it is a ledge: the feet as they stood, and the fall as before. One test a frame took a 15 fps dodge down a
/// walkable slope for a fall: mp6's Seer Priest (`BF_BOTS_SEED=5`, 50.73 s), 1.16 m a frame down the 32 to 42 degrees of the south
/// hill, "walked off a ledge" 0.7 m high at (-1.9, -38.0), and with no stop to hold a body in the air flew on into the liquid that
/// burns at the hill's foot and died in it. The game's body follows a walkable slope at any pace, as `bot_climb` says of the way up. It isn't asked where
/// the end's floor is within a step, so a crack the ledge grace stands over takes no bot in (`bot_climb`'s seam). The campaign's
/// characters keep the frame's test.
fn bot_descend(a: &world::Arena, u: &Player, feet: f32) -> f32 {
    let (from, to, who) = (u.prev_xz, Vec2::new(u.position.x, u.position.z), world::Mover::of(u.controlled));
    let floor = |p: Vec2, feet: f32| bot_ground(a, p.x, p.y, feet, u.ledge_grace, who).map(|f| f.0);
    let length = from.distance(to);
    if !(GROUND_STEP..BOT_MOVE_MOST).contains(&length) || !floor(to, feet).is_some_and(|g| feet - g > STEP_UP) {
        return feet;
    }
    let steps = (length / GROUND_STEP).ceil() as usize;
    let mut down = feet;
    for k in 1..=steps {
        match floor(from.lerp(to, k as f32 / steps as f32), down) {
            Some(g) if down - g <= STEP_UP => down = g,
            _ => return feet,
        }
    }
    down
}

/// A deathmatch bot's feet lifted onto the ground where its move ends (#915, Reloaded's own; `feet` as `bot_climb` left
/// them, `stands`: with a floor within a step of them, `bot_ground`): a floor under its middle more than a step and no
/// more than two over the feet, which its body's lower half would be in; with no floor within a step of the feet, one
/// round its middle there too (the ledge grace's ring); where the body stands clear of the walls there (`Arena::clear`,
/// the ground loop's step-up rule, #285). The game's body is a vertical cylinder that meets a floor's triangles with
/// the whole of its height (FUN_00152d20: only a steep one is met from a raised base), from over the floor's plane, its
/// middle (the base and half the height) in front of it (#285), so it can't walk on under a floor at its knees; the
/// ground loop's floor test from a step over the feet finds the floor under that one instead, and the walls
/// (`Arena::move_body`) leave floors out. Two steps (1.0 m) is Reloaded's own bound, near the half height (0.95 m). On
/// main (3ee22e17) mp2's overlapping layers of ground at (-49.5, 57.0), the upper at 34.6 to 34.8 m and the lower going
/// on under it from 34.3 down to 33.2, took bots walking up from the lower on under the upper, where "no floor under
/// it" held them: the Seer Slave for 7.7 s from 96.20 s at (-50.4, 57.6) and again at (-49.3, 57.2), #869's rule
/// putting it on at 103.87 and 152.13 s (`BF_BOTS_SEED=5`). The ledge grace stood bots on the lower side of a step a
/// little over STEP_UP with their middle over the higher side and their feet under its floor: on main (546043a4) mp2's
/// ramp foot by h_07656217 held them with "no floor under it", the Confed Marine at (-19.7, 20.4) from 17.60 s until
/// #869's rule put it on at 20.07 (seed 3), Sgt. Gonzales at (-19.6, 19.9) for the match's last 3.1 s (seed 4). The
/// ring is left out where there's a floor within a step: on a first build of this change mp2's Brutus stood 0.7 m in a
/// seam of its ground at (-21.25, 23.33) for 6.8 s. None where there's no such ground (the edge of the map, a hole):
/// the stop holds the move as before.
fn bot_lift(a: &world::Arena, u: &Player, feet: f32, stands: bool) -> Option<f32> {
    let (x, z, who) = (u.position.x, u.position.z, world::Mover::of(u.controlled));
    let (low, top) = (feet + STEP_UP, feet + 2.0 * STEP_UP);
    let g = a.floor_at(x, z, top, who).map(|f| f.0).filter(|&g| g > low)
        .or_else(|| (!stands).then(|| a.floor_around(x, z, u.ledge_grace, low, top, who).map(|f| f.0)).flatten())?;
    a.clear(Vec2::new(x, z), BODY_RADIUS, g, g + BODY_HEIGHT, STEP_UP, who).then_some(g)
}

/// A deathmatch bot's floor at (x, z) with its feet at `feet` (#915; the ground loop's `here` and floor): the floor
/// under its middle within a step; where that one is more than a step down, a fall, the ledge grace's floor round its
/// middle first (`Arena::floor_around`, `grace` m round it, its ledge grace, and GRACE_DROP), and the one under its
/// middle only without it; with none under its middle, the grace's. Before a fall starts the game probes round the
/// character's feet (0.8 x its radius, 1.4 m tall) and any walkable triangle there keeps it standing (FUN_0012b950, the
/// ledge grace), so a crack narrower than the probe takes no one in; the ground loop takes the grace only where there's
/// no floor under the middle at all, and a crack's bottom is one. On main (3ee22e17) mp2's Hunter Lord dodged at 132.53
/// s over a crack that runs from (-44.4, -4.3) to (-44.3, -8.3), its bottom at 40.6 to 41.0 m in ground at 42.4 to
/// 42.8, and fell 1.6 m into it; from 141 s it ran in place along it, through the stuck rule's detours at 149.00 and
/// 157.73 s, until the third stuck put it on at 165.20 s (`BF_BOTS_SEED=6`). Nor does a dip no deeper than a step that
/// would hold it (#1057, `over_dip`). Everyone else keeps the ground loop's test: the game's rule is everyone's, and the
/// campaign's characters fall into such cracks as before.
fn bot_ground(a: &world::Arena, x: f32, z: f32, feet: f32, grace: f32, who: world::Mover) -> Option<(f32, Vec3, u8)> {
    let under = a.floor_at(x, z, feet + STEP_UP, who);
    match under {
        Some(f) if feet - f.0 <= STEP_UP => over_dip(a, (x, z), feet, f.0, grace, who).or(under),
        _ => a.floor_around(x, z, grace, feet - GRACE_DROP, feet + STEP_UP, who).or(under),
    }
}

/// A deathmatch bot's floor over a dip in the ground that would hold it (#1057, Reloaded's own; for `bot_ground`, with the
/// floor under its middle at `under`, no more than a step below the feet). Two places across from each other on the ledge
/// grace's ring, `grace` m round its middle, hold it up where the higher one's floor is over a step up from `under`, which
/// makes it a wall to a body that stands there (`Arena::move_body`), but not from the feet, and the lower one's is no more
/// than GRACE_DROP below the feet: it stands on the lower one, of several such pairs the lowest, as `Arena::floor_around`
/// has it. None where there's no such dip. mp2's ground has them where a bank meets the foot of a rock or of the next bank:
/// on the leg from h_ed785dfa to h_ee91855a it falls from 35.4 to 34.8 m within 0.4 m, and there the rock's side is 0.7 m
/// high, at (-20.6, 19.2); on the way to h_0bffcf16 it falls 0.5 m within 0.3 to a side of 0.7, at (-41.1, -13.2), and to
/// h_1140d287 0.4 m within 0.25 to one of 0.6, at (-43.8, -10.2). A bot's step at the captures' 15 frames a second, 0.2 to
/// 0.5 m, goes across. At 60, as the game is played, its feet went down into the dip with its middle, and the far side put
/// it back out each time. In 26 matches at that rate on mp2 and mp7 (`BF_BOTS_SEED` from 101) bots of v0.2.2 were held for
/// 2 s or more 25 times, 13 of them in these three dips; now none is held in one. The game's body is a vertical cylinder
/// that meets a floor's triangles with its whole width (FUN_00152d20), so its base comes to rest on both sides of a dip
/// that is narrower.
fn over_dip(a: &world::Arena, (x, z): (f32, f32), feet: f32, under: f32, grace: f32, who: world::Mover) -> Option<(f32, Vec3, u8)> {
    // (none with the feet on the floor under the middle: no floor within a step of them is over a step from that)
    if feet <= under {
        return None;
    }
    let side = |at: Vec2| a.floor_at(x + at.x, z + at.y, feet + STEP_UP, who).filter(|f| f.0 > under && f.0 >= feet - GRACE_DROP);
    (0..4).filter_map(|k| {
        let to = Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4) * grace;
        let (p, q) = (side(to)?, side(-to)?);
        let (low, high) = if p.0 < q.0 { (p, q) } else { (q, p) };
        (high.0 - under > STEP_UP).then_some(low)
    }).reduce(|a, b| if b.0 < a.0 { b } else { a })
}

/// A move down a steep face this frame (from `prev_xz` to where it is, its feet coming down
/// `face_drop` along it), followed in steps of at most GROUND_STEP as `ground_walk` follows the
/// ground: at the first point where there's a floor at the feet or no face under them (steep
/// terrain or a rock's flank, #285: the face's foot, a cliff past it) they stop this frame, their
/// feet where the move had brought them, so the ground loop lands them or lets them fall on from
/// there. Taken whole, a 15 fps frame's move carried them up to a metre past the foot before the
/// floor was seen, and the landing (and its damage) hung on the frame rate (#264). Their feet's
/// height where they stop.
fn face_walk(a: &world::Arena, u: &mut Player, feet: f32) -> f32 {
    let from = u.prev_xz;
    let to = Vec2::new(u.position.x, u.position.z);
    let length = from.distance(to);
    if !(GROUND_STEP..4.0).contains(&length) {
        return feet;
    }
    let steps = (length / GROUND_STEP).ceil() as usize;
    for k in 1..steps {
        let t = k as f32 / steps as f32;
        let p = from.lerp(to, t);
        let at = feet - u.face_drop * t;
        let floor = a.floor_at(p.x, p.y, at + FACE_TOUCH, world::Mover::of(u.controlled)).is_some_and(|f| at - f.0 <= FACE_TOUCH + u.face_drop / steps as f32);
        // (the face: steep terrain, or a rock's flank, #285)
        let top = at + FACE_TOUCH + u.face_drop;
        if floor || (a.slope_below(p.x, p.y, top).is_none() && a.flank_below(p.x, p.y, top, world::Mover::of(u.controlled)).is_none()) {
            u.position.x = p.x;
            u.position.z = p.y;
            u.position.y = at - GROUND;
            return at;
        }
    }
    feet
}

/// A body on a steep face (`slide_on_face`) whose feet are within this (m) of it, more than its
/// move along the face brought them down, is touching it. The demo's.
const FACE_TOUCH: f32 = 0.02;

/// The game's slide on the ground under `u` (normal `n`, collision `material`), see SLIDE_COS.
/// Moves `u` while sliding (its own movement this frame replaced, or blended back in as the
/// slide fades) and keeps the slide clip on. `g` is the ground where its own move took it, and
/// `start` the feet's height where the slide's move starts (`prev_xz`, where the last frame
/// stood it): its sweep's (#285), as the collision's sweep of the own move is.
fn slide(u: &mut Player, a: &world::Arena, g: f32, start: f32, n: Vec3, material: u8, dt: f32) {
    let here = Vec2::new(u.position.x, u.position.z);
    let own = here - u.prev_xz;
    // (the move the amount counts: none standing, `stands_still`)
    let moving = !stands_still(u) && own.length() > 1e-3 && own.length() < 1.0;     // (not a spawn's jump)
    let flagged = world::Arena::slides(material);
    let s = u.slide_active as usize;
    let lo = SLIDE_COS[1 - s];
    let mut f = (n.y - lo) / (SLIDE_COS[2] - lo);
    if flagged {
        f = f.max(0.5);
    }
    if f <= 0.0 || moving {
        u.slide_amount += f * SLIDE_RATE[s] * dt;
    }
    // downhill along the ground: gravity's part in the ground plane
    let along = (Vec3::NEG_Y + n * n.y).normalize_or_zero();
    let push = along * (1.0 - n.y) * SLIDE_PUSH;
    if u.slide_amount > 1.0 {
        u.slide_amount = 1.0;
        if flagged && !u.slide_active {
            u.slide_active = true;
            if std::env::var("BF_SLIDE_LOG").is_ok() {
                println!("  slide surface {:.0} deg (material {material:#04x})", n.y.clamp(-1.0, 1.0).acos().to_degrees());
            }
            u.slide_vel = push + Vec3::Y * SLIDE_DOWN;
        }
    } else if u.slide_amount <= 0.0 {
        u.slide_amount = 0.0;
        u.slide_active = false;
        u.slide_vel = Vec3::ZERO;
    }
    if !u.slide_active {
        return;
    }
    let target = u.slide_vel + push + Vec3::Y * (SLIDE_DOWN * dt);
    u.slide_vel += (target - u.slide_vel) * (SLIDE_EASE * dt).min(1.0);
    u.slide_vel = u.slide_vel.clamp_length_max(SLIDE_MAX_SPEED);
    let mv = u.slide_vel * dt * u.slide_amount;
    let slid = u.prev_xz + Vec2::new(mv.x, mv.z);
    // fading out: the player's own movement comes back, the more the more they face downhill
    let to = if u.slide_amount >= SLIDE_RELEASE { slid } else {
        let facing = Vec2::new(-u.yaw.sin(), -u.yaw.cos());
        let w = (facing.dot(Vec2::new(u.slide_vel.x, u.slide_vel.z).normalize_or_zero()).max(0.0)
                 * (SLIDE_RELEASE - u.slide_amount) / SLIDE_RELEASE).clamp(0.0, 1.0);
        slid + (here - slid) * w
    };
    // blocked: the game ends the slide when the sweep achieves under a tenth of the move asked
    // (FUN_0012cd10 -> FUN_0012bf40): a wall, the edge of the map, or flat slide-flagged
    // ground, where the slide only presses down into the floor. The slide's move swept as the
    // character's own is (`Arena::move_body`, #285: not into a rock at the canyon's foot), from
    // the feet where it starts (from the ground the own move reached, down a slope, the slope's
    // twin facing into the ground would have the feet in front of it and push them back up)
    let asked = to - u.prev_xz;
    let to = a.move_body(u.prev_xz, to, BODY_RADIUS, start, start + BODY_HEIGHT, STEP_UP, None, world::Mover::of(u.controlled));
    let kept = if asked.length() > 1e-5 { ((to - u.prev_xz).length() / asked.length()).min(1.0) } else { 1.0 };
    let floor = a.floor_at(to.x, to.y, g + STEP_UP, world::Mover::of(u.controlled));
    let across = Vec2::new(mv.x, mv.z).length() * kept;
    match floor {
        Some((g2, _, _)) if across >= SLIDE_BLOCKED * mv.length() => u.position = Vec3::new(to.x, g2 - GROUND, to.y),
        _ => {
            u.slide_active = false;
            u.slide_amount = 0.0;
            u.slide_vel = Vec3::ZERO;
            return;
        }
    }
    let down = Vec2::new(along.x, along.z);
    if down.length() > 1e-3 {
        u.slide_yaw = (-down.x).atan2(-down.y);
    }
    u.sliding = SLIDE_HOLD;
}

/// Whether `u` stands with no ground move of its own this step, for the slide's amount (`slide`):
/// idle on its feet or kneeling, not sliding, no motion of an enemy's own playing (an MT_KNOCKDOWN
/// or a dodge moves by its root, FUN_0012cb40). The game's slide update counts the step's
/// ground move (FUN_0012cd10 hands FUN_0012c020 what FUN_0012c6c0 or FUN_0012cb40 moved the body
/// by), and a standing character has none: MT_IDLE has no ground speed (FUN_0012c6c0) and isn't
/// moved by its clip's root (FUN_0012cb40). So neither the idle clip's root sway, which the
/// demo's root motion moves the body by, nor a push from a squadmate or a wall builds a slide up
/// under a character standing on slide-flagged ground: one did, and slid off turned downhill
/// with no input (#294: on sdm_e34's 36-degree face at (23, 10), Flint after 42 s, Tex after 83 s).
fn stands_still(u: &Player) -> bool {
    !u.slide_active && u.gait == Gait::Idle && matches!(u.action, Action::None | Action::Crouched)
        && u.enemy.motion.is_none() && u.enemy.drive.is_none()
}

/// The character's velocity as it dies, which its ragdoll starts with (FUN_00127290: in the air
/// (movement modes 2 / 3) its air velocity, char+0x6ec; else its mover's, char+0x470).
fn death_velocity(u: &Player) -> Vec3 {
    if u.action.airborne() { Vec3::new(u.air_velocity.x, u.vy, u.air_velocity.z) } else { u.last_velocity }
}

/// Write a pose (local transforms) to a character's joints.
fn apply_pose(l: &Loaded, local: &[(Quat, Vec3)], transforms: &mut Query<&mut Transform>) {
    for (e, (q, t)) in l.joints.iter().zip(local) {
        if let Ok(mut tr) = transforms.get_mut(*e) {
            tr.rotation = *q;
            tr.translation = *t;
        }
    }
}

/// Where a ragdoll's body lies (world: its root body, the character's node, which 0x1271a0 keeps
/// on it), and its thud on the ground (the surface's landing sound, once, when the root comes
/// down: `Ragdoll::landed`).
fn body_thud(r: &ragdoll::Ragdoll, thud: &mut bool, body_at: &mut Option<Vec3>, land: &[u32], queue: &mut Vec<(u32, f32)>, rng: &mut u32) {
    *body_at = Some(r.root());
    if !*thud && r.landed() {
        *thud = true;
        if !land.is_empty() {
            *rng ^= *rng << 13;
            *rng ^= *rng >> 17;
            *rng ^= *rng << 5;
            queue.push((land[*rng as usize % land.len()], 0.9));
        }
    }
}

/// Damage `u` (hit at `at`, world, by `ammo`, -1 for a blast; `cause` what its record says of
/// whom and how, play_chatter.rs `Cause`): blood; its hurt line through the chatter gate (by
/// FUN_00125ad0's table); at 0 they die (the death cry and the killer's line, the body goes limp
/// with `push`); a squad member that lives sidesteps by its command mode's personality
/// (play_squad_hit.rs). Nothing knocks a living one down: the game has no such reaction for the
/// squad (#471).
fn hurt(u: &mut Player, game: &Game, amount: f32, cause: chatter::Cause, push: Vec3, at: Vec3, ammo: i64) {
    take_hit(u, game, amount, cause, push, at, ammo, false);
}

/// A liquid's hit on `u` (play_liquids.rs), at `at` (the record's point: the character's
/// position): as `hurt`, through the same handler (each game frame's share too, as the game's
/// liquid sends every one to it, 0x221780), but it floors nobody (take03 of #146: thirteen entry
/// hits of 30 left Brutus walking) and its blood is the game's decals alone (`Bleed::burn`:
/// FUN_00124a70 runs after any hit on a character, but there's no weapon's impact: no particles,
/// no hit effect or sound). No push (the record's direction is straight down, 0x221780). Each
/// hit, the entry's and every frame's share, asks its hurt line (a liquid's record: no attacker,
/// +0x5c bit 2, ef32191d): its 20 s replay delay keeps it to one, at the entry (todo/5-liquid-sounds
/// leads §4.3: a 0.5-0.7 s voice-like burst after the first entry hit in both takes, and nothing
/// between the foot events after it while Brutus stands burning).
fn burn(u: &mut Player, game: &Game, amount: f32, at: Vec3) {
    take_hit(u, game, amount, chatter::Cause::liquid(liquids::DTYPE_FLAME), Vec3::ZERO, at, -1, true);
}

/// `hurt` and `burn`'s hit: `liquid` for a liquid's (`burn`). Its hurt line is asked before the hit
/// points go down (CBT_DAMAGED: FUN_00125ad0 reads them before FUN_002232d0 takes the hit off),
/// the death's lines after.
#[allow(clippy::too_many_arguments)]
fn take_hit(u: &mut Player, game: &Game, amount: f32, cause: chatter::Cause, push: Vec3, at: Vec3, ammo: i64, liquid: bool) {
    // (nor while a cutscene has the world: the damage handler 0x125600 leaves at once while the
    // world's +0xc50 bit 4 is set, play_script.rs; nor one not in the world yet)
    // (nor the driver parked in a hummer, whatever it is: #649, vehicles::safe_inside)
    if u.dead || amount <= 0.0 || script::in_cutscene() || u.absent || vehicles::safe_inside(u) {
        return;
    }
    // (#951: a deathmatch bot knows whoever hurts it, one its shield keeps it from too: play_brain.rs `hit_by`)
    brain::hit_by(u, cause.by);
    let dir = push.normalize_or(Vec3::Y);
    // an enemy's stamina shield takes it first (#129, play_enemies.rs: the deathmatch Shrikes');
    // one it takes whole draws no blood (the shield's look instead) and no CBT_DAMAGED
    let amount = enemies::absorb(u, game, amount);
    if amount <= 0.0 {
        u.blood.push(Bleed { at, dir, ammo, a: 0.0, hp_left: u.health, shielded: true, record: None, burn: liquid });
        return;
    }
    // (a hit that vaporises makes no voice line at all: not the hurt line for the killing hit,
    // and not the death's lines below; the only sound is the carrier blast's, #147)
    let vaporising = amount >= u.health && cause.damage_type == ragdoll::BIOREACTIVE && !invincible::protects(u);
    if !vaporising {
        chatter::hurt_line(u, cause, amount);
    }
    u.lose_health(amount);
    // (the bio build-up: a type-3 record's amount after every factor, char+0x554, 0x1257dc; the
    // game adds it to a body already dead too, which the early return above keeps out until the
    // corpse rule's slice, #419)
    if cause.damage_type == ragdoll::BIOREACTIVE {
        u.bio = (u.bio + amount).min(u.max_health);
        if std::env::var("BF_BIO_LOG").is_ok() {
            println!("  bio {:.1} of {:.0}", u.bio, u.max_health);
        }
    }
    // (the game's blood decals size by the amount over the type's damage-multiplier, and by the
    // hit points left after it: FUN_00124a70, play_fx.rs)
    let a = amount / damage::damage_multiplier(game, u).max(1e-3);
    u.blood.push(Bleed { at, dir, ammo, a, hp_left: u.health, shielded: false, record: None, burn: liquid });
    if std::env::var("BF_COMBAT_LOG").is_ok() {
        println!("hit {}{} for {amount:.1} -> {:.1} hp at {at:.2} by ammo type {ammo}", unit_name(u),
                 u.npc.map_or(String::new(), |n| format!(" (NPC {})", n.id)), u.health);
    }
    if u.health <= 0.0 {
        // (a Molotov Mutant's death by his own Self-Destruct: credited to the hostile mutant whose
        // lunge met his, or his own, which takes no point off in a deathmatch: #884, #885, Reloaded's
        // own rules, play_molotov_mutant.rs `credit`)
        let cause = molotov::credit(u, cause);
        u.dead = true;
        u.death_push = push;
        u.killer = cause.by;
        u.killer_slot = cause.slot;
        u.killer_turret = cause.object_attacker;
        u.fire = false;
        u.aim = false;
        // (a type-3 kill is vaporised, not ragdolled: the damage handler clears the ragdoll-deaths
        // byte around the record, 0x1257a7, and FUN_001252b0 takes the body out; #366's take02)
        u.vaporised = vaporising;
        if u.vaporised {
            u.vaporise = Some((u.position, cause.by, u.max_health, cause.slot));
        }
        // the stats' kill, score and death (FUN_00125f40, from the CBT_DEAD handler FUN_00115f90 at
        // 0x116028: a vaporise's too, #214, play_stats.rs), and a deathmatch's slots' (#853,
        // play_slots.rs)
        stats::died(u, cause);
        slots::died(u, cause);
        // the death's lines (FUN_00125f40): its cry, an enemy's from its type's chatter library
        // too, and its killer's line; a teammate's reply is the cry's response (play_chatter.rs).
        // A vaporised body says none, as #147 read it: the vaporise's effect lists no sound and the
        // only sound is the carrier blast's own (play_bio.rs); the death's own cry wasn't traced.
        // Why isn't settled: FUN_001252b0, which the damage handler 0x125600 calls for a type-3
        // hit, takes the body out, but the CBT_DEAD chain (FUN_002232d0 -> FUN_002230a0 ->
        // FUN_000e4190), and with it FUN_00125f40, runs for a type-3 death too, as the stats' count
        // above takes it (todo/214 leads §11); #214's shot list A12 listens for the cry
        if !u.vaporised {
            chatter::death(u, cause);
        }
        // (a character's brain tells the friends within 15 m of its death, when a character killed it:
        // EVT_FRIEND_DEATH_NOISE, the handler's death case 0x3e670, play_alarm.rs)
        if let Some(killer) = cause.by {
            alarm::died(u, killer);
        }
        return;
    }
    // what the brain makes of a hit that didn't kill: an enemy by its personality (#129: a stun or a
    // knock-down clip, play_enemies.rs), an AI squad member by its command mode's (a dodge or nothing:
    // play_squad_hit.rs, #471; the controlled character's brain is off, so it does nothing). A
    // liquid's hit has no attacker and draws nothing for either (take03 of #146: thirteen entry hits
    // of 30 left Brutus walking; an enemy's reaction to one isn't filmed). A damage trigger's record
    // has a null attacker (`Cause::null_attacker`), and so does a turret's instant ray (#549): an enemy that knows no
    // enemy draws nothing from either
    if !liquid {
        if enemies::enemy(u) {
            enemies::damaged(u, game, amount, dir, cause.null_attacker);
        } else {
            squad_hit::hit(u, game, &cause);
        }
    }
}

/// Distance along a ray to a standing character (an upright cylinder of BODY_RADIUS from the
/// ground to BODY_HEIGHT), if hit within `max`. None for one lying limp, thrown out of a hummer
/// that rolled over (#668, play_vehicle_seated.rs `lying`): it isn't standing there, and the
/// demo's own rule, a moment before it gets up, is that a shot passes it.
fn ray_body(origin: Vec3, dir: Vec3, u: &Player, max: f32) -> Option<f32> {
    if vehicle_seated::lying(u) {
        return None;
    }
    ray_cylinder(origin, dir, u.position + Vec3::Y * (GROUND + u.height), max)
}

/// `ray_body` for the body standing with its feet at `feet` (a character's, or `Seen::feet`): the
/// distance along the ray (`dir` a unit vector) to the upright cylinder of BODY_RADIUS from `feet`
/// up to BODY_HEIGHT, if hit within `max`.
fn ray_cylinder(origin: Vec3, dir: Vec3, feet: Vec3, max: f32) -> Option<f32> {
    let (o, d) = (Vec2::new(origin.x - feet.x, origin.z - feet.z), Vec2::new(dir.x, dir.z));
    let a = d.length_squared();
    if a < 1e-8 {
        return None;
    }
    let (b, c) = (o.dot(d), o.length_squared() - BODY_RADIUS * BODY_RADIUS);
    let disc = b * b - a * c;
    if disc < 0.0 {
        return None;
    }
    let t = (-b - disc.sqrt()) / a;
    let t = if t < 0.0 { (-b + disc.sqrt()) / a } else { t };
    let y = origin.y + dir.y * t - feet.y;
    (t > 0.05 && t < max && (0.0..BODY_HEIGHT).contains(&y)).then_some(t)
}

/// Collision: characters are circles (BODY_RADIUS) on the ground: pushed out of the pillars and
/// apart from each other (the player - units[0] when `player_first` - gives way less). On a map
/// one left in a rock is taken out of it first (`out_of_rocks`), then each one's move is swept
/// from where the last frame left it (`prev_xz`) against the walls (`walls`), and so is each
/// push apart after it, so nothing takes a body through a wall or into a rock (#285).
fn collide(units: &mut [&mut Player], player_first: bool) {
    let arena = world::arena();
    if let Some(a) = arena.as_deref() {
        out_of_rocks(a, units);
    }
    // (where each one's sweep starts: last frame's place, then where the last sweep left it)
    let mut from: Vec<Vec2> = units.iter().map(|u| u.prev_xz).collect();
    for _ in 0..2 {
        for u in units.iter_mut() {
            for c in pillars() {
                let half = 0.3 + BODY_RADIUS;
                let d = u.position - c;
                if d.x.abs() < half && d.z.abs() < half && u.height < 3.0 {
                    if half - d.x.abs() < half - d.z.abs() {
                        u.position.x = c.x + half * d.x.signum();
                    } else {
                        u.position.z = c.z + half * d.z.signum();
                    }
                }
            }
        }
        if let Some(a) = arena.as_deref() {
            walls(a, units, &mut from, player_first);
        }
        for i in 0..units.len() {
            let (a, b) = units.split_at_mut(i + 1);
            let u = &mut a[i];
            for (k, v) in b.iter_mut().enumerate() {
                let d = Vec2::new(u.position.x - v.position.x, u.position.z - v.position.z);
                let dist = d.length();
                if dist < 2.0 * BODY_RADIUS {
                    let dir = if dist > 1e-4 { d / dist } else { Vec2::new(1.0, (k as f32).sin()).normalize() };
                    let push = 2.0 * BODY_RADIUS - dist;
                    let share = if i == 0 && player_first { 0.2 } else { 0.5 };
                    u.position += Vec3::new(dir.x, 0.0, dir.y) * push * share;
                    v.position -= Vec3::new(dir.x, 0.0, dir.y) * push * (1.0 - share);
                }
            }
        }
    }
    // (the last push apart swept too)
    if let Some(a) = arena.as_deref() {
        walls(a, units, &mut from, player_first);
    }
}

/// Each of `units` moved from `from` (its own) to where it is now, swept against the walls
/// (`Arena::move_body`, #285: the game's sweep, FUN_00153810, stops a move before it passes
/// through a face, so a sprint, a dodge or a dive can't carry a body into a rock). Not
/// off the steep face they're on or stepping onto, which they slide down (#264, `slide_on_face`;
/// for the player or one in the air: one the AI steers keeps to floors, and the face stays a wall
/// that turns it along the slope). One in the air whose move across would end in a rock's solid
/// (into a rock's slope, which isn't a wall, rising over its feet faster than it falls) stays
/// where it was across and comes down on the slope, where the game's sweep takes it along it; one
/// on its feet is the ground loop's, which may yet stand it on the rock. (The fall's drop isn't
/// swept: one over a rock's steep side is stood on it by the ground loop, `Arena::flank_below`,
/// and one that drops into a rock anyway is taken out at the start of the collision,
/// `out_of_rocks`, before it's drawn.) One out of the world (`Player::absent`) stays where it is.
fn walls(a: &world::Arena, units: &mut [&mut Player], from: &mut [Vec2], player_first: bool) {
    for (i, u) in units.iter_mut().enumerate() {
        if u.absent {
            continue;
        }
        let feet = u.position.y + GROUND + u.height;
        let (x, z) = (u.position.x, u.position.z);
        let steps_on = (player_first && i == 0) || u.action.airborne();
        let face = u.face.or_else(|| steps_on.then(|| a.floor_at(x, z, feet + STEP_UP, world::Mover::of(u.controlled)).is_none().then(|| a.slope_below(x, z, feet + STEP_UP)).flatten()).flatten().map(|s| s.1));
        let who = world::Mover::of(u.controlled);
        let mut at = a.move_body(from[i], Vec2::new(x, z), BODY_RADIUS, feet, feet + BODY_HEIGHT, STEP_UP, face, who);
        // (BF_HELD_LOG: what held the controlled character's move short, #292)
        if u.controlled && at.distance(Vec2::new(x, z)) > HELD_SHORT && std::env::var("BF_HELD_LOG").is_ok() {
            let by: Vec<String> = a.holding(at, Some(Vec2::new(x, z)), BODY_RADIUS, feet, feet + BODY_HEIGHT, STEP_UP, face, who).into_iter()
                .map(|b| body_name(a, b)).collect();
            println!("t {:.2}: {} held {:.2} m short at ({:.2}, {:.2}, {:.2}) by {}", u.sim_time, unit_name(u), at.distance(Vec2::new(x, z)),
                     at.x, feet, at.y, if by.is_empty() { "nothing it touches (slid off its way)".to_string() } else { by.join(", ") });
        }
        if u.action.airborne() && a.inside_span(at, feet + STEP_UP, feet + BODY_HEIGHT).is_some()
            && a.inside_span(from[i], feet + STEP_UP, feet + BODY_HEIGHT).is_none() {
            at = from[i];
        }
        u.position.x = at.x;
        u.position.z = at.y;
        from[i] = at;
    }
}

/// Each of `units` in a rock's solid where the last frame left it (`Arena::out_of_rock`, #285:
/// put there by a spawn or a test teleport, or by this frame's fall, which isn't swept, dropping
/// it past a rock's side it slid off) is taken out to the nearest place clear of it, its feet on the
/// floor there unless it's in the air, and its move this frame is over (`prev_xz` there too: the
/// ground loop follows none). One out of the world (`Player::absent`) stays where it is.
/// BF_INSIDE_LOG logs it.
fn out_of_rocks(a: &world::Arena, units: &mut [&mut Player]) {
    for u in units.iter_mut() {
        if u.absent {
            continue;
        }
        let feet = u.position.y + GROUND + u.height;
        let Some(out) = a.out_of_rock(u.prev_xz, BODY_RADIUS, feet, feet + BODY_HEIGHT, STEP_UP, world::Mover::of(u.controlled)) else { continue };
        if std::env::var("BF_INSIDE_LOG").is_ok() {
            println!("t {:.2}: {} taken out of a rock from {:.2} to {:.2} (feet {feet:.2}, the floor there {:.2?})", u.sim_time, unit_name(u),
                     u.prev_xz, out.at, out.floor);
        }
        u.position.x = out.at.x;
        u.position.z = out.at.y;
        u.prev_xz = out.at;
        if let Some(g) = out.floor.filter(|_| !u.action.airborne()) {
            u.position.y = g - GROUND;
            u.height = 0.0;
        }
    }
}

/// The seed of a shooter's fire loop (play_shots.rs `FireState::run`): the demo's own hash of
/// its character and, for a test tool's or a trigger's NPC, its number (the primes 7919 and
/// 104729 are the demo's). Wrapping, as a hash: a number above ~41,000 overflowed a u32 (#229);
/// below that the seeds are what they were.
fn shot_seed(character: usize, npc: Option<u32>) -> u32 {
    (character as u32).wrapping_mul(7919).wrapping_add(npc.map_or(0, |id| id.wrapping_mul(104_729)))
}

/// The slot the weapon switch draws with slot `weapon` in hand: the next one, round, where there is another and it has a gun
/// (`HeldWeapon::empty`, #930), else None (FUN_0011e130 asks the slot holders for a stowed gun, FUN_00122da0 and its siblings).
/// play_hud.rs's "switch to <weapon>" hint asks it too (#946), so it names no empty slot and never the gun already in hand.
fn switch_target(weapons: &[HeldWeapon], weapon: usize) -> Option<usize> {
    let to = (weapons.len() > 1).then(|| (weapon + 1) % weapons.len())?;
    (!weapons[to].empty).then_some(to)
}

/// The switch to `p`'s other weapon starts (the weapon switch's press, `step_player`; a script's
/// CT_TOGGLE_WEAPON, `toggle_weapon`): its switch clip, or a swap at once without one. Not while
/// busy, nor during a skill's toggle overlay either: one overlay at a time is the demo's choice
/// (the game queues a toggle overlay only into a free overlay slot, char+0x218 or +0x244,
/// 0x12253a-0x122587; whether a switch waits for one isn't traced). Nor while the skill's overlay
/// filter refuses the switch's overlay (Tex's berserk, `skills::overlays_blocked`), nor while the
/// skill says the character isn't free (FUN_0011e130 asking FUN_00117210: Flint's targeting on,
/// `skills::lets_act`). Nor, the demo's own (#410, play_reach.rs), while one of Kingman's hands is on its
/// way to or from its hip (a swap mustn't start while a hand is mid-reach). Nor through a Power
/// Blade swing (#145, play_power_blade.rs: its overlay is the one that plays). Nor to a slot with no
/// gun in it (`HeldWeapon::empty`, #930), so never for a character with one gun. Whether it started.
fn start_switch(p: &mut Player, l: &Loaded) -> bool {
    if !(l.weapons.len() > 1 && p.switching.is_none() && p.reloading.is_none() && p.throwing.is_none() && p.using.is_none()
        && p.skill.toggling.is_none() && p.blade.is_none() && !skills::overlays_blocked(p) && skills::lets_act(p) && !p.reach.busy()) {
        return false;
    }
    // (the game's slot change FUN_0011e130 asks the slot holders for a stowed gun, FUN_00122da0, FUN_00122940 and FUN_00122b20
    // by the pickup mode, and says no without one: no sound, no weapon list, the burst kept)
    let Some(to) = switch_target(&l.weapons, p.weapon) else { return false };
    p.fire_state.reset_burst(0);                        // FUN_0022dc00
    // the two sounds are the HUD's: the weapon panel's rows (vtables 0x39f0b8 / 0x39f078, their
    // update 0xcb970) watch the slot in hand (inventory +0x1cc / +0x1d0) of their HUD entry's
    // character (entry+0xe0; every squad member has an entry, and every entry's rows update),
    // and their state setter FUN_000cbec0 plays ff820fda / e1e97460 (0xcbfda) through
    // FUN_000bb220 as a row leaves or takes the hand. FUN_000bb220 plays a squad member's entry's
    // sound only when a player slot controls that member (0x8cf60), so only the controlled
    // character's switch is heard: an AI member's, as a script's toggle of e40's Hawk and
    // Brutus, is silent (the opening plays its own sound-triggers). A cutscene doesn't silence
    // the controlled one's (#282): the entries update every frame of play (0x7a140) and the
    // cutscene's HUD hide is the HUD's alpha (FUN_000b8e30), not the rows' hidden bit, the one
    // FUN_000bb220 reads
    if p.controlled {
        p.sound_queue.push((SWITCH_SOUNDS[0], 0.9));
        p.switch_sound_in = SWITCH_SOUND_GAP;
    }
    p.open_list();
    if to < 2 && l.switch_clips[to].is_some() {
        p.switching = Some(Switching { to, time: 0.0, dropped: false, grabbed: false });
        p.aim_hold = 0.0;
    } else {
        // no clip: swap at once
        p.weapon = to;
        p.weapon_dirty = true;
    }
    true
}

/// CT_TOGGLE_WEAPON (9) sent to `p` (the command handler 0x122040's case at 0x12258c: out of the
/// scope, then the slot change FUN_0011e130): a script's code 100 (play_script.rs). The switch
/// starts as the press starts it (`start_switch`). Whether it started.
fn toggle_weapon(p: &mut Player) -> bool {
    let Some(l) = p.loaded.take() else { return false };
    p.leave_scope();
    let started = start_switch(p, &l);
    p.loaded = Some(l);
    started
}

/// One character's step of the frame: its clock, input, motion, clips and pose, the face over the
/// body (`faces::step`), written to its joints. Its face controller ticks in it: the game ticks each
/// living character's controller once an update (FUN_0011caa0 at 0x11dc87).
fn step_player(p: &mut Player, l: &Loaded, game: &Game, kits: &[grenade::GrenadeKit], dt: f32, transforms: &mut Query<&mut Transform>) {
    p.sim_time += dt;
    // (the character update counts the cautious-idle timer down after the AI update, for every character: #620, #932,
    // play_idle_pick.rs)
    idle_pick::tick(p, dt);
    // (a rider drawn in a hummer's seat, #668, play_vehicle_seated.rs: its seat for this step, nothing that moves it, a kneeler
    // crouched at once)
    vehicle_seated::before_step(p, l);
    // (the heading the step starts from, for BF_HEADING_LOG)
    let yaw_was = p.yaw;
    // a special use under way (#145, play_special_use.rs): its frame, and while it runs the input is
    // the use's (the walk to the use point, else none)
    special_use::step(p, l, game, dt);
    // a Power Blade swing under way (#145, play_power_blade.rs): its clip's time and events
    power_blade::step(p, l, game, dt);
    if p.next_surface && !game.surfaces.is_empty() {
        p.surface = (p.surface + 1) % game.surfaces.len();
    }
    let surface = game.surfaces.get(p.surface).cloned().unwrap_or_default();
    // an enemy's own motion (#129, play_enemies.rs): a hit reaction or the test hook's drive,
    // played in place of the gait, its own inputs dropped meanwhile
    // (or, with none, the clip a script's 104 started: play_script_body.rs)
    let scripted = enemies::step(p, l, game, dt).or_else(|| script_body::clip_step(p, l, game, dt));
    // a skill that holds the move stick under the run (Flint's targeting, 0.55: FUN_001195c0
    // through its +0x38) walks, as in the scope: no run, no sprint. Only this frame's gait takes
    // it (the inputs stay as read: the autopilot doesn't set the walk again each frame). Two of
    // the demo's choices: the AI's Flint walks too (the game's cap is on the stick's way,
    // FUN_001195c0), and the sprint (the game's dash) is barred with the pistol as well, where the
    // game's dash command comes from the stick before the cap (0x134f52) and her own motions,
    // which the pistol keeps, have a dash (not filmed)
    let capped = skills::move_capped(p);
    let (sprint, walk) = (p.sprint && !capped, p.walk || capped);

    // camera-relative directions (camera yaw 0 looks down -Z)
    let fwd = Vec3::new(-p.cam_yaw.sin(), 0.0, -p.cam_yaw.cos());
    let right = Vec3::new(p.cam_yaw.cos(), 0.0, -p.cam_yaw.sin());
    let input = p.move_input;
    // (no move from the stick while a weapon pickup's clip holds the character where it stands:
    // FUN_001195c0 skips the move and the turn while the playing overlay has h_f6a410e6,
    // `weapon_pickups::GunUse::holds_still`, #293; nor while the motion a skill's toggle asked for
    // does, the MOTION's own h_f6a410e6: the Wrath's `spirit` pose, `skills::holds_still`, #208)
    let moving = input.length() > 0.1 && !p.gun_use.as_ref().is_some_and(|u| u.holds_still()) && !skills::holds_still(p);
    let dir = if moving { (right * input.x + fwd * input.y).normalize() } else { Vec3::ZERO };
    let dir_yaw = (-dir.x).atan2(-dir.z);
    // (the step's own turns of the body, to the stick, the aim, a settle heading, a slide or a throw: none for a body
    // its drive turned this frame, which is its move's, FUN_001195c0's target taken by the step at 0x11d7fb, and
    // which nothing else turns while the character moves (`enemies::State::steered`, #444: a gun-up enemy's body was
    // pulled to its aim here at 9 rad/s and back to its move by the drive, ran crabwise and shook); nor for one in a hummer's seat, which
    // its seat turns (#679: its aim turns its upper body, play_vehicle_seated.rs)
    let steered = p.enemy.steered || vehicle_seated::seated(p);
    let turn_to = |yaw: &mut f32, want: f32, rate: f32| {
        if !steered {
            *yaw = wrap_angle(*yaw + wrap_angle(want - *yaw).clamp(-rate * dt, rate * dt));
        }
    };
    let dur = |c: Option<usize>| c.map(|c| l.model.anims[c].duration).unwrap_or(0.3);
    let c = &l.clips;
    let four = p.on_all_fours && c.leg4_launch.is_some();
    // the held weapon's stance set (kneel and dive clips)
    let stance = &c.slots[stance_of(l, p.weapon)];
    // the special motions while a skill's toggle has taken them (SpecialClips, play_skills.rs:
    // Tex's berserk set, Flint's sniper set): their own jump (Tex's) and slide; no crouch, dash,
    // dodge or dive, which they have no transition to, nor a jump in Flint's
    let special = if p.skill.special_motions { c.special.as_ref() } else { None };
    let (jump_crouch, jump_launch, jump_fall, jump_land, slide_clip) = match special {
        Some(s) => (s.jump_crouch.or(c.jump_crouch), s.jump_launch.or(c.jump_launch), s.jump_fall.or(c.jump_fall),
                    s.jump_land.or(c.jump_land), s.slide.or(c.slide)),
        None => (c.jump_crouch, c.jump_launch, c.jump_fall, c.jump_land, c.slide),
    };
    // a crouch asked for in them is dropped, not kept for after the off: the demo's choice until
    // a take shows what the game does with one (#35's shot T3); kept, he'd drop into a crouch at
    // the off. Switched on kneeling, Flint gets up through her crouch2stand into the sniper idle:
    // also the demo's, where ms_flint.xml's crouch idle has its type 45 transition straight to
    // `Sc_w1_sniper_idle` (with the motion blend; not filmed)
    if special.is_some() {
        p.crouch_wanted = false;
    }
    // (the crouch command's gate, 0x134df6, is on the key, not here: Z and the test hooks ask
    // `skills::lets_act` before they toggle `crouch_wanted` in `read_input`, so a crouch asked for
    // before a skill came on is the skill's to end: the Wrath's `start_pose` and the `special`
    // motions above stand the character up, #208)
    let crouch_wanted = p.crouch_wanted;
    // (the Wrath's pose, the MT_TOGGLE_SPECIAL MOTION, has a transition to the fall alone: no dodge
    // and no jump from it)
    let posing = skills::holds_still(p);
    let dodge_pressed = p.dodge_pressed && special.is_none() && !posing;
    // (an AI member's dodge side, `squad_ai`'s: taken every frame, so none is left over for a key's)
    let dodge_side = p.dodge_side.take();

    // ---- actions: dodge and the jump chain (crouch -> launch -> fall -> land) ----
    p.action_left -= dt;
    p.jump_buffer = if p.jump_pressed && !posing { 0.4 } else if posing { 0.0 } else { p.jump_buffer - dt };
    let start_launch = |p: &mut Player| {
        p.action = Action::JumpLaunch;
        p.action_left = dur(if four { c.leg4_launch } else { jump_launch });
        // (the game's launch as its steps carry it: JUMP_TAKE_OFF)
        p.vy = JUMP_TAKE_OFF;
        p.air_velocity = Vec3::new(p.last_velocity.x, 0.0, p.last_velocity.z);
        p.fall_from = p.position.y + GROUND;
        p.sound_queue.push((l.jump_sound, 1.0));
    };
    match p.action {
        Action::JumpCrouch if p.action_left <= 0.0 => start_launch(p),
        Action::JumpLaunch if p.action_left <= 0.0 => p.action = Action::JumpFall,
        Action::Dodge { .. } | Action::JumpLand | Action::Rising | Action::Dive if p.action_left <= FADE => p.action = Action::None,
        Action::Crouching if p.action_left <= FADE => p.action = Action::Crouched,
        // (moving, it crouch-walks where the stance has one, else stands)
        Action::Crouched if !crouch_wanted || (moving && stance.cr_walk.is_none()) || p.jump_buffer > 0.0 || dodge_pressed => {
            p.action = Action::Rising;
            p.action_left = dur(stance.crouch2stand);
            if stance.crouch2stand.is_none() {
                p.action = Action::None;
            }
        }
        _ => {}
    }
    let grounded = !p.action.airborne();
    // a grenade close by: dive away (out of a kneel too)
    if let Some(from) = p.dive_from.take() {
        if grounded && matches!(p.action, Action::None | Action::Crouching | Action::Crouched) && stance.dive.is_some() && special.is_none() {
            let away = Vec3::new(p.position.x - from.x, 0.0, p.position.z - from.z).normalize_or(Vec3::Z);
            p.yaw = (-away.x).atan2(-away.z);
            p.action = Action::Dive;
            p.action_left = dur(stance.dive);
            // (GOAL_DIVE's start sets the DODGE cooldown to 7 s: its blast draws no dodge, #471)
            squad_hit::dived(p);
            if std::env::var("BF_COMBAT_LOG").is_ok() {
                println!("  dive: {} away from {from:.1}", unit_name(p));
            }
            p.crouch_wanted = false;
            p.still_time = 0.0;
        }
    }
    // (a jump pressed in motions with no transition to one is dropped: Flint's sniper set)
    if special.is_some_and(|s| !s.jumps) {
        p.jump_buffer = 0.0;
    }
    if grounded && matches!(p.action, Action::None) {
        if p.jump_buffer > 0.0 {
            p.jump_buffer = 0.0;
            if moving {
                start_launch(p);                             // running jump: straight into the launch
            } else {
                p.action = Action::JumpCrouch;
                p.action_left = dur(jump_crouch);
                if jump_crouch.is_none() {
                    start_launch(p);
                }
            }
        } else if crouch_wanted && moving && stance.cr_walk.is_some() && stance.crouch_idle.is_some() {
            // crouching on the move: straight into the crouch walk
            p.action = Action::Crouched;
        } else if crouch_wanted && !moving && stance.stand2crouch.is_some() && stance.crouch_idle.is_some() {
            p.action = Action::Crouching;
            p.action_left = dur(stance.stand2crouch);
        } else if dodge_pressed {
            let side = if moving { wrap_angle(dir_yaw - p.yaw).sin() } else { -input.x };
            let left = dodge_side.unwrap_or(side > 0.0);
            // (the stance of the gun in hand now: its clip to the roll's end, `Player::dodge_stance`)
            if let Some(clip) = if left { stance.carry.dodge_left } else { stance.carry.dodge_right } {
                p.action = Action::Dodge { left };
                p.dodge_stance = stance_of(l, p.weapon);
                p.action_left = l.model.anims[clip].duration;
                p.queue_any(&surface.slide, 0.7);
            }
        }
    }

    // ---- weapons: switch and fire ----
    let armed = !l.weapons.is_empty();
    // (#938) a new character's panel opens as the world first runs: at the round's cut, or as the LOADING cover goes
    if dt > 0.0 && p.controlled {
        if let Some(start) = p.panel_due.take() {
            weapon_panel::open(p, l, start);
        }
    }
    // (not the key's during a weapon pickup: its own switch is the use's, play_weapon_pickups.rs)
    if p.switch_pressed && p.gun_use.is_none() {
        start_switch(p, l);
    }
    if p.switch_sound_in >= 0.0 {
        p.switch_sound_in -= dt;
        if p.switch_sound_in < 0.0 {
            p.sound_queue.push((SWITCH_SOUNDS[1], 0.9));
        }
    }
    if let Some(sw) = p.switching.as_mut() {
        let before = sw.time;
        sw.time += dt;
        let clip = l.switch_clips[sw.to].as_ref().unwrap();
        // the events that move the stowed guns (Tex's: `StowPlaces`, #297), at their times
        for &(t, id) in &clip.stow_events {
            if before < t && t <= sw.time && p.stow.event(id) {
                p.weapon_dirty = true;
            }
        }
        let (mut drop_now, mut grab_now) = (false, false);
        if !sw.dropped && sw.time >= clip.drop {
            sw.dropped = true;
            drop_now = true;
        }
        if !sw.grabbed && sw.time >= clip.grab {
            sw.grabbed = true;
            grab_now = true;
        }
        let (to, done) = (sw.to, sw.time >= clip.duration);
        if drop_now {
            p.holding = false;                               // the held gun goes to its stow point
            p.weapon_dirty = true;
        }
        if grab_now {
            p.weapon = to;
            p.holding = true;
            p.weapon_dirty = true;
        }
        if done {
            p.switching = None;
            p.cooldown = 0.1;
        }
    }
    // ---- the hands' reaches to their hip holsters (the demo's own, #410, play_reach.rs): each
    // hand goes to its own hip while the gun the game has it hold (`hand_gun`) isn't the one it
    // holds, takes it or lets go of it there, and comes back; so a swap's drop sends the hand in
    // use to its hip with its gun, and its grab the other hand to the other hip for the other gun,
    // and the berserk's second gun is fetched and put back by its own hand. In a weapon pickup's clip
    // the guns go between the ground and the hand as the clip has them (play_weapon_pickups.rs): the
    // hand holds what the game has it hold, with no reach
    if l.reach.is_some() && !l.weapon_dropped {
        let picking = p.gun_use.as_ref().is_some_and(|u| u.overlay().is_some());
        for left in [false, true] {
            let wanted = hand_gun(p, l, left);
            let hand = if left { &mut p.reach.left } else { &mut p.reach.right };
            let had = hand.held;
            let changed = if picking { hand.held = wanted; had != wanted } else { hand.step_to(wanted, dt) };
            if changed {
                p.weapon_dirty = true;
                if std::env::var("BF_WEAPON_LOG").is_ok() && !picking {
                    let gun = wanted.or(had).map_or(String::new(), |i| format!("slot {} {}", i + 1, l.weapons[i].def.label));
                    println!("t {:.2}: {}'s {} hand at the hip {} {gun}", p.sim_time, unit_name(p), if left { "left" } else { "right" },
                             if wanted.is_some() { "takes" } else { "lets go of" });
                }
            }
        }
        // (the arms exchanged as the side of the gun in hand: from the swap's grab, as the hand that
        // let go comes back up and the other goes down for its gun)
        let side = if l.weapons.get(p.weapon).is_some_and(|w| w.left) { 1.0 } else { 0.0 };
        let ramp = dt / reach::LEG_TIME;
        p.hand += (side - p.hand).clamp(-ramp, ramp);
    }
    // ---- a weapon pickup (#17): the slot it goes to into the hand, then the drop-and-pickup clip
    // and its events (play_weapon_pickups.rs)
    weapon_pickups::step(p, l, game, dt);
    p.hud_list -= dt;
    p.panel_left -= dt;
    // ---- ammo: a reload (started by play_ammo.rs, which empties the clip at once: the HUD
    // shows 0, in red) plays the stance's reload clip; the clip is full again at its
    // magazine-in event
    if let Some(mut r) = p.reloading.take() {
        r.time += dt;
        let def = &l.weapons[r.weapon].def;
        let clip = l.reload_clips[stance_of(l, r.weapon)].as_ref();
        let duration = clip.map_or(def.reload_time.max(RELOAD_TIME), |c| c.duration);
        let mag_in = clip.and_then(|c| c.event(EV_MAG_IN)).unwrap_or(duration * 0.8);
        if !r.filled && r.time >= mag_in {
            r.filled = true;
            p.ammo[r.weapon] = [r.fill, 0];
            if def.reload_sound != 0 {
                p.sound_queue.push((def.reload_sound, 0.8));        // lasers have none
            }
        }
        if r.time < duration {
            p.reloading = Some(r);
        }
    }
    // ---- a medkit: the stance's use_item clip; in the hand from its reach event (1a6b4920), used
    // at its 0a6e8f79 event (the heal, #361) and let go at its 19f8311b. The OrgSen (`use_face`):
    // the stance's bring2face clip, in the hand from its reach event (1a6b4920), put on the face
    // at its attach_item (play_vision.rs)
    p.item_used = false;
    p.item_let_go = false;
    if let Some(t0) = p.using.take() {
        let t = t0 + dt;
        let (clip, on) = if p.use_face {
            (l.face_clips[stance_of(l, p.weapon)].as_ref(), EV_ATTACH_ITEM)
        } else {
            (l.use_clips[stance_of(l, p.weapon)].as_ref(), EV_ITEM_USE)
        };
        let duration = clip.map_or(1.0, |c| c.duration);
        let grab = clip.and_then(|c| c.event(EV_REACH)).unwrap_or(duration * 0.2);
        let used = clip.and_then(|c| c.event(on)).unwrap_or(duration * if p.use_face { 0.8 } else { 0.25 }); // (fallbacks: guesses, for a clip without the event; every squad clip has it)
        // (the medkit leaves the hand at the clip's let-go event; the OrgSen goes on the face)
        let let_go = if p.use_face { used } else { clip.and_then(|c| c.event(EV_LET_GO)).unwrap_or(duration * 0.8) };
        p.item_in_hand = t >= grab && t < let_go;
        if t0 < used && t >= used {
            p.item_used = true;
        }
        if !p.use_face && t0 < let_go && t >= let_go {
            p.item_let_go = true;
        }
        if t < duration && !p.dead {
            p.using = Some(t);
        } else {
            p.item_in_hand = false;
        }
    }
    // ---- grenade: the selected type (play_grenade.rs). Thrown: the stance's throw clip; the
    // grenade is in the hand from the reach event and leaves it at the release event. Placed
    // (Roller, Sentry): set down at the feet at the press, no meter
    let kind = match p.item { Some(Item::Grenade(k)) if p.grenades.get(k).is_some_and(|&n| n > 0) => kits.get(k).map(|kit| (k, kit)), _ => None };
    // (not during a skill's toggle overlay: the demo's choice, as for the weapon switch above;
    // nor in Tex's berserk, whose overlay filter refuses the throw's and whose motions have no
    // throw: #35 take26 20.5 s, LT throws nothing and the count stays; nor while the skill says
    // the character isn't free: the item use FUN_001210c0 asks FUN_00117210 for all but
    // IOU_JUST_USE, 0x121139, so not in Flint's targeting, `skills::lets_act`; nor through a Power
    // Blade swing, #145: one overlay at a time; nor through a special use, #145: the player controller's
    // use branch skips the item and grenade section while char+0x640 is set, 0x134236 -> 0x1350a7, so a
    // charge under way when the use starts isn't thrown. The demo lets it go, the meter fading from its
    // level as for any charge that ends unthrown; the game's charge, left as it was, isn't followed)
    let can_throw = kind.is_some() && l.throw_hand.is_some() && p.throwing.is_none() && p.gun_use.is_none()
        && p.reloading.is_none() && p.using.is_none() && p.switching.is_none() && p.skill.toggling.is_none() && p.blade.is_none()
        && p.special.is_none() && !skills::overlays_blocked(p) && skills::lets_act(p) && matches!(p.action, Action::None) && !p.on_all_fours;
    p.meter_after.1 = (p.meter_after.1 - dt).max(0.0);
    if !p.throw_held {
        p.place_latch = false;
    }
    if let (Some((k, kit)), true) = (kind, kind.is_some_and(|(_, kit)| kit.placed())) {
        // the press sets it down: the count drops then, with the item's event sound
        let slot = stance_of(l, p.weapon);
        if p.throw_held && can_throw && !p.place_latch && l.place_clips[slot].is_some() {
            p.place_latch = true;
            p.grenades[k] -= 1;
            if kit.def.arm_sound != 0 {
                p.sound_queue.push((kit.def.arm_sound, 0.8));
            }
            p.throwing = Some(Throw { power: 0.0, time: 0.0, slot, grabbed: false, released: false, kind: k, place: true });
            // the item use's skill call (FUN_00121170 -> +0x104, IOU_PLACE_ON_GROUND): Hawk's cost;
            // it leaves the scope first, as every use but IOU_JUST_USE (FUN_001249b0)
            skills::used_item(p, kit.def.use_type);
            p.leave_scope();
        }
        p.charge = 0.0;
    } else if p.throw_held && can_throw {
        // hold to charge (the HUD meter), let go to throw: the charge sets how far it goes
        if p.charge == 0.0 {
            // the item's event sound starts the gauge (capture: heard as the meter appears)
            if let Some(s) = kind.map(|(_, kit)| kit.def.arm_sound).filter(|&s| s != 0) {
                p.sound_queue.push((s, 0.8));
            }
        }
        p.charge = (p.charge + dt / CHARGE_TIME).min(1.0);
        // the meter: its level and a full timer every frame the charge is above 0 (0x134823)
        p.meter_after = (p.charge, METER_TIME);
    } else if p.charge > 0.0 {
        // (and the frame it ends, thrown or not: nothing writes the meter after, so it holds and
        // fades from this level, 0xad950)
        p.meter_after = (p.charge, METER_TIME);
        let slot = stance_of(l, p.weapon);
        if let (true, true, Some((k, kit))) = (can_throw, l.throw_clips[slot].is_some(), kind) {
            // the power the charge gives (0x1348fd-0x134941), kept for the release
            p.throwing = Some(Throw { power: grenade::throw_power(p.charge), time: 0.0, slot, grabbed: false, released: false, kind: k,
                                      place: false });
            p.aim_hold = 0.0;
            // the item use leaves the scope first (FUN_00121170 -> FUN_001249b0: a grenade isn't
            // IOU_JUST_USE), with its sound and its button's lockout
            p.leave_scope();
            // the count drops at the button (one game frame after it in the recordings)
            p.grenades[k] -= 1;
            // the item use's skill call (FUN_00121170 -> +0x104, IOU_THROW_TO_USE): Hawk's cost,
            // with the count (#35 take13: 15.1 at 6.19-6.24 s, the count at 6.21)
            skills::used_item(p, kit.def.use_type);
        }
        p.charge = 0.0;
    }
    if let Some(mut t) = p.throwing.take() {
        t.time += dt;
        let (clip, let_go) = if t.place { (&l.place_clips[t.slot], EV_PLACED) } else { (&l.throw_clips[t.slot], EV_RELEASE) };
        let (reach, release, duration) = clip.as_ref()
            .map_or((0.0, 0.0, 0.0), |c| (c.event(EV_REACH).unwrap_or(c.duration * 0.2), c.event(let_go).unwrap_or(c.duration * 0.55), c.duration));
        t.grabbed |= t.time >= reach;
        if !t.released && t.time >= release {
            t.released = true;
            p.pending_release = Some((t.power, t.kind, t.place));
        }
        if t.time < duration {
            p.throwing = Some(t);
        }
    }
    p.aim_hold -= dt;
    // the right mouse's aim (no scope) holds the gun raised, its ready timer at 4 s or more: the
    // demo's stand-in for an aim the game has none of without a shot (the product owner's call,
    // #126), so the follow camera stays in while it's held and eases out the game's way after it
    // (play_camera.rs); scoped, the game's own raise every frame (FUN_0011a440 at 0x11a5ba). A
    // motion that can't aim lowers it every frame (`can_aim`), the aim's hold included
    if p.aim && p.controlled && armed {
        p.fire_state.keep_raised();
    }
    if !can_aim(p) {
        p.fire_state.lower();
    }
    // (nor during a weapon pickup, from the hold to the clip's end: the demo's, as for the other
    // overlays; the game's use lowers the gun, char+0x7dc = 0 at FUN_00121670)
    // (and Kingman's only in its own hand, up from the hip: #410, play_reach.rs)
    // (nor through a Power Blade swing, whose overlay swings the gun arm too: the demo's, as for the
    // throw; #145)
    let gun_up = armed && p.reloading.is_none() && p.throwing.is_none() && p.gun_use.is_none() && p.blade.is_none()
        && p.switching.is_none() && p.holding && !matches!(p.action, Action::Dodge { .. }) && !p.on_all_fours
        && (l.reach.is_none() || l.weapons.get(p.weapon).is_some_and(|w| hand_still(p, w, p.weapon)));
    let clip_of = |p: &Player, w: usize| p.ammo.get(w).map_or(0, |a| a[0]);
    // the second hand's gun (Tex's berserk): the trigger fires it too, each gun while it has a
    // round (take05: the gun in hand empty, the other fires on alone)
    // (only one with a mount to be held at: `second_hand`; a model with neither hardpoint fires nothing;
    // and Kingman's only once its own hand has it up from the hip, #410, play_reach.rs)
    let second = p.second.filter(|s| l.weapons.get(s.weapon).is_some_and(|w| w.second_hand.is_some()))
        .filter(|s| l.reach.is_none() || l.weapons.get(s.weapon).is_some_and(|w| hand_still(p, w, s.weapon)));
    let can_fire = [gun_up && clip_of(p, p.weapon) > 0, gun_up && second.is_some_and(|s| clip_of(p, s.weapon) > 0)];
    // (an AI holds a lobbed weapon's fire while its target is within 1.5 x the blast's radius of it:
    // the attack check's refusal, FUN_00024f80 reason 10, `missile::lob_holds`, for every brain; its
    // node is `position`, the target's its hips (the vtable +0x40 point) before the accuracy miss,
    // `ai_hips`)
    let node = p.ai_target.map(|t| p.ai_hips.unwrap_or(t));
    let held = node.zip(l.weapons.get(p.weapon)).is_some_and(|(t, w)| missile::lob_holds(&w.def, game, p.position, t))
        // (#679) and a seated rider's while its upper body turns round to its aim (the AI's target, the lock's point or the
        // crosshair's line 80 m out, the aim's own end with nothing met below), so a target switch's first rounds don't leave the
        // side of its gun (play_vehicle_seated.rs `turning`)
        || (vehicle_seated::seated(p)
            && vehicle_seated::turning(p, p.ai_target.or(p.lock_aim).unwrap_or_else(|| { let (cam, ray) = aim_ray(p); cam + ray * 80.0 }), dt));
    // (#800) the world's cutscene bit stops every gun, the AI's as the player's: the weapon's fire update (FUN_0022efe0,
    // its test at 0x22efe6) sets its cooldown and burst counter to 0, drops the fire flag and returns before the fire
    // loop (0x22f003), so nothing fires through a squad deathmatch's round banner or a script's cutscene, and a press
    // riding out the raise is dropped
    let cut = script::in_cutscene();
    if cut {
        p.fire_state.drop_pull();
    }
    // (a press is kept for each gun only while the raise runs, and only the player's: an AI's trigger is its attack
    // check's answer this frame, play_shots.rs `pull`, #569's review)
    let pulled = p.fire_state.pull(p.fire && !held && !cut, can_fire, p.controlled);
    if pulled.contains(&true) {
        if p.aim_hold <= 0.0 && !p.fire_state.raised() && !p.aim {
            // raise the gun before the first shot, for the character's own in-time (#140; both
            // guns: take04's first berserk shots went in one frame). The AI aims before it fires:
            // its raise is `ai_fire`'s
            raise(p, ready_times(p, l).0);
        }
        p.aim_hold = 0.7;
        // (and in the first-person body view, until its gun is up: it is lowered again after the hold, where the ready
        // timer raises nothing more, `view_raise`)
        if let Some(wait) = first_person::shot_wait(p, l).filter(|w| w + shots::TICK > p.cooldown) {
            view_raise(p, wait);
        }
    }
    // the fire loop in 30 Hz game frames (play_shots.rs): the cooldown, bursts and pellets,
    // accuracy; each round fired takes one from its clip and plays one report. The fire command
    // sets both guns' fire flags (0x122614-0x122655): each runs its own loop
    if let Some(def) = l.weapons.get(p.weapon).map(|w| &w.def) {
        // (an empty gun's dry cycle: the button down, or a press riding out the raise for the other
        // gun's shot, as the game's request sets both guns' fire flags)
        let dry = ((p.fire && !held) || pulled.contains(&true)) && gun_up && p.using.is_none() && !cut;
        // (the accuracy object's bonus from the holder: a level character's placement's, #227,
        // play_brain.rs; -1 for the rest)
        let bonus = p.brain.as_ref().map_or(shots::ACCURACY_BONUS, |b| b.gun_bonus);
        let trigger = |hand: usize, clip: i64| shots::Trigger { held: pulled[hand], dry, clip, scoped: p.scope > 0.5, crouched: crouch_wanted, bonus };
        let seed = shot_seed(p.character, p.npc.map(|n| n.id));
        let mut guns = vec![shots::Gun { hand: 0, weapon: p.weapon, def, trigger: trigger(0, clip_of(p, p.weapon)), cooldown: p.cooldown, rounds: 0 }];
        // (its cooldown as the raise above left it)
        if let Some(s) = second.and(p.second) {
            guns.push(shots::Gun { hand: 1, weapon: s.weapon, def: &l.weapons[s.weapon].def, trigger: trigger(1, clip_of(p, s.weapon)),
                                   cooldown: s.cooldown, rounds: 0 });
        }
        if cut {
            // (FUN_0022efe0 under the cutscene bit: each gun's cooldown and burst counter to 0 and its fire flag
            // dropped, so the loop below runs with the trigger let go and fires nothing. The weapon's update
            // FUN_0022ee30 runs on around that early return: the owed casings before it (FUN_0022eee0) and the
            // accuracy's regain after it (FUN_00222b30, the cooldown being 0), so the recoil recovers through a
            // cutscene; the character's own timers, the raise's, run on too)
            for g in guns.iter_mut() {
                g.cooldown = 0.0;
                g.trigger.held = false;
                g.trigger.dry = false;
                p.fire_state.reset_burst(g.hand);
            }
        }
        p.fire_state.run(&mut guns, seed, dt);
        for g in &guns {
            if g.hand == 0 {
                p.cooldown = g.cooldown;
            } else if let Some(s) = p.second.as_mut() {
                s.cooldown = g.cooldown;
            }
            for _ in 0..g.rounds {
                // one sound per round (each fire sound is a single report); fast guns overlap
                // several (the minigun's ~0.4 s sounds at 15/s), so they play a little quieter
                p.queue_any(&g.def.fire_sounds, if g.def.rate >= 8.0 { 0.55 } else { 0.8 });
                p.shots_fired += 1;
                // (the stats' shots-fired, the player's character's alone: FUN_0022f690, #214)
                stats::fired(p);
                // (and a deathmatch bot's, for the results' Accuracy, #217)
                results::fired(p);
                // (ammo-count -1 is an infinite clip, the creatures' natural weapons' (every
                // weapon-type 7 definition): the clip counter weapon+0x1f8 is -1 and FUN_0022fe00
                // takes nothing from it, so FUN_0022f2a0 never finds it empty and nothing
                // reloads, #83)
                if g.def.ammo >= 0 {
                    p.ammo[g.weapon][0] -= 1;
                }
                match p.second.as_mut().filter(|_| g.hand == 1) {
                    Some(s) => (s.recoil, s.flash) = (1.0, 0.05),
                    None => (p.recoil, p.flash) = (1.0, 0.05),
                }
                // the skill's +0xb0 for each round taken (FUN_0022f640 from the fire loop):
                // Hawk's flash and cost while stealthed
                skills::fired(p, g.def);
                // (#387) the round's noise for the AI's hearing (0x22de10, from the same block of the
                // fire loop, FUN_0022f2a0 at 0x22f437), delivered at the frame's end (play_hearing.rs)
                hearing::gun(p, g.def);
            }
        }
    }

    // ---- sliding down steep ground: the slide clip, facing downhill ----
    let sliding = p.sliding > 0.0 && matches!(p.action, Action::None) && slide_clip.is_some() && !p.on_all_fours;
    if sliding != p.slide_on && std::env::var("BF_SLIDE_LOG").is_ok() {
        println!("t={:.2} {} slide {} at {:.1}", p.sim_time, unit_name(p), if sliding { "starts" } else { "ends" }, p.position);
    }
    if sliding && !p.slide_on {
        p.queue_any(&surface.slide, 0.8);
    }
    p.slide_on = sliding;

    // ---- gait, facing and upper-body twist (on the ground, outside actions) ----
    // aiming points the gun, not the chest: the held weapon's yaw in the animated pose (muzzle_off)
    // is subtracted, so a gun carried across the body still lines up with the crosshair
    let aim_yaw = p.cam_yaw;
    // (the first-person body view turns the body by its own: the gun's yaw in the ready pose of what the clips play,
    // raised or carried, `first_person::turn_yaw`; outside the view `muzzle_off` itself)
    let off = if armed { first_person::turn_yaw(p) } else { 0.0 };
    // (and while a skill holds the gun raised: FUN_00123ea0 every frame of Flint's targeting, and
    // the ready timer's 4 s after the off, `skills::gun_raised`; the camera comes in with it,
    // play_camera.rs)
    // (a rider drawn in a hummer's seat, #668, keeps the calm idle's arms, the gun down, play_vehicle_seated.rs `seated`, unless it aims
    // or has just fired from it, #679: an AI rider at its target, the player's aim; never by a skill's raise or the first-person view)
    let upper_aim = if vehicle_seated::seated(p) {
        armed && (p.aim || p.aim_hold > 0.0)
    } else {
        p.aim || (p.aim_hold > 0.0 && armed) || (armed && skills::gun_raised(p)) || (armed && p.fp_ready)
    };
    // (#679) a front passenger leans out of its window while it aims, and sits back in after (play_vehicle_seated.rs `lean_step`)
    vehicle_seated::lean_step(p, upper_aim, dt);
    // (the first-person view's body, #465, keeps to the aim as it moves, unless a cutscene holds or walks it)
    let fp_moves = p.fp_body.is_some() && !p.held && p.script_walk.is_empty();
    let mut twist_goal = 0.0;
    if let Some((want, rate)) = special_use::facing(p) {
        // (a special use's turn to its object's button after the walk, then held where it faces
        // through its clips: #145)
        turn_to(&mut p.yaw, want, rate);
        p.gait = Gait::Idle;
    } else if sliding {
        let down = p.slide_yaw;
        turn_to(&mut p.yaw, down, TURN_RATE);
        p.gait = Gait::Idle;
    } else if matches!(p.action, Action::None) || (matches!(p.action, Action::Crouched) && stance.cr_walk.is_some()) {
        // (the berserk set's side steps for the aimed ones, SpecialClips)
        let sides = match special {
            Some(s) => &s.side,
            None if matches!(p.action, Action::Crouched) => &stance.cr_side,
            None => &stance.rp_side,
        };
        // an AI route walker (#363) moves by the motion FUN_001195c0 picks from its stick in its own
        // view, which its steering turned toward its way this frame (play_avoid.rs `view_turn`,
        // `pick`), never by a camera's: it runs facing its move with the gun on its target by the
        // upper body (the aim below), and steps sideways or backs off only while its view lags its
        // move. Its body turns at TURN_RATE where the game's turns at 400 degrees a second x k
        // (FUN_001195c0's request, FUN_0011caa0's step): the demo's body carries its move, so it keeps
        // up with the move's 200. Held at a stand (its pace level 1), its body follows its view
        // (FUN_00119fa0), the gun on its target by the upper body (`stick_view`: not a view a drive's walk turned)
        let ai_view = stick_view(p);
        p.gait = if let Some(view) = ai_view {
            if moving {
                let pick = avoid::pick(view.yaw, p.yaw, dir_yaw, p.fire_state.raised(), p.gait == Gait::Sprint);
                if let Some(v) = p.router.avoid.view.as_mut() {
                    v.backing = !pick.forward;
                }
                turn_to(&mut p.yaw, pick.body, TURN_RATE);
                ai_gait(pick.motion, p.gait, sprint && special.is_none(), walk, sides, &stance.rp_side_run)
            } else {
                turn_to(&mut p.yaw, view.yaw, TURN_RATE);
                Gait::Idle
            }
        } else if p.aim {
            if !moving {
                // (a body with no spine bone under its gun's hand turns its feet to the aim all along: #655; one whose arm
                // aims turns them to the view, as the game's do: #952, play_arm_aim.rs)
                if !arm_aim::feet(p, l, game, dt) {
                    let goal = stand_aim_yaw(p, aim_yaw - off, !l.arm_chain.is_empty());
                    turn_to(&mut p.yaw, goal, TURN_RATE);
                }
                Gait::Idle
            } else if let Some(side) = side_step(wrap_angle(dir_yaw - aim_yaw), sides, armed) {
                // stepping sideways: the side-walk clips twist the upper body about a quarter
                // turn off the root, whose motion runs straight along it (forward steps forward,
                // back steps back, as far as the walks). So the character turns until the gun is
                // on the crosshair (its measured yaw, as standing), and walks where the clip takes
                // it: across the aim, a little forward or back
                let off = arm_aim::side_off(p, l, off);
                turn_to(&mut p.yaw, aim_yaw - off, TURN_RATE);
                side
            } else if wrap_angle(dir_yaw - aim_yaw).abs() > 2.0 {
                turn_to(&mut p.yaw, wrap_angle(dir_yaw + std::f32::consts::PI), TURN_RATE);
                if sprint { Gait::RunBack } else { Gait::WalkBack }
            } else {
                turn_to(&mut p.yaw, dir_yaw, TURN_RATE);
                if sprint { Gait::Run } else { Gait::Walk }
            }
        } else if fp_moves && moving {
            // the first-person view (#465, demo-own): the body kept turned to the aim as the aimed gait above keeps it,
            // at the free run's pace. The eyes are its head's (play_first_person.rs `raise`), and a body turned to the
            // move swung them round the hips: backing off turned it to face the camera, its vest filling the picture.
            // Within SIDE_FROM of the aim it runs forward (the walk with the walk; the sprint's dash, which faces its
            // move, there only), across it the set's running side steps (`side_step`'s range: its side walks with the
            // walk, where it has no running ones, and for the Shadoon, whose running ones are for the arm that aims,
            // #952), past that the run back (the walk back with the walk)
            let rel = wrap_angle(dir_yaw - aim_yaw);
            if let Some(Gait::Side { left, back }) = side_step(rel, sides, armed) {
                turn_to(&mut p.yaw, aim_yaw - off, TURN_RATE);
                let i = side_index(left, back);
                let runs = special.is_none() && l.arm_aim.is_none() && (stance.rp_side_run[i].is_some() || stance.side_run[i].is_some());
                if walk || !runs { Gait::Side { left, back } } else { Gait::SideRun { left, back } }
            } else if rel.abs() > 2.0 {
                turn_to(&mut p.yaw, wrap_angle(dir_yaw + std::f32::consts::PI), TURN_RATE);
                if walk { Gait::WalkBack } else { Gait::RunBack }
            } else {
                turn_to(&mut p.yaw, dir_yaw, TURN_RATE);
                if sprint && special.is_none() { Gait::Sprint } else if walk { Gait::Walk } else { Gait::Run }
            }
        } else if let Some(pick) = (moving && upper_aim && !sprint).then(|| arm_aim::pick(p, l, dir_yaw)).flatten() {
            // (one whose arm aims fires on the move as the game has everyone move, #952: facing the move or its reverse, on a side
            // step when the view is across it. The aimed gait above is Reloaded's own, for its aim button)
            turn_to(&mut p.yaw, pick.body, TURN_RATE);
            ai_gait(pick.motion, p.gait, false, walk, sides, &stance.rp_side_run)
        } else if moving {
            turn_to(&mut p.yaw, dir_yaw, TURN_RATE);
            // (no dash in the berserk set: the dash request finds no transition, the run goes on)
            if sprint && special.is_none() { Gait::Sprint } else if walk { Gait::Walk } else { Gait::Run }
        } else {
            // (the first-person view's body, #465/#468, stays turned to the aim standing as it does moving, the gun carried
            // or raised: its eyes are its head's, and a body left at the heading it stopped at has its shoulder in the picture)
            if upper_aim || fp_moves {
                if !arm_aim::feet(p, l, game, dt) {
                    let goal = stand_aim_yaw(p, aim_yaw - off, !l.arm_chain.is_empty());
                    turn_to(&mut p.yaw, goal, TURN_RATE);
                }
            } else if let Some(f) = settle_heading(p) {
                turn_to(&mut p.yaw, f, TURN_RATE * 0.35);      // squadmates settle facing the leader's way
            }
            Gait::Idle
        };
        if upper_aim && !armed {
            twist_goal = wrap_angle(aim_yaw - p.yaw).clamp(-1.75, 1.75);
        }
        // crouched there's only the crouch walk: forward, back or sideways
        if matches!(p.action, Action::Crouched) {
            p.gait = match p.gait {
                Gait::Idle => Gait::Idle,
                Gait::WalkBack | Gait::RunBack => Gait::WalkBack,
                Gait::Side { left, back } | Gait::SideRun { left, back } => Gait::Side { left, back },
                _ => Gait::Walk,
            };
        }
        p.on_all_fours = p.gait == Gait::Sprint;
    } else if p.action.airborne() && moving {
        turn_to(&mut p.yaw, dir_yaw, TURN_RATE * 0.3);      // a little air steering
    } else if matches!(p.action, Action::Crouching | Action::Crouched) && enemies::driven(p) {
        // (#384) an enemy crouching or crouched with no crouch walk of its own turns to its view,
        // as the AI's body follows its view at a stand (FUN_00119fa0): ATTACK_COVER's look at its
        // point (play_cover.rs). take06's Ugly turned 20 degrees in its crouch's transition at
        // h_157fd721 (todo/132 watch, 8.22-8.59 s). The squad's own kneel keeps its heading; a bot of
        // a squad type turns as the enemies do (#936, `enemies::driven`)
        if let Some(f) = settle_heading(p) {
            turn_to(&mut p.yaw, f, TURN_RATE);
        }
    }
    let k = 1.0 - (-10.0 * dt).exp();
    p.twist += (twist_goal - p.twist) * k;
    // a standing throw turns to where the crosshair is
    if p.throwing.is_some() && !moving && matches!(p.action, Action::None) {
        turn_to(&mut p.yaw, aim_yaw, TURN_RATE);
    }
    // test hook: BF_HEADING_LOG=1 prints, each frame, the controlled character's heading, how much
    // the step turned it this frame, the aim's yaw and its place, with what may turn it standing:
    // the stick, the aim (right mouse), the gun raised, a slide, a throw; and a `face_yaw` left
    // on it, which it no longer settles to (`settle_heading`, #294)
    if p.controlled && std::env::var("BF_HEADING_LOG").is_ok() {
        let flags = [(moving, " moving"), (p.aim, " aim"), (upper_aim, " raised"), (sliding, " slide"), (p.throwing.is_some(), " throw")];
        println!("t {:.3} {}: heading {:+.5} ({:+.6} this step), aim yaw {:+.5}, at {:.4}{}{}", p.sim_time, unit_name(p), p.yaw,
                 wrap_angle(p.yaw - yaw_was), p.cam_yaw, p.position, flags.iter().filter(|f| f.0).map(|f| f.1).collect::<String>(),
                 p.face_yaw.map_or(String::new(), |f| format!(" face_yaw {f:+.5}{}", if settle_heading(p).is_some() { " (settling)" } else { "" })));
    }

    // weapon up (ready pose) while aiming or firing, carried otherwise
    // the held weapon's slot picks the locomotion set (arms carry that gun); its ready pose
    // while aiming or firing. During a switch the set changes when the new gun is grabbed.
    // (the berserk set carried and aimed alike: its script is its ready-script)
    let set = &c.slots[if armed { stance_of(l, p.weapon) } else { 0 }];
    // (the first-person view's body steps and runs sideways in the ready pose, #468, demo-own: the
    // game steps sideways aimed, its side walks are the ready set's (`sides` below), and its carried
    // side runs keep the chest square to the root, the head alone turned to the view, so the view's
    // arms held Brutus's carried Minigun across the middle of the picture running right and out of
    // it at its lower right running left)
    let fp_side = fp_moves && matches!(p.action, Action::None) && matches!(p.gait, Gait::Side { .. } | Gait::SideRun { .. });
    let ready_set = special.is_none() && (upper_aim || fp_side) && armed && set.rp.idle.is_some() && set.rp.run.is_some();
    let lo = match special {
        Some(s) => &s.loco,
        None if ready_set => &set.rp,
        None => &set.carry,
    };
    // the gun going up or down: the ready pose blended in over the in-time and out over the
    // out-time (FUN_0011a440: FUN_00150420 with the ready times as the timer leaves 0 and as it
    // reaches it), any other change over FADE
    let fade = match (p.ready_pose, ready_set) {
        (false, true) => ready_times(p, l).0,
        (true, false) => ready_times(p, l).1,
        _ => FADE,
    };
    p.ready_pose = ready_set;
    // (where his arm aims, the Shadoon's side steps are all his running ones: the same clips, but for the one put together, #952)
    let sides = if arm_aim::aims_here(p, l) { &set.rp_side_run } else { special.map_or(&set.rp_side, |s| &s.side) };
    // (the running side steps: the ready set's with the gun up, else the carried; a special set
    // has none loaded: its side walks)
    let side_runs = if special.is_some() { sides } else if ready_set { &set.rp_side_run } else { &set.side_run };
    // (the ground speed of its run and dash, `speed::targets`: none for a character of a type of its own that no player controls; the
    // Shadoon's aimed side step ahead goes at the run's, #952)
    let (ground, kind) = (speed::targets(p, game), speed::gait_kind(p.gait).or_else(|| arm_aim::aimed_side(p, l, walk)));
    // (the Hunter Lord's run on his dash's clip, `speed::dash_run`: a player's, his gun down)
    let dash_run = c.dash_run.filter(|_| ground.is_some() && !ready_set).map(|r| r.0);
    let gait_clip = match p.gait {
        Gait::Idle => lo.idle,
        Gait::Walk => lo.walk,
        Gait::Run => dash_run.or(lo.run),
        Gait::Sprint => lo.sprint.or(lo.run),
        Gait::WalkBack => lo.walk_back.or(lo.run_back),
        Gait::RunBack => lo.run_back.or(lo.walk_back),
        Gait::Side { left, back } => sides[side_index(left, back)].or(lo.walk),
        Gait::SideRun { left, back } => side_runs[side_index(left, back)].or(set.rp_side_run[side_index(left, back)]).or(if back { lo.run_back } else { lo.run }),
    }.or(lo.idle);
    // (a level enemy crouched with its gun down, GOAL_IDLE_VARY's PAUSE_CROUCH, plays the crouch MOTION's own script: the ready-script
    // `rp_crouch_idle` plays only while the ready timer char+0x7dc runs, whose raising `upper_aim` is here, FUN_0011a440; #620. Not a
    // follower: the Confed marines' squad kneel stays main's `rp_crouch_idle` until there is footage of the game's, `idle_pick::calm_crouch`)
    // (a rider kneeling in a hummer's seat, #668, plays the ready script's kneel whoever it is: the product owner's `Sc_w1_rp_crouch_idle`)
    let calm_crouch = !upper_aim && !vehicle_seated::seated(p) && idle_pick::calm_crouch(p);
    let (action_clip, once) = match p.action {
        Action::None => (if sliding { slide_clip } else { None }, false),
        Action::Dodge { left } => {
            let set = &c.slots[p.dodge_stance].carry;
            (if left { set.dodge_left } else { set.dodge_right }, true)
        }
        Action::JumpCrouch => (jump_crouch, true),
        Action::JumpLaunch => (if four { c.leg4_launch } else { jump_launch }, true),
        Action::JumpFall => (if four { c.leg4_fall } else { jump_fall }, false),
        Action::JumpLand => (if four { c.leg4_land } else { jump_land }, true),
        Action::Crouching => (stance.stand2crouch, true),
        Action::Crouched => (match p.gait {
            Gait::Walk => stance.cr_walk,
            Gait::WalkBack => stance.cr_back_walk.or(stance.cr_walk),
            Gait::Side { left, back } => stance.cr_side[side_index(left, back)].or(stance.cr_walk),
            _ => None,
        }.or(if calm_crouch { stance.crouch_calm } else { None }).or(stance.crouch_idle), false),
        Action::Rising => (stance.crouch2stand, true),
        Action::Dive => (stance.dive, true),
    };
    // (an enemy's own motion over both, play_enemies.rs)
    let (action_clip, once) = match &scripted {
        Some(s) => (Some(s.clip), s.once),
        None => (action_clip, once),
    };
    // a character of a type of its own that stands (no action, no motion over it) plays its idle MOTION's clip: the default
    // motion's first, then the pick of general-idle or the look-around cautious-idle at each clip's end (#620, #932,
    // play_idle_pick.rs, FUN_00116ea0); anything else it does starts the sequence over
    let mut gait_clip = gait_clip;
    let mut fresh = false;
    if idle_pick::applies(p) {
        if action_clip.is_none() && p.gait == Gait::Idle && special.is_none() {
            gait_clip = idle_pick::clip(p, l, lo.idle, ready_set, dt).or(gait_clip);
            fresh = p.enemy.idle.take_fresh();
        } else {
            p.enemy.idle.reset();
        }
    }
    let Some(want) = action_clip.or(gait_clip) else { return };

    // ---- crossfade stack ----
    // (a reaction played again from its start: a second stun or knock-down on the same clip)
    let restart = std::mem::take(&mut p.enemy.restart);
    // (a script's clip, a 104: it begins at its own time 0, faded in over the block's transition time
    // and smoothstep-eased, and moves nothing by its root: play_script_body.rs)
    let script = scripted.as_ref().and_then(|s| s.ease);
    // (a clip that two gaits play fades in over itself as the gait changes, for its speed to ease as it does between two clips,
    // `speed::another_pace`, #935; the Hunter Lord's dash clip too as he passes between a player and the AI in a dash, for its
    // sway to ease into the pose and out of it, `Layer::sway`)
    let sways = ground.is_some() && c.dash_run.is_some_and(|r| r.0 == want);
    let another_pace = |x: &Layer| x.sway.is_some() != sways || ground.is_some_and(|t| speed::another_pace(&c.ground, t, want, x.kind, kind));
    if p.layers.last().map(|x| x.clip) != Some(want) || restart || p.layers.last().is_some_and(another_pace) {
        // loops start in phase with the current clip (keeps feet in step), one-shots from 0
        let phase = p.layers.last().map(|x| x.time / l.model.anims[x.clip].duration.max(1e-3)).unwrap_or(0.0);
        let first = p.layers.is_empty();
        let time = if once || script.is_some() || fresh { 0.0 } else { phase * l.model.anims[want].duration };
        p.layers.push(Layer { clip: want, time, weight: if first { 1.0 } else { 0.0 }, once, rate: 1.0, fade: script.unwrap_or(fade), script: script.is_some(),
                              in_place: script.is_some(), kind, sway: sways.then_some(1.0) });
    } else if let Some(top) = p.layers.last_mut() {
        top.wanted_again();
        top.kind = kind;
    }
    if let Some(top) = p.layers.last_mut() {
        match (&scripted, c.dash_run) {
            (Some(s), _) => top.rate = s.rate,
            // (the Hunter Lord's dash clip, a player's run on it at a rate of its own, and the dash, an AI's too, at 1)
            (None, Some((clip, rate))) if top.clip == clip => top.rate = if ground.is_some() && kind == Some(speed::Kind::Run) { rate } else { 1.0 },
            _ => {}
        }
    }
    let n = p.layers.len();
    let top = (p.layers[n - 1].weight + dt / p.layers[n - 1].fade.max(1e-3)).min(1.0);
    let rest: f32 = p.layers[..n - 1].iter().map(|x| x.weight).sum();
    for (i, layer) in p.layers.iter_mut().enumerate() {
        layer.weight = if i == n - 1 { top } else if rest > 0.0 { layer.weight / rest * (1.0 - top) } else { 0.0 };
    }
    p.layers.retain(|x| x.weight > 1e-3);

    // ---- advance clips: root motion and poses ----
    // (the run and the dash take the game's ground speed: each such layer's root step is scaled by
    // the type's speed over the clip's own, `speed::scale`; the newest layer's gait is the gait's
    // kind; a walk's clip that is run on, and the deathmatch Hunter Lord's dash clip under a player,
    // go evenly instead, `speed::even_step`)
    let mut delta = Vec3::ZERO;
    // (the newest layer's own step on the ground, whole, m: `arm_aim::along`'s)
    let mut newest = 0.0;
    let mut poses = vec![];
    let top = (kind, p.layers.len().saturating_sub(1));
    // (a script's clip fading in is smoothstep-eased, 0x280330, and the layers under it share what
    // its eased weight leaves, as their stored weights share what the linear one does)
    let (top_weight, eased) = (p.layers.last().map_or(1.0, |x| x.weight), p.layers.last().filter(|x| x.script).map(|x| script_body::smoothstep(x.weight)));
    for (i, layer) in p.layers.iter_mut().enumerate() {
        let before = delta;
        let d = l.model.anims[layer.clip].duration.max(1e-3);
        let (step_dt, dt) = (dt, dt * layer.rate);
        let mut sway = Vec3::ZERO;
        if layer.once {
            let step = (d - layer.time).clamp(0.0, dt);
            if !layer.in_place {
                delta += locomotion::root_delta(&l.model, game, layer.clip, layer.time, step) * layer.weight;
            }
            layer.time = (layer.time + dt).min(d - 1e-3);
        } else {
            let k = ground.map_or(layer.sway.unwrap_or(1.0), |t| speed::scale(&c.ground, t, layer.clip, top.0.filter(|_| i == top.1), layer.kind));
            layer.sway = layer.sway.map(|_| k);
            let even = speed::even_step(&l.model, game, &c.ground, layer.clip, step_dt, k).filter(|_| !layer.in_place);
            if !layer.in_place {
                delta += match even {
                    Some(step) => step * layer.weight,
                    None => clip_root_delta(&l.model, game, c, layer.clip, layer.time, dt) * (layer.weight * k),
                };
            }
            layer.time = (layer.time + dt) % d;
            if layer.sway.is_some() {
                sway = speed::sway(&l.model, game, layer.clip, layer.time);
            }
        }
        let mut pose = l.model.pose(game, layer.clip, layer.time, None, 0.0);
        pose[0].1.x = sway.x;                                // root motion moves the entity instead
        pose[0].1.z = sway.z;
        let weight = match eased {
            Some(e) if i == top.1 => e,
            Some(e) if top_weight < 1.0 => layer.weight * (1.0 - e) / (1.0 - top_weight),
            _ => layer.weight,
        };
        poses.push((pose, weight));
        newest = Vec2::new(delta.x - before.x, delta.z - before.z).length() / layer.weight.max(1e-3);
    }
    let mut pose = locomotion::blend(&poses);
    // (the stance's pose before the overlays: what the gun's yaw is read in below in the first-person body view, #465, and through a
    // weapon switch, #931, `yaw_from_stance`; and where the view's eyes take the head's place from, play_first_person.rs `raise`)
    let in_view = p.fp_body.is_some();
    let mut stance_pose = yaw_from_stance(p).then(|| pose.clone());
    // the lift for what's playing: the crouch clips' own, the stance's otherwise
    let (mut lift, mut weight) = (0.0, 0.0);
    for layer in &p.layers {
        let here = match l.crouch_lift.get(&layer.clip) {
            Some(t) if t.len() > 1 => {
                let d = l.model.anims[layer.clip].duration.max(1e-3);
                let x = (layer.time / d).clamp(0.0, 1.0) * (t.len() - 1) as f32;
                let (i, f) = (x.floor() as usize, x.fract());
                t[i] + (t[(i + 1).min(t.len() - 1)] - t[i]) * f
            }
            Some(t) => t[0],
            None => l.lift,
        };
        lift += here * layer.weight;
        weight += layer.weight;
    }
    p.lift_now = if weight > 0.0 { lift / weight } else { l.lift };
    // weapon switch: the overlay clip on its bones (upper body), faded in and out over 0.2 s
    if let Some(sw) = &p.switching {
        if let Some(clip) = &l.switch_clips[sw.to] {
            let t = sw.time.min(clip.duration - 1e-3);
            let k = (t / FADE).min((clip.duration - t) / FADE).clamp(0.0, 1.0);
            let over = l.model.pose(game, clip.clip, t, None, 0.0);
            for (b, m) in clip.mask.iter().enumerate() {
                if *m {
                    let (q0, t0) = pose[b];
                    let q1 = if q0.dot(over[b].0) < 0.0 { -over[b].0 } else { over[b].0 };
                    pose[b] = (q0.lerp(q1, k).normalize(), t0.lerp(over[b].1, k));
                }
            }
        }
    }
    // reload and throw: whole body standing still, upper body on the move
    let standing = !moving && matches!(p.action, Action::None);
    if let Some(r) = &p.reloading {
        if let Some(c) = &l.reload_clips[stance_of(l, r.weapon)] {
            apply_overlay(&mut pose, &l.model, game, c, r.time, standing, false);
        }
    }
    if let Some(t) = p.using {
        if let Some(c) = if p.use_face { &l.face_clips } else { &l.use_clips }[stance_of(l, p.weapon)].as_ref() {
            apply_overlay(&mut pose, &l.model, game, c, t, standing, false);
        }
    }
    // a Power Blade swing (#145, play_power_blade.rs `posed`): whole body standing, upper body on the
    // move (take18: her legs run on through it), blended over the overlay's own transition
    if let Some((c, t, blend)) = power_blade::posed(p, l) {
        apply_overlay_blend(&mut pose, &l.model, game, c, t, standing, false, blend);
    }
    // a weapon pickup's drop-and-pickup clip (#17, play_weapon_pickups.rs): the whole body, its
    // root too (#293); the character is held still while it plays (`moving` above)
    if let Some((c, t)) = p.gun_use.as_ref().and_then(|u| u.overlay()) {
        apply_overlay(&mut pose, &l.model, game, c, t, standing, true);
    }
    if let Some(t) = &p.throwing {
        if let Some(c) = if t.place { &l.place_clips[t.slot] } else { &l.throw_clips[t.slot] } {
            apply_overlay(&mut pose, &l.model, game, c, t.time, standing, false);
        }
    }
    // GOAL_ALERT's alert overlay (#389, play_alert.rs): whole body standing, upper body on the move (the pace ramp
    // brings the walk to a stand while it plays)
    if let Some(t) = p.goals.alert.overlay() {
        if let Some(c) = &l.alert_clips[stance_of(l, p.weapon)] {
            apply_overlay(&mut pose, &l.model, game, c, t, standing, false);
        }
    }
    // the skill's toggle overlay (play_skills.rs times it and switches at its event); or the motion
    // its toggle asked for (MT_TOGGLE_SPECIAL, `Toggling::pose`: the Wrath's `spirit`), which is the
    // whole body's, root included, with the character held where he stands
    if let Some(t) = &p.skill.toggling {
        if t.pose {
            if let Some(c) = l.pose_clips[t.stance].as_ref().or(l.skill_clips[0][t.stance].as_ref()) {
                apply_overlay_blend(&mut pose, &l.model, game, c, t.time, true, true, skills::pose_blend(p));
            }
        } else if let Some(c) = &l.skill_clips[t.slot()][t.stance] {
            apply_overlay(&mut pose, &l.model, game, c, t.time, standing, false);
        }
    }
    // the corpse eater's feed (#210): the kneel's start, the loop he feeds in or the stand-up, the
    // whole body's with its root, where he is (`SkillKind::feeding`). The chain's clips follow one
    // another: the kneel fades in from his stance, the loop and the stand-up begin where the clip
    // before ended (no fade at their join, where `apply_overlay`'s FADE both ways stood the body
    // up for 0.2 s at every clip), and the stand-up fades out to the stance at its end
    if let Some((slot, t)) = p.skill.feeding() {
        if let Some(c) = l.eat_clips[slot].as_ref() {
            let blend = match slot { 0 => (FADE, 0.0), 1 => (0.0, 0.0), _ => (0.0, FADE) };
            apply_overlay_blend(&mut pose, &l.model, game, c, t, true, true, blend);
            // (his own lift, not the standing soles': the kneel's lowest point is a knee, and the
            // clip's root brings its drop; the stance's lift has him in the air, `clip_lift`. It
            // takes the overlay's own weight, so a fade has the feet where its pose has them)
            if let Some(lift) = clip_lift_at(l, c.clip, t) {
                p.lift_now += (lift - p.lift_now) * overlay_weight(c, t, blend);
            }
        }
    }
    // a special use's clips (#145, play_special_use.rs `posed`): the start, the countdown's loop and
    // the end, the whole body's with its root where the character stands, as the corpse eater's
    // chain: the start fades in from the stance, the loop and the end join where the clip before
    // ended, the end fades out to the stance; its own lift (the low variant's kneel)
    if let Some((variant, stance, slot, t, blend)) = special_use::posed(p, l) {
        if let Some(c) = l.special_clips[variant][stance][slot].as_ref() {
            apply_overlay_blend(&mut pose, &l.model, game, c, t, true, true, blend);
            if let Some(lift) = clip_lift_at(l, c.clip, t) {
                p.lift_now += (lift - p.lift_now) * overlay_weight(c, t, blend);
            }
        }
    }
    // the Phase's teleport chain (#206, play_phase.rs `posed`): MT 38's clips of the same table, laid over
    // the whole body as the special use's are, the start fading in, the idle and the stop joined, the stop
    // fading out; its own lift
    if let Some((c, t, blend)) = phase::posed(p, l) {
        apply_overlay_blend(&mut pose, &l.model, game, c, t, true, true, blend);
        if let Some(lift) = clip_lift_at(l, c.clip, t) {
            p.lift_now += (lift - p.lift_now) * overlay_weight(c, t, blend);
        }
    }
    // the arms exchanged while Kingman holds his left-side gun (the demo's own, #410,
    // play_mirror_arm.rs `MirrorArm::swap`): his left arm carries it, swings it, reloads it and goes
    // up to aim it as the clips and the overlays above have his right do it, mirrored across the
    // torso's plane, and his right hangs and swings empty as they have his left; the aim below then
    // turns the spine for the gun in the left hand as it does for the right's
    if let (Some(arms), true) = (l.mirror_arm.as_ref().filter(|_| l.reach.is_some()), p.hand > 0.0) {
        let normal = arms.torso(&l.model, &pose);
        arms.swap(&l.model, &mut pose, normal, reach::ease(p.hand));
        // (and the stance's pose set aside the same, #465: the gun's yaw in it, below, is the drawn arm's)
        if let Some(base) = stance_pose.as_mut() {
            let normal = arms.torso(&l.model, base);
            arms.swap(&l.model, base, normal, reach::ease(p.hand));
        }
    }
    // (in the first-person body view, #465, the gun's yaw in the stance's pose before the upper-body clips, `stance_pose`,
    // its arms swapped as drawn for Kingman's left-side gun: the view turns the standing body and the side steps' root
    // by it, and a clip's swing of the gun isn't theirs to follow there (a switch's reach to the back swung Tex's body
    // round half a turn under the camera, his collar and the neck's cap into the picture); the clip's swing is drawn as
    // the clip has it, moved into the picture (#482). Outside the view the same through a weapon switch, #931,
    // `yaw_from_stance`. Held through such a clip instead, the yaw went stale: a side step begun under a reload ran along
    // the stance's heading, Flint 11 m straight ahead with A held, #465 review)
    let gun_pose: &[(Quat, Vec3)] = stance_pose.as_deref().unwrap_or(&pose);
    if let Some(w) = l.weapons.get(p.weapon) {
        if let Some((hb, r, _)) = w.in_hand {
            let d = l.model.world(gun_pose)[hb].transform_vector3(r * w.fire_dir);
            let off = (-d.x).atan2(-d.z);
            p.muzzle_off = wrap_angle(p.muzzle_off + wrap_angle(off - p.muzzle_off) * (1.0 - (-8.0 * dt).exp()));
            // (and the body view's own turn of the body, the gun's yaw in the ready pose whether raised or not, #468)
            first_person::follow_turn(p, l, game, off, dt);
        }
    }
    // aim the gun itself: yaw and pitch from the barrel in the animated pose to what the crosshair
    // is on, turned over the spine bones that carry the trigger arm. Not over a skill's toggle
    // overlay: the motion sets' `<overlay>` entries all say aim="false" (ms_*.xml; that the
    // game's aim follows the flag isn't traced)
    let held = l.weapons.get(p.weapon).and_then(|w| w.in_hand.map(|h| (w, h)));
    let want_aim = if upper_aim && armed && p.switching.is_none() && p.reloading.is_none() && p.throwing.is_none() && p.using.is_none()
        && p.skill.toggling.is_none() && p.gun_use.is_none() && p.goals.alert.overlay().is_none() && !special_use::holds(p)
        && p.blade.is_none() && !phase::holds(p) { 1.0 } else { 0.0 };
    p.aim_weight += (want_aim - p.aim_weight) * (1.0 - (-10.0 * dt).exp());
    // (#952: the Shadoon's right arm goes to the aim by itself, as everyone's does in the game, and his spine keeps the clip's
    // pose, play_arm_aim.rs)
    let by_arm = arm_aim::step(p, l, &mut pose, want_aim > 0.0, dt);
    match held {
        Some((w, (hb, r, t))) if p.aim_weight > 0.01 && !l.arm_chain.is_empty() && !by_arm => {
            let mut hit = aim_point(p);
            let heading = Vec3::new(-p.cam_yaw.sin(), 0.0, -p.cam_yaw.cos());
            let reach = (hit - p.position).dot(heading);
            if reach < MIN_AIM_REACH {
                hit += heading * (MIN_AIM_REACH - reach);
            }
            // (a rider drawn in a hummer's seat aims from where its seat draws it, #679: play_vehicle_seated.rs `root`)
            let root = vehicle_seated::root(p).unwrap_or_else(|| {
                Transform::from_translation(p.position + Vec3::Y * p.height).with_rotation(Quat::from_rotation_y(p.yaw)).compute_matrix()
            });
            // (#679) a seated rider's upper body turns round to a new target at a rate, not in one frame (play_vehicle_seated.rs
            // `ease_aim`: the target turned back toward where its aim was by what is left of the turn)
            let target = vehicle_seated::ease_aim(p, root.inverse().transform_point3(hit), dt);
            // (#679) a bed rider's hips take part of the turn to the target, the spine the rest, and its seat sets how far the spine
            // may turn (play_vehicle_seated.rs `turn_hips`, `aim_limits`; on foot the aim's own 1.9 and 0.8 radians)
            vehicle_seated::turn_hips(p, l, &mut pose, target, p.aim_weight);
            let (yaw_reach, pitch_reach) = vehicle_seated::aim_limits(p);
            let yaw_of = |d: Vec3| (-d.x).atan2(-d.z);
            let pitch_of = |d: Vec3| d.y.clamp(-1.0, 1.0).asin();
            // turning the spine also moves the muzzle, so correct twice (the second pass is small)
            p.aim_turned = 0.0;
            for pass in 0..2 {
                let world = l.model.world(&pose);
                let muzzle = world[hb].transform_point3(r * w.muzzle.point + t);
                let barrel = world[hb].transform_vector3(r * w.fire_dir).normalize();
                let want = (target - muzzle).normalize();
                let weight = if pass == 0 { p.aim_weight } else { p.aim_weight.powi(4) };
                let full = wrap_angle(yaw_of(want) - yaw_of(barrel)).clamp(-yaw_reach, yaw_reach);
                if pass == 0 {
                    p.aim_residual = full;
                }
                let dyaw = full * weight;
                locomotion::turn(&l.model, &mut pose, &l.arm_chain, Vec3::Y, dyaw);
                p.aim_turned += dyaw;
                let heading = yaw_of(barrel) + dyaw;
                let right = Vec3::new(heading.cos(), 0.0, -heading.sin());
                // (none in the first-person body view, #465: the spine bent over the pitch took the eyes, which ride it,
                // 0.2-0.4 m forward and down looking down, away from the legs; the view turns its arms and gun about the
                // eyes to the pitch instead, play_first_person.rs `raise`, #482)
                let dpitch = if p.fp_body.is_some() { 0.0 } else { (pitch_of(want) - pitch_of(barrel)).clamp(-pitch_reach, pitch_reach) * weight };
                locomotion::turn(&l.model, &mut pose, &l.arm_chain, right, dpitch);
            }
        }
        _ => {
            (p.aim_residual, p.aim_turned) = (0.0, 0.0);
            // (#679: a seated rider's turn to its aim starts afresh on its next aim, play_vehicle_seated.rs `aim_off`)
            vehicle_seated::aim_off(p);
            locomotion::twist(&l.model, &mut pose, &l.aim_chain, p.twist)
        }
    }
    // (#679) a front passenger leaning out of its window tips its spine out through it, its arms, gun and head kept on the aim
    // (play_vehicle_seated.rs `lean_pose`)
    vehicle_seated::lean_pose(p, l, &mut pose);
    // the head turned to what a script's 113 has it look at (play_script_body.rs: the head's aim
    // controller, the neck and head), over the body's own aim, under the face
    script_body::apply_look(p, l, game, &mut pose, dt);

    // the left arm as the mirror of the right while a second gun is held, for a model without
    // berserk clips of its own (the demo's own, #407, play_mirror_arm.rs): eased in as the gun is
    // drawn and out as it is stowed (#409), across the torso's plane while the arms hang, swing or
    // run and across the aim's while they aim (`MirrorArm::plane`, by `aim_weight`). With the reach
    // (#410) it is wanted while the second gun's own hand holds it, so it eases in as the hand brings
    // the gun up from the hip and out as it goes back down there empty; and the arm mirrored is the
    // one without the gun in hand: the right one, from the left, while the left-side gun is in hand
    let mirrored = l.mirror_arm.as_ref().zip(l.weapons.get(p.weapon).and_then(|w| w.in_hand.map(|m| (m, w))));
    let holds = match &l.reach {
        Some(_) => p.second.is_some_and(|s| l.weapons.get(s.weapon).is_some_and(|w| p.reach.held(w.left) == Some(s.weapon))),
        None => p.second.is_some(),
    };
    let wanted = if holds && mirrored.is_some() { 1.0 } else { 0.0 };
    let ramp = dt / mirror_arm::BLEND_TIME;
    p.mirror += (wanted - p.mirror).clamp(-ramp, ramp);
    if let (Some((arms, ((_, r, _), w))), true) = (mirrored, p.mirror > 0.0) {
        let normal = arms.plane(&l.model, &pose, r * w.fire_dir, p.aim_weight, w.left);
        arms.apply(&l.model, &mut pose, normal, p.mirror * p.mirror * (3.0 - 2.0 * p.mirror), w.left);
    }
    // the hands reaching to their hip holsters (the demo's own, #410, play_reach.rs), over the clips,
    // the arms' exchange, the aim and the mirrored arm: each for the gun it carries or goes for, at
    // that gun's own holster (a gun in the hand stays in its mount there)
    if let (Some(arms), false) = (&l.reach, l.weapon_dropped) {
        for left in [false, true] {
            let hand = *p.reach.hand(left);
            if !hand.busy() {
                continue;
            }
            let world = l.model.world(&pose);
            if let Some(at) = hand.gun.and_then(|i| holstered(&world, p, l, arms.hand(left), i)) {
                let clavicle = pose[arms.clavicle(left)].0;
                reach::pose_arm(&l.model, &mut pose, arms, left, &at, hand.at);
                let shrug = clavicle.angle_between(pose[arms.clavicle(left)].0).to_degrees();
                reach_log(p, l, &pose, arms, left, &at, hand.held.is_some(), shrug);
            }
        }
    }

    // ---- the face: the controller's pose on the face bones, the blink's on the lids, after the
    // body's layers, overlays and aim (play_faces.rs, #255): the game's body clips never move
    // them ----
    faces::step(p, l, game, dt, &mut pose);
    // ---- a rider drawn in a hummer's seat (#668, play_vehicle_seated.rs): its legs bent onto the seat's floor, over everything above.
    // Its root is placed by its seat after the drive (play_vehicle_riders.rs `seat`), over the one written below ----
    vehicle_seated::pose(p, l, &mut pose);

    // ---- move: root motion on the ground, ballistic in the air ----
    let facing = Quat::from_rotation_y(p.yaw);
    if p.action.airborne() {
        p.air_velocity *= AIR_DRAG.powf(dt / GAME_FRAME);
        if let Some(n) = p.face {
            // on a steep face (#264): the free fall goes on (FUN_0012cd10: vy -= 18 dt, x/z x0.99
            // a frame) and its move slides along the face (`face_move`); the ground loop keeps
            // their feet on it (`slide_on_face`). No landing on it
            // (the fall's move over the frame at its mean speed, so it doesn't hang on the frame
            // rate: the game's own steps are fixed)
            let m = face_move(Vec3::new(p.air_velocity.x, p.vy - 0.5 * GRAVITY * dt, p.air_velocity.z) * dt, n);
            p.vy -= GRAVITY * dt;
            p.position += Vec3::new(m.x, 0.0, m.z);
            p.face_drop = (-m.y).max(0.0);
            p.height = 0.0;
        } else {
            p.position += p.air_velocity * dt;
            let was = p.height;
            p.height += (p.vy - 0.5 * GRAVITY * dt) * dt;
            p.vy -= GRAVITY * dt;
            // (#714) a rise held under the rock of the map editor's volume ground, its speed kept
            if p.height > was {
                p.height = under_rock(p, was);
            }
        }
        if p.face.is_none() && p.height <= 0.0 && p.vy < 0.0 {
            p.height = 0.0;
            p.vy = 0.0;
            p.action = Action::JumpLand;
            p.action_left = dur(if four { c.leg4_land } else { jump_land });
            // (not with a part in a liquid: the landing's dust and sound are skipped while
            // char+0x104 > 0, 0x12d842)
            if !liquids::in_liquid(p) {
                p.queue_any(&surface.jump_land, 0.9);
            }
            p.step_mute = 0.3;
        }
    } else {
        // (an enemy driven by the test hook, or sliding to a stop after, moves by its type's
        // speeds, not its clip's root: play_enemies.rs. A cutscene moves everyone by the root times
        // char+0x720, x and z alike, FUN_0012cb40's scripted branch: `speed::cutscene_factor`, #499)
        let root_k = speed::cutscene_factor(p);
        let step = enemies::glide(p, scripted.as_ref(), dt).unwrap_or(facing * Vec3::new(delta.x * root_k, 0.0, delta.z * root_k));
        // (one whose arm aims goes along its stick while the pick turns its body: #952, play_arm_aim.rs)
        let step = arm_aim::along(p, moving.then_some(dir_yaw), newest / dt.max(1e-4), dt).unwrap_or(step);
        p.position += step;
        if dt > 0.0 {
            p.last_velocity = step / dt;
        }
    }
    // ---- the first-person body view (#465, #482, play_first_person.rs `raise`): the eyes at the head's `los`, smoothed,
    // and the arms and the gun as the clips, the overlays and the aim made them, shifted up into the picture as one piece,
    // where the root now is, before the joints are written: the shots, the throws and the camera see what is drawn. The
    // game's pose, before it, is the body's for the rest (`Player::last_world`: the corpse, the hit parts, #484) ----
    let view_base = stance_pose.filter(|_| in_view);
    let game_pose = view_base.as_ref().map(|_| pose.clone());
    if let Some(base) = &view_base {
        first_person::raise(p, l, game, &mut pose, base, dt);
    }
    if let Ok(mut tr) = transforms.get_mut(l.root) {
        tr.translation = p.position + Vec3::Y * (p.height + p.lift_now);
        tr.rotation = facing;
    }
    for (e, (q, t)) in l.joints.iter().zip(&pose) {
        if let Ok(mut tr) = transforms.get_mut(*e) {
            tr.rotation = *q;
            tr.translation = *t;
        }
    }

    let world = l.model.world(&pose);
    match &game_pose {
        Some(unmoved) => {
            p.last_world = l.model.world(unmoved);
            first_person::keep_drawn(p, &world);
        }
        None => p.last_world.clone_from(&world),
    }
    arm_aim::log(p, l, &world);
    // test hook: BF_MIRROR_LOG=1 (#407, play_mirror_arm.rs) prints, while a second gun is drawn, both
    // guns' muzzles and barrels in the world (yaw and pitch of each barrel, degrees) and the left
    // muzzle's place from the right's: across the right barrel's heading, up, along it; and (#409)
    // the aim's weight and the arm's blend, the heading of the plane the arm is mirrored across
    // (degrees, in the world) beside the torso's and the aim's own, and how far the left muzzle is
    // from the right one's reflection across that plane and across the torso's
    if p.controlled && std::env::var("BF_MIRROR_LOG").is_ok() {
        // (Kingman's once its own hand has it, and his guns by their sides, the right-side one as the
        // right, #410)
        let second = p.second.filter(|s| l.reach.is_none() || l.weapons.get(s.weapon).is_some_and(|w| p.reach.held(w.left) == Some(s.weapon)))
            .and_then(|s| l.weapons.get(s.weapon)).and_then(|w| w.second_hand.map(|m| (w, m)));
        let mut pair = (l.weapons.get(p.weapon).and_then(|w| w.in_hand.map(|m| (w, m))), second);
        if pair.0.is_some_and(|(w, _)| w.left) {
            pair = (pair.1, pair.0);
        }
        if let (Some((rw, (rb, rr, rt))), Some((lw, (lb, lr, lt)))) = pair {
            let at = |bone: usize, r: Quat, t: Vec3, w: &HeldWeapon| {
                let m = Mat4::from_rotation_translation(facing, p.position + Vec3::Y * (p.height + p.lift_now)) * world[bone];
                (m.transform_point3(r * w.muzzle.point + t), m.transform_vector3(r * w.fire_dir).normalize())
            };
            let ((rm, rd), (lm, ld)) = (at(rb, rr, rt, rw), at(lb, lr, lt, lw));
            let yaw = |d: Vec3| (-d.x).atan2(-d.z).to_degrees();
            let pitch = |d: Vec3| d.y.asin().to_degrees();
            let heading = Vec3::new(rd.x, 0.0, rd.z).normalize_or_zero();
            let side = Vec3::new(-heading.z, 0.0, heading.x);
            let d = lm - rm;
            // (the plane's heading, the yaw of its horizontal line forward as a barrel's yaw is
            // read, for the aim's weight as it is, 0 and 1)
            let planes = mirrored.map_or([0.0; 3], |(arms, ((_, r, _), w))| [p.aim_weight, 0.0, 1.0].map(|aim| {
                let n = facing * arms.plane(&l.model, &pose, r * w.fire_dir, aim, w.left);
                (-n.z).atan2(n.x).to_degrees()
            }));
            // (how far the left muzzle is from the right one's reflection across the plane used, and
            // across the torso's, each through the point between the shoulders: 0 for a true mirror)
            let errors = mirrored.map_or([0.0; 2], |(arms, ((_, r, _), w))| {
                let mid = Mat4::from_rotation_translation(facing, p.position + Vec3::Y * (p.height + p.lift_now)).transform_point3(arms.between_shoulders(&world));
                [p.aim_weight, 0.0].map(|aim| {
                    let n = facing * arms.plane(&l.model, &pose, r * w.fire_dir, aim, w.left);
                    lm.distance(rm - 2.0 * n * (rm - mid).dot(n))
                })
            });
            println!("t={:.2} mirror: right muzzle {:.2} barrel yaw {:.1} pitch {:.1} | left muzzle {:.2} barrel yaw {:.1} pitch {:.1} | cam yaw {:.1} body yaw {:.1} at {:.1} | left from right: across {:+.2} up {:+.2} along {:+.2}, apart {:.2} m | aim {:.2} blend {:.2} plane heading {:.1} (torso's {:.1}, aim's {:.1}), left muzzle off the right's reflection {:.3} m across that plane, {:.3} m across the torso's",
                     p.sim_time, rm, yaw(rd), pitch(rd), lm, yaw(ld), pitch(ld), p.cam_yaw.to_degrees(), p.yaw.to_degrees(), p.position, d.dot(side), d.y, d.dot(heading), d.length(),
                     p.aim_weight, p.mirror, planes[0], planes[1], planes[2], errors[0], errors[1]);
        }
    }
    // test hook: BF_FEET_LOG=1 prints, each frame, the controlled character's soles (the posed
    // model's lowest skinned vertex, `lowest_vertex`) and its two foot bones over its ground (the
    // floor GROUND under its node), with the overlays playing and their times (#293)
    if p.controlled && std::env::var("BF_FEET_LOG").is_ok() {
        let up = p.height + p.lift_now - GROUND;
        let overlays: Vec<String> = [p.gun_use.as_ref().and_then(|u| u.overlay()).map(|(c, t)| ("pickup", t, c.duration)),
                                     p.using.zip(if p.use_face { &l.face_clips } else { &l.use_clips }[stance_of(l, p.weapon)].as_ref()).map(|(t, c)| ("use", t, c.duration)),
                                     p.reloading.as_ref().and_then(|r| l.reload_clips[stance_of(l, r.weapon)].as_ref().map(|c| ("reload", r.time, c.duration))),
                                     p.throwing.as_ref().map(|t| (if t.place { "place" } else { "throw" }, t.time, 0.0))]
            .into_iter().flatten().map(|(n, t, d)| format!(" {n} {t:.2} / {d:.2} s")).collect();
        println!("t {:.2} {}: soles {:+.3} m over its ground, foot bones {:.3} {:.3}{}{}", p.sim_time, unit_name(p), lowest_vertex(&l.model, &world) + up,
                 world[l.feet[0]].w_axis.y + up, world[l.feet[1]].w_axis.y + up, if moving { " moving" } else { "" }, overlays.concat());
    }

    // (the root's lift, the clips' own, under the grenade's hand in the first-person view: the body is drawn on it (the joints'
    // root above), and the first-person shots left 0.13 m under the raised muzzle without it (#465, measured on shots, not
    // throws). `fp_lift` feeds only the throws now. The third person's throws leave the root's height alone, as before: their
    // gap is a follow-up ticket. The guns' muzzles have the lift in every view since
    // #548: the shots below leave the muzzle as drawn, where the flash is, and the AI's corridor starts at the same point,
    // play_reticle.rs `gun_muzzle`)
    let fp_lift = if p.fp_body.is_some() { p.lift_now } else { 0.0 };
    // ---- grenade release: from the throwing hand, 15 degrees above the aim (the release event,
    // FUN_00117660 at 0x117be4; `grenade::throw_velocity`) ----
    if let Some((power, kind, placed)) = p.pending_release.take() {
        if let Some((bone, point)) = l.throw_hand {
            let root = Transform::from_translation(p.position + Vec3::Y * (p.height + fp_lift)).with_rotation(facing).compute_matrix();
            let hand = (root * world[bone]).transform_point3(point);
            // the thrower's own sideways speed: the demo's, kept until a take settles it (#161's
            // shot D): the game's release gives the body only its push, and whether the body
            // already moves with the hand isn't traced
            let carry = Vec3::new(p.last_velocity.x, 0.0, p.last_velocity.z);
            // the AI's throw (the grenade goal, play_throw.rs): the release clears its impulse bit
            // (0x117d01) and pushes at 12 + 18 p^2 along the thrower's own frame, the body's facing here
            let ai = std::mem::take(&mut p.ai_throw);
            // (an AI placer's Roller seeks with the placer as its owner, its point along the placer's facing,
            // the body's: play_grenade.rs `launch_grenades`, #428)
            let by = ai.then(|| (p.who(), facing * Vec3::NEG_Z));
            let (pos, velocity) = if placed {
                // a placed one is let go from the hand and drops at the feet
                (hand, carry)
            } else {
                // moved along the world's (0, sin 15, -cos 15) first, then pushed along the aim
                // frame (the camera's turn, the demo's stand-in for char+0x5bc) by its type's mass
                let mass = kits.get(kind).map_or(1.0, |k| k.def.mass);
                let push = if ai { grenade::ai_throw_velocity(facing, power, mass) } else { grenade::throw_velocity(camera::aim_turn(p), power, mass) };
                (hand + grenade::throw_nudge(), push + carry)
            };
            // (#917) a hand through a wall the thrower is up against, or moved over one by the world-axis nudge, lets it
            // go on his side of the wall; one still in the wall his start point put him in (#919) lets it go as it is
            let feet = p.position + Vec3::Y * (GROUND + p.height.max(0.0));
            let pos = if p.start_wall { pos } else { grenade::release_point(feet, pos) };
            p.thrown.push(grenade::Thrown { pos, velocity, kind, landed: false, team: ai.then_some(p.team), by });
        }
    }

    // ---- shots: from the muzzle to whatever the crosshair is on, turned by the accuracy and a
    // burst's spread (play_shots.rs); the second hand's gun's from its own muzzle to the same
    // point (take04: both guns' shots meet at the one crosshair) ----
    if !p.fire_state.pellets.is_empty() {
        let mounts = [l.weapons.get(p.weapon).and_then(|w| w.in_hand.map(|m| (p.weapon, w, m))),
                      p.second.and_then(|s| l.weapons.get(s.weapon).and_then(|w| w.second_hand.map(|m| (s.weapon, w, m))))];
        for (side, mount) in mounts.into_iter().enumerate() {
            let Some((index, w, (hb, r, t))) = mount else { continue };
            // (a rider drawn in a hummer's seat fires from where its seat draws it, #679: play_vehicle_seated.rs `root`)
            let root = vehicle_seated::root(p)
                .unwrap_or_else(|| Transform::from_translation(p.position + Vec3::Y * (p.height + p.lift_now)).with_rotation(facing).compute_matrix());
            let hand = root * world[hb];
            let barrel = hand.transform_vector3(r * w.fire_dir).normalize();
            let (cam, ray) = aim_ray(p);
            // in the scope the shot leaves from the eye along the crosshair's ray (the hidden
            // muzzle sits ~0.4 m lower: through a 5-10x zoom its line lands visibly low), or to
            // the lock's point when the crosshair holds one
            let scoped = p.scope > 0.5 && side == 0;
            // (the bullet's range in this character's hands, FUN_002324c0: Flint's rifles x1.25)
            let reach = skills::weapon_range(p, &w.def);
            let range = reach.max(20.0);
            // to the AI's target, the crosshair's lock (FUN_0022e5b0: the muzzle to the aim point
            // the reticle gave, char+0x804), or what the crosshair is on. Every gun is steered so:
            // the demo's choice, as FUN_0022e5b0 leaves a weapon whose data +0x170 is set alone
            // (which weapons have it isn't traced)
            // (past the hummer it rides in a passenger's seat, #679, play_vehicle_gunners.rs `ride_past`)
            let own = vehicle_gunners::ride_past(p);
            let target = p.ai_target.or(p.lock_aim).unwrap_or_else(|| cam + ray * ray_hit_past(cam, ray, range + 10.0, &own).unwrap_or(range));
            // (and in the first-person view, from the raised hand's muzzle, or from the eye when the target, or a
            // body, is nearer than the muzzle: play_first_person.rs `shot_origin`)
            let origin = if scoped {
                cam + ray * 0.3
            } else {
                first_person::shot_origin(p, hand.transform_point3(r * w.muzzle.point + t), cam, ray, target)
            };
            // (#679) from a hummer's passenger's seat, a shot whose line meets the hummer or a body in it is held as it leaves, a
            // burst's next round after the aim's own check let the first go (play_vehicle_gunners.rs `holds_shot`)
            if vehicle_gunners::holds_shot(p, origin, target) {
                continue;
            }
            let mut dir = if scoped && p.lock_aim.is_none() { ray } else { (target - origin).normalize_or_zero() };
            if dir.dot(ray) < 0.3 || dir == Vec3::ZERO {
                dir = if upper_aim { ray } else { barrel };
            }
            // bullet-type 4 is an instant ray whatever its speed (FUN_0022f1d0: the Bower's and
            // MK's 80 m/s aren't used; their tracer effect flies on its own); speed 1 marks
            // the others' instant hits; the rest fly at the bullet's speed
            let speed = if w.def.shots.bullet_type == 4 || w.def.bullet_speed < 10.0 { INSTANT_SHOT } else { w.def.bullet_speed };
            let accuracy = p.fire_state.accuracy(index);
            // a mesh projectile (bullet-type 2: the Therm Sweeper and the Sweeper V, steered at a
            // steady speed, the iKhan-GPL's lobbed round, #239, and the hounds' lobbed balls, #83)
            // is a missile of its own
            // (FUN_0022f1d0 case 2 -> FUN_0022fb50, play_missile.rs): it leaves the muzzle along
            // the shot with the aim point and the shooter's line
            let missile = missile::flies(&w.def);
            let look = if p.ai_target.is_some() { (origin, dir) } else { (cam, ray) };
            // an AI's lobbed round goes to its aim point raised: the attack check adds
            // FUN_00024c00's offset to the point it gives such a gun (`missile::aim_raise`; the
            // brain's bit 13, which FUN_00017f80 sets for a gun whose round falls, but not for a
            // squad type's brain, `missile::raises`), and FUN_0022e5b0 turns the gun straight onto
            // it. The distance is node to node before the accuracy miss (`ai_hips`); the line
            // (`look`) stays the straight one
            if p.ai_target.is_some() && missile::lobs(&w.def, game) && missile::raises(game, p.kind) {
                let up = missile::aim_raise(p.position.distance(p.ai_hips.unwrap_or(target)));
                dir = (target + Vec3::Y * up - origin).normalize_or(dir);
            }
            for (pellet, dir) in p.fire_state.directions(side, dir, w.def.shots.burst_spread) {
                if missile {
                    p.launches.push(missile::Launch { weapon: w.def.name, origin, dir, aim: target, look });
                    if std::env::var("BF_SHOT_LOG").is_ok() {
                        println!("t={:.2} missile launch: origin {:.2} dir {dir:.3} aim {target:.2} {pellet:?} accuracy {accuracy:?}", p.sim_time, origin - p.position);
                    }
                    continue;
                }
                // (an AI's shot aimed at a rider in the player's hummer passes the hummer and its cargo, #561: the
                // riders are not safe from fire, only the driver is; `ai_hips` is the seat's hips the AI aimed at)
                // (and a rider's own shot passes the hummer it rides, a graze off its hull's edge from a line `holds_shot` let go,
                // #679: play_vehicle_gunners.rs `past`)
                let past = p.ai_target.and(p.ai_hips).and_then(vehicle_ai::shot_passes).or_else(|| vehicle_gunners::past(p));
                let hit = match &past {
                    Some(objects) => shots::hit_normal_past(origin, dir, range, objects),
                    None => shots::hit_normal(origin, dir, range),
                };
                let breakable = hit.and_then(|(t, _)| scenery::struck_at(origin, dir, t));
                p.shots.push(Shot { weapon: w.def.name, origin, dir, dist: hit.map_or(range, |h| h.0), hit: hit.is_some(), speed,
                                    flight: if pellet.tracer { w.def.flight_effect } else { 0 }, hit_fx: w.def.hit_effect,
                                    damage: [w.def.damage_min.min(w.def.damage), w.def.damage], damage_type: w.def.damage_type, ammo: w.def.ammo_type,
                                    decal: w.def.decal, normal: hit.map_or(-dir, |h| h.1),
                                    breakable, struck_pose: breakable.and_then(scenery::struck_pose), falloff: w.def.shots.falloff,
                                    // (the falloff runs over the bullet's range in the holder's
                                    // hands, FUN_00230040 at 0x2302ef)
                                    range: reach,
                                    // (FUN_0022f1d0: types 0 and 3 to FUN_0022bac0; flying, not
                                    // instant: the speed check above)
                                    bolt: matches!(w.def.shots.bullet_type, 0 | 3) && speed < INSTANT_SHOT, body: false,
                                    // (FUN_00230860: an instant ray takes n1 + n2 hits with the
                                    // pass flag, one without; two or more go through the
                                    // multi-hit ray, play_rays.rs)
                                    pass: speed >= INSTANT_SHOT && w.def.shots.pass_through
                                        && w.def.shots.object_hits + w.def.shots.character_hits >= 2,
                                    scoped, past_ride: past.is_some() });
                // (the pellet's hand: 0 the gun in hand, 1 the second hand's; the shooter last, as
                // the combat log names it)
                if std::env::var("BF_SHOT_LOG").is_ok() {
                    println!("t={:.2} yaw {:.0} aim {:.0} off {:.0} twist {:.0} residual {:.0}  barrel {:.2} ray {:.2} dir {:.3} origin {:.2} dist {:.1} {pellet:?} accuracy {accuracy:?} by {}{}",
                             p.sim_time, p.yaw.to_degrees(), p.cam_yaw.to_degrees(), p.muzzle_off.to_degrees(), p.twist.to_degrees(), p.aim_residual.to_degrees(),
                             barrel, ray, dir, origin - p.position, hit.map_or(range, |h| h.0), unit_name(p), p.npc.map_or(String::new(), |n| format!(" (NPC {})", n.id)));
                }
            }
        }
        // (nothing to fire them from: dropped)
        p.fire_state.pellets.clear();
    }

    // ---- footsteps: a foot coming down to its planted height ----
    p.step_mute -= dt;
    let walking = !p.action.airborne() && p.step_mute <= 0.0 && !matches!(p.action, Action::JumpLand | Action::JumpCrouch) && (p.gait != Gait::Idle || matches!(p.action, Action::Dodge { .. }));
    // (the surface's four variants for the character's footstep type: the ground's pick of
    // FUN_00119020, which `liquids::step` makes when the foot isn't in a liquid)
    let steps = surface.footsteps.get(&l.footstep_type).cloned().unwrap_or_default();
    for f in 0..2 {
        // planted level and swing height of the current clip blend (idle stance otherwise)
        let (mut low, mut swing, mut total) = (0.0, 0.0, 0.0);
        for layer in &p.layers {
            if let Some(r) = l.foot_range.get(&layer.clip) {
                low += r[f].0 * layer.weight;
                swing += (r[f].1 - r[f].0) * layer.weight;
                total += layer.weight;
            }
        }
        let (low, swing) = if total > 1e-3 { (low / total, swing / total) } else { (l.foot_rest[f], 0.0) };
        let y = world[l.feet[f]].w_axis.y - low;
        let contact = FOOT_CONTACT.max(0.25 * swing);
        let y = y - contact + FOOT_CONTACT;                   // contact band starts at FOOT_CONTACT
        if walking && y < FOOT_CONTACT && p.foot_prev[f] >= FOOT_CONTACT {
            // (the foot's bone in the world, as drawn)
            let foot = Mat4::from_rotation_translation(Quat::from_rotation_y(p.yaw), p.position + Vec3::Y * (p.height + p.lift_now))
                .transform_point3(world[l.feet[f]].w_axis.truncate());
            // FUN_00119020's request for the foot event: the ground's step, the liquid's wading
            // step or none, with the volume, the 2D or 3D place and the pitch the game gives it
            // (play_liquids.rs `step`)
            if let Some(s) = liquids::step(p, foot, &steps) {
                p.world_sounds.push(s);
            }
        }
        p.foot_prev[f] = y;
    }
}

/// A sound request with play parameters of its own (`Player::world_sounds`, #5, #324): what the
/// game's FUN_00179250 takes for the liquids' sounds and the footsteps (ECX's play-parameter
/// block; todo/5-liquid-sounds leads §2.1), where `Player::sound_queue` holds the demo's plain (id,
/// volume) ones.
#[derive(Clone, Copy, Debug)]
struct WorldSound {
    /// the sound id
    id: u32,
    /// where it plays from (the block's position +0 with its set byte +0xc): heard by its library
    /// entry's distances from the listener, and dropped at or beyond its max distance
    /// (0x17932a-0x179334: 15 m for every liquid sound, 10 m for a footstep). None plays it 2D
    /// (the controlled character's own step, wading or on the ground, whose point FUN_00119020
    /// writes into the block's +0x10)
    at: Option<Vec3>,
    /// its volume (+0x48 with its set byte +0x4c), which replaces the library entry's (FUN_0017ec80:
    /// 1.0 for a splash, where the bank has 0.5); None for the entry's own (FUN_0022feb0's ray sets
    /// none)
    volume: Option<f32>,
    /// its pitch (+0x40 with +0x44) in octaves (FUN_0017f580: DirectSound's 1/4096-octave units):
    /// played at 2^pitch the speed
    pitch: f32,
    /// the request's kind, FUN_00179250's third argument (KIND_STEP, KIND_SPLASH, KIND_RAY, and
    /// play_weapon_voice.rs's KIND_FIRE, 0: a weapon's fire voice is played by FUN_0017c110 directly, with no
    /// request and so no kind, #566; play_vehicle_sound.rs's KIND_NONE, 0: the hummer's knocks, which
    /// the knock rule 0x16a7f0 plays through FUN_0017c020 at once, no request (#639; the demo's own skid
    /// and door take it too); and
    /// play_turret_gun.rs's KIND_EFFECT, the same 5 as a splash's: the game pushes 5 for both; for
    /// BF_SOUND_LOG, where the id tells those two apart)
    kind: u8,
    /// a footstep's gait factor, the share of its volume FUN_00119020's gait branch gives it
    /// (0x119059-0x1190a4: 1.0 dashing or running, 0.35 crouch-walking, 0.5 otherwise); 0 for the
    /// other kinds. The volume already has it in: this is for BF_SOUND_LOG
    gait: f32,
}

impl WorldSound {
    /// How loud it's heard from `listener` with its library entry `entry` (FUN_00179250, FUN_0017ec80),
    /// and how far it is: a positional one by the entry's distances (`distance_gain`; a 2D entry,
    /// min distance -1, at its volume), None at or beyond the entry's max distance or without an
    /// entry (0x17932a-0x179334); a 2D one at its volume. Its volume is its own when it has one,
    /// else the entry's.
    fn heard(&self, entry: Option<bf_viewer::bf::audio::SoundParams>, listener: Vec3) -> Option<(f32, Option<f32>)> {
        let own = self.volume.unwrap_or(entry.map_or(1.0, |e| e.volume));
        match (self.at, entry) {
            (Some(at), Some(e)) => {
                let d = listener.distance(at);
                let gain = if e.min_distance >= 0.0 { triggers::sounds::distance_gain(d, e.min_distance, e.max_distance) } else { 1.0 };
                (d < e.max_distance).then_some((own * gain, Some(d)))
            }
            (Some(_), None) => None,
            (None, _) => Some((own, None)),
        }
    }
}

/// The kinds of sound request FUN_00179250 is given (its third argument, pushed by its callers): a
/// footstep (FUN_00119020, 0x1192a2), a splash (FUN_00221af0, before 0x221dc2) and an instant ray
/// through a liquid's surface (FUN_0022feb0, 0x22ffb9), kept at the request record's +0x74. An
/// effect object's sound (FUN_0021abe0, 0x21ad26; play_turret_gun.rs's KIND_EFFECT) is asked for
/// with 5 too, so a kind isn't one source. What the manager does by a kind isn't traced; here they
/// label the log.
const KIND_STEP: u8 = 4;
const KIND_SPLASH: u8 = 5;
const KIND_RAY: u8 = 7;

/// Decode queued sound ids (cached as in-memory WAVs) and play them: the plain queue
/// (`Player::sound_queue`) as it is, the world's sounds (`WorldSound`) as the game requests them.
fn play_sounds(mut commands: Commands, mut player: ResMut<Player>, mut squad: ResMut<Squad>, game: Res<GameData>,
               mut cache: ResMut<SoundCache>, mut sources: ResMut<Assets<AudioSource>>, cutscenes: Res<script::Cutscenes>, settings: Res<Settings>,
               mut voices: ResMut<weapon_voice::WeaponVoices>) {
    // squad members' sounds join the player's, quieter with distance (none from one not in the
    // world yet, play_script.rs: its queue is dropped; the player's own queue carries the world's
    // sounds to the listener too, so an absent leader's stays, its body making none: no step)
    let here = player.position;
    let mut world = std::mem::take(&mut player.world_sounds);
    for m in squad.0.iter_mut() {
        if m.absent {
            m.sound_queue.clear();
            m.world_sounds.clear();
            continue;
        }
        let k = (1.0 - m.position.distance(here) / 35.0).clamp(0.15, 1.0) * 0.8;
        let queued: Vec<(u32, f32)> = m.sound_queue.drain(..).map(|(id, v)| (id, v * k)).collect();
        player.sound_queue.extend(queued);
        world.append(&mut m.world_sounds);
    }
    let log = std::env::var("BF_SOUND_LOG").is_ok();
    // (each voice's class is its sound entry's: a footstep and a line of speech go to their own sliders, #508)
    let mix = sound_classes::Mix::from_settings(&settings);
    let how = |id: u32, volume: f32| sound_classes::describe(mix, sound_classes::voice_class(&game.0.sounds, id), volume);
    if log {
        for (id, volume) in &player.sound_queue {
            println!("t={:6.2} sound {id:08x} vol {volume:.2} action {:?} height {:.2} [{}]", player.sim_time, player.action, player.height, how(*id, *volume));
        }
    }
    // the world's sounds (FUN_00179250): a positional one is heard from the listener (FUN_00178c10:
    // the followed character's feet, or the cutscene's camera while one is shown, or the turret's
    // view while the player runs one, play_turret_control.rs `listener`, as the sound-triggers hear
    // theirs, play_sound_triggers.rs `listener`) by its library entry's distances
    // (`distance_gain`), and dropped where that's at or beyond the entry's max distance or the
    // library hasn't the id; a 2D one plays at its volume
    let listener = cutscenes.camera_at().or_else(turret_control::listener).or_else(vehicles::listener).unwrap_or(player.position + Vec3::Y * (GROUND + player.height.max(0.0)));
    let mut queue: Vec<(u32, f32, f32, Option<usize>)> = player.sound_queue.drain(..).map(|(id, v)| (id, v, 1.0, None)).collect();
    // (a weapon's fire voices come after the rest, each with its slot: the weapon's kept voice is cut
    // first, play_weapon_voice.rs)
    let fire: Vec<_> = voices.take().into_iter().map(|f| (f.sound, Some(f.slot))).collect();
    let now = player.sim_time;
    for (s, slot) in world.into_iter().map(|s| (s, None)).chain(fire) {
        if let Some(slot) = slot {
            // 0x22df20-0x22df5c: the weapon's last voice is stopped before the next is made; the voice
            // is kept only when a library has the sound (FUN_0017c170 finds an entry)
            let cut = voices.cut(slot, now);
            if let Some((_, Some(e))) = &cut {
                commands.entity(*e).try_despawn();
            }
            // (a voice asked for earlier in this frame hasn't been spawned yet: dropped, not orphaned)
            queue.retain(|q| q.3 != Some(slot));
            if log {
                println!("{}", weapon_voice::cut_line(slot, cut.as_ref().map(|c| &c.0)));
            }
            if game.0.sounds.params(s.id).is_some() {
                let len = voices.length(&game.0.sounds, s.id);
                voices.made(slot, s.id, now, len);
            }
        }
        // (a weapon's voice is made from the libraries (FUN_0017c170): with no entry there is none, 2D or not)
        let heard = s.heard(game.0.sounds.params(s.id), listener).filter(|_| slot.is_none() || game.0.sounds.params(s.id).is_some());
        if log {
            let place = match (s.at, heard) {
                (_, None) if slot.is_some() && game.0.sounds.params(s.id).is_none() => "no library has this sound (FUN_0017c170 makes no voice)".to_string(),
                (Some(at), Some((_, Some(d)))) => format!("at {at:.2}, {d:.1} m from the listener"),
                (Some(at), _) => format!("at {at:.2}, {:.1} m from the listener: not heard (beyond the entry's max distance, or no entry)", listener.distance(at)),
                (None, _) => "2D".to_string(),
            };
            // (a footstep's gait factor, the share of its asked volume the gait gave it)
            let gait = if s.kind == KIND_STEP { format!(" gait {:.2}", s.gait) } else { String::new() };
            println!("t={:6.2} sound {:08x} kind {} vol {:.2} (asked {}){gait} pitch {:+.3} oct {place} [{}]", player.sim_time, s.id, s.kind,
                     heard.map_or(0.0, |h| h.0), s.volume.map_or("the entry's".to_string(), |v| format!("{v:.2}")), s.pitch,
                     how(s.id, heard.map_or(0.0, |h| h.0)));
        }
        if let Some((volume, _)) = heard.filter(|h| h.0 > 0.0) {
            queue.push((s.id, volume, 2f32.powf(s.pitch), slot));
        }
    }
    if std::env::var("BF_MUTE").is_ok() {
        return;
    }
    for (id, volume, speed, slot) in queue {
        let handle = cache.0.entry(id).or_insert_with(|| {
            game.0.sounds.wav(id).map(|w| sources.add(AudioSource { bytes: Arc::from(w.into_boxed_slice()) }))
        });
        match handle.clone() {
            Some(h) => {
                let voice = commands.spawn((AudioPlayer::new(h), PlaybackSettings { speed, ..PlaybackSettings::DESPAWN },
                                            sound_classes::Voice::new(sound_classes::voice_class(&game.0.sounds, id), volume))).id();
                if let Some(slot) = slot {
                    voices.attach(slot, voice);
                }
            }
            None => if log {
                println!("  sound {id:08x}: no sample data in the loaded banks");
            }
        }
    }
}

/// Capture frames still warming up (shaders compiling); the simulation waits for them.
static WARMUP: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(60);

/// Capture's fixed step: 15 per second, or BF_CAPTURE_FPS.
fn capture_step() -> f32 {
    1.0 / std::env::var("BF_CAPTURE_FPS").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(15.0).max(1.0)
}

/// Set by the match (play_match.rs, #432) when its limit ends it under a capture: `capture` takes the
/// frame it is at as the first it leaves out (as if BF_CAPTURE_FRAMES were reached) and quits after
/// its idle frames, since the front end the match would go back to saves nothing without BF_MENU_PRESS.
pub(crate) static CAPTURE_END: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Makes the folder BF_CAPTURE names (and the folders above it), once per run: the screenshot's
/// save doesn't, so a missing folder left the run exiting 0 with no frames, and Bevy's "Cannot save
/// screenshot" error once a frame as the only sign (found in #506). A relative folder is made in the
/// folder the run starts in. A folder it can't make is an error on stderr once, not one a frame.
pub(crate) fn make_capture_dir(dir: &str) {
    static MADE: std::sync::Once = std::sync::Once::new();
    MADE.call_once(|| {
        if let Err(e) = std::fs::create_dir_all(dir) {
            eprintln!("BF_CAPTURE: couldn't make the folder {dir}: {e}: no frames will be saved");
        }
    });
}

/// The frames `capture` has gone through since it started saving (its first saved frame is 0), for
/// `app_clock`.
static CAPTURED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The app's real-time clock (s), for what the game runs on its own clock and not the simulation's
/// (the squad chevrons' lighting, `update_squad_hud`): `time.elapsed_secs()`, or under BF_CAPTURE
/// the capture's steps counted from its first saved frame. The app's own clock counts the frames
/// the capture waits through first, the LOADING cover's and the warm-up's, whose number differs
/// from run to run (#240).
fn app_clock(time: &Time) -> f32 {
    if std::env::var("BF_CAPTURE").is_ok() {
        CAPTURED.load(std::sync::atomic::Ordering::Relaxed) as f32 * capture_step()
    } else {
        time.elapsed_secs()
    }
}

/// The game's clock stopped under a menu: the objectives menu (play_objectives.rs), a tutorial
/// panel (play_panels.rs), the item list (play_itembox.rs) or the Squad Command menu
/// (play_squad_menu.rs). The game's app clock [[0x469b54]+0x38] stops while one is open
/// (take04's watch log: clk 60275 from the press at 62.6 s to the B at 74.5 s). `frame_dt` is 0
/// meanwhile, so nothing in the world moves (the characters, the triggers' timers, the effects'
/// clock), and `read_input` takes no input. Each menu holds a bit of its own (PAUSE_OBJECTIVES,
/// PAUSE_PANELS): the clock runs again once none holds it, so one closing doesn't restart it
/// under the other.
static PAUSED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// The objectives menu's hold on the clock (see PAUSED).
const PAUSE_OBJECTIVES: u32 = 1;
/// The tutorial panels' hold on the clock (see PAUSED).
const PAUSE_PANELS: u32 = 2;
/// The item list's hold on the clock (play_itembox.rs): FUN_000ac080 pauses the game (the
/// session's pause through the app, 0x7a320) while the list is open in single player; #196 take02's
/// app clock still from the open to the release, take03's grenade hanging in the air.
const PAUSE_ITEMS: u32 = 4;
/// The Squad Command menu's hold on the clock (play_squad_menu.rs, #319): FUN_000c10d0 pauses
/// the game (the app's vtable +0x10) as the menu opens in single player, FUN_000c1150 lets go at
/// its fade-out's end; #33 take01's session clock still from 2.44 to 6.96 s.
const PAUSE_SQUAD: u32 = 8;
/// The cover over a level that is still getting ready (play_warmup.rs, #311): the game's clock
/// stands still behind its LOADING screen, so the level's script and its characters begin when
/// the screen goes.
const PAUSE_LOADING: u32 = 16;
/// `BF_CAPTURE_FREEZE`'s hold on the clock (`capture`): the simulation stands still from a
/// captured frame on, to see whether the drawing of one state repeats (play_determinism.rs).
const PAUSE_FREEZE: u32 = 32;
/// The pause menu's hold on the clock (play_pause_menu.rs, #40): START's menu h_fdcd29b4 is modal,
/// and a modal menu pauses the game with one player (0x100a90). Taken a frame after START is read
/// (the session takes the app's queued pause at its next pre-update, 0x7a230), and, unlike the
/// other menus', with every sound paused too (`FUN_0007a360` with its argument set).
const PAUSE_MENU: u32 = 64;
/// The map editor's freeze (play_editor_freeze.rs, #192; the demo's own, the game has no editor):
/// the world stands still while the editor works on (its camera, its tools, the hooks' clock run on
/// `editor_dt`, which this bit alone doesn't stop).
const PAUSE_EDITOR: u32 = 128;

/// Stops (`on`) or lets go of the game's clock for one of its holders (a PAUSE_ bit; see PAUSED).
fn set_paused(by: u32, on: bool) {
    if on {
        PAUSED.fetch_or(by, std::sync::atomic::Ordering::Relaxed);
    } else {
        PAUSED.fetch_and(!by, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Whether the game's clock is stopped (see PAUSED).
fn paused() -> bool {
    PAUSED.load(std::sync::atomic::Ordering::Relaxed) != 0
}

/// Whether the LOADING cover is still over the map (see PAUSE_LOADING): a capture waits for it.
fn loading_cover() -> bool {
    PAUSED.load(std::sync::atomic::Ordering::Relaxed) & PAUSE_LOADING != 0
}

/// The menus under which a match's clock stands where one human plays, each by its bit of PAUSED and
/// its name for the log: the pause menu, the item list (B held) and squad deathmatch's Squad Command
/// menu. Reloaded's own rule (#881, the product owner's of 2026-12-20 and 2026-12-22; play_match.rs
/// `stopping_menu`). The other holders are none of a match's (the campaign's objectives menu and
/// tutorial panels, the map editor's and a capture's freezes) or stand the match's clock by a rule of
/// their own (the LOADING cover, play_match.rs `clock_step`).
const MATCH_MENUS: [(u32, &str); 3] =
    [(PAUSE_MENU, "the pause menu"), (PAUSE_ITEMS, "the item list"), (PAUSE_SQUAD, "the Squad Command menu")];

/// The menu of MATCH_MENUS that `bits` of PAUSED show holding the game's clock, by its name (the
/// table's first where more than one does); None with none of them up.
fn match_menu(bits: u32) -> Option<&'static str> {
    MATCH_MENUS.iter().find(|(bit, _)| bits & bit != 0).map(|&(_, name)| name)
}

/// The match's menu holding the game's clock now (`match_menu`): each holds its bit while the world
/// stands under it. The match's clock stands with it (play_match.rs `update`, #881).
fn match_menu_holding() -> Option<&'static str> {
    match_menu(PAUSED.load(std::sync::atomic::Ordering::Relaxed))
}

/// Whether a holder other than `by` (a PAUSE_ bit) has the game's clock stopped.
fn paused_by_other(by: u32) -> bool {
    PAUSED.load(std::sync::atomic::Ordering::Relaxed) & !by != 0
}

/// The holders of the game's clock that are modal menus: the objectives menu, a tutorial panel and
/// the pause menu (the menu data's `is-modal`; not the item list, the Squad Command menu, the
/// LOADING cover or a capture's freeze). The game's player controller returns at once while a modal
/// menu is open and the app is paused (0x1332b8-0x1332cc, todo/40 leads 1.4), so none of its
/// sections runs: a grenade's charge, the item section's lock and timers and what the buttons last
/// read all stand as they were, and a button still held reads again on the first frame that runs
/// (`item_controls`). The triggers' frame (`play_triggers.rs` `run`) stands under them too, from the
/// second frame of the pause on unless the frame brings input only it reads (`stands`): the game's
/// world update stands under every pause, the item list's and the Squad Command menu's too, but the
/// demo takes only these for #40.
const PAUSE_MODAL: u32 = PAUSE_OBJECTIVES | PAUSE_PANELS | PAUSE_MENU;

/// Whether a modal menu has the game paused (see PAUSE_MODAL).
fn modal_pause() -> bool {
    PAUSED.load(std::sync::atomic::Ordering::Relaxed) & PAUSE_MODAL != 0
}

fn frame_dt(time: &Time) -> f32 {
    if paused() {
        return 0.0;
    }
    if std::env::var("BF_CAPTURE").is_ok() {
        if WARMUP.load(std::sync::atomic::Ordering::Relaxed) > 0 { 0.0 } else { capture_step() }
    } else {
        time.delta_secs().min(0.1)
    }
}

/// The frame's time for the map editor's own work (#192): its camera and the flights between the
/// modes, the selection's and the ground tool's drags and strokes, the status line's messages and the
/// test hooks' clock (play_editor_freeze.rs `held`). `frame_dt` but for the editor's freeze
/// (PAUSE_EDITOR), which stops the world and not the editor; 0 while any other holder has the clock (a
/// menu, the LOADING cover, BF_CAPTURE_FREEZE) and in a capture's warm-up, as `frame_dt` is. Without the
/// freeze the two are the same number.
fn editor_dt(time: &Time) -> f32 {
    if paused_by_other(PAUSE_EDITOR) {
        return 0.0;
    }
    if std::env::var("BF_CAPTURE").is_ok() {
        if WARMUP.load(std::sync::atomic::Ordering::Relaxed) > 0 { 0.0 } else { capture_step() }
    } else {
        time.delta_secs().min(0.1)
    }
}

#[allow(clippy::too_many_arguments)]
fn follow_camera(time: Res<Time>, mut player: ResMut<Player>, mut squad: ResMut<Squad>, game: Res<GameData>,
                 mut cam: Query<(&mut Transform, &mut Projection), With<MainCamera>>, mut vis: Query<&mut Visibility>,
                 mut view: ResMut<first_person::FirstPerson>, cutscenes: Res<script::Cutscenes>, tools: Res<testtools::Tools>,
                 editor: Res<editor::Editor>) {
    let dt = frame_dt(&time);
    // the scope: none in Tex's berserk either, from the accepted press to the second gun's
    // stowing (his toggle only refuses a press made scoped, 0x13d490): the demo's choice until a
    // take shows whether the game lets him (#35's shot T2). Scoped, the second gun's muzzle effect
    // washes the view, and a shot in the start clip leaves from behind his shoulder. (Flint scopes
    // in her sniper motions: take15 14.5 s.) Out of it while busy (FUN_001249b0: a reload, the
    // switch, death) and once the gun in hand has fewer levels (none: no gun that zooms)
    let berserk = skills::bars_scope(&player) || player.second.is_some();
    let busy = player.switching.is_some() || player.reloading.is_some() || player.dead || berserk;
    if busy || player.scope_level > scope_levels(&player) {
        player.leave_scope();
    }
    let level = player.scope_level;
    // the ramp (FUN_0011aa20 at 0x11acc6-0x11ae79), SCOPE_CALLS steps a frame: in the scope the
    // progress (+0x7cc) gains dt / the in time and the zoom (+0x7ac) climbs at (the level's zoom
    // - the level below's) / the in time (FUN_0011ae80) to the level's, never past it; out of it
    // the progress loses dt / the out time and the zoom falls at the top level's / the out time
    // (FUN_0011af10: the skill's count, +0x28 with 1, through FUN_00124920) to 1; a time of 0
    // snaps. Linear in the zoom (the takes: the zoom's steps a game frame even, the last one cut
    // short), so the view's angle narrows fastest at first
    let step = dt * SCOPE_CALLS;
    let times = game.0.scope;
    let was = (player.zoom, player.scope);
    if level > 0 {
        let (z, below) = (level_zoom(&player, level), level_zoom(&player, level - 1));
        if times.zoom_in > 0.0 {
            player.scope = (player.scope + step / times.zoom_in).min(1.0);
            if z > player.zoom {
                player.zoom += ((z - below) / times.zoom_in * step).min(z - player.zoom);
            }
        } else {
            (player.scope, player.zoom) = (1.0, z);
        }
    } else {
        // (the game's FUN_0011af10 never meets a gun without a scope in hand here: its swap comes
        // at the switch clip's event, after the scope was left and its zoom fell, and with that
        // gun's zoom of 0 the fall would stop. The demo's gun can change at once (its test hooks,
        // a squad hand-back) with the zoom still up: then the zoom falls at its own rate. A gun in
        // the second hand or none in hand keeps the game's top of 1, FUN_00124920's)
        let top = level_zoom(&player, skills::scope_levels(&player, 1).clamp(0, u8::MAX as i64) as u8);
        let top = if top > 0.0 { top } else { player.zoom };
        if times.zoom_out > 0.0 {
            player.scope = (player.scope - step / times.zoom_out).max(0.0);
            if player.zoom > 1.0 {
                player.zoom -= (top / times.zoom_out * step).min(player.zoom - 1.0);
            }
        } else {
            (player.scope, player.zoom) = (0.0, 1.0);
        }
    }
    // the scope button's lockout (+0x7c8) runs down in the same calls (0x11ae42-0x11ae70)
    player.scope_lock = (player.scope_lock - step).max(0.0);
    // BF_SCOPE_LOG=1: the ramp's zoom and progress on each frame they move (and each level change
    // and hook press, below and in `scope_input`)
    if std::env::var("BF_SCOPE_LOG").is_ok() && (player.zoom, player.scope) != was {
        println!("t={:.3} scope ramp: zoom {:.3}, progress {:.3}, level {level}", player.sim_time, player.zoom, player.scope);
    }
    // the aim's wander in the scope (none for Flint)
    let t = player.sim_time;
    let wander = Vec2::new((0.9 * t).sin() + 0.45 * (2.3 * t + 0.7).sin(), 0.8 * (1.3 * t + 1.1).sin() + 0.35 * (2.9 * t).sin());
    player.sway = if player.data_slot() == STILL_SNIPER { Vec2::ZERO } else { wander * SWAY * player.scope };
    // the character's scope sounds: the in sound with each level gone up (FUN_00124340 at the
    // press: the type's +0x260), the out sound as it leaves (FUN_001249b0: +0x264)
    if level != player.scope_heard {
        let id = if level > player.scope_heard { player.scope_sounds.0 } else if level == 0 { player.scope_sounds.1 } else { 0 };
        player.scope_heard = level;
        if id != 0 {
            player.sound_queue.push((id, SCOPE_SOUND_VOLUME));
        }
        if std::env::var("BF_SCOPE_LOG").is_ok() {
            // (with the level's field of view, down and across the game's 4:3 picture)
            let (zoom, fov) = (level_zoom(&player, level), fov_at(level_zoom(&player, level)));
            let across = 2.0 * ((fov * 0.5).tan() / 0.75).atan();
            println!("t={:.2} scope level {level}: zoom {:.2} -> {zoom:.2}, {:.2} degrees down, {:.2} across (lockout {:.3} s)", player.sim_time, player.zoom,
                     fov.to_degrees(), across.to_degrees(), player.scope_lock);
        }
    }
    // its breathing, in a loop while scoped
    if player.scope > 0.9 {
        player.breath_in -= dt;
        if player.breath_in <= 0.0 {
            if let Some((id, len)) = player.snipe_sound {
                player.sound_queue.push((id, BREATH_VOLUME));
                player.breath_in = len + BREATH_GAP;
            }
        }
    } else {
        player.breath_in = 0.0;
    }
    // the follow camera (play_camera.rs): placed after the character's step, its view the aim's.
    // Every other character's is cut to its wanted place every frame (the cut flag, set every
    // frame for a character no player controls: FUN_000702a0 at 0x70548), so the ray its aim
    // takes without a target has a camera to come from, and a hand-over finds the camera in place
    // (the first-person view, #268: the eyes the camera sits at while the character is seen from
    // them, unless a cutscene's camera or the test tools' free camera is the view, play_first_person.rs)
    // (or the map editor's camera flies back to play, or a turret's is the view: play_turret_control.rs)
    // (in the player's hummer, in any seat: #554's driver, #561's riders)
    let blocked = cutscenes.camera_shown(player.sim_time) || tools.freecam.is_some() || editor.flying() || turret_control::connected()
        || vehicle_riders::aboard(&player);
    // (a pitch the view left under the game's limit eases back up to it, #465)
    camera::ease_pitch(&mut player, dt);
    let was_seen = view.is_seen();
    let eye = view.begin(&player, &game.0, blocked);
    // (a view the character's death or fall, a cutscene or a flight suspends is cut to the follow camera's place, not
    // eased out from the eyes through the body: it would draw the head's insides for the frames the camera takes)
    if was_seen && eye.is_none() && view.is_on() {
        camera::cut_walled(&mut player);
    }
    let (at, turn) = camera::update(&mut player, &game.0, dt, eye);
    for m in squad.0.iter_mut() {
        m.rig.cut = true;
        camera::update(m, &game.0, dt, None);
    }
    // the body: not drawn by its own camera in the scope (the zoom above 1) or with the camera at
    // its near plane (0x126bc0); its fade by the camera is play_stealth.rs's. The first-person body
    // view keeps it drawn once the camera is at the eyes (its head cut out of the meshes), out of the scope
    if let Some(root) = player.loaded.as_ref().map(|l| l.root) {
        if let Ok(mut v) = vis.get_mut(root) {
            // (a body parked in a hummer, #554, isn't drawn, unless a cutscene's camera is the picture: play_vehicles.rs `hidden`)
            let want = if view.hides_body(&player) || vehicles::hidden(&player, cutscenes.camera_shown(player.sim_time)) { Visibility::Hidden } else { Visibility::Inherited };
            if *v != want {
                *v = want;
            }
        }
    }
    // (a body parked in a hummer, #554, leaves the camera to the ride's view: play_vehicle_camera.rs `place_view` writes it after this system,
    // and what reads it in the next Update chain, the reticle and the Squad Command menu's Move To cursor, reads that view, a frame behind;
    // so does one riding hidden in a passenger's seat after a hand-over, #561. One drawn in its seat looks, aims and fires from it with its
    // own view, #679: play_vehicle_gunners.rs `chase_view`)
    if vehicle_gunners::chase_view(&player) {
        return;
    }
    // (a ride just left blends its last view into this one, #556)
    let (at, turn) = vehicle_camera::blend_back(at, turn, player.rig.hang().0, player.who(), dt);
    if let Ok((mut tr, mut projection)) = cam.single_mut() {
        *tr = Transform::from_translation(at).with_rotation(turn);
        if let Projection::Perspective(pp) = projection.as_mut() {
            let fov = fov_at(player.zoom);
            if (pp.fov - fov).abs() > 1e-4 {
                pp.fov = fov;
            }
            let near = view.near();
            if pp.near != near {
                pp.near = near;
            }
        }
    }
}

fn update_hud(player: Res<Player>, game: Res<GameData>, mut hud: Query<(&mut Text, &mut Node, &mut TextLayout), With<Hud>>, test: Option<Res<testmap::TestMap>>,
              off: Res<hud::HudOff>) {
    let Ok((mut text, mut node, mut layout)) = hud.single_mut() else { return };
    // the "H: help" hint, bottom centre between the radar and the item box; the panel, top left
    // under the health bars, clear of the radar, the item box and the tools' panel (right)
    let (top, bottom, left, right, width, justify) = if player.show_help {
        (Val::Percent(17.0), Val::Auto, Val::Percent(1.5), Val::Auto, Val::Percent(48.0), JustifyText::Left)
    } else {
        (Val::Auto, Val::Px(6.0), Val::Px(0.0), Val::Px(0.0), Val::Auto, JustifyText::Center)
    };
    if node.top != top || node.bottom != bottom {
        (node.top, node.bottom, node.left, node.right, node.max_width) = (top, bottom, left, right, width);
        layout.justify = justify;
    }
    // the controls panel is the test map's (cargo run --bin bf_play -- --test)
    let Some(test) = test else {
        text.0.clear();
        return;
    };
    // (the panel is part of the HUD: it goes with it, as the level began it, `hud::HudOff`)
    if off.0 {
        text.0.clear();
        return;
    }
    if !player.show_help {
        if text.0 != "H: help" {
            text.0 = "H: help".into();
        }
        return;
    }
    let state = match player.action {
        Action::None => match player.gait {
            Gait::Idle => "idle", Gait::Walk => "walk", Gait::Run => "run", Gait::Sprint => "sprint",
            Gait::WalkBack => "walk back", Gait::RunBack => "backpedal",
            Gait::Side { left: true, back: false } => "step left", Gait::Side { left: false, back: false } => "step right",
            Gait::Side { left: true, back: true } => "step back left", Gait::Side { left: false, back: true } => "step back right",
            Gait::SideRun { left: true, back: false } => "side run left", Gait::SideRun { left: false, back: false } => "side run right",
            Gait::SideRun { left: true, back: true } => "side run back left", Gait::SideRun { left: false, back: true } => "side run back right",
        },
        Action::Dodge { left: true } => "dodge left",
        Action::Dodge { left: false } => "dodge right",
        Action::JumpCrouch => "jump: crouch",
        Action::JumpLaunch => "jump: launch",
        Action::JumpFall => "jump: fall",
        Action::JumpLand => "jump: land",
        Action::Crouching => "kneel",
        Action::Crouched => match player.gait {
            Gait::Idle => "kneeling",
            Gait::Side { .. } => "crouch side step",
            _ => "crouch walk",
        },
        Action::Rising => "stand up",
        Action::Dive => "dive",
    };
    let clip = player.layers.last().map(|l| format!("clip {}", l.clip)).unwrap_or_default()
        + if player.switching.is_some() { "   [switching weapon]" } else { "" };
    let surf = game.0.surfaces.get(player.surface).map(|s| format!("surface {} (id {})", player.surface, s.id)).unwrap_or_default();
    let weapon = player.loaded.as_ref().and_then(|l| l.weapons.get(player.weapon).map(|w| format!("   weapon: {} ({}/{})",
        w.def.label, player.weapon + 1, l.weapons.len()))).unwrap_or_default();
    let s = format!(
        "{}   {}   {}{}   {}{}\n\
         WASD move   Shift sprint   Ctrl walk   Space jump   C dodge   Z crouch   Right mouse aim   Left mouse fire   Q switch weapon   R reload (demo)   G use item   Tab next item (hold: the list, W/D S/A or the wheel)   B medkit   E use   V special skill   M surface   H hide\n\
         click: mouse look, Esc release   1-4 take control of Brutus / Flint / Hawk / Tex (their places: T fills them with any type)   G hold to charge a grenade\n\
         test map: hold E at a weapon on the rack to swap it in   K instant kill: {}   X die\n\
         {}",
        unit_name(&player), state, clip, if player.aim { "   [aiming]" } else { "" }, surf, weapon,
        if test.instant_kill { "on" } else { "off" }, testtools::HELP);
    if text.0 != s {
        text.0 = s;
    }
}

/// Weapon placement (hand / back), recoil, minigun spin, muzzle flash, and tracers for new shots,
/// for the player and the squad.
#[allow(clippy::too_many_arguments)]
fn update_weapons(
    mut commands: Commands,
    time: Res<Time>,
    mut player: ResMut<Player>,
    mut squad: ResMut<Squad>,
    fx: Res<Fx>,
    mut transforms: Query<&mut Transform, Without<Tracer>>,
    mut visibility: Query<&mut Visibility>,
    mut lights: Query<&mut PointLight>,
    globals: Query<&GlobalTransform>,
    guns: Option<Res<weapon_pickups::Guns>>,
) {
    let dt = frame_dt(&time);
    let mission = guns.as_ref().is_none_or(|g| g.mission);
    for p in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
        let Some(mut l) = p.loaded.take() else { continue };
        // the dead let go of the gun in their hand: it falls from where it is, thrown a little
        // by what killed them, and tumbles like any loose object (see pickups::Thrown)
        // (and the one on their back: it would prop the body up, and the ragdoll can't feel it).
        // Each then lies as a pickup with the rounds it had: the ragdoll's start drops whatever
        // both slots hold (FUN_00127290 -> FUN_0014dfd0), and
        // release_weapon's dead path (FUN_00117660 at 0x118a64) leaves the dead's rounds in the
        // gun (#17, play_weapon_pickups.rs). Not a creature's own attack, which the game drops as any
        // other: it stays on the body and goes with it (Reloaded's own, #956,
        // `weapon_pickups::goes_with_the_dead`). FUN_0014dfd0 starts its vanish timer: 20 s outside a
        // mission, 300 s in one for a squad member's (#278, `weapon_pickups::death_vanish`)
        // (not yet from one dead in a hummer's seat, #668: the ride's schedule sets its body down at a door after this system,
        // play_vehicle_riders.rs `seat`, and its guns go from its hands there in the next frame, with the body; dropped in the seat
        // they lay in the bed and hung in the air once the hummer drove off. The demo's own: the game has no riding)
        if p.dead && !l.weapon_dropped && !vehicle_riders::rides(p) {
            l.weapon_dropped = true;
            for (i, w) in l.weapons.iter().enumerate() {
                if visibility.get(w.entity).is_ok_and(|v| *v == Visibility::Hidden) {
                    continue;
                }
                if let (false, Ok(g)) = (weapon_pickups::goes_with_the_dead(w.def.weapon_type), globals.get(w.entity)) {
                    // (an enemy's drops at its feet, #129: the takes' guns lie at the standing spot)
                    let push = if enemies::enemy(p) { Vec3::ZERO } else { p.death_push * DROP_PUSH + Vec3::Y * DROP_HOP };
                    let spin = Vec3::new(p.random(100) as f32 - 50.0, p.random(100) as f32 - 50.0, p.random(100) as f32 - 50.0) * 0.1;
                    let clip = p.ammo.get(i).map_or(0, |a| a[0]);
                    commands.entity(w.entity).remove::<ChildOf>()
                        .insert((g.compute_transform(), pickups::Thrown { velocity: push, spin },
                                 weapon_pickups::LyingGun { kind: w.def.name, clip, name: 0 }));
                    let vanish = weapon_pickups::death_vanish(mission, p.in_squad());
                    if let Some(v) = vanish {
                        commands.entity(w.entity).insert(weapon_pickups::Vanish(v));
                    }
                    if std::env::var("BF_WEAPON_LOG").is_ok() {
                        println!("t {:.2}: {} dies and lets go of {} ({clip} rounds) at {:.2}{}", p.sim_time, unit_name(p), w.def.label, g.translation(),
                                 vanish.map_or(String::new(), |v| format!(", gone in {v} s")));
                    }
                }
                if let Ok(mut v) = visibility.get_mut(w.flash) {
                    *v = Visibility::Hidden;
                }
                if let Ok(mut light) = lights.get_mut(w.light) {
                    light.intensity = 0.0;
                }
            }
            // (no longer held: nothing places them on the body again)
            p.holding = false;
        }
        weapon_fx(&mut commands, p, &l, &fx, &mut transforms, &mut visibility, &mut lights, dt);
        p.loaded = Some(l);
    }
}

/// A dead character's dropped gun: how much of what killed them it's thrown with, and its hop
/// (m/s). The demo's choice.
const DROP_PUSH: f32 = 0.5;
const DROP_HOP: f32 = 1.5;

/// The demo's own muzzle light, for a gun whose muzzle effect names no light-effect (`HeldWeapon::
/// data_light`: the iKhan-GPL's, and the guns with no muzzle effect): a lamp (`level_scene::
/// lamp_light`) of colour (1, 0.75, 0.4) and range 6 m, which its light is made with
/// (`HeldWeapon::light`); lit it's at the lamp's full colour, `LAMP_LUMENS`. The demo's choice, not
/// the data's: the game has no light there. (Before #272 it was 250 lumens, falling off as 1 / d^2,
/// which burnt a surface 1 m from the muzzle white; the lamps the data names have colours of at
/// most 0.98 and ranges of 0.28-4.6 m at a shot.)
const FLASH_LIGHT: f32 = bf_viewer::level_scene::LAMP_LUMENS;

/// The gun the game has the hand of a side hold (`left`, or the right), for a character with the
/// demo's reach (#410, play_reach.rs `Reach::step_to`): the gun in hand if it is that side's
/// (`HeldWeapon::left`) and held, or the berserk's second gun if that is.
fn hand_gun(p: &Player, l: &Loaded, left: bool) -> Option<usize> {
    let ours = |i: usize| l.weapons.get(i).is_some_and(|w| w.left == left);
    if p.holding && ours(p.weapon) {
        return Some(p.weapon);
    }
    p.second.map(|s| s.weapon).filter(|&i| ours(i))
}

/// Whether weapon `i` (`w`) is in its own side's hand and the hand is still, in its pose, not on
/// its way to or from the hip (#410, play_reach.rs): only then is the gun up to fire and kick in a
/// character with the demo's reach.
fn hand_still(p: &Player, w: &HeldWeapon, i: usize) -> bool {
    let hand = p.reach.hand(w.left);
    hand.held == Some(i) && !hand.busy()
}

/// Weapon `i` at its holster (its slot's stow place, `StowPlaces`) as the bone `hand` reaching for it
/// holds it (#410, play_reach.rs `Holstered`): its place there in the model's space (`world`, this
/// frame's pose), its mount in its own side's hand (`in_hand`, which `second_hand` is too for these
/// guns, `build_weapon`), and its grip. None for a gun with no holster or no mount on that hand bone
/// (a pickup's stand-in).
fn holstered(world: &[Mat4], p: &Player, l: &Loaded, hand: usize, i: usize) -> Option<reach::Holstered> {
    let w = l.weapons.get(i)?;
    let (bone, r, t) = p.stow.of(i).and_then(|k| w.stow[k])?;
    let (held, mr, mt) = w.in_hand?;
    (held == hand).then(|| reach::Holstered { gun: world[bone] * Mat4::from_rotation_translation(r, t), mount: (mr, mt), grip: w.grip })
}

/// Test hook: BF_REACH_LOG=1 (#410, play_reach.rs) prints, each frame the controlled character's hand
/// is on its way to or from its hip holster: which hand, how far along it is (`Reach::at`: 0 its own
/// pose, 1 at the hip); the gun's grip point as the hand holds it (in its mount, whether the hand
/// has the gun or not) and at the holster (`holstered`), in the model's space, and how far apart they
/// are, with the angle between the gun as the hand holds it and the holstered one: both 0 at the hip,
/// where a gun goes between the hand and the hip, so nothing pops there; the elbow; the wrist's turn
/// from straight (the bind pose's hand), and how far the upper arm, the forearm and the hand turned
/// since the last frame (a pop is a jump there); the grip's and the gun's clearance from his body,
/// the least distance from each to the lines of his thigh bones and his spine (`reach::Arms::body`),
/// against their reach out of them, which a coat and a thigh fill; and how straight the arm is
/// (`reach::Arms::stretch`: 1 straight) and how far the clavicle shrugs this frame (`shrug`,
/// degrees, play_reach.rs `CLAVICLE_REACH`).
#[allow(clippy::too_many_arguments)]
fn reach_log(p: &Player, l: &Loaded, pose: &[(Quat, Vec3)], arms: &reach::Arms, left: bool, at: &reach::Holstered, holding: bool, shrug: f32) {
    if !p.controlled || std::env::var("BF_REACH_LOG").is_err() {
        return;
    }
    let world = l.model.world(pose);
    let reach = if left { p.reach.left } else { p.reach.right };
    let hand = world[arms.hand(left)];
    let (r, t) = at.mount;
    let (held, holster) = (hand.transform_point3(r * at.grip + t), at.gun.transform_point3(at.grip));
    let off = (hand.to_scale_rotation_translation().1 * r).angle_between(at.gun.to_scale_rotation_translation().1).to_degrees();
    // (the gun as the hand holds it: half way from its origin to its muzzle)
    let gun = reach.gun.and_then(|i| l.weapons.get(i)).map(|w| hand.transform_point3(r * (w.muzzle.point * 0.5) + t));
    let clear = |p: Vec3| arms.body(&world).iter().map(|&(a, b, name)| (reach::distance_to_segment(p, a, b), name))
        .min_by(|x, y| x.0.total_cmp(&y.0)).map_or(String::new(), |(d, name)| format!("{d:.3} m from his {name}"));
    // (the wrist's turn from the bind pose's straight hand: its bend and wring together, degrees)
    let bone = arms.hand(left);
    let bent = pose[bone].0.angle_between(l.model.bind_local()[bone].0).to_degrees();
    // (and how far each bone of the arm turned since the last frame, `last_world`: a pop is a jump)
    let [upper, fore, palm] = arms.turned(&p.last_world, &world, left);
    let holds = if holding { "" } else { " (the hand empty)" };
    println!("t={:.3} reach {}: at {:.3} grip {:.3} holster {:.3} off {:.3} m {off:.1} deg{holds}, elbow {:.3}, wrist turned {bent:.0} deg, this frame {upper:.1} / {fore:.1} / {palm:.1} deg; the grip {}, the gun {}; the arm {:.2} straight, the clavicle shrugged {shrug:.1} deg",
             p.sim_time, if left { "left" } else { "right" }, reach.at, held, holster, held.distance(holster), arms.elbow(&world, left), clear(held),
             gun.map_or(String::new(), clear), arms.stretch(&world, left));
}

/// One unit's weapons: placement, recoil, spin, flash, and tracers for its new shots.
#[allow(clippy::too_many_arguments)]
fn weapon_fx(commands: &mut Commands, p: &mut Player, l: &Loaded, fx: &Fx, transforms: &mut Query<&mut Transform, Without<Tracer>>,
             visibility: &mut Query<&mut Visibility>, lights: &mut Query<&mut PointLight>, dt: f32) {
    // (not the dead's: they've let go of their guns, which fall loose, `update_weapons`)
    if std::mem::take(&mut p.weapon_dirty) && !l.weapon_dropped {
        for (i, w) in l.weapons.iter().enumerate() {
            // the gun in the hand, the one drawn into the second hand (Tex's berserk), the rest
            // at their stow points. (Kingman's are each in its own side's hand only once the hand has
            // taken it from its hip, and until it puts it back: #410, play_reach.rs)
            let (drawn, second) = match &l.reach {
                Some(_) => {
                    let held = p.reach.held(w.left) == Some(i);
                    (held && i == p.weapon, held && i != p.weapon)
                }
                None => (i == p.weapon && p.holding, p.second.is_some_and(|s| s.weapon == i)),
            };
            // (stowed: at its slot's place, `StowPlaces`)
            let stow_at = p.stow.of(i);
            let stowed = stow_at.and_then(|k| w.stow[k]);
            let place = if drawn { w.in_hand } else if second { w.second_hand.or(stowed) } else { stowed };
            // a gun put away (the second hand's at berserk's end) leaves no flash or light on
            if !drawn && !second {
                if let Ok(mut v) = visibility.get_mut(w.flash) { *v = Visibility::Hidden; }
                if let Ok(mut light) = lights.get_mut(w.light) { light.intensity = 0.0; }
            }
            // test hook: BF_WEAPON_LOG=1 (play_weapon_pickups.rs's) also prints where each gun
            // hangs whenever that changes (in the hand, the second hand, or at which stow
            // hardpoint) and the stance it's held in
            if std::env::var("BF_WEAPON_LOG").is_ok() {
                let at = match (drawn, second, stow_at) {
                    _ if w.empty => "none (a pickup's stand-in)".to_string(),
                    // (Kingman's, #410: in which hand)
                    (true, ..) | (_, true, _) if l.reach.is_some() => format!("in the {} hand{}", if w.left { "left" } else { "right" },
                                                                             if second { " (the second gun)" } else { "" }),
                    (true, ..) => "in the hand".to_string(),
                    (_, true, _) => "in the second hand".to_string(),
                    (_, _, Some(k)) => format!("stowed at {:08x}{}", weapon::STOW[k],
                                               stowed.map_or(" (not on this model)".to_string(), |(b, ..)| format!(" (bone {:08x})", l.model.bones[b]))),
                    _ => "not placed".to_string(),
                };
                println!("t {:.2}: {}'s slot {} {} (class {}, stance w{}): {at}", p.sim_time, unit_name(p), i + 1, w.def.label, w.def.weapon_type,
                         w.stance + 1);
            }
            // (Kingman's guns go between a hand and the hip only when the hand is at the hip, #410:
            // placed at once, they don't pop)
            match place {
                Some((bone, r, t)) => {
                    commands.entity(w.entity).insert((ChildOf(l.joints[bone]), Transform::from_translation(t).with_rotation(r)));
                    if let Ok(mut v) = visibility.get_mut(w.entity) { *v = Visibility::Inherited; }
                }
                None => if let Ok(mut v) = visibility.get_mut(w.entity) { *v = Visibility::Hidden; },
            }
        }
    }
    p.recoil *= (-16.0 * dt).exp();
    let flash_on = p.flash > 0.0;
    p.flash -= dt;
    let firing = p.aim_hold > 0.5 && p.fire;
    if let Some(w) = l.weapons.get(p.weapon) {
        // recoil: kick the gun back along its barrel (only while it's in the hand: between a
        // switch's drop and grab it hangs from its stow point; and Kingman's only while its hand
        // holds it and isn't carrying it to or from the hip, #410)
        let kick = p.holding && (l.reach.is_none() || hand_still(p, w, p.weapon));
        if let (true, Some((_, r, t)), Ok(mut tr)) = (kick, w.in_hand, transforms.get_mut(w.entity)) {
            tr.translation = t - r * w.fire_dir * (0.04 * p.recoil);
            tr.rotation = r;
        }
        // the barrel's turn: a Minigun's (IFSET_MINIGUN) by its spin level, which
        // play_minigun.rs sets `spin` from (1 at once while firing, falling over 1 s); any other
        // gun's spinning parts by the demo's own ease while firing
        if !minigun::spins(&w.def) {
            let target = if firing { minigun::BARREL_TURN } else { 0.0 };
            p.spin += (target - p.spin) * (1.0 - (-(if firing { 6.0 } else { 1.5 }) * dt).exp());
        }
        p.spin_angle = (p.spin_angle + p.spin * dt) % std::f32::consts::TAU;
        for (e, axis, offset) in &w.spinners {
            if let Ok(mut tr) = transforms.get_mut(*e) {
                *tr = Transform::from_translation(*offset).with_rotation(Quat::from_axis_angle(*axis, p.spin_angle));
            }
        }
        // (the data's muzzle effect replaces the plain flash where there is one, play_shots.rs;
        // the light stays)
        let on = flash_on && w.def.shots.muzzle_effect == 0;
        if let Ok(mut v) = visibility.get_mut(w.flash) {
            *v = if on { Visibility::Inherited } else { Visibility::Hidden };
        }
        // (turned only as the simulation steps: a turn each frame counted the warm-up frames, which
        // differ from run to run, so a capture's flash was another run's roll, play_determinism.rs)
        if let (true, Ok(mut f)) = (dt > 0.0, transforms.get_mut(w.flash)) {
            f.rotation = f.rotation * Quat::from_rotation_z(1.3);      // vary the flash shape
        }
        if let Ok(mut light) = lights.get_mut(w.light) {
            // (off in the holder's scope: from the hidden gun under the eye it lit a hard-edged
            // disc on the ground; the demo's rule. Off for a gun whose muzzle effect brings its
            // own light: play_shots.rs plays that one)
            light.intensity = if flash_on && p.scope <= 0.5 && !w.data_light { FLASH_LIGHT } else { 0.0 };
        }
    }
    // the second hand's gun (Tex's berserk): its own kick, plain flash and light, as the gun in
    // hand's; its barrels spin with the gun in hand's (one trigger fires both)
    let spin_angle = p.spin_angle;
    // (Kingman's only once its own hand holds it, and not on the way to or from the hip: until then
    // it hangs on the hip, #410)
    let kick = p.second.is_some_and(|s| l.reach.is_none() || l.weapons.get(s.weapon).is_some_and(|w| hand_still(p, w, s.weapon)));
    if let Some(s) = p.second.as_mut() {
        s.recoil *= (-16.0 * dt).exp();
        let flash_on = s.flash > 0.0;
        s.flash -= dt;
        if let Some(w) = l.weapons.get(s.weapon) {
            if let (Some((_, r, t)), Ok(mut tr)) = (w.second_hand.filter(|_| kick), transforms.get_mut(w.entity)) {
                tr.translation = t - r * w.fire_dir * (0.04 * s.recoil);
                tr.rotation = r;
            }
            for (e, axis, offset) in &w.spinners {
                if let Ok(mut tr) = transforms.get_mut(*e) {
                    *tr = Transform::from_translation(*offset).with_rotation(Quat::from_axis_angle(*axis, spin_angle));
                }
            }
            let on = flash_on && w.def.shots.muzzle_effect == 0;
            if let Ok(mut v) = visibility.get_mut(w.flash) {
                *v = if on { Visibility::Inherited } else { Visibility::Hidden };
            }
            if let Ok(mut light) = lights.get_mut(w.light) {
                light.intensity = if flash_on && !w.data_light { FLASH_LIGHT } else { 0.0 };
            }
        }
    }
    for s in p.shots.drain(..) {
        // (a bolt is play_bolts.rs's from its shot: it flies there, with its flight effect)
        if s.bolt {
            continue;
        }
        // the weapon's own effects (see `projectiles`), else a plain streak
        if s.flight != 0 || s.hit_fx != 0 || s.decal != 0 {
            // (an instant ray's hit waits two frames, `Projectile::wait`)
            commands.spawn((Transform::from_translation(s.origin).looking_to(s.dir, Vec3::Y), Visibility::default(),
                            Projectile { shot: s, travelled: 0.0, started: false, wait: 2 }));
            continue;
        }
        let speed = s.speed.min(s.dist.max(1.0) / 0.16);
        let len = (speed * 0.03).clamp(0.8, 4.0).min(s.dist);
        commands.spawn((
            Tracer { dir: s.dir, origin: s.origin, travelled: -1.0, dist: s.dist, speed, len, hit: s.hit },
            Mesh3d(fx.tracer.clone()), MeshMaterial3d(fx.tracer_mat.clone()), NotShadowCaster,
            Transform::from_translation(s.origin).looking_to(s.dir, Vec3::Y).with_scale(Vec3::new(0.035, 0.035, 0.001)),
        ));
    }
}

/// A shot drawn with its weapon's effects that isn't a bolt (a bolt is play_bolts.rs's): in
/// flight it carries the flight effect (an instant ray's is placed once along the ray, its beam
/// or tracer, `beam_line`; a shot flying at its speed carries it along), and where it lands on
/// the world it plays the hit (`world_hit`).
#[derive(Component)]
struct Projectile {
    shot: Shot,
    travelled: f32,
    started: bool,
    /// an instant ray's frames before it lands (its beam placed, then emitting)
    wait: u8,
}

/// An effect entity that goes after this many seconds (its particles finish on their own).
#[derive(Component)]
struct AleExpire(f32);

/// Instant-hit guns: how fast the shot reaches its hit point (their tracer particle flies at
/// its own speed, 113.6 m/s for `tracer`).
const INSTANT_SHOT: f32 = 400.0;

impl Shot {
    /// How long after its shot's frame a hit `t` m along this shot lands, for a shot whose hits
    /// are found at the shot (`update_player`, play_scenery.rs, play_sentry.rs): when it gets
    /// there, an instant ray's t / INSTANT_SHOT. (A bolt's come on its sweeps, play_bolts.rs.)
    fn delay(&self, t: f32) -> f32 {
        t / self.speed.max(1.0)
    }

    /// Whether this shot's hits are found by a module of their own rather than by the shots'
    /// readers here: a bolt's on its sweeps as it flies (play_bolts.rs, #136), a pass-through
    /// ray's all along its line (play_rays.rs, #238). The shots' other readers (`update_player`'s
    /// bodies and Sentries, play_scenery.rs, play_pickups.rs, the bodies on the ground) leave them
    /// alone.
    fn swept(&self) -> bool {
        self.bolt || self.pass
    }
}

/// default.xbe's one random state, the LCG at 0x46cfd8 (x 0x19660d + 0x3c6ef35f a draw, from the
/// .bss's 0): a weapon hit takes its damage roll from it (FUN_0022c940: the new state's bits 9-31
/// as a [0, 1) fraction) and its hit sound (FUN_0022b5b0: one of the struck material's four, by
/// its low 2 bits; the demo's by a stirred draw, see `world_hit`). In the game every random
/// choice draws from it, so its draws vary from hit to hit; the demo's copy is drawn by its shots
/// only: each shot's flight effect's seed, a bolt's roll at its launch (play_bolts.rs,
/// FUN_0022bac0), and at a hit on the world the roll (an instant ray's), the hit effects' seed and
/// the sound (`projectiles`, `world_hit`; the seeds are the demo's draws), and a turret weapon's fire
/// voice's pick, one draw a round (FUN_00076310: play_weapon_voice.rs, #566). It replaces a
/// seed from the muzzle's place, which saturated to 0 wherever x 977 + z 131 was negative (every
/// shot at e34's gate: one sound, one roll, one burst). Shots draw from this one and nothing
/// else does: the chatter keeps a copy of its own (play_chatter.rs `Lcg`) and so do the
/// hummer's sound (play_vehicle_sound.rs `Hum::random`, a value of this type that is not the
/// resource), each damaged hummer's cues (play_vehicle_damage.rs `Hummer::random`, #663) and a
/// destroyed hummer's blast's kick (play_vehicle_wreck.rs `kick`, #807, seeded from the hummer and
/// the time of its death, stirred), so a line's roll, a squeal's pitch, a burst of sparks or a wreck's throw
/// moves no shot's damage, effect or hit sound.
#[derive(Resource, Default)]
struct GameRandom(u32);

impl GameRandom {
    /// The next state (FUN_0022c940's and FUN_0022b5b0's step).
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(0x0019_660D).wrapping_add(0x3C6E_F35F);
        self.0
    }

    /// A fraction in [0, 1) as FUN_0022c940 makes it: the next state's bits 9-31 under a float's
    /// exponent of 1 (1.0 to 2.0), less 1.
    fn unit(&mut self) -> f32 {
        f32::from_bits((self.next() >> 9) | 0x3F80_0000) - 1.0
    }

    /// The next state stirred by a 32-bit integer hash (the "lowbias32" shifts and multipliers,
    /// the demo's choice) for the demo's own uses, the effects' seeds and the hit sound's pick: a
    /// run of the LCG's states drawn the same number of times a shot repeats itself in its low
    /// bits (a period of 4: x 0x19660d is 1 mod 4, + 0x3c6ef35f is 3) and clusters in its top
    /// ones (a lone shooter's first five gate hits drew one sound of the four).
    fn stirred(&mut self) -> u32 {
        let mut x = self.next();
        x ^= x >> 16;
        x = x.wrapping_mul(0x7FEB_352D);
        x ^= x >> 15;
        x = x.wrapping_mul(0x846C_A68B);
        x ^ (x >> 16)
    }
}

/// The ALE effects of an effect type, compiled.
fn effects_of(game: &mut Game, ale: &mut bf_viewer::ale_fx::AleAssets, images: &mut Assets<Image>,
              materials: &mut Assets<StandardMaterial>, effect_type: u32) -> Vec<std::sync::Arc<bf_viewer::ale_fx::Compiled>> {
    let list = game.effect_types.get(&effect_type).cloned().unwrap_or_default();
    list.into_iter().filter_map(|e| ale.load(game, images, materials, e)).collect()
}

/// An instant ray's flight effect type's ALE effects, compiled for a beam (`AleAssets::load_beam`:
/// their kill fields run).
fn beam_effects_of(game: &mut Game, ale: &mut bf_viewer::ale_fx::AleAssets, images: &mut Assets<Image>,
                   materials: &mut Assets<StandardMaterial>, effect_type: u32) -> Vec<std::sync::Arc<bf_viewer::ale_fx::Compiled>> {
    let list = game.effect_types.get(&effect_type).cloned().unwrap_or_default();
    list.into_iter().filter_map(|e| ale.load_beam(game, images, materials, e)).collect()
}

/// The farthest an instant ray's beam reaches by its user parameter (m): FUN_002312e0 clamps the
/// ray's length to 200.0 and takes x 0.005 of it.
const BEAM_REACH: f32 = 200.0;
/// How far right of the scoped eye (m) a scoped ray's beam starts (FUN_002312e0: x 0.25 the frame
/// FUN_0001d0c0 builds from the ray's way, its first axis)...
const BEAM_SCOPED_RIGHT: f32 = 0.25;
/// ... and how far below it (m: x 0.1 its second axis, taken off).
const BEAM_SCOPED_DOWN: f32 = 0.1;

/// Where an instant ray's flight effect is placed and its user parameter (FUN_002317e0 ->
/// FUN_002312e0, #237): at the muzzle, turned along the ray (FUN_0001d0c0's frame: its -z along
/// the way, its x the world's up x that), with the user parameter min(d, BEAM_REACH) /
/// BEAM_REACH for the ray's length d (`Shot::dist`: where it hit, or stopped going through,
/// play_rays.rs; its range when it met nothing; FUN_00230860 writes it back). The effects are
/// authored so: their emitters, turned -90 degrees about x, throw and carry their particles along
/// the -z (tracer.emt at 113.6 m/s; rgun_beam.emt's offset out to 100 m in 0.24 s), and their kill
/// fields stand that far out (ale_fx.rs CLASS_KILL_FIELD). Fired from the scoped eye, the beam
/// starts BEAM_SCOPED_RIGHT right of and BEAM_SCOPED_DOWN below it and is aimed from there at the
/// ray's end. Before #237 the demo spun the effect's +y along the shot, which its emitters' turn
/// threw down instead (the tracers went into the ground at the muzzle), and gave it no length.
fn beam_line(s: &Shot) -> (Transform, f32) {
    let up = |d: Vec3| if d.y.abs() > 0.9848 { Vec3::Z } else { Vec3::Y };
    let sp = s.dist.min(BEAM_REACH) / BEAM_REACH;
    if !s.scoped {
        return (Transform::from_translation(s.origin).looking_to(s.dir, up(s.dir)), sp);
    }
    let frame = Transform::default().looking_to(s.dir, up(s.dir));
    let from = s.origin + frame.right() * BEAM_SCOPED_RIGHT - frame.up() * BEAM_SCOPED_DOWN;
    let to = s.origin + s.dir * s.dist;
    let way = (to - from).normalize_or(s.dir);
    (Transform::from_translation(from).looking_to(way, up(way)), sp)
}

/// FUN_0022cd80's user parameter for the struck material's hit effect and its debris, from the
/// hit record's damage (the damage handler 0x22d0b0 passes the record's +8, `damage::Hit::record`):
/// 0.036 of it, at most 0.9, or 1.0 when the hit killed (its second argument, the handler's kill
/// flag). The weapon's own hit effect, played where the material has none, takes 1.0. It picks
/// between the effects' variants (plasma_hit_green_spark's rate, wmat_concrete's speed, the
/// bio-flash's emit count ...).
fn hit_sp(record: f32, killed: bool) -> f32 {
    if killed { 1.0 } else { (0.036 * record).min(0.9) }
}

/// A shot's hit effect frame for an alignment-type (EffectType::aligns, FUN_0021a850): a frame
/// FUN_0001d0c0 builds from a direction d, its z axis -d and its x up x z (Bevy's `looking_to`),
/// from the shot's way (0, ALIGN_TO_EFFECT: FUN_0022cbe0 turns the effect by the hit's velocity),
/// that way reflected about the struck surface (1, inferred: FUN_0021a850 reflects the effect
/// frame's own axis, FUN_0001fdd0, about what isn't read; the data's three alchemy entries with
/// it name no effect), the surface's normal (2, the hit record's +0x10, stored as it is, outward:
/// answers-batch1.md §2, the sign inferred) or the world's axes (3). The hits' emitters are
/// turned -90 degrees about x (sonic_can_hit.emt, plasma_hit_green_spark.emt,
/// sminigun_hit.emt ...), so they fire along d: out of the surface for 2, on along the shot for
/// 0. (The demo turned every hit's +y back along the shot before, so those emitters fired across
/// it.)
fn hit_frame(at: Vec3, align: i64, dir: Vec3, normal: Vec3) -> Transform {
    let place = Transform::from_translation(at);
    let d = match align {
        1 => dir - 2.0 * dir.dot(normal) * normal,
        2 => normal,
        3 => return place,
        _ => dir,
    }.normalize_or(dir);
    // (FUN_0001d0c0's up hint: world y, or world z for a way within 10 degrees of the vertical)
    place.looking_to(d, if d.y.abs() > 0.9848 { Vec3::Z } else { Vec3::Y })
}

/// Effect type `kind` played once at a hit `at` (FUN_0022cbe0): each of its ALE effects in its
/// alignment's frame (`hit_frame`), and its light-effect (a "light_" effect: a point light, its
/// size the reach, ale_fx.rs) at the point, with the user parameter `sp` (FUN_0021c380) and the
/// type's bounding sphere for the distance LOD. Compiled with the game's emission count, shapes
/// and facing 3 (`load_recorded_facing`): the hits' bursts are emit-count keys (sonic_can_hit.emt
/// 16.3 / 17.2 / 18.4), one particle under the demo's other count.
#[allow(clippy::too_many_arguments)]
fn hit_effect_at(commands: &mut Commands, game: &mut Game, ale: &mut bf_viewer::ale_fx::AleAssets, images: &mut Assets<Image>,
                            materials: &mut Assets<StandardMaterial>, kind: u32, at: Vec3, dir: Vec3, normal: Vec3, sp: f32, seed: u32) {
    let Some(t) = game.effect_type_defs.get(&kind).cloned() else { return };
    let effects = t.effects.iter().enumerate().map(|(i, &e)| (e, t.aligns.get(i).copied().unwrap_or(0)));
    for (k, (effect, align)) in effects.chain((t.light != 0).then_some((t.light, 0))).enumerate() {
        let Some(fx) = ale.load_recorded_facing(game, images, materials, effect) else { continue };
        let life = fx.duration();
        let run = bf_viewer::ale_fx::AleEffect::once(fx, sp, seed.wrapping_add((k as u32).wrapping_mul(0x9E37_79B9))).with_lod_sphere(t.bounds);
        commands.spawn((hit_frame(at, align, dir, normal), Visibility::default(), run, AleExpire(life)));
    }
}

/// A bolt's flight effect type started on it: its ALE effects (and its light, if it has one)
/// riding on the shot's entity `on`, compiled for a flight (`load_flight`: the heads' particles
/// travel with the bolt and go with it, the trails' stay in the world; the game's facing 3).
#[allow(clippy::too_many_arguments)]
fn start_flight(commands: &mut Commands, game: &mut Game, ale: &mut bf_viewer::ale_fx::AleAssets, images: &mut Assets<Image>,
                materials: &mut Assets<StandardMaterial>, kind: u32, on: Entity, seed: u32) {
    let Some(t) = game.effect_type_defs.get(&kind).cloned() else { return };
    for (k, &effect) in t.effects.iter().chain((t.light != 0).then_some(&t.light)).enumerate() {
        let Some(fx) = ale.load_flight(game, images, materials, effect) else { continue };
        let run = bf_viewer::ale_fx::AleEffect::new(fx, 0.0, seed.wrapping_add((k as u32).wrapping_mul(0x9E37_79B9))).with_lod_sphere(t.bounds);
        commands.spawn((Transform::default(), Visibility::default(), run, ChildOf(on)));
    }
}

#[allow(clippy::too_many_arguments)]
fn projectiles(mut commands: Commands, time: Res<Time>, mut game: ResMut<GameData>, ale: Option<ResMut<bf_viewer::ale_fx::AleAssets>>,
               mut images: ResMut<Assets<Image>>, mut materials: ResMut<Assets<StandardMaterial>>,
               mut shots: Query<(Entity, &mut Projectile, &mut Transform)>, mut expiring: Query<(Entity, &mut AleExpire)>,
               mut holes: ResMut<fx::HoleRequests>, mut player: ResMut<Player>, camera: Query<&GlobalTransform, With<MainCamera>>,
               mut chance: ResMut<GameRandom>) {
    let dt = frame_dt(&time);
    for (e, mut x) in &mut expiring {
        x.0 -= dt;
        if x.0 <= 0.0 {
            commands.entity(e).despawn();
        }
    }
    let Some(mut ale) = ale else { return };
    let listener = camera.iter().next().map(|c| c.translation());
    for (e, mut p, mut tr) in &mut shots {
        let s = p.shot;
        let instant = s.speed >= INSTANT_SHOT;
        if !p.started {
            p.started = true;
            // (its flight effect's seed: a draw of the shots' random state)
            let seed = chance.stirred();
            if instant {
                // the beam (#237): its effect placed once along the ray (`beam_line`), its user
                // parameter the ray's length over 200 m, where its kill fields stop it
                let (place, sp) = beam_line(&s);
                for fx in beam_effects_of(&mut game.0, &mut ale, &mut images, &mut materials, s.flight) {
                    let life = fx.duration();
                    commands.spawn((place, Visibility::default(), bf_viewer::ale_fx::AleEffect::once(fx, sp, seed), AleExpire(life)));
                }
            } else {
                for fx in effects_of(&mut game.0, &mut ale, &mut images, &mut materials, s.flight) {
                    // (a shot flying at its speed that isn't a bolt: the effect rides on it)
                    commands.spawn((Transform::default(), Visibility::default(), bf_viewer::ale_fx::AleEffect::new(fx, 0.0, seed), ChildOf(e)));
                }
            }
        }
        // the first frames only start the beam (placed, then emitting). Only frames the game's clock
        // runs count them (not a menu's held frames, nor the map editor's freeze, #192), so a ray
        // caught by a freeze lands as many running frames after its shot as one never held
        if p.wait > 0 {
            if dt > 0.0 {
                p.wait -= 1;
            }
            continue;
        }
        p.travelled += s.speed * dt;
        if p.travelled < s.dist {
            tr.translation = s.origin + s.dir * p.travelled;
            continue;
        }
        // landed: the hit on the world (bodies bleed instead, see play_fx)
        let at = s.origin + s.dir * s.dist;
        commands.entity(e).despawn();
        // through a liquid's surface on the way: an instant ray's (bullet-type 4) splash there,
        // FUN_0022feb0 from FUN_00230860's hit loop (0x230f7c): the liquid type's shot effect
        // upright at user parameter 1.0 (0x22ff6b) and its shot sound at the crossing, kind 7, at
        // the library's volume and pitch (no play parameters set, 0x22ff8f-0x22ffcf). A flying
        // shot or a bolt has no liquid code (todo/146-liquids leads §5.1). (The ocean's trail along
        // the ray under the surface, +0x168, isn't done.)
        let ray = game.0.weapons.get(&s.weapon).is_some_and(|d| d.shots.bullet_type == 4);
        if let Some((surface, liquid)) = world::arena().filter(|_| ray).and_then(|a| a.liquid_crossing(s.origin, at)) {
            let effect = liquid.effects[LIQUID_SHOT];
            if effect != 0 {
                spawn_once(&mut commands, &mut game.0, &mut ale, &mut images, &mut materials, effect, Transform::from_translation(surface), 1.0);
            }
            if liquid.sounds[LIQUID_SHOT] != 0 {
                player.world_sounds.push(WorldSound { id: liquid.sounds[LIQUID_SHOT], at: Some(surface), volume: None, pitch: 0.0, kind: KIND_RAY, gait: 0.0 });
            }
            if std::env::var("BF_LIQUID_LOG").is_ok() {
                println!("t {:.2}: an instant ray through a liquid's surface (type {}) at {surface:.2}: effect h_{effect:08x}, sound {:08x}",
                         player.sim_time, liquid.kind, liquid.sounds[LIQUID_SHOT]);
            }
        }
        if s.hit {
            // the bullet's hole or scorch where it met the world, on the breakable object it met
            // there if it was one (play_fx.rs)
            if s.decal != 0 {
                holes.0.push((s.decal, at, s.normal, s.breakable, s.struck_pose));
            }
            world_hit(&mut commands, &mut game.0, &mut ale, &mut images, &mut materials, &s, at, &mut chance, listener, &mut player, None);
        }
    }
}

/// How loud a sound at `at` is heard: the library's volume, by its distances from the listener
/// (`distance_gain`) where it has them.
fn heard_at(game: &Game, id: u32, at: Vec3, listener: Option<Vec3>) -> f32 {
    match (game.sounds.params(id), listener) {
        (Some(p), Some(l)) if p.min_distance >= 0.0 => triggers::sounds::distance_gain(l.distance(at), p.min_distance, p.max_distance) * p.volume,
        (Some(p), _) => p.volume,
        _ => 1.0,
    }
}

/// A shot's explosion at a direct hit, on the world or a body (the damage handler 0x22d0b0 ->
/// FUN_0022cfc0, before the struck material's hit effect, FUN_0022cd80): the bullet's own effect
/// type (`WeaponDef::blast_effect`, h_ec23d593, the weapon type's +0x250) through FUN_0022cbe0 at
/// user parameter 1.0, in its alignment's frame (`hit_effect_at`), and its impact sound
/// (`WeaponDef::impact_sound`, h_e5618348, +0x254) heard from the hit. Of the hand guns' shots
/// only the two cutters' come here with one (cutter_hit and plut_cutter_hit with
/// light_hit_cutter: the white star where a blade strikes, #53 take01 and take03, #65). The
/// iKhan-GPL names one too (h_e26237da, exp_mirvgrenade), and after weapons batch 2 its round,
/// then a plain shot, played it here where it hit (#287); since #239 it flies as a lobbed
/// missile, which plays it where it goes off (play_missile.rs). The grenades' and missiles'
/// explosions are their own (play_grenade.rs, play_missile.rs), and so, since #83, are the
/// hounds' Breath Attacks' (lobbed missiles, `missile::flies`). Its particles' seed is a draw of
/// `chance` when there's an effect, so no other gun's draws move. Not done: the per-material overrides at
/// +0x25c, which FUN_0022cfc0 takes when the hit record's +0x58 bit 1 is set (not traced for a
/// bolt). Returns the effect type played, for the logs.
#[allow(clippy::too_many_arguments)]
fn shot_explosion(commands: &mut Commands, game: &mut Game, ale: &mut bf_viewer::ale_fx::AleAssets, images: &mut Assets<Image>,
                  materials: &mut Assets<StandardMaterial>, s: &Shot, at: Vec3, normal: Vec3, chance: &mut GameRandom,
                  listener: Option<Vec3>, player: &mut Player) -> Option<u32> {
    let (effect, sound) = game.weapons.get(&s.weapon).map_or((0, 0), |d| (d.blast_effect, d.impact_sound));
    if sound != 0 && game.sounds.has(sound) {
        let volume = heard_at(game, sound, at, listener);
        if volume > 0.0 {
            player.sound_queue.push((sound, volume));
        }
    }
    if effect == 0 {
        return None;
    }
    let seed = chance.stirred();
    hit_effect_at(commands, game, ale, images, materials, effect, at, s.dir, normal, 1.0, seed);
    Some(effect)
}

/// A shot landing on the world at `at`: the damage handler's tail (0x22d0b0 -> FUN_0022cd80,
/// FUN_0022b5b0) by the struck triangle's world material (`Arena::ray_material`; the flat test
/// floor's 0) and the shot's ammo-type, after the bullet's own explosion (`shot_explosion`, the
/// cutters' white star):
///  - the material's hit effect for the ammo-type (world-materials h_f6f08598; the world's
///    materials have none, only the fleshes), else the weapon's own (h_08d28037) at user
///    parameter 1.0;
///  - the material's debris effect (`debris-effect`: wmat_sand's tan puff, wmat_concrete's
///    grey dust ...), the record's user parameter (`hit_sp`, the roll x the falloff: no kill);
///  - each with its light-effect (the hit lights: light_hit_sonic's cyan wash, #57; the debris
///    have none) and in its alignment's frame (`hit_effect_at`);
///  - one of the material row's four hit sounds (FUN_0022b5b0: the row's +0x28 entries, picked
///    by the random state's low 2 bits), heard from the hit by the library's distances
///    (`distance_gain`: the sonic rows' full within 9 m, silent beyond 20 m).
///
/// The roll, the effects' seed and the sound's pick are three draws of `chance` (GameRandom), in
/// the handler's order: the record's roll, the effects, the sound. A bolt's hit brings its record
/// and the struck material (`swept`: the roll FUN_0022bac0 made at its launch, and the material
/// its sweep met, which leaves the level's blockers out, play_bolts.rs), so no roll is drawn for
/// it.
#[allow(clippy::too_many_arguments)]
fn world_hit(commands: &mut Commands, game: &mut Game, ale: &mut bf_viewer::ale_fx::AleAssets, images: &mut Assets<Image>,
             materials: &mut Assets<StandardMaterial>, s: &Shot, at: Vec3, chance: &mut GameRandom, listener: Option<Vec3>,
             player: &mut Player, swept: Option<(f32, i64)>) {
    let material = swept.map(|x| x.1)
        .unwrap_or_else(|| world::arena().and_then(|a| a.ray_material(s.origin, s.dir, s.dist + 0.1)).map_or(0, |(_, m)| m as i64));
    let surface = game.surfaces.iter().find(|x| x.id == material).cloned();
    // (the roll the record carries, FUN_0022c940: Damage min..max x an instant ray's falloff;
    // the world takes no hit part)
    let [lo, hi] = s.damage;
    let roll = swept.map(|x| x.0).unwrap_or_else(|| (lo + (hi - lo) * chance.unit()) * s.falloff_at(s.dist));
    let sp = hit_sp(roll, false);
    let place = at - s.dir * 0.05;
    let explosion = shot_explosion(commands, game, ale, images, materials, s, place, s.normal, chance, listener, player);
    // (the hit effects' particles: the demo's draw)
    let seed = chance.stirred();
    let row = surface.as_ref().and_then(|x| x.hit_effect.get(&s.ammo)).copied();
    let (main, main_sp) = match row {
        Some(kind) => (kind, sp),
        None => (s.hit_fx, 1.0),
    };
    let log = std::env::var("BF_SHOT_LOG").is_ok();
    if main != 0 {
        hit_effect_at(commands, game, ale, images, materials, main, place, s.dir, s.normal, main_sp, seed);
    }
    let debris = surface.as_ref().and_then(|x| x.debris_effect).filter(|&d| d != 0);
    if let Some(d) = debris {
        hit_effect_at(commands, game, ale, images, materials, d, place, s.dir, s.normal, sp, seed ^ 0x5DEE_CE66);
    }
    // (FUN_0022b5b0: one of the row's four slots for a draw. The game takes the state's low 2
    // bits, which an LCG of this kind steps through with a period of 4: there the rest of the
    // game's draws between two hits mix them, here a shot draws the same number every time and
    // the low bits would pick one slot for good, so the demo takes the top 2 of a stirred draw
    // (`GameRandom::stirred`). The row as loaded keeps its ids in order and drops empty ones, and
    // every hit row in the data has all four or none; a missing slot, or an id the level's banks
    // don't hold, is silent.)
    let sounds = surface.as_ref().and_then(|x| x.hit_sounds.get(&s.ammo)).cloned().unwrap_or_default();
    let slot = (chance.stirred() >> 30) as usize;
    let mut heard = None;
    if let Some(id) = sounds.get(slot).copied().filter(|&id| game.sounds.has(id)) {
        let volume = heard_at(game, id, at, listener);
        if volume > 0.0 {
            player.sound_queue.push((id, volume));
        }
        heard = Some((id, volume));
    }
    if log {
        let light = |k: u32| game.effect_type_defs.get(&k).map_or(0, |t| t.light);
        // (a bolt's sweep starts at its last checked point: its own line says how far out it is)
        let out = if swept.is_some() { format!("{:.1} m along its sweep", s.dist) } else { format!("{:.1} m out", s.dist) };
        println!("t={:.2} hit on world material {material} at {at:.2} {out} (ammo-type {}): {}effect h_{main:08x} sp {main_sp:.2} light h_{:08x}{}, debris {}, sound {}",
                 player.sim_time, s.ammo, explosion.map_or(String::new(), |x| format!("explosion h_{x:08x} light h_{:08x}, ", light(x))),
                 light(main), if row.is_some() { " (the material's)" } else { " (the weapon's)" },
                 debris.map_or("none".into(), |d| format!("h_{d:08x} sp {sp:.2}")),
                 heard.map_or("none".into(), |(id, v)| format!("h_{id:08x} vol {v:.2} (slot {slot})")));
    }
}

/// Tracers fly to their hit point and leave a spark; sparks fade.
fn move_tracers(mut commands: Commands, time: Res<Time>, fx: Res<Fx>,
                mut tracers: Query<(Entity, &mut Tracer, &mut Transform), Without<Impact>>,
                mut impacts: Query<(Entity, &mut Impact, &mut Transform), Without<Tracer>>) {
    let dt = frame_dt(&time);
    for (e, mut t, mut tr) in &mut tracers {
        // first frame: just the segment leaving the muzzle
        t.travelled = if t.travelled < 0.0 { t.len } else { t.travelled + t.speed * dt };
        let head = t.travelled.min(t.dist);
        let tail = (t.travelled - t.len).max(0.0);
        if tail >= t.dist {
            commands.entity(e).despawn();
            if t.hit {
                commands.spawn((Impact(0.2), Mesh3d(fx.spark.clone()), MeshMaterial3d(fx.spark_mat.clone()), NotShadowCaster,
                                Transform::from_translation(t.origin + t.dir * t.dist).with_scale(Vec3::splat(0.14))));
            }
            continue;
        }
        tr.translation = t.origin + t.dir * ((head + tail) * 0.5);
        tr.scale.z = (head - tail).max(0.001);
    }
    for (e, mut i, mut tr) in &mut impacts {
        i.0 -= dt;
        if i.0 <= 0.0 {
            commands.entity(e).despawn();
        } else {
            tr.scale = Vec3::splat(0.14 * (i.0 / 0.2) + 0.03);
        }
    }
}

/// BF_CAPTURE=<dir> (use with BF_AUTOPILOT): fixed 15 fps steps, saves every frame as
/// <dir>/frame_NNN.png, then quits. BF_CAPTURE_EVERY=<n> saves only every n-th of them (a long
/// run at the capture's step for its logs, #294), keeping their numbers. A capture is made to
/// repeat from one run to the next (play_determinism.rs, #240); BF_CAPTURE_FREEZE=<n> holds the
/// simulation from captured frame n on. As it quits, the player's stats so far are printed with
/// BF_STATS_LOG (`stats::run_ends`, #214: the map isn't left, so they aren't folded).
#[allow(clippy::too_many_arguments)]
fn capture(mut commands: Commands, player: Res<Player>, mut frame: Local<usize>, mut ended: Local<Option<usize>>,
           mut exit: EventWriter<AppExit>, (mut stats, game, squad, mut told): (ResMut<stats::Stats>, Res<GameData>, Res<Squad>, Local<bool>)) {
    let Ok(dir) = std::env::var("BF_CAPTURE") else { return };
    make_capture_dir(&dir);
    // BF_CAPTURE_EARLY=1 (#311): from the level's first frame, with no wait for the character and
    // no warm-up, to see what a level's start shows before everything is ready
    let early = std::env::var("BF_CAPTURE_EARLY").is_ok();
    if early {
        WARMUP.store(0, std::sync::atomic::Ordering::Relaxed);
    }
    // (once the character is in; the map editor's stand-in never has a body to wait for)
    if !early && (loading_cover() || player.loaded.is_none() && !player.stand_in) {
        return;
    }
    let left = WARMUP.load(std::sync::atomic::Ordering::Relaxed);
    if left > 0 {
        WARMUP.store(left - 1, std::sync::atomic::Ordering::Relaxed);
        return;
    }
    let mut frames: usize = std::env::var("BF_CAPTURE_FRAMES").ok().and_then(|s| s.parse().ok()).unwrap_or(200);
    // a match that ended (play_match.rs, #432) is the first frame the capture leaves out: it saves no more and
    // quits after the same idle frames as at BF_CAPTURE_FRAMES, so every requested frame is written
    if CAPTURE_END.load(std::sync::atomic::Ordering::Relaxed) {
        frames = frames.min(*ended.get_or_insert(*frame));
    }
    let every: usize = std::env::var("BF_CAPTURE_EVERY").ok().and_then(|s| s.parse().ok()).unwrap_or(1).max(1);
    // BF_CAPTURE_FREEZE=<n>: the simulation stands still from captured frame n on (frame_dt is 0,
    // as under a menu), so the frames after it are drawn from one unchanging state, which shows
    // whether the drawing itself repeats (play_determinism.rs)
    if std::env::var("BF_CAPTURE_FREEZE").ok().and_then(|s| s.parse::<usize>().ok()) == Some(*frame) {
        set_paused(PAUSE_FREEZE, true);
    }
    CAPTURED.store(*frame, std::sync::atomic::Ordering::Relaxed);
    if *frame < frames {
        if *frame % every == 0 {
            commands.spawn(bevy::render::view::screenshot::Screenshot::primary_window())
                .observe(bevy::render::view::screenshot::save_to_disk(format!("{dir}/frame_{:03}.png", *frame)));
        }
    } else if *frame > frames + 20 {
        if !*told {
            *told = true;
            stats::run_ends(&mut stats, &game.0, &player, &squad);
        }
        exit.write(AppExit::Success);
    }
    *frame += 1;
}

/// BF_DUMP_SOUNDS=<dir>: write the character's jump sound and the first surface's footstep,
/// landing and slide sounds as WAV files (for checking the decoder), then exit.
fn dump_sounds(game: &mut Game, character: usize, dir: &str) {
    let name = CHARACTERS[character];
    let (footstep, jump) = game.character_audio.get(name).copied().unwrap_or((-1, 0));
    println!("{name}: footstep type {footstep}, jump sound {jump:08x}; {} surfaces", game.surfaces.len());
    if let Ok(model) = Character::load(game, name, 0) {
        let clips = pick_clips(&model, game);
        println!("{}", faces::describe(name, &model));
        let (feet, rest) = find_feet(&model, game, clips.loco.idle);
        if let Some(run) = clips.loco.run {
            let d = model.anims[run].duration;
            let ys: Vec<[f32; 2]> = (0..40).map(|k| {
                let w = model.world(&model.pose(game, run, d * k as f32 / 40.0, None, 0.0));
                [w[feet[0]].w_axis.y - rest[0], w[feet[1]].w_axis.y - rest[1]]
            }).collect();
            for f in 0..2 {
                let v: Vec<f32> = ys.iter().map(|y| y[f]).collect();
                println!("foot {f} bone {:08x} rest {:.3} run rel min {:.3} max {:.3}", model.bones[feet[f]], rest[f],
                         v.iter().cloned().fold(f32::MAX, f32::min), v.iter().cloned().fold(f32::MIN, f32::max));
            }
        }
    }
    let mut out: Vec<(String, u32)> = vec![(format!("{name}_jump"), jump)];
    if let Some(s) = game.surfaces.iter().find(|s| s.footsteps.get(&footstep).is_some_and(|v| !v.is_empty())) {
        for (i, id) in s.footsteps[&footstep].iter().enumerate() {
            out.push((format!("surface{}_footstep{footstep}_{i}", s.id), *id));
        }
        for (i, id) in s.jump_land.iter().enumerate() {
            out.push((format!("surface{}_land_{i}", s.id), *id));
        }
        for (i, id) in s.slide.iter().enumerate() {
            out.push((format!("surface{}_slide_{i}", s.id), *id));
        }
    }
    std::fs::create_dir_all(dir).ok();
    for (label, id) in out {
        match game.sounds.pcm(id) {
            Some((rate, pcm)) => {
                let path = format!("{dir}/{label}_{id:08x}.wav");
                std::fs::write(&path, bf_viewer::bf::audio::wav_bytes(rate, &pcm)).ok();
                println!("{label:28} {id:08x} {rate} Hz {:5.2} s -> {path}", pcm.len() as f32 / rate as f32);
            }
            None => println!("{label:28} {id:08x} not found"),
        }
    }
}

/// BF_DUMP_TYPES=all: every archive of data/ into `game` (common's and the map's are in already;
/// one loaded twice adds nothing: first loaded wins), in name order, as the test map loads its
/// levels (`Game::load_level_data`: their data, not their texture libraries).
fn dump_all_archives(game: &mut Game) {
    let t = std::time::Instant::now();
    let mut names: Vec<String> = std::fs::read_dir(data_dir()).into_iter().flatten().filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().to_str().and_then(|n| n.strip_suffix(".tgz")).map(str::to_string))
        .filter(|n| n != "common").collect();
    names.sort();
    for n in &names {
        if let Err(e) = game.load_level_data(&data_dir(), n) {
            eprintln!("{n}: {e}");
        }
    }
    println!("loaded {} archives in {:.1} s", names.len(), t.elapsed().as_secs_f32());
}

/// BF_DUMP_WEAPONS=1: each character's weapons as loaded (definition, model, hardpoints, sounds).
fn dump_weapons(game: &Game) {
    println!("{} weapon definitions, {} strings", game.weapons.len(), game.strings.len());
    for &name in &CHARACTERS[..SQUAD] {
        let hand = Character::load(game, name, 0).ok().map(|m| {
            [weapon::TRIGGER_HAND, weapon::SUPPORT_HAND].iter().chain(&weapon::STOW)
                .map(|k| format!("{k:08x}:{}", m.hardpoints.get(k).map(|(b, _)| format!("bone {:08x}", m.bones[*b])).unwrap_or("-".into())))
                .collect::<Vec<_>>().join(" ")
        }).unwrap_or_default();
        println!("{name}: hand/back hardpoints {hand}");
        for w in game.character_weapons.get(name).cloned().unwrap_or_default() {
            let Some(d) = game.weapons.get(&w) else { println!("   {w:08x} (no definition)"); continue };
            let sounds: Vec<String> = d.fire_sounds.iter().map(|s| match game.sounds.pcm(*s) {
                Some((rate, pcm)) => format!("{s:08x} {:.2}s", pcm.len() as f32 / rate as f32),
                None => format!("{s:08x} (missing)"),
            }).collect();
            print!("   {:18} type {} rate {:5.2}/s ammo {:3} speed {:5.0} range {:4.0} arch {:08x} sounds [{}]",
                   d.label, d.weapon_type, d.rate, d.ammo, d.bullet_speed, d.range, d.archetype, sounds.join(" "));
            match weapon::WeaponModel::load(game, d.archetype) {
                Ok(m) => {
                    let geo: Vec<String> = m.parts.iter().map(|p| format!("{}g/{}v{}", p.geosets.len(),
                        p.geosets.iter().map(|g| g.positions.len()).sum::<usize>(), if p.spin_axis.is_some() { " spin" } else { "" })).collect();
                    let mut hps: Vec<String> = m.hardpoints.keys().map(|k| format!("{k:08x}")).collect();
                    hps.sort();
                    // (each muzzle the definition names, found on the model or not)
                    let muzzles: Vec<String> = d.muzzles.iter().map(|k| format!("{k:08x} {}", if m.hardpoints.contains_key(k) { "ok" } else { "MISSING" })).collect();
                    println!(" parts [{}] hardpoints [{}] muzzles [{}]", geo.join(", "), hps.join(" "), muzzles.join(", "));
                }
                Err(e) => println!(" model error: {e}"),
            }
        }
    }
    // the definitions with more than one muzzle (the map's turrets), each found on its model or not
    let mut many: Vec<&weapon::WeaponDef> = game.weapons.values().filter(|d| d.muzzles.len() > 1).collect();
    many.sort_by_key(|d| d.name);
    for d in many {
        let model = weapon::WeaponModel::load(game, d.archetype).ok();
        let muzzles: Vec<String> = d.muzzles.iter().map(|k| format!("{k:08x} {}", match &model {
            Some(m) if m.hardpoints.contains_key(k) => "ok",
            Some(_) => "MISSING",
            None => "no model",
        })).collect();
        println!("h_{:08x} ({}, arch {:08x}): muzzles [{}]", d.name, d.label, d.archetype, muzzles.join(", "));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A direct start keeps startup's entities after the first map, while the map itself stays
    /// outside the snapshot. A front-end start has no map snapshot during Startup (#859).
    #[test]
    fn startup_entities_join_only_an_existing_map_snapshot() {
        for direct in [true, false] {
            let mut app = App::new();
            let map = app.world_mut().spawn_empty().id();
            if direct {
                app.insert_resource(Before::default());
            }
            app.add_systems(Startup, |mut commands: Commands| { commands.spawn_empty(); });
            let mut order = app.world_mut().resource_mut::<MainScheduleOrder>();
            order.insert_startup_before(PreStartup, StartupBegins);
            order.insert_startup_after(PostStartup, StartupEnds);
            app.add_systems(StartupBegins, startup_begins).add_systems(StartupEnds, startup_ends);
            app.update();
            assert!(!app.world().contains_resource::<BeforeStartup>());
            if direct {
                let before = app.world().resource::<Before>();
                assert!(!before.0.contains(&map), "the first map remains removable");
                assert_eq!(before.0.len(), 1, "the startup entity is kept");
            } else {
                assert!(!app.world().contains_resource::<Before>());
            }
        }
    }

    /// #863: pads first seen during a map retain their entities for gilrs across map ends,
    /// including after a disconnect removes Gamepad. Map-owned entities still go away.
    #[test]
    fn pads_connected_after_the_snapshot_survive_the_map() {
        use bevy::ecs::system::RunSystemOnce;

        let mut world = World::new();
        let existing = world.spawn_empty().id();
        world.insert_resource(Before([existing].into_iter().collect()));
        let connected = world.spawn((GamepadSettings::default(), bevy::input::gamepad::Gamepad::default())).id();
        let disconnected = world.spawn(GamepadSettings::default()).id();
        let map = world.spawn_empty().id();

        world.run_system_once(|mut commands: Commands, before: Option<Res<Before>>, all: MapEntities| {
            despawn_map(&mut commands, before.as_deref(), &all)
        }).unwrap();

        assert!(world.get_entity(existing).is_ok());
        assert!(world.get::<GamepadSettings>(connected).is_some());
        assert!(world.get::<GamepadSettings>(disconnected).is_some());
        assert!(world.get_entity(map).is_err());
    }
    /// #270 (FUN_0012cd10, FUN_0012b630): the jump the demo flies (JUMP_TAKE_OFF's parabola)
    /// passes through the heights the game's own steps give, 18 dt^2 (2 cm) over them: each step
    /// moves by the speed it has, then takes gravity off, from the second step on (the falling
    /// flag set by the first step's sweep).
    #[test]
    fn the_jump_flies_through_the_game_steps() {
        let dt = GAME_FRAME;
        let (mut y, mut v) = (0.0f32, JUMP_SPEED);
        for n in 1..=24 {
            y += v * dt;
            if n >= 2 {
                v -= GRAVITY * dt;
            }
            let t = n as f32 * dt;
            let demo = JUMP_TAKE_OFF * t - 0.5 * GRAVITY * t * t;
            assert!((demo - GRAVITY * dt * dt - y).abs() < 1e-4, "step {n}: the game's {y}, the demo's {demo}");
        }
    }

    /// #145: an overlay with no fade-in is whole from its first frame (the special use's loop and end
    /// clip, the corpse eater's: each starts where the clip before ended), one with a fade-in starts
    /// from nothing, and the fade-out leaves the last millisecond to the pose under it.
    #[test]
    fn an_overlay_without_a_fade_in_is_whole_from_its_first_frame() {
        let c = OverlayClip { clip: 0, duration: 1.2, events: vec![], mask: vec![], upper: vec![], whole: vec![] };
        assert_eq!(overlay_weight(&c, 0.0, (0.0, 0.0)), 1.0);
        assert_eq!(overlay_weight(&c, 0.0, (0.0, FADE)), 1.0);
        assert_eq!(overlay_weight(&c, 0.0, (FADE, 0.0)), 0.0);
        assert!((overlay_weight(&c, FADE / 2.0, (FADE, 0.0)) - 0.5).abs() < 1e-5);
        assert_eq!(overlay_weight(&c, 1.2, (0.0, 0.0)), 1.0);
        assert!(overlay_weight(&c, 1.2, (0.0, FADE)) < 0.01);
    }

    /// #5 (FUN_00179250): a liquid sound's entry (min 5 m, max 15 m, volume 0.5) heard at its own
    /// volume within 5 m, by the rolloff curve to 15 m and not at all from there; at the entry's
    /// volume when it asks none; 2D at its volume wherever the listener is; none without an entry.
    #[test]
    fn a_world_sound_is_heard_by_its_entry() {
        let entry = Some(bf_viewer::bf::audio::SoundParams { min_distance: 5.0, max_distance: 15.0, volume: 0.5 });
        let splash = |x: f32| WorldSound { id: 1, at: Some(Vec3::new(x, 0.0, 0.0)), volume: Some(1.0), pitch: 0.0, kind: KIND_SPLASH, gait: 0.0 };
        assert_eq!(splash(4.0).heard(entry, Vec3::ZERO), Some((1.0, Some(4.0))));
        // (the curve's second stretch, 7-9 m: 1.0 to 0.375)
        let (v, _) = splash(8.0).heard(entry, Vec3::ZERO).unwrap();
        assert!((v - 0.6875).abs() < 1e-5, "{v}");
        assert!(splash(14.9).heard(entry, Vec3::ZERO).is_some_and(|h| h.0 < 0.01));
        assert_eq!(splash(15.0).heard(entry, Vec3::ZERO), None);
        assert_eq!(splash(4.0).heard(None, Vec3::ZERO), None);
        let ray = WorldSound { volume: None, kind: KIND_RAY, ..splash(2.0) };
        assert_eq!(ray.heard(entry, Vec3::ZERO), Some((0.5, Some(2.0))));
        let own_step = WorldSound { at: None, volume: Some(0.375), kind: KIND_STEP, ..splash(0.0) };
        assert_eq!(own_step.heard(entry, Vec3::new(100.0, 0.0, 0.0)), Some((0.375, None)));
    }

    /// #262: e34's gate has a clip a leaf. The console's USE_OBJECT starts one leaf's clip and, 5 s
    /// later (the timer h_e4c2a242), the other's: each leaf follows its own clock, the door's
    /// collision opens once either is past 0.6 of its length, and a clip that names none of the
    /// leaves plays them all, as the door played before the clocks.
    #[test]
    fn a_gates_two_clips_run_on_their_own_clocks() {
        use bf_viewer::level_scene::{Door, DoorClip, Leaf, LeafMotion};
        let leaf = |clip| Leaf { entity: Entity::PLACEHOLDER, closed: Transform::IDENTITY, clip,
                                 motion: LeafMotion::Slide { axis: Vec3::Y, travel: 3.9, curve: vec![], interval: 1.0 } };
        let clips = vec![DoorClip { name: 10, duration: 4.96 }, DoorClip { name: 20, duration: 4.96 }];
        let mut d = DoorState::new(Door { name: 1, object: 0, centre: Vec3::ZERO, leaves: vec![leaf(10), leaf(20)], duration: 4.96, clips });
        assert!(!d.opening() && !d.open());
        // the first clip at the use: only its clock plays
        d.play(10, true, 1.0, false);
        assert!(d.clocks[0].opening && !d.clocks[1].opening && d.opening());
        d.clocks[0].t = 0.6 * 4.96 - 0.01;
        assert!(!d.open());
        d.clocks[0].t = 0.6 * 4.96 + 0.01;
        assert!(d.open(), "one leaf up: the doorway is open (one collision flag for the door)");
        // the second 5 s later
        d.play(20, true, 1.0, false);
        assert!(d.clocks[1].opening);
        // closing one clip leaves the other
        d.play(10, false, 2.0, false);
        assert!(!d.clocks[0].opening && d.clocks[1].opening && d.clocks[0].rate == 2.0 && d.clocks[1].rate == 1.0);
        // a clip no leaf names plays every clock
        d.play(99, true, 1.5, false);
        assert!(d.clocks.iter().all(|c| c.opening && c.rate == 1.5));
        // #545: m01_a's gate h_fa445160 is one object with two clips (h_e6eb82bd, h_1af51c14) on two
        // clocks: an entry that plays one clip again after it ended starts that clock over, not the other's
        d.clocks[0].t = d.clocks[0].duration;
        d.clocks[1].t = 1.0;
        let p = d.play(10, true, 1.0, false);
        assert!(p.restarted && d.clocks[0].t == 0.0 && d.clocks[1].t == 1.0 && d.clocks[1].rate == 1.5);
        // a door whose leaves no clip names has the one clock, which any clip plays
        let one = Door { name: 2, object: 0, centre: Vec3::ZERO, leaves: vec![leaf(0)], duration: 1.2, clips: vec![DoorClip { name: 0, duration: 1.2 }] };
        let mut d = DoorState::new(one);
        d.play(7, true, 1.0, false);
        assert!(d.clocks.len() == 1 && d.opening());
    }

    /// #486: a looping clip's clock wraps at the clip's end by the overshoot modulo its length (the
    /// game's player, FUN_00233d40: no pause at the wrap), however many lengths a step covers; a
    /// backward loop counts down and goes from 0 round to the length; a step that ends inside the
    /// clip doesn't wrap.
    #[test]
    fn a_looping_clock_wraps_by_the_overshoot() {
        let length = 23.966_67;
        // (the blade doors: x24, one 15 fps capture frame is 1.6 clip seconds)
        let step = 24.0 / 15.0;
        assert_eq!(loop_time(0.0, step, true, length), (step, 0));
        let (t, laps) = loop_time(length - 0.5, step, true, length);
        assert_eq!(laps, 1);
        assert!((t - (step - 0.5)).abs() < 1e-4, "{t}");
        // a step of more than a length: the whole lengths are dropped, and counted
        let (t, laps) = loop_time(1.0, 2.5 * length, true, length);
        assert_eq!(laps, 2);
        assert!((t - (1.0 + 0.5 * length)).abs() < 1e-3, "{t}");
        // a long run agrees with the formula: 60 s at x24 and 1/15 s a step
        let (mut t, mut laps) = (0.0f32, 0u32);
        for _ in 0..900 {
            let (n, l) = loop_time(t, 24.0 / 15.0, true, length);
            (t, laps) = (n, laps + l);
        }
        let expected = (60.0f64 * 24.0) % length as f64;
        assert!((t as f64 - expected).abs() < 0.01, "{t} against {expected}");
        assert_eq!(laps, (60.0f64 * 24.0 / length as f64).floor() as u32);
        // backward: from the clip's end the time counts down and comes round from 0 to the length
        let (t, laps) = loop_time(length, step, false, length);
        assert!((t - (length - step)).abs() < 1e-4 && laps == 0, "{t} {laps}");
        let (t, laps) = loop_time(0.5, step, false, length);
        assert_eq!(laps, 1);
        assert!((t - (length - (step - 0.5))).abs() < 1e-4, "{t}");
        // a clip of no length stays put
        assert_eq!(loop_time(0.0, 1.0, true, 0.0), (0.0, 0));
    }

    /// A door with the one clip 5 (the blade doors' 23.96667 s) on a sliding leaf, for the loop tests.
    fn loop_door() -> DoorState {
        use bf_viewer::level_scene::{Door, DoorClip, Leaf, LeafMotion};
        let leaf = Leaf { entity: Entity::PLACEHOLDER, closed: Transform::IDENTITY, clip: 5,
                          motion: LeafMotion::Slide { axis: Vec3::Y, travel: 1.0, curve: vec![], interval: 1.0 } };
        DoorState::new(Door { name: 1, object: 0, centre: Vec3::ZERO, leaves: vec![leaf], duration: 23.96667, clips: vec![DoorClip { name: 5, duration: 23.96667 }] })
    }

    /// #486: a door whose clip an entry loops is never open however far the clock is, and isn't
    /// "opening" for a panel's prompt; its period is the clip's length over the time-scale; an
    /// entry that plays the clip once ends the loop and goes on from where the clock is.
    #[test]
    fn a_looping_clip_never_opens_its_door() {
        let mut d = loop_door();
        d.play(5, true, 24.0, true);
        assert!(d.clocks[0].looping && d.clocks[0].t == 0.0 && d.clocks[0].rate == 24.0);
        assert!((d.period(5, 24.0).unwrap() - 0.998_611).abs() < 1e-5);
        d.clocks[0].t = 20.0;
        assert!(!d.open() && !d.opening(), "a loop opens nothing, wherever its clock is");
        // played once: the loop ends, an ordinary door from where it is (FUN_000cde60 shows the
        // entry again with the player's time as its start)
        d.play(5, true, 1.0, false);
        assert!(!d.clocks[0].looping && d.clocks[0].t == 20.0 && d.open() && d.opening());
    }

    /// #486: an entry for a loop that is running goes on from where the clock is, as the game's
    /// does (FUN_000cde60, case 0: the new record's start is the player's current time, mirrored
    /// to the length less the time when the direction changes, which keeps the sampled time `t`):
    /// e23's props play again on every ENTER_DETECTOR and are not thrown back to frame 0. Only an
    /// entry for a clip the queue doesn't hold starts at the first frame (a backward loop's last):
    /// the first play, or one after a once-played clip ended (FUN_000cdf90 drops it then).
    #[test]
    fn a_replayed_loop_goes_on_from_where_it_is() {
        let length = 23.96667;
        let mut d = loop_door();
        // the first play: a new entry, at the clip's first frame; nothing was running
        assert!(!d.play(5, true, 1.0, true).carried);
        assert!(d.clocks[0].looping && d.clocks[0].t == 0.0 && d.clocks[0].laps == 0);
        // it runs: 9 s into the clip, 3 wraps counted
        (d.clocks[0].t, d.clocks[0].laps) = (9.0, 3);
        // played again forward, even at another time-scale: the same place and the same count
        assert!(d.play(5, true, 2.0, true).carried, "a loop was running");
        assert!(d.clocks[0].t == 9.0 && d.clocks[0].laps == 3 && d.clocks[0].rate == 2.0 && d.clocks[0].opening);
        // and played again backward (e23's one AM_BACKWARD_LOOP entry): the direction changes at
        // the same place in the clip
        assert!(d.play(5, false, 1.0, true).carried);
        assert!(d.clocks[0].t == 9.0 && d.clocks[0].laps == 3 && !d.clocks[0].opening && d.clocks[0].looping);
        // the clock goes on the other way from there
        let (t, _) = loop_time(d.clocks[0].t, 1.0, d.clocks[0].opening, length);
        assert!((t - 8.0).abs() < 1e-4, "{t}");
        // a new backward loop starts at the clip's last frame
        let mut b = loop_door();
        assert!(!b.play(5, false, 1.0, true).carried);
        assert_eq!(b.clocks[0].t, length);
        // a once-played clip that ended (the door open) left the queue: a loop starts over
        let mut o = loop_door();
        o.play(5, true, 1.0, false);
        o.clocks[0].t = length;
        assert!(!o.play(5, true, 1.0, true).carried);
        assert!(o.clocks[0].looping && o.clocks[0].t == 0.0);
        // one still running is on the queue: the loop goes on from where it is
        let mut r = loop_door();
        r.play(5, true, 1.0, false);
        r.clocks[0].t = 4.0;
        assert!(!r.play(5, true, 1.0, true).carried);
        assert!(r.clocks[0].looping && r.clocks[0].t == 4.0);
    }

    /// #545: a clip played once leaves the animation queue as it ends (FUN_000cdf90) and an entry
    /// for it after that is a new one (FUN_000cdd10), at the first frame; one still running goes on
    /// from where it is (FUN_000cde60), and a clock no entry has played isn't started over.
    #[test]
    fn an_ended_once_clip_starts_over_when_played_again() {
        let mut d = loop_door();
        // the AA gun's recoil: played forward, runs to its end
        assert!(!d.play(5, true, 5.0, false).restarted, "its first play is no restart");
        d.clocks[0].t = d.clocks[0].duration;
        // the next pulse of the script's timer: the entry is new, from the first frame
        let p = d.play(5, true, 5.0, false);
        assert!(p.restarted && !p.carried && d.clocks[0].t == 0.0 && d.clocks[0].opening && !d.clocks[0].looping);
        // sent again while it runs: it goes on from where it is
        d.clocks[0].t = 0.4;
        assert!(!d.play(5, true, 5.0, false).restarted && d.clocks[0].t == 0.4);
        // opened, then closed: a backward entry on a clip that ended forward starts at the last frame
        // it is already at; played again after it ended backward, it starts over from there
        d.clocks[0].t = d.clocks[0].duration;
        assert!(!d.play(5, false, 1.0, false).restarted);
        d.clocks[0].t = 0.0;
        let p = d.play(5, false, 1.0, false);
        assert!(p.restarted && d.clocks[0].t == d.clocks[0].duration);
        // a clock nothing has played yet is a new entry's too: a backward one starts at the last frame
        let mut f = loop_door();
        f.play(5, false, 1.0, false);
        assert!(f.clocks[0].t == f.clocks[0].duration);
    }

    /// #294: the controlled character settles to no heading of its own (a `face_yaw` a warp or a
    /// script's walk left on it), an AI one to its `face_yaw`; a character standing (on its feet
    /// or kneeling, not sliding) has no ground move for the slide, one walking, dodging or sliding
    /// has.
    #[test]
    fn a_standing_character_keeps_its_heading_and_builds_no_slide() {
        let mut p = Player::new(3);
        p.face_yaw = Some(1.0);
        p.controlled = true;
        assert_eq!(settle_heading(&p), None);
        p.controlled = false;
        assert_eq!(settle_heading(&p), Some(1.0));
        assert!(stands_still(&p));
        p.action = Action::Crouched;
        assert!(stands_still(&p));
        p.gait = Gait::Walk;
        assert!(!stands_still(&p));
        p.gait = Gait::Idle;
        p.action = Action::Dodge { left: true };
        assert!(!stands_still(&p));
        p.action = Action::None;
        p.slide_active = true;
        assert!(!stands_still(&p));
    }

    /// #409's review: a switch cut short (a hit reaction) between its drop and its
    /// grab gives the gun let go back to the hand, where it had left both stowed for good; before
    /// the drop, or after the grab, there is nothing to give back.
    #[test]
    fn a_switch_cut_short_between_its_drop_and_grab_gives_the_gun_back() {
        let switching = |dropped, grabbed| Some(Switching { to: 1, time: 0.3, dropped, grabbed });
        let mut p = Player::new(3);
        (p.switching, p.holding, p.weapon_dirty) = (switching(true, false), false, false);
        p.cancel_switch();
        assert!(p.switching.is_none() && p.holding && p.weapon_dirty && p.weapon == 0);
        // (before the drop the old gun is in the hand, after the grab the new one: nothing to give back)
        for (dropped, grabbed) in [(false, false), (true, true)] {
            (p.switching, p.holding, p.weapon_dirty) = (switching(dropped, grabbed), true, false);
            p.cancel_switch();
            assert!(p.switching.is_none() && p.holding && !p.weapon_dirty, "dropped {dropped} grabbed {grabbed}");
        }
    }

    /// A body for `step_player` with no game data (#931): a root, a chest and the hand before it; two guns in that hand, pointing
    /// ahead, each with an aimed idle that moves nothing (clip 0); and the switch between them (clip 1, the hand alone), which
    /// starts a quarter turn off the aim, as about Tex's does, and swings the hand once round to the left, as the squad's switch
    /// clips take the one gun to the back and bring the other round.
    fn two_gun_body() -> (Loaded, Game) {
        use bf_viewer::bf::character::{AnimDef, Channel, DT_XFORM};
        // the switch's length (s; the squad's are 1.0 to 1.83), its keys, 30 degrees apart, and the names of its one channel and the
        // hand's bone (the test's own)
        const LENGTH: f32 = 1.1;
        const KEYS: usize = 13;
        const SWING: u32 = 0x931;
        const HAND: u32 = 3;
        let at = Vec3::new(0.0, 0.1, -0.4);
        let mut game = Game::empty(Default::default());
        let mut blob = vec![];
        for k in 0..KEYS {
            let q = Quat::from_rotation_y(std::f32::consts::TAU * (0.25 + k as f32 / (KEYS - 1) as f32));
            // (a key holds x, y and z, its w at least 0)
            let q = if q.w < 0.0 { -q } else { q };
            at.to_array().iter().for_each(|c| blob.extend_from_slice(&c.to_le_bytes()));
            [q.x, q.y, q.z].iter().for_each(|c| blob.extend_from_slice(&((c * 32767.0) as i16).to_le_bytes()));
        }
        game.channels.insert(SWING, Channel { data_type: DT_XFORM, keyed: false, interval: LENGTH / (KEYS - 1) as f32, frames: KEYS, offset: 0,
                                              size: blob.len(), blob: std::sync::Arc::new(blob) });
        let clip = |duration: f32, targets: Vec<(u32, u32)>| AnimDef { name: 0, duration, targets, event_channel: 0, root_height: None, move_speed: None };
        let model = Character {
            bones: vec![1, 2, HAND], parent: vec![None, Some(0), Some(1)], bind_rows: vec![Mat3::IDENTITY; 3], bind_pos: vec![Vec3::ZERO; 3],
            parent_point: vec![Vec3::ZERO, Vec3::Y * 1.2, at], child_point: vec![Vec3::ZERO; 3], inverse_bind: vec![Mat4::IDENTITY; 3], geosets: vec![],
            anims: vec![clip(1.0, vec![]), clip(LENGTH, vec![(HAND, SWING)])], face_anims: vec![], default_face: None, face: None,
            hardpoints: Default::default(), part_collision: vec![vec![]; 3].into(), part_mass_centre: vec![None; 3], part_spheres: vec![None; 3], bounds: None,
        };
        let idle = || Locomotion { idle: Some(0), ..Default::default() };
        let set = || SlotClips { carry: idle(), rp: idle(), ..Default::default() };
        let gun = |stance: usize| HeldWeapon {
            def: Default::default(), stance, entity: Entity::PLACEHOLDER, spinners: vec![], light: Entity::PLACEHOLDER, data_light: false,
            flash: Entity::PLACEHOLDER, muzzle: Hardpoint { point: Vec3::NEG_Z * 0.5, rot: Quat::IDENTITY }, shell: None, fire_dir: Vec3::NEG_Z,
            grip: Vec3::ZERO, foregrip: None, left: false, in_hand: Some((2, Quat::IDENTITY, Vec3::ZERO)), stow: [None; 3], second_hand: None, empty: false,
        };
        let switch = || Some(SwitchClip { clip: 1, duration: LENGTH, drop: 0.3, grab: 0.7, stow_events: vec![], mask: vec![false, false, true] });
        let body = Loaded {
            index: 0, kind: 0, flesh: 0, root: Entity::PLACEHOLDER, joints: vec![], clips: Clips { slots: [set(), set()], ..Default::default() },
            aim_chain: vec![1], arm_chain: vec![1], arm_aim: None, mirror_arm: None, holsters: None, reach: None, feet: [0, 0], lift: 0.0, weapon_dropped: false,
            crouch_lift: HashMap::new(), foot_rest: [0.0; 2], foot_range: HashMap::new(), footstep_type: 0, jump_sound: 0, ready_pc: READY_FALLBACK,
            ready_npc: READY_FALLBACK, weapons: vec![gun(0), gun(1)], switch_clips: [switch(), switch()], reload_clips: [None, None],
            use_clips: [None, None], face_clips: [None, None], throw_clips: [None, None], place_clips: [None, None], alert_clips: [None, None],
            throw_hand: None, skill_clips: Default::default(), pose_clips: [None, None], eat_clips: [None, None, None], special_clips: Default::default(),
            blade_clips: Default::default(), motions: Default::default(), seated: vehicle_seated::Body::new(&model, &game, None, None, None, None), model,
        };
        (body, game)
    }

    /// #931: a standing, aimed body keeps its heading through a weapon switch (`yaw_from_stance`, `stand_aim_yaw`), the controlled
    /// character's and an AI member's alike, in `step_player` itself: the clip swings the gun once round, and a body turned against
    /// the drawn gun's yaw went round with it.
    #[test]
    fn the_body_keeps_its_heading_through_a_switch() {
        let (l, game) = two_gun_body();
        let mut world = World::new();
        let mut state = bevy::ecs::system::SystemState::<Query<&mut Transform>>::new(&mut world);
        for (controlled, fps) in [(true, 15), (true, 60), (false, 15), (false, 60)] {
            let mut p = Player::new(3);
            (p.controlled, p.aim) = (controlled, true);
            // (something to aim at, straight ahead)
            p.ai_target = Some(Vec3::new(0.0, 1.3, -40.0));
            let mut step = |p: &mut Player| step_player(p, &l, &game, &[], 1.0 / fps as f32, &mut state.get_mut(&mut world));
            for _ in 0..fps {
                step(&mut p);
            }
            let settled = p.yaw;
            assert!(settled.abs() < 0.05 && p.aim_weight > 0.9, "aimed ahead: heading {settled}, aim {}", p.aim_weight);
            assert!(start_switch(&mut p, &l));
            let (mut off, mut swung) = (0.0f32, 0.0f32);
            while p.switching.is_some() {
                step(&mut p);
                off = off.max(wrap_angle(p.yaw - settled).abs());
                let barrel = p.last_world[2].transform_vector3(Vec3::NEG_Z);
                swung = swung.max((-barrel.x).atan2(-barrel.z).abs());
            }
            assert!(swung > 2.5 && p.weapon == 1, "the clip took the gun behind the body ({swung} rad) and the other gun came to hand");
            assert!(off < 0.1, "controlled {controlled}, {fps} fps: the body went {off} rad off its heading");
        }
    }

    /// #938: a new character's weapon panel (`Player::panel_due`) opens on the first step the world runs, for the
    /// controlled character: nothing while it is held (`dt` 0, as under the LOADING cover), both switch sounds as it
    /// runs, once. An AI member's makes nothing, and a switch ends a start's list.
    #[test]
    fn a_start_opens_the_panel_as_the_world_runs() {
        let (l, game) = two_gun_body();
        let mut world = World::new();
        let mut state = bevy::ecs::system::SystemState::<Query<&mut Transform>>::new(&mut world);
        let mut step = |p: &mut Player, dt: f32| step_player(p, &l, &game, &[], dt, &mut state.get_mut(&mut world));
        let heard = |p: &Player| p.sound_queue.iter().map(|x| x.0).collect::<Vec<_>>();
        for controlled in [true, false] {
            let mut p = Player::new(3);
            (p.controlled, p.panel_due) = (controlled, Some(weapon_panel::Start::Loud));
            step(&mut p, 0.0);
            assert!(heard(&p).is_empty() && p.panel_left <= 0.0, "controlled {controlled}: the world is held");
            let start = if controlled { SWITCH_SOUNDS.to_vec() } else { vec![] };
            for frame in 0..2 {
                step(&mut p, 1.0 / 15.0);
                assert_eq!(heard(&p), start, "controlled {controlled}, frame {frame}: both at once, once");
                assert_eq!(p.panel_left > 0.0, controlled);
            }
            assert!(start_switch(&mut p, &l));
            assert!(p.panel_left <= 0.0, "controlled {controlled}: a switch ends the start's list");
        }
    }

    /// #924: while the motion lowers the gun or an overlay can't aim (`can_aim`), an AI character's attack (`ai_fire`) and its hold on a
    /// blocked line (`hold_up`) start no raise and fire nothing (FUN_00123ea0 writes 0 there, 0x123ec7-0x123ee0): the raise comes once,
    /// on the first step after the motion ends, and counts up. Before, it was started on every frame and lowered again by the step, its
    /// cooldown held on and on (the log's "raises the gun" on each frame of a reload). Through a weapon switch, the brain's call before
    /// the character's step as the game runs them (FUN_000d9770, then FUN_000d9840), then in the other motions that lower the gun.
    #[test]
    fn a_raise_waits_for_a_motion_that_lowers_the_gun() {
        let at = Some(Vec3::new(0.0, 1.3, -40.0));
        for hold in [false, true] {
            let call = |p: &mut Player| if hold { hold_up(p) } else { ai_fire(p, at) };
            let (l, game) = two_gun_body();
            let mut world = World::new();
            let mut state = bevy::ecs::system::SystemState::<Query<&mut Transform>>::new(&mut world);
            let mut p = Player::new(3);
            assert!(start_switch(&mut p, &l));
            p.loaded = Some(l);
            let mut frames = 0;
            while p.switching.is_some() {
                call(&mut p);
                assert!(!p.fire_state.raised() && !p.fire && p.cooldown == 0.0, "hold {hold}, frame {frames}: a raise during the switch");
                let l = p.loaded.take().unwrap();
                step_player(&mut p, &l, &game, &[], shots::TICK, &mut state.get_mut(&mut world));
                p.loaded = Some(l);
                frames += 1;
            }
            assert!(frames > 20, "the switch ran ({frames} steps)");
            call(&mut p);
            assert!(p.fire_state.raising() && !p.fire, "hold {hold}: the raise starts on the first step after it");
            // (the other motions that lower the gun, each set on a character with the gun down)
            let motions: [(&str, fn(&mut Player)); 4] = [
                ("a reload", |p| p.reloading = Some(Reload { weapon: 0, time: 0.0, fill: 1, filled: false })),
                ("a kneel", |p| p.action = Action::Crouching),
                ("a stand-up", |p| p.action = Action::Rising),
                ("a dive", |p| p.action = Action::Dive),
            ];
            for (name, motion) in motions {
                let (l, _) = two_gun_body();
                let mut p = Player::new(3);
                p.loaded = Some(l);
                motion(&mut p);
                call(&mut p);
                assert!(!p.fire_state.raised() && !p.fire && p.cooldown == 0.0, "hold {hold}: a raise during {name}");
            }
        }
    }

    /// #923: a character's hit parts held for the AI's muzzle corridors (`damage::held_parts`, `Seen::parts`) are the ones its own ray test has
    /// (`damage::ray_parts`), as its last step posed them, turned and moved with it: every line of a net round it meets both or neither. The
    /// sphere round them comes first, as in the game's test (0x1148f0): a line that passes it by meets none of them.
    #[test]
    fn a_bodys_hit_parts_are_held_as_they_are_posed() {
        use bf_viewer::bf::character_type::{CharacterType, HitBone, MotionSet};
        let (mut l, mut game) = two_gun_body();
        // (its one hit part, a cube of 0.2 m round the hand: each side's two triangles, by the corners' bits)
        let corner = |k: usize| Vec3::from([k & 1, k >> 1 & 1, k >> 2].map(|bit| if bit == 1 { 0.1 } else { -0.1 }));
        let cube = [[0, 1, 3, 2], [4, 5, 7, 6], [0, 1, 5, 4], [2, 3, 7, 6], [0, 2, 6, 4], [1, 3, 7, 5]].iter()
            .flat_map(|&[a, b, c, d]| [[a, b, c], [a, c, d]].map(|t| t.map(corner))).collect();
        l.model.part_collision = vec![vec![], vec![], cube].into();
        let mut p = Player::new(3);
        (p.position, p.yaw) = (Vec3::new(2.0, 0.5, -3.0), 0.7);
        game.character_types.insert(p.kind, CharacterType { motion_set: 0x923, ..default() });
        game.motion_sets.insert(0x923, MotionSet { hit_bones: vec![HitBone { bone: l.model.bones[2], ..default() }], ..default() });
        let mut world = World::new();
        let mut state = bevy::ecs::system::SystemState::<Query<&mut Transform>>::new(&mut world);
        step_player(&mut p, &l, &game, &[], 1.0 / 15.0, &mut state.get_mut(&mut world));
        let hand = damage::model_root(&p).transform_point3(p.last_world[2].w_axis.truncate());
        p.loaded = Some(l);
        let from = hand + Vec3::new(1.0, 0.5, 6.0);
        // (how many of the net's lines the held parts meet with a sphere of `radius` round the hand, and how many its own ray test does, which has
        // no sphere; and that no line is met by the held parts alone)
        let mut lines = |radius: Option<f32>| {
            p.loaded.as_mut().unwrap().model.part_spheres[2] = radius.map(|r| (Vec3::ZERO, r));
            let held = damage::held_parts(&p, &game);
            let mut met = (0, 0);
            for (x, y) in (-20..=20).flat_map(|x| (-20..=20).map(move |y| (x, y))) {
                let dir = (hand + Vec3::new(x as f32, y as f32, 0.0) * 0.02 - from).normalize();
                let (kept, own) = (held.met(from, dir, 20.0), damage::ray_parts(&p, &game, from, dir, 20.0).is_some());
                assert!(own || !kept, "a line met by the held parts alone: {x}, {y}");
                assert!(!held.met(from, dir, 5.0), "short of the part");
                met = (met.0 + usize::from(kept), met.1 + usize::from(own));
            }
            met
        };
        let (kept, own) = lines(None);
        assert!(kept == own && (100..1000).contains(&own), "{kept} lines meet the held parts, {own} the character's own");
        assert_eq!(lines(Some(0.2)), (own, own), "in a sphere round the whole of it");
        let (kept, all) = lines(Some(0.05));
        assert!(all == own && (1..own / 2).contains(&kept), "a sphere most of them pass by: {kept} of {own}");
    }

    /// #934: a dodge plays the clip of the stance the gun in hand is held in, the MOTION's clip in that stance (FUN_00150670
    /// at 0x15075b), and keeps the one it began with through a switch of guns, however late in it the gun comes to hand. The
    /// keeping is Reloaded's own for now: the game picks the current MOTION's slot again when char+0x5b0 changes (FUN_0011a440,
    /// 0x11a742-0x11a79d, FUN_00150420), so there a switch that reaches its grab inside a roll changes its clip; and it refuses
    /// a switch begun during one (block-overlay MOTIONs, FUN_00117210, FUN_0011e130), so the first block below is a state of
    /// Reloaded's own. Before, a dodge played the data pick's clip (`Clips::loco`'s) whatever the stance. The clips are made
    /// up, each with a length of its own and all much longer than the switch (1.1 s).
    #[test]
    fn a_dodge_plays_its_stances_clip_and_keeps_it() {
        use bf_viewer::bf::character::AnimDef;
        let (mut l, game) = two_gun_body();
        // (clips 2 and 3 the data pick's left and right, 4 and 5 the first stance's, 6 and 7 the second's)
        for duration in [3.6, 3.8, 3.0, 2.8, 2.6, 2.4] {
            l.model.anims.push(AnimDef { name: 0, duration, targets: vec![], event_channel: 0, root_height: None, move_speed: None });
        }
        (l.clips.loco.dodge_left, l.clips.loco.dodge_right) = (Some(2), Some(3));
        for (k, set) in l.clips.slots.iter_mut().enumerate() {
            (set.carry.dodge_left, set.carry.dodge_right) = (Some(4 + 2 * k), Some(5 + 2 * k));
        }
        let mut world = World::new();
        let mut state = bevy::ecs::system::SystemState::<Query<&mut Transform>>::new(&mut world);
        // (a press lasts a frame, as `read_input`'s does)
        let mut step = |p: &mut Player| {
            step_player(p, &l, &game, &[], 1.0 / 15.0, &mut state.get_mut(&mut world));
            p.dodge_pressed = false;
        };
        // a body with the gun `weapon` in hand
        let body = |weapon: usize| {
            let mut p = Player::new(3);
            (p.controlled, p.weapon) = (true, weapon);
            p
        };
        // a dodge asked of it, as the key or an AI member's `squad_ai` asks
        let ask = |p: &mut Player, left: bool| (p.dodge_pressed, p.dodge_side) = (true, Some(left));
        let want = |stance: usize, left: bool| 4 + 2 * stance + usize::from(!left);
        let top = |p: &Player| p.layers.last().map(|x| x.clip);
        for (first, left) in [(0, true), (0, false), (1, true), (1, false)] {
            let second = 1 - first;
            let mut p = body(first);
            ask(&mut p, left);
            step(&mut p);
            assert_eq!(p.action, Action::Dodge { left });
            assert_eq!(top(&p), Some(want(first, left)), "gun {first}, left {left}: its stance's clip");
            assert!((p.action_left - l.model.anims[want(first, left)].duration).abs() < 1e-5, "and its length");
            // (a switch begun during it, which the game refuses: the other gun comes to hand, the clip stays)
            assert!(start_switch(&mut p, &l));
            while p.switching.is_some() {
                step(&mut p);
                assert!(p.action == Action::Dodge { left } && top(&p) == Some(want(first, left)), "gun {}: clip {:?}", p.weapon, top(&p));
            }
            assert_eq!(p.weapon, second);
            // (a switch before it: the old gun's stance until the other gun comes to hand, the new one's from then)
            for grabbed in [false, true] {
                let mut p = body(first);
                assert!(start_switch(&mut p, &l));
                step(&mut p);
                let mut steps = 0;
                while grabbed && p.weapon == first {
                    step(&mut p);
                    steps += 1;
                    assert!(steps < 60, "switching from {first}: the other gun never came to hand");
                }
                ask(&mut p, left);
                step(&mut p);
                let stance = if grabbed { second } else { first };
                assert_eq!(top(&p), Some(want(stance, left)), "switching from {first}, grabbed {grabbed}");
            }
        }
    }

    /// `two_gun_body` with legs that move it (#935): a walk (clip 2), a run (3) and a dash (4) of a second each, the root going ahead at
    /// 1.5, 4.5 and 8 m/s, for a type that runs at 5 and dashes at 9. With `shared` it runs on its walk's clip, as the Seer Priests,
    /// the Shadoon and the deathmatch Hunter Lord do by their MOTION tables.
    fn moving_body(shared: bool) -> (Loaded, Game) {
        use bf_viewer::bf::character::{AnimDef, Channel, DT_XFORM};
        let (mut l, mut game) = two_gun_body();
        for (name, speed) in [(0x9351, 1.5f32), (0x9352, 4.5), (0x9353, 8.0)] {
            // (its first and last key: a place of three f32 and a turn of three i16, none)
            let blob: Vec<u8> = [0.0, -speed].iter().flat_map(|z| [0.0, 0.0, *z].into_iter().flat_map(f32::to_le_bytes).chain([0; 6])).collect();
            game.channels.insert(name, Channel { data_type: DT_XFORM, keyed: false, interval: 1.0, frames: 2, offset: 0, size: blob.len(), blob: std::sync::Arc::new(blob) });
            l.model.anims.push(AnimDef { name, duration: 1.0, targets: vec![(1, name)], event_channel: 0, root_height: None, move_speed: None });
        }
        for slot in &mut l.clips.slots {
            slot.carry = Locomotion { idle: Some(0), walk: Some(2), run: Some(if shared { 2 } else { 3 }), sprint: Some(4), ..Default::default() };
        }
        l.clips.ground = speed::clip_speeds(&l.model, &game, &l.clips.slots);
        let ty = bf_viewer::bf::character_type::CharacterType { speeds: [0.0, 1.5, 5.0, 9.0], ..Default::default() };
        game.character_types.insert(Player::new(OTHER).kind, ty);
        (l, game)
    }

    /// The ground speed (m/s) of each step of a body through `gaits`, 60 a second, and the most clips it had playing at once in each:
    /// whether a player controls it, the gait and its number of steps.
    fn paces((l, game): &(Loaded, Game), gaits: &[(bool, Gait, usize)]) -> (Vec<f32>, Vec<usize>) {
        let mut world = World::new();
        let mut state = bevy::ecs::system::SystemState::<Query<&mut Transform>>::new(&mut world);
        let mut p = Player::new(OTHER);
        let (mut speeds, mut layers) = (vec![], vec![]);
        for &(controlled, gait, steps) in gaits {
            p.controlled = controlled;
            p.move_input = if gait == Gait::Idle { Vec2::ZERO } else { Vec2::Y };
            (p.walk, p.sprint) = (gait == Gait::Walk, gait == Gait::Sprint);
            layers.push(0);
            for _ in 0..steps {
                step_player(&mut p, l, game, &[], 1.0 / 60.0, &mut state.get_mut(&mut world));
                assert_eq!(p.gait, gait);
                speeds.push(Vec2::new(p.last_velocity.x, p.last_velocity.z).length());
                *layers.last_mut().unwrap() = p.layers.len().max(layers[layers.len() - 1]);
            }
        }
        (speeds, layers)
    }

    /// #935: a type that walks and runs on one clip changes its pace under a player as one with a clip for each, step for step: from the
    /// walk it eases into the run over the crossfade's 0.2 s (12 steps) and back, a run never dips on its way into the dash, and a stop
    /// falls from the run's speed. The clip's own root had the fading run at 1.5 m/s in one step, and nothing faded between the walk and
    /// the run. One the AI drives goes by the clip's root, walked and run on alike, in one layer; taken back from it in a walk, it walks on.
    #[test]
    fn a_walk_and_a_run_on_one_clip_ease_as_two_clips_do() {
        let gaits = [Gait::Walk, Gait::Run, Gait::Sprint, Gait::Run, Gait::Walk, Gait::Run, Gait::Idle].map(|g| (true, g, 30));
        let ((two, _), (one, _)) = (paces(&moving_body(false), &gaits), paces(&moving_body(true), &gaits));
        for (k, (a, b)) in two.iter().zip(&one).enumerate() {
            assert!((a - b).abs() < 0.02, "step {k}: {b:.2} m/s on one clip, {a:.2} on two");
        }
        // (each gait's steps, from the last of the one before)
        let gait = |k: usize| &one[k * 30 - 1..(k + 1) * 30];
        let settled = |k: usize, speed: f32| assert!(gait(k)[13..].iter().all(|v| (v - speed).abs() < 0.02), "gait {k} at {speed} m/s: {:?}", gait(k));
        let (climbs, falls) = (|v: &[f32]| v.windows(2).all(|w| w[1] > w[0] - 1e-3), |v: &[f32]| v.windows(2).all(|w| w[1] < w[0] + 1e-3));
        for (k, speed) in [(1, 5.0), (2, 9.0), (3, 5.0), (4, 1.5), (5, 5.0), (6, 0.0)] {
            settled(k, speed);
        }
        for k in [1, 2, 5] {
            assert!(climbs(gait(k)), "never slower on its way up: {:?}", gait(k));
        }
        for k in [3, 4, 6] {
            assert!(falls(gait(k)), "never faster on its way down: {:?}", gait(k));
        }
        // (a twelfth of the way a step: 0.29 m/s of the walk's 3.5 to the run)
        assert!(one.windows(2).all(|w| (w[1] - w[0]).abs() < 0.45), "no step of more than a stop's twelfth of the run: {one:?}");
        let (by_root, layers) = paces(&moving_body(true), &[(false, Gait::Walk, 30), (false, Gait::Run, 30)]);
        assert!(by_root.iter().all(|v| (v - 1.5).abs() < 0.02), "the AI's, by the clip's root: {by_root:?}");
        assert_eq!(layers, [1, 1], "and in one layer");
        // (the player's run, handed to the AI, which walks on in the same layer: its kind is the walk's then)
        let (back, _) = paces(&moving_body(true), &[(true, Gait::Run, 30), (false, Gait::Walk, 30), (true, Gait::Walk, 30)]);
        assert!(back[60..].iter().all(|v| (v - 1.5).abs() < 0.02), "taken back in a walk, no burst of the run: {:?}", &back[60..]);
    }

    /// `moving_body` as the deathmatch Hunter Lord's set has it: a walk and a run on one clip (2), and the clip his dash plays and a player's
    /// run too (4, `speed::dash_run`), whose root is 0.3 m ahead of its even pace halfway through; with the gun up, the run is clip 3.
    fn hunter_lord_body() -> (Loaded, Game) {
        let (mut l, mut game) = moving_body(true);
        let blob: Vec<u8> = [0.0, -4.3, -8.0].iter().flat_map(|z| [0.0, 0.0, *z].into_iter().flat_map(f32::to_le_bytes).chain([0; 6])).collect();
        let channel = game.channels.get_mut(&0x9353).unwrap();
        (channel.interval, channel.frames, channel.size, channel.blob) = (0.5, 3, blob.len(), std::sync::Arc::new(blob));
        for slot in &mut l.clips.slots {
            slot.rp.run = Some(3);
        }
        let ty = bf_viewer::bf::character_type::CharacterType { motion_set: bf_viewer::bf::hash::h("ms_dm_hunter_lord"), speeds: [0.0, 1.5, 5.0, 9.0], ..Default::default() };
        l.clips.ground = speed::clip_speeds(&l.model, &game, &l.clips.slots);
        l.clips.dash_run = speed::dash_run(&mut l.clips.ground, &l.clips.slots, &ty);
        (l, game)
    }

    /// #935: the deathmatch Hunter Lord a player controls runs on his dash's clip (`speed::dash_run`) at his type's 5 m/s in every step,
    /// and what he stands on holds: the clip's root goes over the ground by its own steps, played at the run's rate, its sway off the
    /// even path in the pose. Run and dash change over in the clip's phase, each at its rate. Gun up he runs on the ready set's clip,
    /// and one the AI drives on his walk's, as before.
    #[test]
    fn the_hunter_lord_runs_on_his_dashs_clip_and_his_feet_hold() {
        let (walk, dash, ready) = (2, 4, 3);
        let (l, game) = hunter_lord_body();
        let mut world = World::new();
        let mut state = bevy::ecs::system::SystemState::<Query<&mut Transform>>::new(&mut world);
        let dt = 1.0 / 60.0;
        let mut step = |p: &mut Player| step_player(p, &l, &game, &[], dt, &mut state.get_mut(&mut world));
        let speed = |p: &Player| Vec2::new(p.last_velocity.x, p.last_velocity.z).length();
        // (its root in the world)
        let root = |p: &Player| p.position + Quat::from_rotation_y(p.yaw) * p.last_world[0].w_axis.truncate();
        let mut p = Player::new(OTHER);
        (p.controlled, p.move_input) = (true, Vec2::Y);
        for _ in 0..20 {
            step(&mut p);
        }
        for gait in [Gait::Run, Gait::Sprint, Gait::Run] {
            let was = p.layers[0].time;
            p.sprint = gait == Gait::Sprint;
            step(&mut p);
            let (rate, pace) = if p.sprint { (1.0, 9.0) } else { (5.0 / 8.0, 5.0) };
            let top = p.layers.last().unwrap();
            assert_eq!((p.gait, top.clip), (gait, dash));
            assert!((top.rate - rate).abs() < 1e-3 && ((top.time - was).rem_euclid(1.0) - dt * top.rate).abs() < 1e-4, "{gait:?}: from {was} to {} at {}", top.time, top.rate);
            for _ in 0..20 {
                step(&mut p);
            }
            for _ in 0..90 {
                let (at, time) = (root(&p), p.layers[0].time);
                step(&mut p);
                assert!((speed(&p) - pace).abs() < 0.02, "{gait:?}: {} m/s", speed(&p));
                // (the dash, faster than its clip's feet, moves them on by the difference, evenly)
                let feet = (root(&p) - at).length() - locomotion::root_delta(&l.model, &game, dash, time, dt * rate).length();
                assert!((feet / dt - (pace - 8.0 * rate)).abs() < 0.1, "{gait:?}: the feet slide {} m/s at {time}", feet / dt);
            }
        }
        // (gun up)
        p.aim_hold = 10.0;
        step(&mut p);
        assert_eq!((p.gait, p.layers.last().unwrap().clip), (Gait::Run, ready));
        // (the AI's)
        let mut p = Player::new(OTHER);
        p.move_input = Vec2::Y;
        step(&mut p);
        assert_eq!((p.gait, p.layers.last().unwrap().clip, p.layers.last().unwrap().rate), (Gait::Run, walk, 1.0));
        // (handed to the AI and taken back, anywhere in the stride: his root goes on, by the pace of the one and then of the other and
        // the ease of a sway of up to 0.3 m between them, where a sway dropped or taken up at once had it jump by all of it, 18 m/s)
        for (sprint, range) in [(false, -0.1..7.0), (true, 5.8..11.2)] {
            for steps in (20..80).step_by(7) {
                let mut p = Player::new(OTHER);
                (p.move_input, p.sprint) = (Vec2::Y, sprint);
                for (turn, controlled) in [true, false, true].into_iter().enumerate() {
                    p.controlled = controlled;
                    for n in 0..steps {
                        let at = (turn > 0).then(|| root(&p));
                        step(&mut p);
                        let Some(at) = at else { continue };
                        let pace = (root(&p) - at).dot(p.last_velocity.normalize_or_zero()) / dt;
                        assert!(range.contains(&pace), "dash {sprint}, turn {turn} after {steps} steps, step {n}: {pace} m/s");
                        assert_eq!(p.layers.last().unwrap().sway.is_some(), controlled, "a player's alone goes evenly");
                    }
                }
            }
        }
    }

    /// `hunter_lord_body` with the Biped's head and arms (#977): a neck on the chest and the head on it, each arm's clavicle, upper
    /// arm, forearm and hand, the guns in the right hand; the eyes a `los` point on the head, 1.9 m up. The dash clip (4) takes the
    /// chest, and the head and the arms with it, 0.15 m up and down once a loop, as the Hunter Lord's does his head (0.29 m a step);
    /// the gun-up run (3) takes them up and down the same and holds the right hand turned 0.6 rad; and a general idle (5, no pose of the
    /// stance's, as the Hunter Lord's clip 10) holds it 0.8 rad, so the run's heading is well off the idle's. His aimed side steps (6) and
    /// his run back with the gun up (7) take the chest up and down as the runs do and swing the right hand from side to side, 0.6 rad
    /// either way.
    fn armed_hunter_lord() -> (Loaded, Game) {
        use bf_viewer::bf::character::AnimDef;
        use bf_viewer::bf::hash::h;
        let (mut l, mut game) = hunter_lord_body();
        // (each new bone's parent and place from it, from bone 3 on: the neck, the head, the right arm's four and the left's)
        let arm = |side: &str, dir: f32, clavicle: usize| {
            [(format!("Bip01 {side} Clavicle"), 3, Vec3::X * 0.1 * dir), (format!("Bip01 {side} UpperArm"), clavicle, Vec3::X * 0.15 * dir),
             (format!("Bip01 {side} Forearm"), clavicle + 1, Vec3::new(0.0, -0.3, -0.05)), (format!("Bip01 {side} Hand"), clavicle + 2, Vec3::new(0.0, -0.05, -0.3))]
        };
        let neck = [("Bip01 Neck".to_string(), 1, Vec3::Y * 0.5), ("Bip01 Head".to_string(), 3, Vec3::Y * 0.2)];
        for (name, parent, at) in neck.into_iter().chain(arm("R", 1.0, 5)).chain(arm("L", -1.0, 9)) {
            let m = &mut l.model;
            m.bones.push(h(&name));
            m.parent.push(Some(parent));
            m.parent_point.push(at);
            m.child_point.push(Vec3::ZERO);
            m.bind_rows.push(Mat3::IDENTITY);
            m.bind_pos.push(Vec3::ZERO);
            m.inverse_bind.push(Mat4::IDENTITY);
            Arc::make_mut(&mut m.part_collision).push(vec![]);
            m.part_mass_centre.push(None);
            m.part_spheres.push(None);
        }
        for w in &mut l.weapons {
            w.in_hand = Some((8, Quat::IDENTITY, Vec3::ZERO));
        }
        l.model.hardpoints.insert(h("los"), (4, Hardpoint { point: Vec3::ZERO, rot: Quat::IDENTITY }));
        let mut channel = |name: u32, keys: &[(Vec3, f32)]| turning(&mut game, name, keys);
        let chest = |d: f32| (Vec3::Y * (1.2 + d), 0.0);
        channel(0x9771, &[chest(0.0), chest(0.15), chest(0.0), chest(-0.15), chest(0.0)]);
        let hand = Vec3::new(0.0, -0.05, -0.3);
        channel(0x9772, &[(hand, 0.6), (hand, 0.6)]);
        channel(0x9773, &[(hand, 0.8), (hand, 0.8)]);
        l.model.anims[4].targets.push((2, 0x9771));
        l.model.anims[3].targets.extend([(2, 0x9771), (h("Bip01 R Hand"), 0x9772)]);
        l.model.anims.push(AnimDef { name: 0x9774, duration: 1.0, targets: vec![(h("Bip01 R Hand"), 0x9773)], event_channel: 0, root_height: None, move_speed: None });
        channel(0x9775, &[(hand, 0.6), (hand, 0.0), (hand, -0.6), (hand, 0.0), (hand, 0.6)]);
        for name in [0x9776, 0x9777] {
            let swing = vec![(2, 0x9771), (h("Bip01 R Hand"), 0x9775)];
            l.model.anims.push(AnimDef { name, duration: 1.0, targets: swing, event_channel: 0, root_height: None, move_speed: None });
        }
        for set in &mut l.clips.slots {
            (set.rp_side, set.rp.run_back) = ([Some(6); 4], Some(7));
        }
        l.clips.idle = std::array::from_fn(|_| idle_pick::Clips { general: Some(5), cautious: Some(5) });
        (l, game)
    }

    /// A channel `name` in `game`: `keys` evenly over 1 s, a bone's places and its turns about y (rad).
    fn turning(game: &mut Game, name: u32, keys: &[(Vec3, f32)]) {
        use bf_viewer::bf::character::{Channel, DT_XFORM};
        let mut blob = vec![];
        for &(at, turn) in keys {
            let q = Quat::from_rotation_y(turn);
            at.to_array().iter().for_each(|c| blob.extend_from_slice(&c.to_le_bytes()));
            [q.x, q.y, q.z].iter().for_each(|c| blob.extend_from_slice(&((c * 32767.0) as i16).to_le_bytes()));
        }
        let interval = 1.0 / (keys.len() - 1) as f32;
        game.channels.insert(name, Channel { data_type: DT_XFORM, keyed: false, interval, frames: keys.len(), offset: 0, size: blob.len(), blob: std::sync::Arc::new(blob) });
    }

    /// The pose the first-person view draws, each bone's frame from the camera (m, along the world's axes), in each step of a controlled
    /// `body` for `secs` seconds at `fps` a second, `drive` moving it before each (the player and the time; #977). The camera is at its eyes, as
    /// play has it, so its gun aims ahead and not back at the world's middle. It starts 4.5 m to the side, so it runs between the test floor's
    /// pillars (`pillars`) and not through one, which draws its gun back and its eyes off it.
    fn drawn_pose((mut l, game): (Loaded, Game), fps: usize, secs: usize, drive: impl Fn(&mut Player, f32)) -> Vec<Vec<Mat4>> {
        let mut world = World::new();
        world.insert_resource(Settings { first_person: true, ..Default::default() });
        let mut view = first_person::FirstPerson::from_world(&mut world);
        let mut state = bevy::ecs::system::SystemState::<Query<&mut Transform>>::new(&mut world);
        let mut p = Player::new(OTHER);
        (p.controlled, p.fp_body, p.position.x) = (true, Some(first_person::Raise::default()), 4.5);
        let mut poses = vec![];
        for step in 0..secs * fps {
            drive(&mut p, step as f32 / fps as f32);
            step_player(&mut p, &l, &game, &[], 1.0 / fps as f32, &mut state.get_mut(&mut world));
            p.prev_xz = Vec2::new(p.position.x, p.position.z);
            p.loaded = Some(l);
            let at = view.begin(&p, &game, false).expect("seen from its eyes").at;
            let turn = camera::aim_turn(&p);
            p.rig.cut = true;
            camera::follow_object(&mut p.rig, at, turn, Vec3::ZERO, 1.0 / fps as f32, None);
            let model = Mat4::from_rotation_translation(Quat::from_rotation_y(p.yaw), p.position + Vec3::Y * (p.height + p.lift_now) - at);
            poses.push(first_person::drawn_world(&p).iter().map(|&bone| model * bone).collect());
            l = p.loaded.take().unwrap();
        }
        poses
    }

    /// The first gun's muzzle in those (`drawn_pose`), from the camera (m).
    fn drawn_muzzle(body: (Loaded, Game), fps: usize, secs: usize, drive: impl Fn(&mut Player, f32)) -> Vec<Vec3> {
        let gun = &body.0.weapons[0];
        let (hand, muzzle) = gun.in_hand.map(|(b, q, t)| (b, q * gun.muzzle.point + t)).unwrap();
        drawn_pose(body, fps, secs, drive).iter().map(|pose| pose[hand].transform_point3(muzzle)).collect()
    }

    /// `armed_hunter_lord`, or (not `his`) the same body without the Hunter Lord's run: any other character.
    fn hunter_lord_or_not(his: bool) -> (Loaded, Game) {
        let (mut l, game) = armed_hunter_lord();
        l.clips.dash_run = l.clips.dash_run.filter(|_| his);
        (l, game)
    }

    /// The Hunter Lord's round in the tests of his gun (#977): 2 s standing, in which the general idle is picked, 2 s of dash, 3 s running
    /// with the gun up, 2 s running with it down, and a stop.
    fn his_round(p: &mut Player, t: f32) {
        p.move_input = if (2.0..9.0).contains(&t) { Vec2::Y } else { Vec2::ZERO };
        p.sprint = (2.0..4.0).contains(&t);
        p.aim_hold = if (4.0..7.0).contains(&t) { 10.0 } else { 0.0 };
    }

    /// The farthest the muzzle goes in one of the steps from `from` to `to` s, and how far it goes across and up and down in them (m).
    fn muzzle_moves(off: &[Vec3], fps: usize, from: f32, to: f32) -> (f32, Vec2) {
        let steps = &off[(from * fps as f32) as usize - 1..(to * fps as f32) as usize];
        let (low, high) = steps[1..].iter().fold((Vec3::MAX, Vec3::MIN), |(low, high), o| (low.min(*o), high.max(*o)));
        (steps.windows(2).map(|w| w[0].distance(w[1])).fold(0.0, f32::max), (high - low).truncate())
    }

    /// #977: in the first-person view the deathmatch Hunter Lord's arms and gun go up and down with his eyes while he runs and dashes on
    /// his dash's clip, so the gun keeps its height under the camera while the clip takes his head up and down; and the run's heading comes
    /// in with its clip, so from his general idle the gun doesn't jump at the first step. The gun goes from one to the next of the idle, the
    /// dash, the gun-up run, the run and the stop in the blends' own time, at 15 steps a second and at 60. Without that run (every
    /// other character) it goes up and down with the head and jumps at the first step, as before.
    #[test]
    fn the_hunter_lords_gun_stays_with_his_eyes_as_he_runs() {
        // (the most in a step as each change comes, a tenth or less over what it is: into the dash, the gun up, down again, the stop. The
        // gun goes 0.54 to 0.8 m from one of these places to the next in a blend's 0.2 s, three steps at 15 a second)
        for (fps, most) in [(15, [0.42, 0.27, 0.285, 0.185]), (60, [0.135, 0.115, 0.096, 0.048])] {
            let off = drawn_muzzle(hunter_lord_or_not(true), fps, 11, his_round);
            for (k, most) in most.into_iter().enumerate() {
                let at = [2.0, 4.0, 7.0, 9.0][k];
                let (jump, _) = muzzle_moves(&off, fps, at, at + 0.6);
                assert!(jump < most, "{fps} a second, {}: {jump} m in a step", ["into the dash", "the gun up", "the gun down", "the stop"][k]);
            }
            for from in [3.0, 8.0] {
                let (_, swing) = muzzle_moves(&off, fps, from, from + 1.0);
                assert!(swing.y < 0.02, "{fps} a second: his gun under the camera from {from} s: {}", swing.y);
            }
            let other = drawn_muzzle(hunter_lord_or_not(false), fps, 11, his_round);
            let (jump, _) = muzzle_moves(&other, fps, 2.0, 2.6);
            assert!(jump > most[0], "{fps} a second: without his run the heading comes in at once: {jump} m in a step");
            let (_, swing) = muzzle_moves(&other, fps, 3.0, 4.0);
            assert!(swing.y > 0.1, "{fps} a second: and the gun goes up and down with the head: {}", swing.y);
        }
    }

    /// #977: with the gun up on the move the Hunter Lord's gun is held where it stands raised, with `GUN_UP_SWAY`'s 7% of the way his clip
    /// swings it, in a run, a diagonal run (on the aimed side steps' clip) and a run back alike, and comes out of each in the blend's own
    /// time. A view that begins in the middle of such a move holds it at once, as one on all along does: without that it swung with the clip
    /// until the gun came down. Any other character's goes with the clip.
    #[test]
    fn the_hunter_lords_gun_is_held_on_the_move_with_a_little_sway() {
        let sideways = |p: &mut Player, t: f32| {
            p.move_input = match t { t if t < 2.0 => Vec2::ZERO, t if (4.0..7.0).contains(&t) => Vec2::ONE, _ => Vec2::Y };
        };
        let backwards = |p: &mut Player, t: f32| {
            his_round(p, t);
            p.move_input *= if (4.0..7.0).contains(&t) { -1.0 } else { 1.0 };
        };
        for fps in [15, 60] {
            for (way, drive) in [("running", &his_round as &dyn Fn(&mut Player, f32)), ("a diagonal", &sideways), ("backing off", &backwards)] {
                let [his, other] = [true, false].map(|his| drawn_muzzle(hunter_lord_or_not(his), fps, 9, drive));
                let [(_, held), (_, own)] = [&his, &other].map(|off| muzzle_moves(off, fps, 5.0, 7.0));
                assert!(own.max_element() > 0.1, "{fps} a second, {way}: the clip's own swing: {own}");
                let share = held.length() / own.length();
                assert!((0.065..0.08).contains(&share), "{fps} a second, {way}: held to {held} of the clip's {own}");
                let (out, _) = muzzle_moves(&his, fps, 7.0, 7.6);
                assert!(out < if fps == 15 { 0.285 } else { 0.096 }, "{fps} a second, {way}: out of it by {out} m in a step");
                // (the view put up at 5.6 s, the gun up since 4.0)
                let late = drawn_muzzle(hunter_lord_or_not(true), fps, 7, |p, t| {
                    drive(p, t);
                    if (t - 5.6).abs() < 0.5 / fps as f32 {
                        p.fp_body = Some(first_person::Raise::default());
                    }
                });
                let from = (5.6 * fps as f32).round() as usize;
                let apart = late[from..].iter().zip(&his[from..]).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
                assert!(apart < 0.01, "{fps} a second, {way}: a view begun in it is {apart} m from one on all along");
            }
        }
    }

    /// #977: the Hunter Lord's gun, up on the move, comes down from where it is held straight to where he carries it next, as the view looks
    /// now: not by way of where it was drawn before it went up, as the view looked then (the view turned up or down meanwhile), nor of
    /// where the clips going out swing it (a stop in each quarter of a diagonal's), nor up to level first (looking down).
    #[test]
    fn the_hunter_lords_gun_comes_down_as_the_view_looks_now() {
        // (the farthest a gun goes in the 0.6 s after `from` from the straight line between its places at their start and end, m)
        let astray = |off: &[Vec3], fps: usize, from: f32| {
            let path = &off[(from * fps as f32) as usize - 1..((from + 0.6) * fps as f32) as usize];
            let (a, way) = (path[0], path[path.len() - 1] - path[0]);
            path.iter().map(|&o| o.distance(a + way * ((o - a).dot(way) / way.length_squared()).clamp(0.0, 1.0))).fold(0.0, f32::max)
        };
        for fps in [15, 60] {
            for (before, after) in [(0.6, -0.2), (0.0, -0.9)] {
                let round = |p: &mut Player, t: f32, first: f32| {
                    his_round(p, t);
                    p.sprint = false;
                    p.cam_pitch = if t < 5.0 { first } else { after };
                };
                let [turned, still] = [before, after].map(|first| drawn_muzzle(hunter_lord_or_not(true), fps, 9, |p, t| round(p, t, first)));
                let from = (6.5 * fps as f32) as usize;
                let apart = turned[from..].iter().zip(&still[from..]).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
                assert!(apart < 0.005, "{fps} a second, from {before} to {after} rad: {apart} m from where it goes with the view so all along");
                // (it goes 0.12 m off it, turning about his hands as it comes down; 0.17 and more by any of those other ways)
                let astray = astray(&turned, fps, 7.0);
                assert!(astray < 0.135, "{fps} a second, at {after} rad: {astray} m off the straight way down");
            }
            for stop in [6.0, 6.25, 6.5, 6.75] {
                let off = drawn_muzzle(hunter_lord_or_not(true), fps, 8, |p, t| {
                    p.move_input = if (2.0..stop).contains(&t) { Vec2::ONE } else { Vec2::ZERO };
                });
                let astray = astray(&off, fps, stop);
                assert!(astray < 0.03, "{fps} a second, a diagonal's stop at {stop} s: {astray} m off the straight way down");
            }
        }
    }

    /// #977: looking down as he runs and dashes, the Hunter Lord's arms and gun are `DASH_DOWN_DROP`'s 0.12 m lower than at the default
    /// look, where they would fill the picture, and none lower down to 0.2 rad. Any other character's stay.
    #[test]
    fn the_hunter_lords_gun_goes_lower_as_the_view_looks_down() {
        for fps in [15, 60] {
            // (how much lower than at the default look, the mean over a second of the dash)
            let height = |his: bool, pitch: f32| {
                let off = drawn_muzzle(hunter_lord_or_not(his), fps, 4, |p, t| {
                    his_round(p, t);
                    p.cam_pitch = pitch;
                });
                off[3 * fps..].iter().map(|o| o.y).sum::<f32>() / fps as f32
            };
            let level = [true, false].map(|his| height(his, 0.0));
            for (pitch, want) in [(-0.2, 0.0), (-0.4, 0.06), (-0.6, 0.12), (-0.9, 0.12), (-1.4, 0.12)] {
                let [his, other] = [level[0] - height(true, pitch), level[1] - height(false, pitch)];
                assert!(other.abs() < 0.01, "{fps} a second, {pitch} rad: any other character's {other} m lower");
                assert!((his - other - want).abs() < 0.003, "{fps} a second, {pitch} rad: his {his} m lower and any other's {other}, not {want} between them");
            }
        }
    }

    /// `hunter_lord_or_not`, he of a Shrike's flesh, with a cannon (#977): his first gun of the heavy guns' weapon-type (2), its FOREGRIP out by
    /// the left hand, which has a SUPPORT_HAND point 13 cm from it; and the clips that turn the right hand turn the neck instead, so both arms,
    /// as the game's clips do, and the left hand keeps its place by the gun. In his side steps' clip (6) the left arm swings 1.2 rad out and
    /// back twice, its hand up to 0.6 m from its place on the bar; in a reload's (1 s) once, and then the shoulder goes 0.4 m up and down again
    /// over a hand that stays by the gun, as the Hunter Lord's own reload has it back on the handle from a shoulder that isn't where the held
    /// arms' is.
    fn with_a_cannon(his: bool) -> (Loaded, Game) {
        use bf_viewer::bf::hash::h;
        let (mut l, mut game) = hunter_lord_or_not(his);
        l.flesh = if his { fx::SHRIKE } else { fx::FLESH };
        for (name, turns) in [(0x9782, &[0.6, 0.6][..]), (0x9783, &[0.8, 0.8]), (0x9785, &[0.6, 0.0, -0.6, 0.0, 0.6])] {
            turning(&mut game, name, &turns.iter().map(|&turn| (Vec3::Y * 0.5, turn)).collect::<Vec<_>>());
        }
        for target in l.model.anims.iter_mut().flat_map(|a| &mut a.targets).filter(|t| t.0 == h("Bip01 R Hand")) {
            *target = (h("Bip01 Neck"), target.1 + 0x10);
        }
        let (clavicle, upper) = (h("Bip01 L Clavicle"), h("Bip01 L UpperArm"));
        turning(&mut game, 0x9786, &[0.0, 1.2, 0.0, 1.2, 0.0].map(|turn| (Vec3::X * -0.15, turn)));
        l.model.anims[6].targets.push((upper, 0x9786));
        turning(&mut game, 0x9788, &[0.0, 0.0, 0.0, 0.4, 0.0].map(|up| (Vec3::X * -0.1 + Vec3::Y * up, 0.0)));
        turning(&mut game, 0x9789, &[(0.0, 0.0), (0.0, 1.2), (0.0, 0.0), (0.4, 0.0), (0.0, 0.0)].map(|(down, turn)| (Vec3::X * -0.15 + Vec3::NEG_Y * down, turn)));
        let (clip, targets) = (l.model.anims.len(), vec![(clavicle, 0x9788), (upper, 0x9789)]);
        l.model.anims.push(bf_viewer::bf::character::AnimDef { name: 0x9787, duration: 1.0, targets, event_channel: 0, root_height: None, move_speed: None });
        let arm: Vec<bool> = l.model.bones.iter().map(|&b| b == clavicle || b == upper).collect();
        l.reload_clips[0] = Some(OverlayClip { clip, duration: 1.0, events: vec![], mask: arm.clone(), upper: arm.clone(), whole: arm });
        l.weapons[0].def.weapon_type = 2;
        l.weapons[0].foregrip = Some(Hardpoint { point: CANNON_FOREGRIP, rot: Quat::IDENTITY });
        l.model.hardpoints.insert(weapon::SUPPORT_HAND, (12, Hardpoint { point: CANNON_HAND, rot: Quat::IDENTITY }));
        (l, game)
    }

    /// The FOREGRIP of `with_a_cannon`'s gun in its frame (m; 0.42 m left of its barrel, as the Minigun's), and the point of the left hand's
    /// SUPPORT_HAND in its bone's.
    const CANNON_FOREGRIP: Vec3 = Vec3::new(-0.42, 0.0, -0.16);
    const CANNON_HAND: Vec3 = Vec3::new(0.02, -0.03, -0.05);

    /// #977: the Hunter Lord's off hand is on the bar of the cannon he holds in every step of the view (`on_bar`, `take_hold`): standing, dashing,
    /// running with the gun up and down, stepping sideways, though that clip swings the hand off the gun, looking down and looking up, where the
    /// arm guard draws the arm from a shoulder it is too short from, and as he goes from one to the other. Its hold point is at the FOREGRIP's
    /// place along the bar and as far from the bar's middle, the arm stretched to no more than nine tenths of its length, and the elbow never
    /// jumps. A reload on the move takes the hand off it, and it is back as the reload's clip has it by the gun again.
    #[test]
    fn the_hunter_lords_off_hand_is_on_his_cannons_bar() {
        let sideways = |p: &mut Player, t: f32| {
            p.move_input = match t { t if t < 2.0 => Vec2::ZERO, t if (4.0..7.0).contains(&t) => Vec2::ONE, _ => Vec2::Y };
        };
        let standing = |p: &mut Player, t: f32| p.aim_hold = if (2.0..4.0).contains(&t) || t > 6.0 { 10.0 } else { 0.0 };
        // (the hand in the gun's frame, which is the other hand's; where its hold point is off the FOREGRIP, m out from the barrel along the bar; and how far
        // that point is from the bar's middle, 3 cm ahead of the FOREGRIP and 3.5 under it: `BAR_MIDDLE`)
        let held = |pose: &Vec<Mat4>| pose[8].inverse() * pose[12];
        let on_bar = |hand: Mat4| {
            let off = hand.transform_point3(CANNON_HAND) - CANNON_FOREGRIP;
            (-off.x, Vec2::new(off.y + 0.035, off.z + 0.03).length())
        };
        // (the elbow's most in a step: a tenth over what it goes here, 0.271 m at 15 a second and 0.0947 at 60. Standing he is bent forward, his eyes this
        // far ahead of his shoulders, m: 0.40 to 0.48 in the game's own as he fires. So the view moves his arms ahead to show them, and the guard draws the off
        // one from its own shoulder, too far back for it to reach the gun)
        for (fps, most) in [(15, 0.295), (60, 0.104)] {
            for (way, drive, bent) in [("ahead", &his_round as &dyn Fn(&mut Player, f32), 0.0), ("a diagonal", &sideways, 0.0), ("standing", &standing, 0.4)] {
                for pitch in [0.0, -0.9, 0.35, 0.6, 0.9] {
                    let (mut l, game) = with_a_cannon(true);
                    l.model.hardpoints.insert(bf_viewer::bf::hash::h("los"), (4, Hardpoint { point: Vec3::NEG_Z * bent, rot: Quat::IDENTITY }));
                    let poses = drawn_pose((l, game), fps, 11, |p, t| {
                        drive(p, t);
                        p.cam_pitch = pitch;
                    });
                    let first = held(&poses[0]);
                    let (out, middle) = on_bar(first);
                    assert!(out.abs() < 1e-3 && (middle - 0.0461).abs() < 1e-3, "{fps} a second, {way}, {pitch} rad: the hand {out} m along the bar and {middle} off its middle");
                    let moved = poses.iter().map(|pose| held(pose).to_cols_array().iter().zip(first.to_cols_array()).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max)).fold(0.0, f32::max);
                    let place = |pose: &Vec<Mat4>, bone: usize| pose[bone].w_axis.truncate();
                    let stretch = poses.iter().map(|pose| {
                        let [s, e, w] = [10, 11, 12].map(|b| place(pose, b));
                        s.distance(w) / (s.distance(e) + e.distance(w))
                    }).fold(0.0, f32::max);
                    let jump = poses[fps / 2..].windows(2).map(|w| place(&w[0], 11).distance(place(&w[1], 11))).fold(0.0, f32::max);
                    assert!(moved < 1e-3, "{fps} a second, {way}, {pitch} rad: the hand moves on the bar by {moved}");
                    assert!(stretch < 0.901, "{fps} a second, {way}, {pitch} rad: the arm stretched to {stretch} of its length");
                    assert!(jump < most, "{fps} a second, {way}, {pitch} rad: the elbow goes {jump} m in a step");
                }
            }
            let reload = drawn_pose(with_a_cannon(true), fps, 7, |p, t| {
                sideways(p, t);
                if (t - 5.0).abs() < 0.5 / fps as f32 {
                    p.reloading = Some(Reload { weapon: 0, time: 0.0, fill: 0, filled: true });
                }
            });
            // (how far the hand gets from its place on the bar, m)
            let off = |from: f32, to: f32| reload[(from * fps as f32) as usize..(to * fps as f32) as usize].iter()
                .map(|pose| held(pose).w_axis.distance(held(&reload[0]).w_axis)).fold(0.0, f32::max);
            let [before, during, back] = [off(4.0, 5.0), off(5.0, 5.6), off(5.9, 7.0)];
            assert!(before < 1e-3 && during > 0.2 && back < 2e-3, "{fps} a second: off the bar by {before} before a reload, {during} in it and {back} from its end on");
        }
    }

    /// #1010: everyone else who carries a cannon has the off hand on its bar in every step of the view too, each in a hold of its own
    /// (`first_person::handle_hold`): the Shrike Heavy, told by his flesh, on the FOREGRIP and rolled 45 degrees back round the bar, as the
    /// Hunter Lord; Tex, told by his model's SECOND_HAND, 0.1 m further in, moved 2.5 cm back and down toward the bar and rolled the same; and
    /// anyone else 1 cm in, unrolled. Standing, running and dashing, the gun up and down, looking level, down and up, the arm stretched to no
    /// more than nine tenths of its length and the elbow never jumping. A reload takes the hand off the bar, and it is back with its clip.
    #[test]
    fn everyone_holds_a_cannon_by_its_bar() {
        // (each one's way in, m, how far its hold point is from the bar's middle, 4.61 cm on the FOREGRIP's own line, and its roll, rad)
        let holders: [(&str, fn(&mut Loaded), f32, f32, f32); 3] = [
            ("the Shrike Heavy", |l| l.flesh = fx::SHRIKE, 0.0, 0.0461, 0.785),
            ("Tex", |l| _ = l.model.hardpoints.insert(weapon::SECOND_HAND, (12, Hardpoint { point: CANNON_HAND, rot: Quat::IDENTITY })), 0.1, 0.0539, 0.785),
            ("anyone else", |_| (), 0.01, 0.0461, 0.0),
        ];
        // (the hand in the gun's frame, whose bar is along x and its frame the hand's: how far in its hold point is, m, how far that is from the
        // bar's middle, and how far round the bar the hand is turned, rad)
        let held = |pose: &Vec<Mat4>| pose[8].inverse() * pose[12];
        let hold = |hand: Mat4| {
            let off = hand.transform_point3(CANNON_HAND) - CANNON_FOREGRIP;
            (off.x, Vec2::new(off.y + 0.035, off.z + 0.03).length(), hand.to_scale_rotation_translation().1.to_scaled_axis().x)
        };
        let standing = |p: &mut Player, t: f32| p.aim_hold = if (2.0..4.0).contains(&t) || t > 6.0 { 10.0 } else { 0.0 };
        for (who, make, inward, off, roll) in holders {
            let body = |bent: f32| {
                let (mut l, game) = with_a_cannon(false);
                make(&mut l);
                l.model.hardpoints.insert(bf_viewer::bf::hash::h("los"), (4, Hardpoint { point: Vec3::NEG_Z * bent, rot: Quat::IDENTITY }));
                (l, game)
            };
            // (the elbow's most in a step in the gun's frame, a tenth over what it goes here, 0.199 m at 15 a second and 0.0745 at 60. In the model's
            // space it goes further, 0.24 m at 60, with the gun: without the Hunter Lord's own rules the made-up body's heading comes in at once)
            for (fps, most) in [(15, 0.22), (60, 0.082)] {
                for (way, drive, bent) in [("ahead", &his_round as &dyn Fn(&mut Player, f32), 0.0), ("standing", &standing, 0.4)] {
                    for pitch in [0.0, -0.9, 0.6] {
                        let poses = drawn_pose(body(bent), fps, 11, |p, t| {
                            drive(p, t);
                            p.cam_pitch = pitch;
                        });
                        let at = format!("{who}, {fps} a second, {way}, {pitch} rad");
                        let first = held(&poses[0]);
                        let (along, middle, turned) = hold(first);
                        assert!((along - inward).abs() < 1e-3 && (middle - off).abs() < 1e-3, "{at}: the hand {along} m in along the bar and {middle} off its middle");
                        assert!((turned.abs() - roll).abs() < 1e-3, "{at}: turned {turned} rad round the bar");
                        let moved = poses.iter().map(|pose| held(pose).to_cols_array().iter().zip(first.to_cols_array()).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max)).fold(0.0, f32::max);
                        let place = |pose: &Vec<Mat4>, bone: usize| pose[bone].w_axis.truncate();
                        let stretch = poses.iter().map(|pose| {
                            let [s, e, w] = [10, 11, 12].map(|b| place(pose, b));
                            s.distance(w) / (s.distance(e) + e.distance(w))
                        }).fold(0.0, f32::max);
                        let elbow = |pose: &Vec<Mat4>| (pose[8].inverse() * pose[11]).w_axis.truncate();
                        let jump = poses[fps / 2..].windows(2).map(|w| elbow(&w[0]).distance(elbow(&w[1]))).fold(0.0, f32::max);
                        assert!(moved < 1e-3, "{at}: the hand moves on the bar by {moved}");
                        assert!(stretch < 0.901, "{at}: the arm stretched to {stretch} of its length");
                        assert!(jump < most, "{at}: the elbow goes {jump} m in a step");
                    }
                }
                let reload = drawn_pose(body(0.0), fps, 7, |p, t| {
                    his_round(p, t);
                    if (t - 5.0).abs() < 0.5 / fps as f32 {
                        p.reloading = Some(Reload { weapon: 0, time: 0.0, fill: 0, filled: true });
                    }
                });
                let off = |from: f32, to: f32| reload[(from * fps as f32) as usize..(to * fps as f32) as usize].iter()
                    .map(|pose| held(pose).w_axis.distance(held(&reload[0]).w_axis)).fold(0.0, f32::max);
                let [before, during, back] = [off(4.0, 5.0), off(5.0, 5.6), off(6.2, 7.0)];
                assert!(before < 1e-3 && during > 0.2 && back < 2e-3, "{who}, {fps} a second: off the bar by {before} before a reload, {during} in it and {back} after it");
            }
        }
    }

    /// #1010: as the clips take the hand off a cannon's bar it comes off from where it last was on it, and the hold doesn't go on after the bar
    /// (`first_person::raise`, `along`): in a diagonal whose clip has the off arm swung away and the gun 1.2 m ahead, as the game's run to the
    /// left begins, the off shoulder is at most 5 cm ahead of where the clips have it once their hand is off, the 4 cm it is ahead on the bar
    /// going. A hold that went on after the bar as it let go had it 10 cm ahead of there at 15 steps a second and 14 at 60.
    #[test]
    fn a_hand_comes_off_a_cannon_where_it_was() {
        use bf_viewer::bf::hash::h;
        let hand = |pose: &Vec<Mat4>| (pose[8].inverse() * pose[12]).transform_point3(CANNON_HAND).distance(CANNON_FOREGRIP);
        let led = [15, 60].map(|fps| {
            // (with a cannon, and with the same gun without a handle to hold, where the arm is the clips' all along)
            let [cannon, clips] = [2, 1].map(|weapon_type| {
                let (mut l, mut game) = with_a_cannon(false);
                l.weapons[0].def.weapon_type = weapon_type;
                turning(&mut game, 0x9786, &[(Vec3::X * -0.15, 1.2); 2]);
                turning(&mut game, 0x9790, &[(Vec3::new(0.1, 0.0, -1.2), 0.0); 2]);
                l.model.anims[6].targets.push((h("Bip01 R Clavicle"), 0x9790));
                drawn_pose((l, game), fps, 7, |p, t| p.move_input = if t < 4.0 { Vec2::Y } else { Vec2::ONE })
            });
            // (from the step in which the clips have the hand off the bar for good: `OFF_FAR`)
            cannon.iter().zip(&clips).skip(4 * fps).filter(|(_, own)| hand(own) > 0.32).map(|(held, own)| own[10].w_axis.z - held[10].w_axis.z).fold(f32::MIN, f32::max)
        });
        assert!(led.iter().all(|&m| m < 0.053), "the off shoulder is {led:?} m ahead of where the clips have it, at 15 and 60 a second");
    }

    /// #1010: with a cannon in hand anyone's run comes in by the poses' share of the blend, as the Hunter Lord's does with any gun
    /// (`first_person::heading_eased`): from the general idle, none of the stance's poses, the gun doesn't jump at the first step. The same gun
    /// without a handle to hold does, as before.
    #[test]
    fn a_cannon_doesnt_jump_as_a_run_begins() {
        // (the most in a step, a tenth over what a cannon goes here: 0.550 m at 15 a second and 0.172 at 60, where the gun without a handle goes
        // 0.743 and 0.579, all of it in the first step)
        for (fps, most) in [(15, 0.605), (60, 0.189)] {
            let [cannon, other] = [2, 1].map(|weapon_type| {
                let (mut l, game) = with_a_cannon(false);
                l.weapons[0].def.weapon_type = weapon_type;
                muzzle_moves(&drawn_muzzle((l, game), fps, 3, his_round), fps, 2.0, 2.6).0
            });
            assert!(cannon < most, "{fps} a second: a cannon goes {cannon} m in a step");
            assert!(other > most, "{fps} a second: a gun without a handle goes {other} m in a step");
        }
    }

    /// #1010: the Shrike Heavy's arms and gun go up and down with his eyes as he runs and dashes with a cannon (`first_person::runs_with_bar`,
    /// `run_share`), so with his fist out on the bar his forearm doesn't pass the camera once a stride: the gun keeps its height under the camera,
    /// `RUN_ARMS_DROP`'s 0.05 m lower than the clips have it on average, and up to `RUN_DOWN_DROP`'s 0.2 lower again looking down. With another
    /// gun he goes with the clip, and so does anyone else with a cannon; and in a diagonal, on the side steps' clip, so does he with the cannon.
    /// The cannon changed for a gun without a handle on the run, and back, his arms ease from one's place to the other's.
    #[test]
    fn the_shrike_heavys_cannon_stays_with_his_eyes_as_he_runs() {
        let (heavy, other) = (fx::SHRIKE, fx::FLESH);
        let body = |flesh: i64, weapon_type: i64| {
            let (mut l, game) = with_a_cannon(false);
            l.flesh = flesh;
            l.weapons[0].def.weapon_type = weapon_type;
            (l, game)
        };
        for fps in [15, 60] {
            for (from, to, what) in [(3.0, 4.0, "dashing"), (5.0, 7.0, "running with the gun up")] {
                let height = |flesh: i64, weapon_type: i64, pitch: f32| {
                    let off = drawn_muzzle(body(flesh, weapon_type), fps, to as usize, |p, t| {
                        his_round(p, t);
                        p.cam_pitch = pitch;
                    });
                    let own = &off[(from * fps as f32) as usize..];
                    (muzzle_moves(&off, fps, from, to).1.y, own.iter().map(|o| o.y).sum::<f32>() / own.len() as f32)
                };
                for (pitch, lower) in [(0.0, 0.05), (-0.2, 0.05), (-0.4, 0.15), (-0.6, 0.25), (-0.9, 0.25)] {
                    let ((his, at), (clip, clips_at)) = (height(heavy, 2, pitch), height(other, 2, pitch));
                    // (with the gun up it is turned about the eyes to the crosshair, and what the clip throws it up with it, so a little of that is left:
                    // up to 0.007 m of 0.16 level and 0.053 of 0.12 looking 0.9 rad down)
                    let most = if what == "dashing" { 0.001 } else { clip / 2.0 };
                    assert!(his < most && clip > 0.08, "{fps} a second, {what}, {pitch} rad: his cannon goes {his} m up and down, another's {clip}");
                    assert!((clips_at - at - lower).abs() < 0.005, "{fps} a second, {what}, {pitch} rad: his cannon {} m lower, not {lower}", clips_at - at);
                    assert_eq!(height(heavy, 1, pitch), height(other, 1, pitch), "{fps} a second, {what}, {pitch} rad: a gun without a handle in his hands and in another's");
                }
            }
            // (how far his gun is from another's, up and down, in each step)
            let apart = |drive: &dyn Fn(&mut Player, f32)| -> Vec<f32> {
                let [his, others] = [heavy, other].map(|flesh| drawn_muzzle(body(flesh, 2), fps, 9, drive));
                his.iter().zip(&others).map(|(a, b)| a.y - b.y).collect()
            };
            let diagonal = apart(&|p, t| p.move_input = if t < 2.0 { Vec2::ZERO } else { Vec2::ONE });
            assert!(diagonal.iter().all(|&y| y == 0.0), "{fps} a second: his cannon in a diagonal is another's");
            let switch = apart(&|p, t| {
                his_round(p, t);
                (p.weapon, p.cam_pitch) = (usize::from((5.0..6.0).contains(&t)), -0.9);
            });
            for from in [5.0, 6.0] {
                let s = &switch[(from * fps as f32) as usize - 1..((from + 0.6) * fps as f32) as usize];
                let (low, high) = s.iter().fold((f32::MAX, f32::MIN), |(a, b), &y| (a.min(y), b.max(y)));
                let step = s.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
                // (a tenth over what it goes in a step: 0.58 to 0.64 of the way at 15 a second, 0.18 to 0.19 at 60)
                let most = (high - low) * if fps == 15 { 0.7 } else { 0.21 };
                assert!(low < -0.25 && high > -0.001 && step < most, "{fps} a second, the gun changed at {from} s: from {low} to {high} m, {step} in a step");
            }
        }
    }

    /// #977: the Hunter Lord's cannon changed for another in a diagonal run, his arms held raised, and taken out of his hand and another given
    /// him 0.3 s later, as he swaps it for one on the ground (play_weapon_pickups.rs `release`, `grab`). His arms ease to the new gun's raised
    /// place, never past it, and his off hand goes from the one's bar to the other's, or comes off it and takes hold again, without a jump.
    #[test]
    fn the_hunter_lords_arms_ease_as_his_cannon_changes() {
        // (a tenth over what they take; the gun hand at the other gun's raised place at once would turn 0.2 rad, and the off hand, let go to the
        // clips' at once, go 0.11 m)
        for (fps, most) in [(15, [[0.068, 0.145, 0.091, 0.041], [0.020, 0.035, 0.086, 0.102]]), (60, [[0.0255, 0.058, 0.088, 0.051], [0.009, 0.022, 0.034, 0.031]])] {
            // (the second gun: a cannon that points 0.2 rad to the left in his hand, so his arms turn as far to the right to raise it, in it from
            // 4 to 5.5 s; or none, the slot a gun let go leaves, from 4 to 4.3)
            for (k, (what, to)) in [("another cannon", 5.5), ("none", 4.3)].into_iter().enumerate() {
                let (mut l, game) = with_a_cannon(true);
                l.weapons[1].def.weapon_type = 2;
                l.weapons[1].foregrip = l.weapons[0].foregrip;
                l.weapons[1].in_hand = (k == 0).then_some((8, Quat::from_rotation_y(0.2), Vec3::ZERO));
                // (each its own entity, as in play: the arms' places are kept by it, `first_person::Raise`)
                for (id, gun) in (1..).zip(&mut l.weapons) {
                    gun.entity = Entity::from_raw(id);
                }
                let poses = drawn_pose((l, game), fps, 7, |p, t| {
                    (p.move_input, p.weapon) = (if t < 2.0 { Vec2::ZERO } else { Vec2::ONE }, usize::from((4.0..to).contains(&t)));
                });
                let place = |pose: &Vec<Mat4>, bone: usize| pose[bone].w_axis.truncate();
                let turn = |pose: &Vec<Mat4>, bone: usize| pose[bone].to_scale_rotation_translation().1;
                // (the largest step in the 0.6 s after each change: his gun hand's, m and rad, and his off hand's and off elbow's, m)
                for from in [4.0, to] {
                    let s = &poses[(from * fps as f32) as usize - 1..((from + 0.6) * fps as f32) as usize];
                    let step = |f: &dyn Fn(&Vec<Mat4>, &Vec<Mat4>) -> f32| s.windows(2).map(|w| f(&w[0], &w[1])).fold(0.0, f32::max);
                    let steps = [step(&|a, b| place(a, 8).distance(place(b, 8))), step(&|a, b| turn(a, 8).angle_between(turn(b, 8))),
                                 step(&|a, b| place(a, 12).distance(place(b, 12))), step(&|a, b| place(a, 11).distance(place(b, 11)))];
                    for (j, step) in steps.into_iter().enumerate() {
                        assert!(step < most[k][j], "{fps} a second, {what} at {from} s: his {} by {step} in a step", ["gun hand", "gun hand's turn", "off hand", "off elbow"][j]);
                    }
                }
                // (how far to the right his gun hand points, rad: at rest with the one, with the other, and the farthest it goes in the change)
                let right: Vec<f32> = poses.iter().map(|pose| { let d = pose[8].transform_vector3(Vec3::NEG_Z); d.x.atan2(-d.z) }).collect();
                let between = |from: f32, to: f32| right[(from * fps as f32) as usize..(to * fps as f32) as usize].iter().fold((f32::MAX, f32::MIN), |(a, b), &r| (a.min(r), b.max(r)));
                let ((_, one), (_, other), (_, far)) = (between(3.0, 4.0), between(4.7, 5.5), between(4.0, 5.0));
                if k == 0 {
                    assert!(other - one > 0.15 && far < other + 0.02, "{fps} a second: from {one} to {other} rad, at most {far}");
                }
            }
        }
    }

    /// #932: `step_player` counts the cautious-idle timer down for every character, one with no brain too (FUN_001195c0 at 0x1197ec,
    /// in the movement step every character's update runs), so its look-around ends and it takes the general idle again. With the
    /// count kept to characters with a brain, as before, the timer stayed where it was set and the pick stayed the cautious idle.
    #[test]
    fn a_character_with_no_brain_counts_its_cautious_timer_down() {
        let (l, game) = two_gun_body();
        let mut world = World::new();
        let mut state = bevy::ecs::system::SystemState::<Query<&mut Transform>>::new(&mut world);
        let mut p = Player::new(OTHER);
        p.sensor.idle_cautious = 3.0;
        assert!(p.brain.is_none() && idle_pick::applies(&p));
        // (the body's one clip is 1 s long: a pick a second)
        let mut step = |p: &mut Player| step_player(p, &l, &game, &[], 1.0 / 15.0, &mut state.get_mut(&mut world));
        for _ in 0..30 {
            step(&mut p);
        }
        assert!((p.sensor.idle_cautious - 1.0).abs() < 1e-3, "two seconds gone: {}", p.sensor.idle_cautious);
        assert_eq!(p.enemy.idle.motion(), idle_pick::Idle::Cautious);
        for _ in 0..60 {
            step(&mut p);
        }
        assert_eq!(p.sensor.idle_cautious, 0.0, "run out");
        assert_eq!(p.enemy.idle.motion(), idle_pick::Idle::General);
    }

    /// #297 (FUN_0011aa20): Flint's and Hawk's guns (pickup mode 1) take their slot's stance,
    /// Brutus's and Tex's (2, 3) their class's, so a rifle in Tex's second slot is held as a
    /// rifle; a type of any other mode holds everything in the first.
    #[test]
    fn a_gun_takes_its_stance_by_the_pickup_mode() {
        // (WTYPE: 0 pistol, 1 rifle, 2 cannon)
        assert_eq!([stance_for(1, 1, 0), stance_for(1, 0, 1), stance_for(1, 2, 1)], [0, 1, 1]);
        for mode in [2, 3] {
            assert_eq!([stance_for(mode, 1, 0), stance_for(mode, 1, 1), stance_for(mode, 2, 0), stance_for(mode, 2, 1)], [0, 0, 1, 1]);
        }
        assert_eq!([stance_for(0, 2, 1), stance_for(4, 1, 1)], [0, 0]);
    }

    /// #297 (0x14c5d0, FUN_00123fa0, FUN_0014d470 / d500 / d570): each slot keeps its own stow
    /// hardpoint but Tex's, whose stowed gun is on place 0 (0xff4c691b, his left ramp) whichever
    /// slot is drawn; his switch clip's events take the gun let go from place 1 through 2 to 0.
    #[test]
    fn tex_stows_on_his_left_ramp_whichever_slot() {
        // Brutus, Flint, Hawk: no swap at the draw, slot 1 on place 0 and slot 2 on 1
        for mode in [1, 2] {
            for in_hand in [0, 1] {
                let mut s = StowPlaces::default();
                s.draw(mode, in_hand);
                assert_eq!(s.place, [0, 1]);
            }
        }
        // Tex drawn with slot 1: slot 2's gun on place 0
        let mut s = StowPlaces::default();
        s.draw(3, 0);
        assert_eq!((s.place, s.swapped), ([1, 0], true));
        // his switch to slot 2: slot 1's gun goes on place 1 at the drop, then the clip's events
        // (ed585109 at 1.20 s, f18780b8 at 1.37-1.40 s) take it through 2 to 0
        assert!(s.event(EV_STOW_ADVANCE));
        assert_eq!(s.place, [2, 1]);
        assert!(s.event(EV_STOW_SETTLE));
        assert_eq!((s.place, s.swapped), ([0, 1], false));
        // the draw finds them laid out for slot 2 in hand: nothing to do; and back to slot 1
        s.draw(3, 1);
        assert_eq!(s.place, [0, 1]);
        s.event(EV_STOW_ADVANCE);
        s.event(EV_STOW_SETTLE);
        assert_eq!((s.place, s.swapped), ([1, 0], true));
        // drawn with slot 2 (BF_START_WEAPON=1): slot 1's gun on place 0 as it is
        let mut s = StowPlaces::default();
        s.draw(3, 1);
        assert_eq!(s.place, [0, 1]);
        // the swap event, and an event that isn't one
        s.event(EV_STOW_SWAP);
        assert_eq!((s.place, s.swapped), ([1, 0], true));
        assert!(!s.event(EV_DROP_WEAPON));
        assert_eq!(s.of(1), Some(0));
        assert_eq!(s.of(2), None);
    }

    /// #229: the seed is the old product for the numbers that fitted, and a number past the old
    /// limit (2^32 / 104729, about 41,010) wraps instead of overflowing.
    #[test]
    fn shot_seed_wraps_past_the_old_limit() {
        for (c, id) in [(0usize, None), (3, None), (2, Some(1u32)), (1, Some(20_000)), (3, Some(41_000))] {
            assert_eq!(shot_seed(c, id), c as u32 * 7919 + id.map_or(0, |n| n * 104_729));
        }
        assert_eq!(shot_seed(3, Some(41_011)), (3u64 * 7919 + 41_011 * 104_729) as u32);
        assert_eq!(shot_seed(4, Some(u32::MAX)), (4u64 * 7919 + u32::MAX as u64 * 104_729) as u32);
    }

    /// #237 (FUN_002312e0): an instant ray's beam at the muzzle along the ray, its user parameter
    /// the length over 200 m and 1 past it; scoped, from 0.25 m right of the eye and 0.1 m below,
    /// aimed at the ray's end.
    #[test]
    fn a_beam_spans_the_ray() {
        let shot = |dist: f32, scoped: bool| Shot { weapon: 0, origin: Vec3::new(1.0, 2.0, 3.0), dir: Vec3::NEG_Z, dist, hit: true, speed: INSTANT_SHOT,
                                                    flight: 0, hit_fx: 0, damage: [1.0, 2.0], damage_type: 0, ammo: 0, decal: 0, normal: Vec3::Z, breakable: None, struck_pose: None,
                                                    falloff: 0, range: 300.0, bolt: false, body: false, pass: false, scoped, past_ride: false };
        let (place, sp) = beam_line(&shot(27.0, false));
        assert!(place.translation.distance(Vec3::new(1.0, 2.0, 3.0)) < 1e-6);
        assert!(place.forward().as_vec3().distance(Vec3::NEG_Z) < 1e-6);
        assert!((sp - 0.135).abs() < 1e-6);
        assert_eq!(beam_line(&shot(250.0, false)).1, 1.0);
        // scoped: right is +x and up +y for a ray along -z
        let (place, sp) = beam_line(&shot(25.0, true));
        let from = Vec3::new(1.25, 1.9, 3.0);
        assert!(place.translation.distance(from) < 1e-6);
        let end = Vec3::new(1.0, 2.0, 3.0 - 25.0);
        assert!(place.forward().as_vec3().distance((end - from).normalize()) < 1e-6);
        assert!((sp - 0.125).abs() < 1e-6);
    }

    /// A deathmatch character's own type (`Rules::character_type`): `seat_deathmatch_type` gives the
    /// player its type and its type's HUD place (h_072ab4af: slot 2 is Flint's place, 1), and a type
    /// not loaded keeps the slot's own.
    #[test]
    fn a_deathmatch_character_takes_its_own_type_and_hud_place() {
        use bf_viewer::bf::character_type::CharacterType;
        let mut game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        let kind = 0x055A_CB5F;
        game.character_types.insert(kind, CharacterType { key: kind, footstep_type: 2, hitpoints: 80.0, ..default() });
        let mut p = Player::new(3);
        assert_eq!((p.kind, p.character, p.own_type()), (squad_type(3), 3, false));
        seat_deathmatch_type(&game, &mut p, kind);
        assert_eq!((p.kind, p.character, p.own_type()), (kind, 1, true), "its type, Flint's place");
        let mut p = Player::new(3);
        seat_deathmatch_type(&game, &mut p, 0xDEAD_BEEF);
        assert_eq!((p.kind, p.character), (squad_type(3), 3), "a type not loaded: the slot's own");
    }

    /// The squad page's member order is not the radar's: each character stands at its type's HUD
    /// slot (h_072ab4af), as the test map's predefined squads seat them (play_testsquad.rs
    /// `seat`): Tex's place for slot 1, Flint's 2, Brutus's 3, Hawk's 4.
    #[test]
    fn a_squad_is_seated_by_its_types_hud_slots() {
        // (slots in the squad's member order -> the place each member takes)
        assert_eq!(seat_places([2, 4, 1, 3]), Some([1, 2, 3, 0]));
        // (the campaign's own seats are each place once)
        assert_eq!(seat_places([3, 2, 4, 1]), Some([0, 1, 2, 3]));
        // (not the four slots once each: no seating)
        assert_eq!(seat_places([1, 1, 2, 3]), None);
        assert_eq!(seat_places([0, 2, 3, 4]), None);
    }

    /// #444's review: the gait's pick (#363) goes by whose walk turned the view, not by the type. A view the
    /// stick's walk turned (`avoid::view_turn`: the squad's follow, `squad_ai`) is the gait's for a squad type and
    /// for a type of its own alike (a level character following, a following test map NPC, #302's squad member of
    /// another type); one a brain goal's walk turned (`avoid::drive_view_turn`: its drive moves the body) is not,
    /// nor one left unturned this frame, nor the controlled character's.
    #[test]
    fn the_gait_picks_against_a_view_the_stick_turned() {
        let dt = 1.0 / 30.0;
        for kind in [squad_type(0), 0x1234_5678] {
            let mut m = Player::new(1);
            m.kind = kind;
            assert_eq!(m.own_type(), kind == 0x1234_5678);
            avoid::view_turn(&mut m, Vec2::X, 1.0, dt);
            assert!(stick_view(&m).is_some_and(|v| !v.driven), "h_{kind:08x}: the stick's walk");
            avoid::drive_view_turn(&mut m, Vec2::X, 1.0, dt);
            assert!(m.router.avoid.view.is_some_and(|v| v.driven) && stick_view(&m).is_none(), "h_{kind:08x}: a brain goal's walk");
            avoid::view_turn(&mut m, Vec2::X, 1.0, dt);
            assert!(stick_view(&m).is_some(), "h_{kind:08x}: the stick's walk again");
            m.controlled = true;
            assert_eq!(stick_view(&m), None, "the controlled character's");
            m.controlled = false;
            m.router.avoid.tick(dt);
            assert_eq!(stick_view(&m), None, "not turned this frame");
        }
    }

    /// #539: the AI's drop stop leaves a move at an edge its part along the edge. The edge is the
    /// line x = 1 with the drop beyond it, a character 0.5 m short of it, and a step that goes over
    /// the drop by `ledge_ahead`'s rule (the first probe at 0.4 m, or the last two at 0.8 and
    /// 1.2 m, which refuses moves within 51 degrees of the normal): a move at 45 degrees to it
    /// slides along it; one straight at it, within 17 degrees of it (under `LEDGE_SLIDE_MIN` of the
    /// move along the edge) or on a point of ground with a drop all round is held; and the slid
    /// step heads neither over the edge nor back from it by more than 1% of a move.
    #[test]
    fn a_move_at_a_drop_slides_along_the_edge() {
        let at = Vec2::new(0.5, 0.0);
        let blocked = |d: Vec2| {
            let over = |t: f32| (at + d * t).x > 1.0;
            over(LEDGE_PROBE[0]) || (over(LEDGE_PROBE[1]) && over(LEDGE_PROBE[2]))
        };
        let slid = slide_along(Vec2::new(0.3, -0.3), blocked).expect("the part along the edge");
        assert!(slid.x.abs() < 0.003 && (slid.y + 0.3).abs() < 0.003, "slid {slid}");
        assert_eq!(slide_along(Vec2::new(0.3, 0.0), blocked), None, "straight at the edge");
        // (20 degrees off the normal: a third of the move is along the edge, over the 0.3 it must
        // keep, and that is all it keeps)
        let slid = slide_along(Vec2::new(0.3, -0.109), blocked).expect("nearly at the edge");
        assert!(slid.x.abs() < 0.003 && (slid.y + 0.109).abs() < 0.003, "slid {slid}");
        // (10 degrees off the normal, either way: under a fifth of the move is along the edge, under
        // the 0.3 it must keep, so it is held whole, as on main)
        assert_eq!(slide_along(Vec2::new(0.3, -0.053), blocked), None, "10 degrees off the normal");
        assert_eq!(slide_along(Vec2::new(0.3, 0.053), blocked), None, "10 degrees off it, the other way");
        assert_eq!(slide_along(Vec2::new(0.3, 0.0), |_| true), None, "a drop all round");
        // (the other way along the edge)
        let slid = slide_along(Vec2::new(0.3, 0.3), blocked).expect("the other way");
        assert!(slid.x.abs() < 0.003 && (slid.y - 0.3).abs() < 0.003, "slid {slid}");
        // no creep over the edge: at every angle the drop refuses the slid step keeps under 1% of a
        // 0.3 m move heading over the edge or back from it, where the 10-degree turns alone left
        // up to 7%; and what it keeps of the move is its part along the edge, to the millimetre.
        // The limit: a move within 17 degrees of the normal is held whole and one 18 or more off
        // slides (between them the normal's 0.3 degrees of error decides: asin 0.3 is 17.5)
        for tenths in -500..=500 {
            let degrees = tenths as f32 * 0.1;
            let moved = Vec2::from_angle(degrees.to_radians()) * 0.3;
            let slid = slide_along(moved, blocked);
            if degrees.abs() < 17.0 {
                assert_eq!(slid, None, "a move at {degrees} degrees is held");
            } else if degrees.abs() > 18.0 {
                assert!(slid.is_some(), "a move at {degrees} degrees slides");
            }
            if let Some(slid) = slid {
                assert!(slid.x.abs() < 0.003 && (slid.y - moved.y).abs() < 0.003, "a move at {degrees} degrees slid {slid}");
            }
        }
    }

    #[test]
    fn a_class_base_names_a_campaign_archive_or_an_option_squad_library() {
        // (the classes made from campaign types: "edward kingman@m03_c")
        assert_eq!(base_target("edward kingman@m03_c"), Some(BaseTarget::Archive("m03_c")));
        // (the V-Squad's Confed Marine: the Ferguson Platoon's deathmatch type, mp_common/sdm_ferg)
        assert_eq!(base_target("confed marine@mp_common/sdm_ferg"), Some(BaseTarget::Library("sdm_ferg")));
        assert_eq!(base_target("no archive"), None);
    }

    /// #919: a character put on a start point that is in a wall walks out of it. The ground rises to the west (0.25 m a metre)
    /// under a wall leaning out over it by 15 degrees, facing west, its head against it at x -0.6: going west, `ground_walk`
    /// takes each step up out of the wall and the ground loop's own test its last one, as it doesn't for one that came there
    /// otherwise; neither for one going on into the wall. Clear of the wall it's held as anyone is, in it again too.
    #[test]
    fn a_character_put_in_a_wall_steps_up_out_of_it() {
        let lean = 15f32.to_radians().tan() * 3.0;
        let quad = |p: Vec3, q: Vec3, r: Vec3, s: Vec3| [([p, r, q], 0u8), ([p, s, r], 0u8)];
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let mut tris = quad(at(0.0, 0.0, -4.0), at(-lean, 3.0, -4.0), at(-lean, 3.0, 4.0), at(0.0, 0.0, 4.0)).to_vec();
        tris.extend(quad(at(0.0, 0.0, 4.0), at(-8.0, 2.0, 4.0), at(-8.0, 2.0, -4.0), at(0.0, 0.0, -4.0)));
        let a = world::Arena::flat(0.0).with_piece(&tris, Mat4::IDENTITY).0;
        let ground = |x: f32| -0.25 * x;
        assert!(a.floor_at(-0.6, 0.0, 1.0, world::Mover::Player).is_some_and(|f| (f.0 - ground(-0.6)).abs() < 1e-3), "the rising ground");
        // (where a move from x `from` to `to` ends, and whether its last step up is taken)
        let go = |u: &mut Player, from: f32, to: f32| {
            u.prev_xz = Vec2::new(from, 0.0);
            u.position = Vec3::new(to, ground(from) - GROUND, 0.0);
            ground_walk(&a, u, ground(from));
            let x = u.position.x;
            (x, steps_up(&a, u, Vec3::new(from, ground(from), 0.0), Vec3::new(to, ground(to), 0.0)))
        };
        let mut u = Player::new(3);
        assert_eq!(go(&mut u, -0.6, -0.9), (-0.6, false), "one that isn't on its start point: held");
        u.start_wall = true;
        leave_start_wall(&a, &mut u, ground(-0.6));
        assert!(u.start_wall, "in the wall it was put in");
        assert_eq!(go(&mut u, -0.6, -0.9), (-0.9, true), "out of it");
        let up = |from: f32, to: f32| steps_up(&a, &u, Vec3::new(from, ground(-0.6), 0.0), Vec3::new(to, ground(-0.6) + 0.05, 0.0));
        assert!(!up(-0.6, -0.55) && !up(-1.2, -0.8), "not further into it, nor into it from outside");
        u.prev_xz = Vec2::new(-1.2, 0.0);
        leave_start_wall(&a, &mut u, ground(-1.2));
        assert!(!u.start_wall, "clear of it");
        assert_eq!(go(&mut u, -0.6, -0.9), (-0.6, false), "in it again: held as anyone is");
    }

    /// #915: `bot_climb`, a deathmatch bot's feet climbed along its move where the frame's test finds no floor within a
    /// step of them at the end. On a 60-degree slope of the map editor's ground (walkable: under 65), a 15 fps dash's
    /// 0.45 m up it rises 0.78 m, over a step, and the frame's test finds no floor at the end; the climb's steps of at most
    /// GROUND_STEP each rise under one, and from the feet it leaves the end's floor is found. It never takes the feet down:
    /// down the slope, or a move on the flat, leaves them where they were, and so does a move it doesn't follow (one over
    /// 1 m, a put).
    #[test]
    fn a_bot_s_feet_climb_a_steep_slope_with_its_move() {
        use bf_viewer::arena::GroundGrid;
        let grid = GroundGrid { origin: Vec2::splat(-8.0), spacing: 1.0, cells: 16 };
        let rise = 60f32.to_radians().tan();
        let ground = |x: f32| x.max(0.0) * rise;
        let heights: Vec<f32> = (0..grid.side().pow(2)).map(|k| ground((k % grid.side()) as f32 - 8.0)).collect();
        let a = world::Arena::ending_at_ground(grid, &heights, 0.0);
        let mut u = Player::new(3);
        let mut moved = |from: f32, to: f32| {
            u.prev_xz = Vec2::new(from, 0.0);
            u.position = Vec3::new(to, ground(to) - GROUND, 0.0);
            bot_climb(&a, &u, ground(from))
        };
        let (from, to) = (1.0, 1.45);
        assert!(a.floor_at(to, 0.0, ground(from) + STEP_UP, world::Mover::Ai).is_none(), "the frame's own test finds no floor");
        let feet = moved(from, to);
        assert!(feet > ground(from) + STEP_UP - 0.2 && feet < ground(to), "climbed to the last step's floor: {feet}");
        let end = a.floor_at(to, 0.0, feet + STEP_UP, world::Mover::Ai).map(|f| f.0);
        assert!(end.is_some_and(|g| (g - ground(to)).abs() < 1e-3), "the end's floor found from the climbed feet: {end:?}");
        assert_eq!(moved(to, from), ground(to), "down the slope: where they were");
        assert_eq!(moved(-4.0, -3.55), 0.0, "on the flat");
        assert_eq!(moved(1.0, 2.2), ground(1.0), "a move over 1 m isn't followed");
    }

    /// #942: `bot_descend`, a deathmatch bot's feet carried down a slope it stays on where the frame's one test starts a fall. Down a
    /// 42-degree slope of the map editor's ground (mp6's south hill at its steepest) a 15 fps dodge's 1.16 m ends 1.04 m under the
    /// feet, over a step: carried to the floor there. Off a deck 2 m high, whose face is too steep to stand on, the same dodge finds
    /// no floor within a step on its way: the feet as they stood, for the fall. So they stay on the flat, up the slope, for a move
    /// that ends within a step of them and for one longer than BOT_MOVE_MOST.
    #[test]
    fn a_bot_s_feet_follow_a_slope_down_with_its_move() {
        use bf_viewer::arena::GroundGrid;
        let grid = GroundGrid { origin: Vec2::splat(-8.0), spacing: 0.25, cells: 64 };
        let fall = 42f32.to_radians().tan();
        let arena = |ground: &dyn Fn(f32) -> f32| {
            let heights: Vec<f32> = (0..grid.side().pow(2)).map(|k| ground((k % grid.side()) as f32 * 0.25 - 8.0)).collect();
            world::Arena::ending_at_ground(grid, &heights, 0.0)
        };
        let mut u = Player::new(3);
        let mut moved = |a: &world::Arena, from: f32, to: f32, feet: f32| {
            u.prev_xz = Vec2::new(from, 0.0);
            u.position = Vec3::new(to, feet - GROUND, 0.0);
            bot_descend(a, &u, feet)
        };
        let hill = |x: f32| 4.0 - x.max(0.0) * fall;
        let a = arena(&hill);
        let end = moved(&a, 1.0, 2.16, hill(1.0));
        assert!((end - hill(2.16)).abs() < 1e-3 && hill(1.0) - end > STEP_UP, "carried down to the slope's floor: {end}");
        assert_eq!(moved(&a, 1.0, 1.4, hill(1.0)), hill(1.0), "an end within a step is the ground loop's own");
        assert_eq!(moved(&a, 2.16, 1.0, hill(2.16)), hill(2.16), "up the slope");
        assert_eq!(moved(&a, -3.0, -1.84, 4.0), 4.0, "on the flat");
        assert_eq!(moved(&a, 0.5, 2.6, hill(0.5)), hill(0.5), "a move over BOT_MOVE_MOST isn't followed");
        let deck = arena(&|x: f32| if x > 0.0 { 2.0 } else { 4.0 });
        assert_eq!(moved(&deck, -0.5, 0.66, 4.0), 4.0, "off a deck: a fall");
    }

    /// #915: `bot_lift`, a deathmatch bot's feet lifted onto a floor over a step: on a 0.25 m grid of the map editor's
    /// ground, a step at x 0 of 0.6 m (its face 67 degrees, a wall to the floor test) and one at x 2 of 0.6 m more, 1.2 m
    /// over the bottom; past x 4 the map ends. A bot over the first step's top with its feet at the bottom is lifted onto
    /// it, also where it stands on a floor within a step (`stands`: a layer of ground under that one, which a height grid
    /// can't have); its feet at the bottom, over the second step's top, two steps' reach doesn't get there; past the map's
    /// end there's nothing to lift it onto. Over the first step's face, its middle 0.2 m short of the top, the ring round
    /// its middle reaches the top: lifted there with no floor within a step of its feet, not with one.
    #[test]
    fn a_bot_under_a_step_s_floor_is_lifted_onto_it() {
        use bf_viewer::arena::GroundGrid;
        let grid = GroundGrid { origin: Vec2::new(-4.0, -4.0), spacing: 0.25, cells: 32 };
        let ground = |x: f32| if x >= 2.0 { 1.2 } else if x >= 0.0 { 0.6 } else { 0.0 };
        let heights: Vec<f32> = (0..grid.side().pow(2)).map(|k| ground((k % grid.side()) as f32 * 0.25 - 4.0)).collect();
        let a = world::Arena::ending_at_ground(grid, &heights, 0.0);
        let mut u = Player::new(3);
        let mut lift = |x: f32, feet: f32, stands: bool| {
            u.position = Vec3::new(x, feet - GROUND, 0.0);
            bot_lift(&a, &u, feet, stands)
        };
        let on = |g: Option<f32>, h: f32| g.is_some_and(|g| (g - h).abs() < 1e-3);
        assert!(a.floor_at(0.6, 0.0, STEP_UP, world::Mover::Ai).is_none(), "the frame's own test finds no floor");
        assert!(on(lift(0.6, 0.0, false), 0.6), "onto the first step");
        assert!(on(lift(0.6, 0.0, true), 0.6), "onto the first step with a floor within a step too");
        assert_eq!(lift(2.6, 0.0, false), None, "the second's 1.2 m up");
        assert!(on(lift(2.6, 0.6, false), 1.2), "from the first step's top");
        assert_eq!(lift(5.0, 0.6, false), None, "past the map's end");
        assert!(a.floor_at(-0.2, 0.0, 2.0, world::Mover::Ai).is_none(), "the face isn't a floor");
        assert!(on(lift(-0.2, 0.0, false), 0.6), "the ring's floor, with none within a step");
        assert_eq!(lift(-0.2, 0.0, true), None, "not the ring's with a floor within a step");
    }

    /// #915: `bot_ground`, a deathmatch bot's floor with the ledge grace before a fall. On a 0.1 m grid of the map editor's
    /// ground at 0, a crack along z 0.3 m wide at the top (x -0.1 to 0.2), its bottom 2 m down between x 0 and 0.1, and a
    /// trench 2 m wide (x 1 to 3), as deep. Over the crack's bottom the floor under the middle is the bottom, a fall;
    /// the ring round the middle stands on the rims. Over the trench's bottom the ring is in the trench too: the bottom.
    /// On the flat, the floor under the middle; past the map's end, none.
    #[test]
    fn a_bot_stands_over_a_crack_on_its_rims() {
        use bf_viewer::arena::GroundGrid;
        let grid = GroundGrid { origin: Vec2::new(-3.2, -3.2), spacing: 0.1, cells: 64 };
        let ground = |x: f32| if (-0.05..0.15).contains(&x) || (1.0..3.05).contains(&x) { -2.0 } else { 0.0 };
        let heights: Vec<f32> = (0..grid.side().pow(2)).map(|k| ground((k % grid.side()) as f32 * 0.1 - 3.2)).collect();
        let a = world::Arena::ending_at_ground(grid, &heights, 0.0);
        let floor = |x: f32| bot_ground(&a, x, 0.0, 0.0, LEDGE_GRACE * BODY_RADIUS, world::Mover::Ai).map(|f| f.0);
        let at = |g: Option<f32>, h: f32| g.is_some_and(|g| (g - h).abs() < 1e-3);
        assert!(at(a.floor_at(0.05, 0.0, STEP_UP, world::Mover::Ai).map(|f| f.0), -2.0), "the floor under the middle: the crack's bottom");
        assert!(at(floor(0.05), 0.0), "over the crack, on its rims: {:?}", floor(0.05));
        assert!(at(floor(2.0), -2.0), "over the trench, its bottom: {:?}", floor(2.0));
        assert!(at(floor(-1.0), 0.0), "on the flat");
        assert_eq!(floor(4.0), None, "past the map's end");
    }

    /// #1057: a deathmatch bot walks across a dip narrower than its ledge grace's ring whose far side would be a wall to it
    /// down there (`over_dip`), on the shape of mp2's ground by h_ee91855a: level at 0 up to x 0, 0.6 m down to x 0.35 and
    /// there a side up to level ground at 0.1, 0.7 m over the dip's bottom. Moved as the movement moves it, its body swept
    /// (`Arena::move_body`) and its feet put on the floor there, it gets across with Hawk's grace (0.24 m) and with Brutus's
    /// (0.4 m), at 3 and 6 m/s at 60 frames a second and at 6 at 15, its feet less than 0.45 m down. On the way back it
    /// comes down the side and up the bank. In a dip a metre wider it goes to the bottom, and the side holds it there. One
    /// no deeper than a step it goes down into and up again.
    #[test]
    fn a_bot_walks_across_a_dip_that_would_hold_it() {
        let who = world::Mover::Ai;
        // (the ground's height along x, 8 m wide, 30 m over the floor)
        let arena = |profile: &[(f32, f32)]| {
            let v = |(x, y): (f32, f32), z: f32| Vec3::new(x, y, z);
            let tris: Vec<_> = profile.windows(2).flat_map(|w| {
                [([v(w[1], 4.0), v(w[1], -4.0), v(w[0], -4.0)], 0u8), ([v(w[1], 4.0), v(w[0], -4.0), v(w[0], 4.0)], 0u8)]
            }).collect();
            world::Arena::flat(-30.0).with_piece(&tris, Mat4::IDENTITY).0
        };
        // (from x `from` by `step` m a frame, 4 m in all: where it gets and the lowest its feet were)
        let walk = |a: &world::Arena, grace: f32, from: f32, step: f32| {
            let mut at = Vec2::new(from, 0.0);
            let mut feet = a.floor_at(from, 0.0, 1.0, who).unwrap().0;
            let mut low = feet;
            for _ in 0..(4.0 / step.abs()) as usize {
                at = a.move_body(at, at + Vec2::X * step, BODY_RADIUS, feet, feet + BODY_HEIGHT, STEP_UP, None, who);
                feet = bot_ground(a, at.x, at.y, feet, grace, who).unwrap().0;
                low = low.min(feet);
            }
            (at.x, low)
        };
        let dip = arena(&[(-6.0, 0.0), (0.0, 0.0), (0.35, -0.6), (0.36, 0.1), (6.0, 0.1)]);
        let wide = arena(&[(-6.0, 0.0), (0.0, 0.0), (0.35, -0.6), (1.35, -0.6), (1.36, 0.1), (6.0, 0.1)]);
        let shallow = arena(&[(-6.0, 0.0), (0.0, 0.0), (0.35, -0.45), (0.36, -0.05), (6.0, -0.05)]);
        for grace in [LEDGE_GRACE * 0.3, LEDGE_GRACE * 0.5] {
            for step in [0.05, 0.1, 0.4] {
                let what = format!("the grace {grace}, by {step} m");
                let (x, down) = walk(&dip, grace, -1.0, step);
                assert!(x > 2.0 && down > -0.45, "over the dip, {what}: at {x}, {down} m down");
                let (x, _) = walk(&dip, grace, 2.0, -step);
                assert!(x < -1.0, "back over it, {what}: at {x}");
                let (x, down) = walk(&wide, grace, -1.0, step);
                assert!(x < 1.0 && down < -0.55, "in the wide one, {what}: at {x}, {down} m down");
                let (x, _) = walk(&shallow, grace, -1.0, step);
                assert!(x > 2.0, "over the shallow one, {what}: at {x}");
            }
            let (_, down) = walk(&shallow, grace, -1.0, 0.05);
            assert!(down < -0.35, "down into the shallow one, the grace {grace}: {down} m");
        }
    }

    /// #870: the ledge grace is 0.8 x each type's own capsule radius (type+0x1d4). On a grid of the map editor's ground at
    /// 0 up to x 0 and 2 m down past it, a character with its middle 0.2 m past the edge stands on the rim whether it's
    /// Hawk (radius 0.3), Tex (0.4) or Brutus (0.5); 0.35 m past it, only Brutus's grace, 0.4 m, reaches it.
    #[test]
    fn the_ledge_grace_is_as_wide_as_the_type_s_radius() {
        use bf_viewer::arena::GroundGrid;
        let grid = GroundGrid { origin: Vec2::new(-3.2, -3.2), spacing: 0.1, cells: 64 };
        let ground = |x: f32| if x > 0.05 { -2.0 } else { 0.0 };
        let heights: Vec<f32> = (0..grid.side().pow(2)).map(|k| ground((k % grid.side()) as f32 * 0.1 - 3.2)).collect();
        let a = world::Arena::ending_at_ground(grid, &heights, 0.0);
        let stands = |x: f32, radius: f32| bot_ground(&a, x, 0.0, 0.0, ledge_grace_of(Some(radius)), world::Mover::Ai).is_some_and(|f| f.0.abs() < 1e-3);
        for radius in [0.3, 0.4, 0.5] {
            assert!(stands(0.2, radius), "0.2 m past the edge, radius {radius}");
        }
        assert!(!stands(0.35, 0.3) && !stands(0.35, 0.4) && stands(0.35, 0.5), "0.35 m past it, Brutus alone");
        assert_eq!(ledge_grace_of(None), LEDGE_GRACE * BODY_RADIUS, "a type without a radius");
        assert_eq!(ledge_grace_of(Some(0.0)), ledge_grace_of(None));
    }

    /// #943: a deathmatch bot at a deck's edge, on mp6's shape: a 0.1 m grid of the map editor's ground at 0 up to x 0, a lip 0.6 m under it
    /// from x 0.1 to 0.7, and past that a drop of 5 m. The step the stop leaves it along the edge may keep to the deck or its rim (the ledge
    /// grace), not go down on the lip nor over the drop (`keeps_floor`). One held on the lip beside the deck, its body in the deck's side, is
    /// stood on the deck (`stand_on_side`); clear of that side it's left where it is, and so is one a wall over the deck leaves no room.
    #[test]
    fn a_bot_at_a_deck_s_edge_keeps_to_the_deck() {
        use bf_viewer::arena::GroundGrid;
        let grid = GroundGrid { origin: Vec2::new(-3.2, -3.2), spacing: 0.1, cells: 64 };
        let ground = |x: f32| if x > 0.75 { -5.0 } else if x > 0.05 { -0.6 } else { 0.0 };
        let heights: Vec<f32> = (0..grid.side().pow(2)).map(|k| ground((k % grid.side()) as f32 * 0.1 - 3.2)).collect();
        let a = world::Arena::ending_at_ground(grid, &heights, 0.0);
        let mut u = Player::new(3);
        u.ledge_grace = LEDGE_GRACE * BODY_RADIUS;
        for (x, keeps) in [(-0.3, true), (0.2, true), (0.5, false), (0.95, false), (1.5, false)] {
            assert_eq!(keeps_floor(&a, &u, Vec2::new(x, 0.0), 0.0), keeps, "to x {x}");
        }
        let mut held = |a: &world::Arena, x: f32| {
            u.prev_xz = Vec2::new(x, 0.0);
            u.position = Vec3::new(x, -0.6 - GROUND, 0.0);
            stand_on_side(a, &mut u, -0.6);
            (u.position.y + GROUND, u.position.xz())
        };
        let on = |(feet, at): (f32, Vec2), h: f32, x: f32| (feet - h).abs() < 1e-3 && at == Vec2::new(x, 0.0);
        assert!(on(held(&a, 0.2), 0.0, 0.2), "in the deck's side: on the deck");
        assert!(on(held(&a, 0.5), -0.6, 0.5), "clear of it");
        let v = |y: f32, z: f32| Vec3::new(0.0, y, z);
        let wall = [([v(0.0, -2.0), v(3.0, -2.0), v(3.0, 2.0)], 0u8), ([v(0.0, -2.0), v(3.0, 2.0), v(0.0, 2.0)], 0u8)];
        let a = a.with_piece(&wall, Mat4::IDENTITY).0;
        assert!(on(held(&a, 0.2), -0.6, 0.2), "no room for its body over the deck");
        // (a 40-degree bank beside it: stood on, unless it's a slide surface, which would take it down again)
        let v = |x: f32, z: f32| Vec3::new(x, -x * 40f32.to_radians().tan(), z);
        let bank = |material: u8| world::Arena::flat(-0.6).with_piece(&[([v(0.0, 2.0), v(0.0, -2.0), v(-2.0, -2.0)], material), ([v(0.0, 2.0), v(-2.0, -2.0), v(-2.0, 2.0)], material)], Mat4::IDENTITY).0;
        assert!(held(&bank(0), 0.2).0 > -0.1, "on the bank");
        assert!(on(held(&bank(bf_viewer::bf::collision::MATERIAL_SLIDE), 0.2), -0.6, 0.2), "not on a slide surface");
    }

    /// #942: a slide surface that takes a body down a drop is an edge to a deathmatch bot (`bot_edge`), on mp6's shape: a deck at 0 up to x 0
    /// and a 59-degree slope from there down to the ground at its foot. The stop's own probe reads it as a slope, however far down it goes. It's an
    /// edge from LEDGE_PROBE's 0.4 m before the rim to the rim, and as far as a longer move goes; not along the rim or away from it, not where the
    /// slope isn't a slide surface, and not where the slide ends after 2 m on ground to stand on; so it is where that ground ends
    /// beside its foot, or is under a liquid that burns, and so is a slide surface whose top is a metre under the rim. One rising from the feet leads back to them:
    /// an edge only with a drop behind them. Of a move slanting at the rim the part along it is left (`ledge_slide`).
    #[test]
    fn a_slide_down_a_drop_is_an_edge_to_a_bot() {
        use bf_viewer::bf::{character::LiquidType, collision::MATERIAL_SLIDE};
        let who = world::Mover::Ai;
        // (the ground's height along x, 8 m wide, each place's material that of the ground on to the next, 30 m over the floor)
        let arena = |profile: &[(f32, f32, u8)]| {
            let v = |(x, y, _): (f32, f32, u8), z: f32| Vec3::new(x, y, z);
            let tris: Vec<_> = profile.windows(2).flat_map(|w| {
                let (p, q, m) = (w[0], w[1], w[0].2);
                [([v(q, 4.0), v(q, -4.0), v(p, -4.0)], m), ([v(q, 4.0), v(p, -4.0), v(p, 4.0)], m)]
            }).collect();
            world::Arena::flat(-30.0).with_piece(&tris, Mat4::IDENTITY).0
        };
        let run = 1.0 / 59f32.to_radians().tan();
        let bank = |down: f32, material: u8, foot: f32| arena(&[(-6.0, 0.0, 0), (0.0, 0.0, material), (down * run, -down, 0), (down * run + foot, -down, 0)]);
        let edge = |a: &world::Arena, x: f32, dir: Vec2, length: f32| bot_edge(a, Vec2::new(x, 0.0), dir, length, 0.0, who);
        let pit = bank(6.6, MATERIAL_SLIDE, 5.0);
        for (x, length, held) in [(-1.5, 0.3, false), (-0.5, 0.3, false), (-0.5, 0.7, true), (-0.35, 0.3, true), (-0.02, 0.3, true)] {
            assert_eq!(edge(&pit, x, Vec2::X, length), held, "a move of {length} m from x {x}");
            assert!(!ledge_ahead(&pit, Vec2::new(x, 0.0), Vec2::X, 0.0), "a slope to the probe, from x {x}");
        }
        assert!(!edge(&pit, -0.35, Vec2::Y, 0.3) && !edge(&pit, -0.35, Vec2::NEG_X, 0.3), "along the rim and away from it");
        for (what, a, held) in [("no slide surface", bank(6.6, 0, 5.0), false), ("2 m to its foot", bank(2.0, MATERIAL_SLIDE, 5.0), false),
                                ("a drop by its foot", bank(2.0, MATERIAL_SLIDE, 0.5), true)] {
            assert_eq!(edge(&a, -0.35, Vec2::X, 0.3), held, "{what}");
        }
        let lava = LiquidType { kind: 2, damage: [50.0, 50.0, 30.0], ..Default::default() };
        let outline = [(0.2, -4.0), (6.0, -4.0), (6.0, 4.0), (0.2, 4.0)].map(|(x, z)| Vec2::new(x, z)).to_vec();
        let burning = bank(2.0, MATERIAL_SLIDE, 5.0).with_pools(&[bf_viewer::arena::PoolVolume { outline, top: -1.0, bottom: -3.0, liquid: lava }]);
        assert!(edge(&burning, -0.35, Vec2::X, 0.3), "into a liquid that burns");
        let under = |material: u8| arena(&[(-6.0, 0.0, 0), (0.0, 0.0, 0), (0.01, -1.0, material), (0.01 + 5.6 * run, -6.6, 0), (0.01 + 5.6 * run + 5.0, -6.6, 0)]);
        assert!(edge(&under(MATERIAL_SLIDE), -0.35, Vec2::X, 0.3) && !edge(&under(0), -0.35, Vec2::X, 0.3), "its top a metre under the rim");
        let rising = |deck: f32| arena(&[(-deck, 0.0, 0), (0.0, 0.0, MATERIAL_SLIDE), (3.0, 3.0 / run, 0)]);
        assert!(!edge(&rising(6.0), -0.35, Vec2::X, 0.3) && edge(&rising(0.8), -0.35, Vec2::X, 0.3), "rising from the feet");
        let at = Vec2::new(-0.2, 0.0);
        let to = ledge_slide(&pit, at, Vec2::splat(0.2), 0.0, who, |dir| bot_edge(&pit, at, dir, 0.28, 0.0, who)).expect("along the rim");
        assert!((to - Vec2::new(-0.2, 0.2)).length() < 0.01, "{to}");
    }
}
