//! Deathmatch classes (#394): a character type made from a campaign type by the rule the squad
//! deathmatch types follow, for the characters the game's multiplayer has no type for.
//!
//! The shipped game's 20 deathmatch characters each have a type of their own in mp_common's
//! libraries (`dm`, `sdm_bf` ... `sdm_ferg`), and each differs from the campaign version of the
//! same character in the same few fields (the analyst's diff of all 20 against every campaign
//! copy, `todo/drafts/done/sdm-classes-kingman-monsters.md` section 1.3; `rule_gaps` and
//! `character_type_report` check it on the loaded data, the `dm` library's 20 types and the `sdm_*`
//! libraries' 20 alike):
//!
//!  - **hit points** by a tier of the role, 45 - 95, not a ratio of the campaign's;
//!  - **damage-multiplier** 1 (the Shrike Hound's species 1.8 aside) and the player flag
//!    h_e78efbb2 true (`CharacterType::player_type`, read by FUN_00190330: the stamina update
//!    FUN_0011a840 runs for it, the AI's speed factor 0.8 FUN_0012cb40 and the lobbed-gun flag
//!    FUN_00016ff0 go by it);
//!  - **no vulnerabilities and no shield** (15 of the 20 have none; the Hunter Lord, the Shrike
//!    Heavy and Soldier and the two hounds keep a species-defining factor, and the three Shrikes
//!    a stamina shield with max-stamina 28 - 45: the dump's "rule gaps");
//!  - **the HUD slot** h_072ab4af 1 - 4 (FUN_000c84e0: Tex 1 top, Flint 2 right, Brutus 3
//!    bottom, Hawk 4 left), each once in a squad, with **the slot's skull** (skull_tex, _flint,
//!    _brutus, _hawk) and **a portrait** of the character's own. The same h_072ab4af is the
//!    footstep enum: the type's set of footsteps is its slot's (play.rs `spawn_unit` takes
//!    `footstep_type` from the type, `step_player` plays `surface.footsteps[footstep_type]`), so a
//!    member steps with Tex's, Flint's, Brutus's or Hawk's, as the sdm types do;
//!  - **radar-range** 60 m or more, **kill reward** 0, **max-stamina** 100 and the skill block's
//!    numbers kept where the type has no skill of its own;
//!  - **speeds** Tex's 3 / 3.6 / 7.8 / 8.5 for a human on ms_militia (the Ferguson four), a
//!    species' own where it has its own clips;
//!  - **the camera**: a player camera of 2.9 - 4 m (walk, run, dash, ready and h_e42d50a5 equal,
//!    dead 3.5 5 0 or the Hunter Lord's 4 5 0, snipe 0.001 0 0), not the campaign enemies' 1.55 m at
//!    10 degrees: the common set `3.2 1 0` on nine of the 20 types (the Ferguson four, Flint, the
//!    Shrike Heavy and Soldier, the hounds), the species' own on the rest (Tex 3.9 at 0.9, Brutus
//!    and the ferals 3.4 at 7, Hawk 2.9 at 1.5, the Follower 4 at 8, the Priest 3.5 at 3, the
//!    Shadoon 4 at 6, the Hunter Lord 4 at 5). A class takes the common set, all eight of them (the
//!    two bosses too: the product owner chose the rule's camera over the Hunter Lord's);
//!  - **the gun** the campaign type carries, with its ammo item.
//!
//! A `Class` is that rule for one character, as a record: the campaign type it starts from
//! (`base`, as `Game::find_character_type` names it), the values that are the class's own
//! (hit points, face, speeds, ammo, and its home slot) and where each came from (`Origin`).
//! `Class::apply` makes the type, `Game::add_classes` adds the loaded ones to
//! `Game::character_types` under the class's key with the place "reloaded/dm" (`CLASS_ARCHIVE`,
//! own_types.rs `DM_LIBRARY`), so the NPC and squad menus, `BF_TEST_NPC`, the HUD's portraits, the
//! damage and the dump read a class as they read any type. Everything else stays the base type's:
//! model, clips, face block, chatter, capsule, decals, death effect, AI block, weapons (#357's
//! chatter rule; the AI block is the open difference, below).
//!
//! **Squads and seats.** The slot is a property of the type (above), but Reloaded's own squads
//! seat a character per squad: the Supermutant is at the right of both the Mutant Horde and the
//! Kingman Posse (slot 2); a seat may also give a slot other than the home one (none of the four
//! squads does: #667's Posse mutant is the Ugly, at the bottom in both its squads, and the
//! V-Squad's four sit in their home slots). A `Squad` lists four `Seat`s (a class, the slot it
//! takes there, and why). Each seat is a type of its own, as each of the game's squad deathmatch
//! libraries has a type of its own of every member, with the slot in it (#832, own_types.rs: the
//! squad's member type `<class key>@<library>`, `Squad::type_key`, made by `Class::apply_seated`),
//! so its place on the radar, its skull and its footsteps all follow the seat; the class's own key
//! is its deathmatch type in "reloaded/dm", as the game's deathmatch characters are types of
//! mp_common's `dm` library apart from their squads' (own_types.rs `DEATHMATCH`); but the V-Squad's
//! Confed Marine, whose deathmatch character is the game's own dm Confed Marine and whose own key
//! names its V-Squad member type (#843: own_types.rs `GAME_DM_TWINS`, `OLD_KEYS`).
//!
//! The classes are the eight characters of Reloaded's three own squads of #394 (the Terrorist
//! Cell, the Kingman Posse and the Mutant Horde, play_testsquad.rs) and the four of the V-Squad
//! (the product owner's request of 2026-12-17: the campaign V-squad's marines Sgt. Gonzales,
//! Private Cogburn and Corporal Stout, and the Ferguson Platoon's Confed Marine, whose base is a
//! squad deathmatch type of mp_common rather than a campaign type: `CONFED_MARINE`); #395 adds
//! the cut characters the data has only pictures for. **Real** values are the data's (the base
//! type's own, or the cut roster's remains); **rule** values are Reloaded's own by the rule
//! above; **guess** values are Reloaded's with no rule behind them. The rule and the guesses are
//! Reloaded's own.
//!
//! What a class does not copy from the sdm types, because the rule table doesn't list it: their
//! shared AI block (alignment 0, vision 80, half-fov 90 ...: the demo's squad AI is its own). Of it
//! the personalities alone are copied, where the base type names none (#712,
//! `SQUAD_PERSONALITIES`): the squad AI (play_orders.rs) draws what it does in each command mode
//! from them.

use super::character::{CameraOffsets, Game};
use super::character_type::CharacterType;
use super::hash::h;

/// The archive a class is "defined" in (`CharacterType::archive`): "reloaded", the mod's own
/// name for the types it makes (the product owner's rename of "demo", 2026-12-17), which the
/// map editor's NPC and squad lists show as the prefix of their names. A class's place in the
/// menus and the dump is "reloaded/<its library>", never the base's archive.
pub const CLASS_ARCHIVE: &str = "reloaded";

/// How far (m) a class's radar reaches round it: `<h_12501487 radar-range>` 60, as the humans',
/// ferals' and Seer Follower's of the 20 sdm types and the squad's (80 the Hunter Lord and Shrike
/// Heavy, 130 the shamans and the Priest, 150 the Shadoon, 180 the hounds). The product owner's
/// brief gave 60 for all eight. `SkillData::radar_range`, read by play_hud.rs `radar_reach`.
pub const RADAR_RANGE: f32 = 60.0;

/// The skull a dead member's place shows, by HUD slot 1 - 4 (`h_00c51907`, the parse record's
/// +0x180: FUN_00190330): skull_tex, skull_flint, skull_brutus, skull_hawk, the same on all 20
/// sdm types by their slot (`BF_DUMP_TYPES=all`'s rule gaps check it). Textures of common's
/// library, found by name hash: h_fe6fa2af, h_18343e47, h_19da7869, h_17bd5b5c.
pub const SKULLS: [u32; 4] = [h("skull_tex.tga"), h("skull_flint.tga"), h("skull_brutus.tga"), h("skull_hawk.tga")];

/// The band the hit points of the 20 sdm types fall in (45 the two hounds, 95 the Shadoon). Most
/// classes take a tier inside it, and three use the product owner's own 65 hp. `rule_gaps` checks it.
pub const HITPOINT_BAND: (f32, f32) = (45.0, 95.0);

/// Tex's speeds (crouch walk, walk, run, dash: `<h_14708eb2 h_113d3e3c>` of the sdm Ferguson
/// four on ms_militia, 3 / 3.6 / 7.8 / 8.5, and Tex's own): what a human of the militia model
/// gets in the rule, the campaign's 1.18 / 3 / 5.5 / 6.8 replaced.
pub const MILITIA_SPEEDS: [f32; 4] = [3.0, 3.6, 7.8, 8.5];

/// The band the walk boom (`CameraOffsets::walk[0]`, m) of the 40 deathmatch types (the `dm`
/// library's 20 and the `sdm_*` ones' 20) lies in: 2.9 Hawk's, 4 the Hunter Lord's, Shadoon's and
/// Follower's. A class's camera is inside it (`rule_gaps`); the campaign enemies' is 1.55 m.
pub const CAMERA_BOOM_BAND: (f32, f32) = (2.9, 4.0);
/// The band the dead camera's first value (`CameraOffsets::dead[0]`) of the 40 deathmatch types
/// lies in: 3.5 on 39 of them (`3.5 5 0`), 4 on the Hunter Lord (`4 5 0`).
pub const CAMERA_DEAD_BAND: (f32, f32) = (3.5, 4.0);

/// A camera block as the deathmatch types carry it (`<h_0d41e5f1>`, FUN_0012eca0): `boom` m at
/// `elevation` degrees for the five live modes (walk, run, dash, ready and h_e42d50a5 are equal on
/// every one of the 40), `dead` m at 5 degrees for the death camera (`dead 5 0`), and the snipe
/// offset `0.001 0 0` they all share.
pub const fn camera(boom: f32, elevation: f32, dead: f32) -> CameraOffsets {
    let live = [boom, elevation, 0.0];
    CameraOffsets { walk: live, run: live, dash: live, ready: live, h_e42d50a5: live, dead: [dead, 5.0, 0.0], snipe: [0.001, 0.0, 0.0] }
}

/// The common camera: `3.2 1 0` alive, `3.5 5 0` dead. Nine of the 20 sdm types carry it (the
/// Ferguson four on ms_militia and ms_mctavish, Flint, the Shrike Heavy and Soldier, the Shrike and
/// Fire Hounds), as do the `dm` library's nine. What the rule gives **every** class (rule): the
/// three militia-model terrorists the same values as the sdm Militia's (the same model), the five
/// others (the two bosses and the three mutants) having no sdm type of their model. The product
/// owner chose it for the bosses, Edward Kingman and the Supermutant, over the sdm Hunter Lord's
/// camera (h_0959b0fc of sdm_shrike: `4 5 0` alive and `4 5 0` dead, the sdm boss of the nearest
/// body, capsule r 0.45 x 2.1 against their 0.5 x 2.0 and 0.5 x 1.9), the other candidate, which
/// the demo doesn't use.
pub const CAMERA_COMMON: CameraOffsets = camera(3.2, 1.0, 3.5);

/// The walk boom over the head's height (the follow camera's pivot, play_camera.rs `head_height`:
/// the "Bip01 Head" bone in the idle's first frame, char+0x48c, FUN_0012f440) that a body no player
/// type shares gets (`guessed_camera`): the game's four's own ratio, Tex 3.9 / 1.985 = 1.96, Flint
/// 3.2 / 1.645 = 1.95, Hawk 2.9 / 1.488 = 1.95 (their offset-walk over their head heights as
/// `BF_CAMERA_LOG` measures them on sdm_e34; Brutus's 3.4 / 1.559 = 2.18 at 7 degrees is the one
/// apart). A guess: Reloaded's own rule, the game puts no such type in a player's hands.
pub const GUESS_BOOM_PER_HEAD: f32 = 1.95;
/// The elevation (degrees) of `guessed_camera`'s boom: the common set's (Flint's 1; Tex's 0.9, Hawk's
/// 1.5). A guess, as `GUESS_BOOM_PER_HEAD`.
pub const GUESS_ELEVATION: f32 = 1.0;

/// Where the camera a player gets on a type came from (`Game::player_camera`), for the logs and the
/// type dump.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraFit {
    /// the type's own block, a player's camera already: its walk boom in `CAMERA_BOOM_BAND` (the
    /// 40 deathmatch types', every class's, and the few player cameras of the campaign's types: the
    /// V-squad marines' `3.2 1 0`, the tutorial's extra squad members (`Game::player_camera`), and
    /// m01_a's Brutus copy's `3.2 3 0`)
    Own,
    /// the block of a player type of the same character, by display name (`CharacterType::label`): a
    /// deathmatch type of mp_common's `dm` or `sdm_*` libraries, else a class (`CharacterType::is_class`);
    /// the key of the type it came from
    Character(u32),
    /// the block of a player type of the same body, by motion set (`CharacterType::motion_set`: the
    /// same skeleton and clips, so the same head height); the key of the type it came from
    Body(u32),
    /// no player type of the loaded data shares the character or the body: Reloaded's own guess from
    /// the body's head height (`guessed_camera`)
    Guess,
}

/// A player camera for a body whose head is `head_height` m over its feet that no player type
/// shares (`CameraFit::Guess`): the walk boom `GUESS_BOOM_PER_HEAD` x the head's height, held to
/// `CAMERA_BOOM_BAND`, at `GUESS_ELEVATION` degrees, so the body takes the same share of the picture
/// as Tex's, Flint's and Hawk's take of theirs; the dead camera `3.5 5 0` and the snipe offset of the
/// 39 deathmatch types that aren't the Hunter Lord (`camera`). A guess.
pub fn guessed_camera(head_height: f32) -> CameraOffsets {
    let boom = (GUESS_BOOM_PER_HEAD * head_height).clamp(CAMERA_BOOM_BAND.0, CAMERA_BOOM_BAND.1);
    camera(boom, GUESS_ELEVATION, 3.5)
}

/// Whether `t` is one of the shipped deathmatch types: mp_common's `dm` library or its `sdm_*`
/// squad deathmatch libraries (the 20 and 20 `rule_gaps` and `class_report` check).
pub fn is_deathmatch(t: &CharacterType) -> bool {
    t.archive == "mp_common" && (t.library == "dm" || t.library.starts_with("sdm_"))
}

/// Whether `t`'s own camera block is a player's: its walk boom in `CAMERA_BOOM_BAND`, the band of
/// the 40 deathmatch types' (a campaign enemy's is 1.55 m, 137 of the data's 198 blocks).
fn player_camera_of(t: &CharacterType) -> Option<CameraOffsets> {
    t.camera.filter(|c| (CAMERA_BOOM_BAND.0..=CAMERA_BOOM_BAND.1).contains(&c.walk[0]))
}

/// Whether `d` is the same character as `t` by display name (`CharacterType::label`), the first of
/// `Game::player_camera`'s donor tests.
fn same_character(t: &CharacterType, d: &CharacterType) -> bool {
    t.label != 0 && d.label == t.label
}

/// Whether `d` has the same body as `t` by motion set (`CharacterType::motion_set`: the same
/// skeleton and clips, so the same head height), the second of `Game::player_camera`'s donor tests.
fn same_body(t: &CharacterType, d: &CharacterType) -> bool {
    t.motion_set != 0 && d.motion_set == t.motion_set
}

/// Whether `d` may give `t` a player's camera by `Game::player_camera`'s rule (#795): a deathmatch
/// type of mp_common (`is_deathmatch`) or a class, with a player's block of its own, of the same
/// character or the same body as `t`. For play.rs `load_camera_donors`, which loads such types of
/// mp_common for a deathmatch character of Reloaded's own whose camera would be the guess (#832).
pub fn camera_donor(t: &CharacterType, d: &CharacterType) -> bool {
    (is_deathmatch(d) || d.is_class()) && player_camera_of(d).is_some() && (same_character(t, d) || same_body(t, d))
}

/// The High ROF Ammo item (objecttypes `<inventory>` entry with function-type 14 and ammo-type
/// h_e5f51266 = 2, name h_02735ad0, stack-limit 600): the reserve of the Kman Auto and the
/// MK-ASLT, which the sdm Hawk (h_fbea9513, objecttypes-sdm_bf.xml line 163), McTavish
/// (h_fac6fa93, objecttypes-sdm_ferg.xml line 105), Gunthar Ghent (h_e714d929, line 227) and
/// Shrike Soldier (h_e08868ca, objecttypes-sdm_shrike.xml line 169) carry 120 of. The sdm Militia
/// (h_1563301d) carries none: the Saryl-45 and 60 Particle Ammo.
pub const HIGH_ROF_AMMO: u32 = 0x0273_5AD0;
/// The Kman Auto (weapon-type 0, a pistol; ammo-type 2, clip 35): Edward Kingman's gun, whose archetype
/// name hash is `CharacterType::weapons`' 0xEAE7F2E3 on his campaign type (what `BF_TEST_GUN` prints
/// for it), and so his second gun too (#407, the product owner's request).
pub const KMAN_AUTO: u32 = 0xEAE7_F2E3;
/// The Bio Ammo item (ammo-type 8, name h_01c1965b, stack-limit 200): the MNR-7 Bio's. No sdm
/// type carries any.
pub const BIO_AMMO: u32 = 0x01C1_965B;

/// Where a value of a class came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// the game's data: the base type's own value kept, or the cut roster's remains
    Real,
    /// the demo's, by the rule of the 20 sdm types (see the module notes)
    Rule,
    /// the demo's, with no rule behind it
    Guess,
}

impl Origin {
    /// "real", "rule" or "guess", for the logs.
    pub fn word(self) -> &'static str {
        match self {
            Origin::Real => "real",
            Origin::Rule => "rule",
            Origin::Guess => "guess",
        }
    }
}

/// A value of a class, where it came from and why: (the value's name, its origin, the reason).
pub type Why = (&'static str, Origin, &'static str);

/// A skill Reloaded's own gives a class or a tuned member type in place of its base type's, set by
/// the product owner and not by the game's data (#407): `Class::apply_seated` and `TunedType::apply`
/// write these into the type's skill block (its skill-set, cost, recovery, start and end sounds,
/// and the type's `max-stamina` too) and keep the rest of the block (the radar range, the hazards
/// and the hit sound).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkillOverride {
    /// the `skill-set` (default.xbe's CSKILL_ table 0x3bd814)
    pub skill_set: i64,
    /// `stamina-cost`
    pub cost: f32,
    /// `stamina-recovery`
    pub recovery: f32,
    /// `max-stamina`: the stamina at spawn and its cap
    pub max_stamina: f32,
    /// the `start-skill` and `end-skill` sounds, `Some((0, 0))` for none, `None` for the base
    /// type's kept
    pub sounds: Option<(u32, u32)>,
}

/// A gun the demo adds to a class's starting weapons (#407, the product owner's request), with the
/// ammo item its ammo-type draws on where the class doesn't carry one already.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExtraGun {
    /// the weapon's archetype name hash, as `CharacterType::weapons` lists them
    pub weapon: u32,
    /// the ammo item (objecttypes `<inventory>`, function-type 14) and how many of it the class
    /// carries; None where `Class::ammo` has it (Kingman's second Kman Auto draws on his High ROF Ammo)
    pub ammo: Option<(u32, i64)>,
}

/// The guns the demo's armed classes carry (#421; the Terrorist's MK-ASLT since 2026-12-17, in
/// place of the Ion Beamer h_ea241276; the V-Squad's three marines' guns of 2026-12-17, in place
/// of the campaign type's Confed LZR-23 h_197bfb0e), by the object type name of each weapon's
/// data entry: the `<base name>` of the entry named by its stringtable name, which is the key
/// `CharacterType::weapons` lists (the Kman Auto's h_19d816bc -> h_eae7f2e3 checks the reading).
/// Saryl-45 h_fe7d9105 -> h_1c8e42e0 (e16's objecttypes-e16.xml line 6050), Bower 20
/// h_fd5e544f -> h_fa9e169d (line 6005), Foley 356 Tact h_173f0051 -> h_e93533d1 (e01's line
/// 5178), Jax-iP h_f71e9371 -> h_fc8af8aa (e23's line 6791), MK-ASLT h_097d01c8 -> h_0c3db625
/// (e16's line 6096; ammo-type 2, 48 a clip), L-Shot-75 h_f88e108c -> h_f14691fc (e16's line
/// 6314; ammo-type 1, 12 a clip) and Jax-iR h_f6cb627f -> h_fa1e9bc8 (e13's line 3996;
/// ammo-type 3, 24 a clip).
pub const SARYL_45: u32 = 0x1C8E_42E0;
pub const BOWER_20: u32 = 0xFA9E_169D;
pub const FOLEY_356: u32 = 0xE935_33D1;
pub const JAX_IP: u32 = 0xFC8A_F8AA;
pub const MK_ASLT: u32 = 0x0C3D_B625;
pub const L_SHOT_75: u32 = 0xF146_91FC;
pub const JAX_IR: u32 = 0xFA1E_9BC8;

/// The guns Reloaded's own squads carry (2026-12-18, `OWN_SQUADS`; the three more of 2026-12-19:
/// `PU_CUTTER`, `THERM_SWEEPER` and `RAIL_CLVR`), besides the armed classes' above: each
/// `Game::weapons` key as the data's entry gives it, with its weapon-type (1 rifle, 2 cannon),
/// ammo-type and clip (`WeaponDef`). Rail RVR h_054f7143 (1, ammo-type 5, 24 a clip);
/// Confed LZR-23 h_197bfb0e (1, 11, 50; in the inventory of objecttypes-dm.xml's mp_tex and
/// mp_brutus and its three ferals h_f9170e8a, h_e3a313c1 and h_e973af9e, and of sdm_bf's Tex
/// h_fa6ca831; sdm_ferg's four carry only the Saryl-45 or the MK-ASLT); A10 Bioreactive h_08ae4782
/// (1, 8, 40); Sweeper V h_ed3f6b0c (2, a cannon: 10, 8; in no type's inventory: e16's Gunthar
/// Ghent h_f0c4ef5b and one of its Terrorists h_0e23d66b carry it as their placements' weapon,
/// levels-e16.xml, and it lies as a pickup on the sdm maps and mp1, mp3, mp6 and mp8); and Feral
/// Cutter h_1545a4e4 (1, 7, 30; the first gun of sdm_feral's four; the m01_a copy h_1bb3c9c7 is the
/// same and no type carries it). The guns of the Hunter Lodge, the Shrike Assault Team and the
/// Seer Zealots (2026-12-19): PU Cutter h_160ad066 (2, a cannon: 7, 50; e40's objecttypes line
/// 5572, stringtable name h_e3f5358d; no type of the data carries it in its inventory), Therm
/// Sweeper h_0781db47 (2, a cannon: 10, 6; e34's line 5681, stringtable name h_f769da24) and Rail
/// CLVR h_1b0310e6 (2, a cannon: 5, 30; m09_b's line 8865, stringtable name h_f2c24f14).
pub const RAIL_RVR: u32 = 0x054F_7143;
pub const CONFED_LZR_23: u32 = 0x197B_FB0E;
pub const A10_BIOREACTIVE: u32 = 0x08AE_4782;
pub const SWEEPER_V: u32 = 0xED3F_6B0C;
pub const FERAL_CUTTER: u32 = 0x1545_A4E4;
pub const PU_CUTTER: u32 = 0x160A_D066;
pub const THERM_SWEEPER: u32 = 0x0781_DB47;
pub const RAIL_CLVR: u32 = 0x1B03_10E6;

/// An archive that defines each gun the armed classes carry (the `guns` of the five classes #421
/// arms and of the V-Squad's three marines, and Kingman's Kman Auto `extra_gun`), for
/// `Game::load_weapon_assets`: where a match's loaded data lacks a class's gun, `play.rs`
/// `load_match_squads` loads its definition and model from it. The multiplayer bank has Saryl-45,
/// Bower 20, Foley 356 Tact and MK-ASLT; the sdm maps have Jax-iR and (all but sdm_e01) L-Shot-75
/// (`sdm_e40` is the first of them by name that has it); no sdm map has the Jax-iP, only campaign
/// levels (e23, the mutants' base's level, among them); the Kman Auto is in m03_c, Kingman's base's
/// level. And the guns of the presets' loadouts (`OWN_SQUADS`, which a match plays since #795): the
/// Confed LZR-23 and the Feral Cutter are mp_common's (the LZR-23 dm's Tex's, Brutus's and three
/// ferals', and sdm_bf's Tex's; the Cutter sdm_feral's four's), the Rail RVR is in every sdm and mp
/// map but none of mp_common's (`mp1` the first by name), the Sweeper V in the sdm maps and mp1,
/// mp3, mp6 and mp8 (`sdm_e34`, which the test map loads too), and the A10 Bioreactive in no
/// multiplayer archive (`m02_a`, the test map's source of it). Of the three guns of 2026-12-19:
/// the PU Cutter is in mp1 (a multiplayer archive; mp2, mp3, mp8 and sdm_e01, sdm_e40 have it
/// too), the Therm Sweeper in mp4 (no sdm map has it; e34, e40 and m09_b do), and the Rail CLVR
/// in `sdm_e34` (which the test map loads too; mp1, mp2, mp3, mp4, mp6, mp7 and mp8 and the sdm
/// maps e01, e10, e40, m03 and m07 have it as well; there is no mp5).
/// Which archives define each: the extracted objecttypes files' `<base name>`s.
pub const GUN_ARCHIVES: [(u32, &str); 16] = [
    (SARYL_45, "mp_common"),
    (BOWER_20, "mp_common"),
    (FOLEY_356, "mp_common"),
    (JAX_IP, "e23"),
    (MK_ASLT, "mp_common"),
    (L_SHOT_75, "sdm_e40"),
    (JAX_IR, "sdm_e40"),
    (KMAN_AUTO, "m03_c"),
    (CONFED_LZR_23, "mp_common"),
    (FERAL_CUTTER, "mp_common"),
    (RAIL_RVR, "mp1"),
    (SWEEPER_V, "sdm_e34"),
    (A10_BIOREACTIVE, "m02_a"),
    (PU_CUTTER, "mp1"),
    (THERM_SWEEPER, "mp4"),
    (RAIL_CLVR, "sdm_e34"),
];

/// Their ammo items, and what a class carries of each (guess: half the item's stack, about the
/// share the sdm types carry; the High ROF Ammo is the sdm types' own 120): the 11mm
/// (h_12302d03, stack 50; the Ugly Mutant's and the L-Shot-75's 25), Sonic h_ef0c4c1e (200; the
/// Filthy Mutant's and the Jax-iR's 100), Particle h_fc0d262e (200) and Shotgun h_e5d6b39e (80)
/// Ammo (`docs/pickups/ammo-boxes.md`). No class carries the Energy Ammo h_15c866a4 (200) since
/// the Terrorist's request of 2026-12-17 gave it the MK-ASLT and 120 High ROF Ammo (the count
/// the sdm Hawk, McTavish, Gunthar Ghent and Shrike Soldier carry: `HIGH_ROF_AMMO`), as the
/// V-Squad's Corporal Stout does now.
pub const AMMO_11MM: u32 = 0x1230_2D03;
pub const SONIC_AMMO: u32 = 0xEF0C_4C1E;
pub const PARTICLE_AMMO: u32 = 0xFC0D_262E;
pub const SHOTGUN_AMMO: u32 = 0xE5D6_B39E;

/// A deathmatch class: one character made by the rule (see the module notes).
#[derive(Clone, Copy, Debug)]
pub struct Class {
    /// its name, hashed into its type's key: the cut roster's archetype name where the data
    /// keeps one (`mp_edward_kingman` h_1b39dea1, `mp_terrorist`, `mp_subversive_marine`
    /// h_1f330430, `mp_supermutant`: the unlock flags of default-global-gameflags.xml's
    /// `<h_1d604469>` group, which have no `<character>`), the demo's own for the rest. What
    /// `BF_TEST_NPC` and `Game::find_character_type` take.
    pub key: &'static str,
    /// the campaign type it starts from, as `Game::find_character_type` names it
    /// ("edward kingman@m03_c")
    pub base: &'static str,
    /// its home squad's library: the squad whose seat at `slot` its deathmatch type takes the slot
    /// of. Every squad that seats it, its home one too, has a member type of its own of it in
    /// "reloaded/<library>" (#832, `Squad::type_key`); its own key's type is its deathmatch
    /// character's, in "reloaded/dm" (`Class::apply`)
    pub library: &'static str,
    /// its hit points: a tier of the sdm types' band (`HITPOINT_BAND`)
    pub hitpoints: f32,
    /// its home slot 1 - 4, `h_072ab4af` of its own key's type: the place round the radar it
    /// takes (play_testsquad.rs `seat`) and its skull (`SKULLS`). The same h_072ab4af is the
    /// footstep enum, so the member steps with its slot's set (Tex's for 1, Flint's 2, Brutus's
    /// 3, Hawk's 4: play.rs `spawn_unit` reads the type's `footstep_type`, `step_player` plays
    /// `surface.footsteps[footstep_type]`), as the sdm types do. Its deathmatch type takes this
    /// slot (play.rs `seat_deathmatch_type` seats the player by it); its seat in a squad
    /// (`Seat::slot`), a member type of its own (#832), may differ
    pub slot: i64,
    /// its portrait: a face texture of common's library (32 x 32), None to keep the base type's
    /// own portrait where it has one (the V-Squad marines': their campaign types' h_f9d94425),
    /// else the "?" (0)
    pub face: Option<&'static str>,
    /// its name where its type isn't loaded (#795: the front end's squad pages, SELECT SQUAD's
    /// members and the join page's Select Character, whose data hasn't the campaign archives the
    /// classes are made from): its base type's display name, the string its type's label gives
    /// once loaded ("Edward Kingman"), the Confed Marine's the sdm_ferg type's
    pub name: &'static str,
    /// its select picture (#795): a 128 x 128 texture of the front end's `splash_screen` library,
    /// which the join page's Select Character shows for it and Reloaded's own squad pictures are
    /// made of (`group_picture`). The cut roster's own picture where the data keeps one
    /// (`terrorist.tga` ...), else the game-options picture of the same model (`vsquad.tga`), else
    /// Reloaded's own derived one (`RED_HAND_PICTURE`)
    pub picture: u32,
    /// its speeds when they aren't the base's (crouch walk, walk, run, dash)
    pub speeds: Option<[f32; 4]>,
    /// the ammo item its gun uses and how many it carries, added to the base's items
    pub ammo: Option<(u32, i64)>,
    /// a second gun the demo adds to the base's weapons, with its ammo item (`ExtraGun`), None for
    /// the base's guns alone: Edward Kingman's only
    pub extra_gun: Option<ExtraGun>,
    /// the guns it carries in place of the base type's (`CharacterType::weapons`'s archetype name
    /// hashes), with the ammo item `ammo` for them, None for the base's own: the five classes #421
    /// arms and the V-Squad's three marines (2026-12-17)
    pub guns: Option<&'static [u32]>,
    /// its camera block (`CharacterType::camera`: the follow camera's boom is its walk, the death
    /// camera's framing its dead): the deathmatch types' 2.9 - 4 m, not the campaign enemies' 1.55 m
    /// at 10 degrees. `CAMERA_COMMON` for every class, by the rule (the sdm Militia's values for the
    /// militia model, the common set for the rest)
    pub camera: CameraOffsets,
    /// a skill of the demo's choosing in place of the base type's (`SkillOverride`), None for the
    /// base's own skill block, kept: every class but the Red Hand and the Subversive (the Orbital
    /// Beam), Edward Kingman (the Berserker), #407, the Terrorist (Gunthar Ghent's Cloak), #205,
    /// and the Supermutant (its pound's demo cost), #212
    pub skill: Option<SkillOverride>,
    /// where each of those values came from (`report` prints them); the slot's reason is the
    /// seat's (`Seat::why`)
    pub why: &'static [Why],
}

/// The squad AI personalities a class type gets for the modes its base type names none of (#712), in
/// `TypeAi::personalities`' order (freewill, follow, formation, guard, wingman, moveout); the
/// freewill is the base's own (0 here). The values are the squad deathmatch types' (every one of
/// mp_common's 20 `sdm_*` types names these, objecttypes-sdm_*.xml): follow h_169b2725, formation
/// h_16334a37, guard h_155e52d6, wingman h_f1f9fd24 and moveout h_0f69b8b2. The 20 `dm` types
/// name the same follow, formation, guard and moveout, 16 of them with the wingman h_06f3949b;
/// the classes take the squad deathmatch one, as their squads are squads. The two wingman ones
/// differ: h_06f3949b adds nothing to the four's h_ea20a17d, while h_f1f9fd24 changes nine of its
/// events (4, 5, 13, 24, 30, 35, 61, 62 and 87 in personality.xml). In Reloaded the difference
/// shows in a class squad member's Fire At Will windows (61: RUN_LATERAL's 4 s alone, where the
/// four draw 2 s or 4 s); the low-health draw (5) only adds GOAL_ATTACK_SM_GUTTERBALL 1 to
/// GOAL_HEAL 4, which Reloaded can't run. A campaign enemy's type names its freewill one alone
/// (the eight classes made from them): with no FOLLOW its squad member answered no EVT_TURRET,
/// took no grant of combat and used no medkit. Its hits are its FREEWILL personality's, before and
/// after (play.rs, the `enemies::damaged` branch).
pub const SQUAD_PERSONALITIES: [u32; 6] = [0, 0x169B_2725, 0x1633_4A37, 0x155E_52D6, 0xF1F9_FD24, 0x0F69_B8B2];

/// The columns of the rule every class gets, whatever its own values (`Class::apply`), with where
/// each came from. Printed after a class's own values by `Class::report`.
pub const RULE: [Why; 9] = [
    ("damage-multiplier", Origin::Real, "1: the campaign type's own (every campaign enemy's) and 19 of the 20 sdm types'"),
    ("player flag h_e78efbb2", Origin::Rule, "true on all 20 sdm types"),
    ("vulnerabilities", Origin::Rule, "none: stripped from the base type, as on 15 of the 20 sdm types (the Shrikes and hounds keep one)"),
    ("shield", Origin::Real, "none: the base type has none (so does every campaign type of the classes)"),
    ("radar-range", Origin::Rule, "60 m: the sdm humans' and ferals' (the product owner's brief for the eight classes, kept for the V-Squad's four)"),
    ("kill reward", Origin::Rule, "0: all 20 sdm types"),
    ("skull", Origin::Rule, "the slot's, skull_tex / _flint / _brutus / _hawk for 1 - 4, on all 20 sdm types"),
    ("skill block", Origin::Real, "the base type's skill-set, stamina cost and recovery and max-stamina 100, kept"),
    ("AI personalities", Origin::Rule, "the base type's where it names one, its freewill one always; else the squad deathmatch types' `SQUAD_PERSONALITIES`: follow h_169b2725, formation h_16334a37, guard h_155e52d6, wingman h_f1f9fd24, moveout h_0f69b8b2 (all 20 sdm types)"),
];

/// Edward Kingman, the boss of the Terrorist Cell (his home) and the Kingman Posse: the campaign
/// type of m03_c, Kingman's own level (311 hp), with:
///  - hit points 95 (rule: the boss tier, the Shadoon's; the product owner's choice);
///  - home slot 1, Tex's place at the top (rule: the boss at the top, as the Shadoon and the
///    Hunter Lord; the product owner's choice);
///  - face_kingman.tga (real: one of the cut faces the data keeps in common's library);
///  - Tex's Berserker, CSKILL_TEX 3, cost 6.5, recovery 1.2, the deathmatch Tex's (guess: demo-own,
///    the product owner's request, #407; the campaign type's CSKILL_KINGMAN 5, the briefcase of
///    #201, isn't built);
///  - speeds 0 / 1.41 / 4.53 / 6.2 kept (guess: no sdm type is of his model; the sdm bosses
///    run 5 - 5.5 and dash 7 - 7.2, the Hunter Lord and the Shadoon, who keeps the campaign's
///    walk and trims its run and dash from 6 / 7.5);
///  - a second Kman Auto (guess: demo-own, the product owner's request, #407; the campaign type
///    carries one), the same ammo item (the High ROF Ammo below);
///  - the Kman Auto (real), 5 Gas grenades (real: `h_e8c67904`), and 120 High ROF Ammo, the
///    Kman Auto's ammo-type 2 (rule: the campaign gun plus its ammo item; guess: 120, the sdm
///    Hawk's, McTavish's, Gunthar Ghent's and Shrike Soldier's count);
///  - the camera 3.2 m at 1 degree alive and 3.5 m dead (rule: the common set, `CAMERA_COMMON`; no
///    sdm type is of his model, and the product owner chose it over the sdm Hunter Lord's 4 m at
///    5), not the campaign type's 1.55 m at 10.
pub const KINGMAN: Class = Class {
    key: "mp_edward_kingman",
    base: "edward kingman@m03_c",
    library: "terrorist_cell",
    hitpoints: 95.0,
    slot: 1,
    face: Some("face_kingman.tga"),
    name: "Edward Kingman",
    picture: h("kingmen.tga"),
    speeds: None,
    ammo: Some((HIGH_ROF_AMMO, 120)),
    extra_gun: Some(ExtraGun { weapon: KMAN_AUTO, ammo: None }),
    guns: None,
    camera: CAMERA_COMMON,
    skill: Some(BERSERKER_DEMO),
    why: &[
        ("name", Origin::Real, "mp_edward_kingman h_1b39dea1: the cut roster's unlock flag in default-global-gameflags.xml"),
        ("hitpoints", Origin::Rule, "95: the boss tier, the sdm Shadoon's; the product owner's choice"),
        ("face", Origin::Real, "face_kingman.tga h_1cc0787c: a cut face in common's textures"),
        ("skill", Origin::Guess, "Tex's Berserker, CSKILL_TEX 3, cost 6.5, recovery 1.2, his start and end sounds, max-stamina 100: demo-own, the product owner's request (#407), in place of the campaign type's CSKILL_KINGMAN 5 (cost 3, recovery 1.5: the briefcase, #201, isn't built). The cost and recovery are the deathmatch Tex's (objecttypes-dm.xml line 51, mp_common's `<base name=\"mp_tex\">`), the product owner's choice, not the campaign Tex's 2.2 / 1.8"),
        ("speeds", Origin::Guess, "the campaign type's 0 / 1.41 / 4.53 / 6.2 kept: no sdm type is his model; the sdm bosses run 5 - 5.5 and dash 7 - 7.2"),
        ("camera", Origin::Rule, "3.2 1 0 alive, dead 3.5 5 0: the common set, carried by 9 of the 20 sdm types; no sdm type is of his model. The product owner chose it over the sdm Hunter Lord's 4 5 0 (h_0959b0fc, the boss of the nearest body: capsule r 0.45 x 2.1 against his 0.5 x 2.0)"),
        ("ammo", Origin::Guess, "High ROF Ammo for the Kman Auto (rule); 120 the sdm Hawk's, McTavish's, Gunthar Ghent's and Shrike Soldier's count"),
        ("second gun", Origin::Guess, "a second Kman Auto h_eae7f2e3 in his second weapon slot (two of the same gun in the inventory), switched between as usual (no dual wield): demo-own, the product owner's request (#407). Against his data: his `<limit-weapon one=\"0 8\" two=\"8 8\">` (objecttypes-m03_c.xml line 71) has slot 1 take pistols (class 0) and slot 2 take nothing, so a second gun in slot 2 is the demo's, which `spawn_unit` allows as it doesn't check `slot_classes`; both draw on the one High ROF Ammo reserve (the `ammo` row). In berserk both are drawn, the second gun in the other hand (the left one at the mirror of the trigger hand's mount), with the arm without the gun in hand posed as the mirror of the other (the demo's own: only Tex's model has a SECOND_HAND and berserk clips; play.rs `build_weapon`, play_mirror_arm.rs). His model has no stow hardpoint either, so the demo gives him a holster on the side of each hip (#410: Flint's pistol holster h_f4ccf78c on the right, scaled to his thigh, set 0.10 m back and 0.12 m up onto his pelvis, and its mirror on the left; #409 had both guns on the left hip), each gun belonging to a side and its hand, the left one held and fired left-handed (his arms exchanged, play_mirror_arm.rs); the swap is a timed switch of the demo's (play_holster.rs, #409) that his hands do side to side, the hand in use holstering its gun and the other drawing from its own hip, and the berserk's second gun is fetched and put back by its own hand (play_reach.rs, #410); a pickup replaces the pistol in the hand in use (#410: his data's mode 0 sends every pickup to slot 1)"),
        ("picture", Origin::Real, "kingmen.tga h_fb53f8eb: the cut roster's select picture of Kingman in his grey suit, in splash_screen"),
    ],
};

/// The Subversive, the Terrorist Cell's senior terrorist and the Kingman Posse's trooper: m03_c's
/// campaign type (36 hp; m08's 88), with hit points 70 (rule: the standard tier, Tex's), home slot 4,
/// Hawk's place at the left (guess: the product owner's seat, #400, which swapped the two cut
/// troopers' seats), face_subversive.tga (real: a cut
/// face), Tex's speeds (rule: the Ferguson four's, on the same ms_militia) and the Bower 20 with 40
/// Shotgun Ammo (guess: demo-own, the product owner's request of 2026-11-09, in place of the base's
/// Confed LZR-23, which has no ammo item). The Orbital Beam, cost 55, recovery 2.3 (guess: demo-own,
/// the product owner's request, #407; the campaign type has skill-set 0).
/// Its camera is 3.2 m at 1 degree alive, 3.5 m dead (rule: the sdm Militia's block h_1563301d, the same
/// ms_militia model and the common set, as their speeds), not the campaign type's 1.55 m at 10.
pub const SUBVERSIVE: Class = Class {
    key: "mp_subversive_marine",
    base: "subversive@m03_c",
    library: "terrorist_cell",
    hitpoints: 70.0,
    slot: 4,
    face: Some("face_subversive.tga"),
    name: "Subversive",
    picture: h("subversive.tga"),
    speeds: Some(MILITIA_SPEEDS),
    ammo: Some((SHOTGUN_AMMO, 40)),
    extra_gun: None,
    guns: Some(&[BOWER_20]),
    camera: CAMERA_COMMON,
    skill: Some(ORBITAL_BEAM_DEMO),
    why: &[
        ("name", Origin::Real, "mp_subversive_marine h_1f330430: the cut roster's unlock flag"),
        ("gun", Origin::Guess, "the Bower 20 h_fa9e169d and 40 Shotgun Ammo h_e5d6b39e, in place of the base type's Confed LZR-23 (which has no ammo item): demo-own, the product owner's request of 2026-11-09"),
        ("hitpoints", Origin::Rule, "70: the standard tier, Tex's; the senior terrorist (36 hp to the Terrorist's 25)"),
        ("face", Origin::Real, "face_subversive.tga h_f7f1acff: a cut face in common's textures"),
        ("skill", Origin::Guess, "the Orbital Beam, CSKILL_ORBITAL_BEAM 9, cost 55, recovery 2.3, max-stamina 100: demo-own, the product owner's request (#407), the dm Confed Marine's skill. The game's Subversive has skill-set 0, no skill"),
        ("speeds", Origin::Rule, "Tex's 3 / 3.6 / 7.8 / 8.5: the Ferguson four's, on the same ms_militia"),
        ("camera", Origin::Rule, "3.2 1 0 alive, dead 3.5 5 0, copied from the sdm Militia h_1563301d: the same ms_militia model (the Ferguson four all carry it)"),
        ("picture", Origin::Real, "subversive.tga h_e1a19b31: the cut roster's select picture, in splash_screen"),
    ],
};

/// The name of the Red Hand's portrait, a texture the demo derives (#400), **not one of the data's**:
/// `Game::texture_rgba` makes it from `RED_HAND_FACE_SOURCE` (`red_hand_face`) when it is asked for,
/// and the HUD caches it as an image like any face. The name is the demo's own.
pub const RED_HAND_FACE: &str = "demo_face_red_hand.tga";

/// The cut face the Red Hand's portrait is derived from: the Terrorist's (h_0be444b1, 32 x 32, in
/// common's library; the Red Hand has the same dark helmet and the data has no face of its own).
pub const RED_HAND_FACE_SOURCE: &str = "face_terrorist.tga";

/// The rows of the Terrorist's face that are the helmet, counted from the top of the picture (a 32
/// row texture: its rim and dark dome, rows 5 - 7 and 8 - 16 of the picture, and the visor), kept as
/// the Terrorist has them. The rows below are the collar, shoulders and chest. Read off the face's
/// value and saturation grid: the helmet's lower edge is the near-black row 16, the body starts at 17.
const RED_HAND_HELMET_ROWS: usize = 17;

/// The Red Hand's armour colours by the value (brightness 0 - 1) of the Terrorist's body texel they
/// replace: (value, red, green, blue). Dark brown in the shadows, a red band for the shaded folds
/// (the model's red markings), then the tans, then a light tan for the highlights. The colours are the
/// dominant ones of the Red Hand's own skin texture h_e2aebd26 (e05's, the colour texture of its
/// material h_f442845f; the model's other textures h_1c7e6cf8, h_fb7fd9a7 and h_0b618930 are the
/// Terrorist's and the Militia's too): a k-means (k = 6) of its texels with saturation over 0.3 and
/// alpha over 40 (about 2,900) gave dark brown (30, 17, 8) and (42, 28, 14), maroon (86, 46, 28) and
/// (114, 61, 49) (the hue 0 - 20 degrees texels' mean), tan (140, 116, 79), (163, 143, 97) (the hue 25 -
/// 55 degrees, value over 0.5 texels' mean) and (171, 146, 104), light tan (206, 169, 129); and a
/// k-means of its fully opaque texels (57) added the strong red of the markings, (146, 24, 13) and
/// (150, 40, 28). The red band uses that strong red, (146, 38, 26). The stops' values (where each
/// colour sits on the source's shading) are a fit by eye, against the Red Hand model in the demo, so
/// that the shaded sides read red and the lit plate tan, as the model's red-and-tan armour does.
const RED_HAND_RAMP: [(f32, [f32; 3]); 7] = [
    (0.00, [30.0, 17.0, 8.0]),
    (0.10, [86.0, 46.0, 28.0]),
    (0.22, [146.0, 38.0, 26.0]),
    (0.32, [128.0, 48.0, 36.0]),
    (0.38, [163.0, 143.0, 97.0]),
    (0.55, [171.0, 146.0, 104.0]),
    (0.75, [206.0, 169.0, 129.0]),
];

/// The Terrorist's own skin, under his visor (#402): the opening of his helmet, a patch of warm mauve
/// and pink-brown texels at picture rows 16 - 20, columns 4 - 7: (74, 52, 57), (98, 76, 76), (123,
/// 100, 95) and the lit chin (148, 125, 115) at rows 19 - 20 (values 0.29 - 0.58), framed by the
/// visor's dark blue-black texels to its right (columns 8 - 11) and the black of the neck under it
/// (rows 20 - 21). Found by exporting `face_terrorist.tga` (h_0be444b1, `tools/tex_tool.py export` on
/// common's archive, flipped upright) and looking at the 32 x 32 picture enlarged. `red_hand_face`
/// took these texels for armour (rows 17 - 20 are below its helmet rows) and recoloured them to the
/// Red Hand's tan and red; it now keeps them as the Terrorist has them: rows 17 - 20 (row 16 is a
/// helmet row, kept already), columns 3 - 11. A fit by eye on the enlarged portrait.
const RED_HAND_SKIN_ROWS: std::ops::Range<usize> = 17..21;
/// The columns of `RED_HAND_SKIN_ROWS`' patch, counted from the picture's left; see that constant.
const RED_HAND_SKIN_COLUMNS: std::ops::Range<usize> = 3..12;

/// How much of the Terrorist's own texel `red_hand_face` keeps at `distance` texels (Chebyshev) outside
/// the patch of `RED_HAND_SKIN_ROWS` x `RED_HAND_SKIN_COLUMNS`: all of it inside, half in the ring of
/// texels round it (the other half the armour's colour, so the patch blends into the collar and hood
/// instead of ending on a box) and none beyond. A fit by eye on the enlarged portrait.
fn red_hand_skin_weight(distance: usize) -> f32 {
    match distance {
        0 => 1.0,
        1 => 0.5,
        _ => 0.0,
    }
}

/// `ramp`'s colour for a texel of value `v` (0 - 1): between its two nearest stops, and the end stop's
/// colour beyond the ends.
fn ramp_colour(ramp: &[(f32, [f32; 3])], v: f32) -> [f32; 3] {
    // (above the last stop the last colour holds)
    let k = ramp.iter().position(|s| s.0 >= v).unwrap_or(ramp.len() - 1).max(1);
    let (lo, hi) = (ramp[k - 1], ramp[k]);
    let t = ((v - lo.0) / (hi.0 - lo.0)).clamp(0.0, 1.0);
    [0, 1, 2].map(|j| lo.1[j] + (hi.1[j] - lo.1[j]) * t)
}

/// The Red Hand's portrait: the Terrorist's face texels (`RED_HAND_FACE_SOURCE`, RGBA8 as
/// `Game::texture_rgba` gives them, `width` texels a row, the bottom row first) with everything below
/// the helmet (`RED_HAND_HELMET_ROWS` rows from the top: the collar, shoulders and chest) recoloured
/// from the Red Hand's skin: each texel's value is looked up in `RED_HAND_RAMP`, so the shading is the
/// source's and the colours the Red Hand's tan and red. Except the Terrorist's own skin under his
/// visor (`RED_HAND_SKIN_ROWS` x `RED_HAND_SKIN_COLUMNS`, #402): those texels stay as the Terrorist
/// has them, and the ring of texels round the patch is mixed half and half with the armour's colour
/// (`red_hand_skin_weight`). The helmet's other texels, with its dark dome, grey rim and visor, and
/// every alpha (the transparent background) are kept. The demo's own derived image, not the data's;
/// the armour's colours are the Red Hand's skin texture's, the stops' values and the rows and columns
/// fits by eye.
pub fn red_hand_face(rgba: &[u8], width: usize) -> Vec<u8> {
    let w = width.max(1);
    let rows = rgba.len() / 4 / w;
    // (how many texels a coordinate lies outside a range)
    let outside = |x: usize, r: &std::ops::Range<usize>| if x < r.start { r.start - x } else if x >= r.end { x + 1 - r.end } else { 0 };
    rgba.chunks_exact(4).enumerate().flat_map(|(i, p)| {
        // (library order: row 0 is the picture's bottom)
        let from_top = rows - 1 - i / w;
        if from_top < RED_HAND_HELMET_ROWS {
            return [p[0], p[1], p[2], p[3]];
        }
        let v = p[0].max(p[1]).max(p[2]) as f32 / 255.0;
        let armour = ramp_colour(&RED_HAND_RAMP, v);
        let keep = if p[3] > 0 {
            red_hand_skin_weight(outside(from_top, &RED_HAND_SKIN_ROWS).max(outside(i % w, &RED_HAND_SKIN_COLUMNS)))
        } else {
            0.0
        };
        let c = |j: usize| (p[j] as f32 * keep + armour[j] * (1.0 - keep)).round() as u8;
        [c(0), c(1), c(2), p[3]]
    }).collect()
}

/// The Filthy Mutant's portrait, a texture the demo derives (#401), **not one of the data's**:
/// `Game::texture_rgba` makes it from `MUTANT_FACE_SOURCE` (`mutant_face`) when it is asked for.
/// The name is the demo's own.
pub const MUTANT_FILTHY_FACE: &str = "demo_face_mutant_filthy.tga";
/// The Molotov Mutant's portrait, derived the same way (#401); the name is the demo's own.
pub const MUTANT_MOLOTOV_FACE: &str = "demo_face_mutant_molotov.tga";
/// The Ugly Mutant's portrait (#401): the data's mutant face in its own colours with the black box
/// cleared and the art fitted; the name is the demo's own.
pub const MUTANT_UGLY_FACE: &str = "demo_face_mutant_ugly.tga";

/// The data's one mutant face (h_fc5f519f, 32 x 32, in common's library) the three mutant portraits
/// are derived from: 27 x 21 texels of art at the picture's top left (columns 0 - 26, picture rows
/// 0 - 20; rows 11 - 31 of the texels as the library keeps them, the bottom row first, like every
/// face's art) with 109 opaque pure-black texels beside the head (a 7 x 10 block at the art's right
/// and a corner at its left, which the radar shows as a hard black box), the rest transparent.
pub const MUTANT_FACE_SOURCE: &str = "face_mutant.tga";

/// The largest value (the brightest channel, 0 - 255) of a texel `mutant_face` takes for the black
/// box: the box is pure black (value 0) and the near-black shading round it starts at 8. 2 is a
/// guess that keeps the shading texels and clears the box (109 texels, the ticket's 107 - 120).
const MUTANT_BOX_BLACK: u8 = 2;

/// The box `mutant_face` fits the cleared art into, in texels of the 32 x 32 picture (#401): the art's
/// whole opaque bounding box is scaled down uniformly (aspect kept, never enlarged) to fit
/// `MUTANT_FIT_WIDTH` x `MUTANT_FIT_HEIGHT`, centred across the texture and `MUTANT_FIT_TOP` rows
/// below its top, so nothing touches the texture's border and no head is cut. Measured on the nine
/// other portraits (`tools/tex_tool.py export`, opaque bounds, the picture's rows from the top): their
/// art is 21 - 27 columns wide (mean 23.4: the Terrorist, the Subversive, Flint's, Hawk's and the
/// Supermutant's 21 - 22, Brutus's, Tex's and Kingman's 27) and 24 - 31 rows tall, starting at the
/// top row (Tex's at 0 - 1) except Kingman's at row 3, and ending at row 26 - 30. The width is the
/// mean rounded, the top Kingman's margin, the height the rows left under it down to row 26 (the
/// most common bottom); the box is a fit by eye on those.
const MUTANT_FIT_WIDTH: f32 = 24.0;
/// See `MUTANT_FIT_WIDTH`: the box's height, rows 3 - 26.
const MUTANT_FIT_HEIGHT: f32 = 24.0;
/// See `MUTANT_FIT_WIDTH`: the rows of clear texels above the fitted art, Kingman's margin.
const MUTANT_FIT_TOP: f32 = 3.0;

/// A skin's colours as the quantiles of its texels: eight colours, the mean of each eighth of the
/// texture's texels sorted by value (the brightest channel), from the darkest eighth to the lightest.
/// What `mutant_face` recolours a face with: a texel's rank among the face's own texels picks the
/// colour at the same rank here, so the face keeps its shading (its light and shadow) and takes the
/// skin's colours.
pub type SkinRamp = [[f32; 3]; 8];

/// The Filthy Mutant's skin: the texture h_1ac02ad3 (256 x 256 in e23, the colour texture of his
/// model's materials h_ed6ca9fc and h_000f0cc9: the head's and hands' skin, brown and pink, mean
/// (110, 70, 52)), eight value-quantile means of all its texels (alpha ignored: the model's material
/// draws it opaque). The Molotov Mutant has the same model and the same textures (e23's h_f0c5e50e
/// carries the compound h_18f5f8dc, materials h_09083c5f, h_ed6ca9fc, h_000f0cc9 and h_1b065d73, as
/// the Filthy's h_0b5f6e21), so the pair's different faces are the demo's choice, not the data's.
pub const FILTHY_SKIN: SkinRamp = [
    [34.0, 22.0, 14.0], [51.0, 33.0, 22.0], [67.0, 41.0, 26.0], [88.0, 51.0, 32.0],
    [111.0, 57.0, 34.0], [142.0, 82.0, 61.0], [186.0, 121.0, 98.0], [222.0, 160.0, 135.0],
];

/// The Molotov Mutant's skin (the demo's choice, see `FILTHY_SKIN`): the texture h_fe8edd48 (256 x 256
/// in e23, the colour texture of the same model's material h_09083c5f, the hair and fur: tan and
/// cream with orange-brown shadows, mean (159, 113, 85), against the blond and tan the model shows),
/// as `FILTHY_SKIN`.
pub const MOLOTOV_SKIN: SkinRamp = [
    [32.0, 1.0, 2.0], [59.0, 23.0, 14.0], [148.0, 96.0, 63.0], [178.0, 119.0, 79.0],
    [195.0, 135.0, 93.0], [209.0, 155.0, 114.0], [218.0, 170.0, 133.0], [236.0, 207.0, 184.0],
];

/// The portrait of a mutant (#401), the demo's own derived image, made from the data's mutant face
/// (`MUTANT_FACE_SOURCE`, RGBA8 as `Game::texture_rgba` gives it, `width` texels a row, the picture's
/// bottom row first) in three steps:
///  1. **the black box**: the opaque near-black texels (`MUTANT_BOX_BLACK`) joined to the art's edge
///     (the texture's border or a transparent texel) turn transparent, a flood fill over the
///     four-connected texels, so the head sits as the other portraits' do;
///  2. **the colours**, when `skin` is given: each texel keeps its place in the face's own shading
///     (its rank among the face's remaining opaque texels by value, ties sharing their mean) and takes
///     the skin's colour at that quantile (`SkinRamp`, interpolated between the eight);
///  3. **the fit**: the cleared art's whole opaque bounding box scaled down to fit the box of
///     `MUTANT_FIT_WIDTH` x `MUTANT_FIT_HEIGHT` (aspect kept), centred across the texture and
///     `MUTANT_FIT_TOP` rows from its top (bilinear on premultiplied colour, so the edge fades into the
///     clear padding): the whole head shows inside the portrait, as the other portraits' art sits.
pub fn mutant_face(rgba: &[u8], width: usize, skin: Option<&SkinRamp>) -> Vec<u8> {
    let w = width.max(1);
    let rows = rgba.len() / 4 / w;
    let mut px: Vec<[u8; 4]> = rgba.chunks_exact(4).map(|p| [p[0], p[1], p[2], p[3]]).collect();
    // 1. the box: flood from the black texels at the border of the art
    let black = |p: &[u8; 4]| p[3] > 0 && p[0].max(p[1]).max(p[2]) <= MUTANT_BOX_BLACK;
    let neighbours = |i: usize| {
        let (x, y) = (i % w, i / w);
        [(x > 0).then(|| i - 1), (x + 1 < w).then(|| i + 1), (y > 0).then(|| i - w), (y + 1 < rows).then(|| i + w)]
    };
    let mut stack: Vec<usize> = (0..px.len())
        .filter(|&i| black(&px[i]) && neighbours(i).iter().any(|n| n.is_none_or(|n| px[n][3] == 0)))
        .collect();
    while let Some(i) = stack.pop() {
        if !black(&px[i]) {
            continue;
        }
        px[i] = [0, 0, 0, 0];
        stack.extend(neighbours(i).into_iter().flatten().filter(|&n| black(&px[n])));
    }
    // 2. the colours, by rank among the opaque texels' values
    if let Some(skin) = skin {
        let mut values: Vec<u8> = px.iter().filter(|p| p[3] > 0).map(|p| p[0].max(p[1]).max(p[2])).collect();
        values.sort_unstable();
        let n = values.len().max(1) as f32;
        for p in px.iter_mut().filter(|p| p[3] > 0) {
            let v = p[0].max(p[1]).max(p[2]);
            let (below, upto) = (values.partition_point(|&x| x < v), values.partition_point(|&x| x <= v));
            let q = (below + upto) as f32 / 2.0 / n;
            // (the eight colours are the quantiles' centres, 1/16, 3/16 ... 15/16; the ends hold)
            let at = (q * 8.0 - 0.5).clamp(0.0, 7.0);
            let k = (at.floor() as usize).min(6);
            let t = at - k as f32;
            let c = |j: usize| (skin[k][j] + (skin[k + 1][j] - skin[k][j]) * t).round() as u8;
            *p = [c(0), c(1), c(2), p[3]];
        }
    }
    // 3. the fit: the whole head inside the box, as the other portraits' art sits
    fit_face(&px, w, rows)
}

/// Step 3 of `mutant_face`, shared with `feral_meancast_face` and `picture_face`: fits the
/// picture's opaque bounding box (its picture rows from the top) into the portraits' box,
/// `MUTANT_FIT_WIDTH` x `MUTANT_FIT_HEIGHT` texels `MUTANT_FIT_TOP` rows below the top of a 32 x
/// 32 picture, centred across it: scaled uniformly (aspect kept, never enlarged), bilinear on
/// premultiplied colour, so the edge fades into the clear padding. `px` holds the picture's RGBA8
/// texels in library order (`width` a row, `rows` rows, the picture's bottom row first); an
/// all-clear picture is returned as it is. See `MUTANT_FIT_WIDTH` for the measurements the box
/// comes from.
fn fit_face(px: &[[u8; 4]], width: usize, rows: usize) -> Vec<u8> {
    fit_face_in(px, width, rows, false)
}

/// `fit_face`'s fit, with `enlarge` true allowing the art to be scaled up into its box: a cut
/// select picture's head is about 12 x 17 texels of 128, smaller than the 24 x 24 box, and
/// `picture_face` enlarges it to fill the box as the portraits' art does. `fit_face`'s own calls
/// keep art smaller than the box at its size.
fn fit_face_in(px: &[[u8; 4]], width: usize, rows: usize, enlarge: bool) -> Vec<u8> {
    let w = width.max(1);
    let from_top = |i: usize| rows - 1 - i / w;
    let (mut x_lo, mut x_hi, mut y_lo, mut y_hi) = (usize::MAX, 0, usize::MAX, 0);
    for (i, _) in px.iter().enumerate().filter(|(_, p)| p[3] > 0) {
        (x_lo, x_hi) = (x_lo.min(i % w), x_hi.max(i % w));
        (y_lo, y_hi) = (y_lo.min(from_top(i)), y_hi.max(from_top(i)));
    }
    if x_lo > x_hi {
        return px.iter().flatten().copied().collect();
    }
    let (bw, bh) = ((x_hi - x_lo + 1) as f32, (y_hi - y_lo + 1) as f32);
    let scale = (MUTANT_FIT_WIDTH / bw).min(MUTANT_FIT_HEIGHT / bh);
    let scale = if enlarge { scale } else { scale.min(1.0) };
    // (the art's left edge lands so its box is centred across the texture)
    let left = (w as f32 - bw * scale) / 2.0;
    let at = |x: i64, y: i64| -> [f32; 4] {
        // (beyond the texture is clear)
        if x < 0 || y < 0 || x >= w as i64 || y >= rows as i64 {
            return [0.0; 4];
        }
        let p = px[y as usize * w + x as usize];
        let a = p[3] as f32 / 255.0;
        [p[0] as f32 * a, p[1] as f32 * a, p[2] as f32 * a, a]
    };
    let mut out = Vec::with_capacity(w * rows * 4);
    for y in 0..rows {
        for x in 0..w {
            let row_from_top = (rows - 1 - y) as f32;
            let u = x_lo as f32 + (x as f32 + 0.5 - left) / scale - 0.5;
            let v_top = y_lo as f32 + (row_from_top + 0.5 - MUTANT_FIT_TOP) / scale - 0.5;
            let v = rows as f32 - 1.0 - v_top;
            let (x0, y0) = (u.floor() as i64, v.floor() as i64);
            let (tx, ty) = (u - x0 as f32, v - y0 as f32);
            let mut s = [0f32; 4];
            for (dx, dy, wgt) in [(0, 0, (1.0 - tx) * (1.0 - ty)), (1, 0, tx * (1.0 - ty)), (0, 1, (1.0 - tx) * ty), (1, 1, tx * ty)] {
                let q = at(x0 + dx, y0 + dy);
                for j in 0..4 {
                    s[j] += q[j] * wgt;
                }
            }
            let a = s[3];
            let un = |c: f32| if a > 0.0 { (c / a).round().clamp(0.0, 255.0) as u8 } else { 0 };
            out.extend_from_slice(&[un(s[0]), un(s[1]), un(s[2]), (a * 255.0).round() as u8]);
        }
    }
    out
}

/// The Feral Meancast's HUD portrait, Reloaded's own derived texture (as #400's and #401's),
/// **not one of the data's**: `Game::texture_rgba` makes it from `FERAL_MEANCAST_FACE_SOURCE`
/// (`feral_meancast_face`) when it is asked for, and the HUD caches it as an image like any face.
/// The data's Feral Meancast types have no portrait of their own (e06's h_19d569c9, e10's
/// h_ec828eed and m01_a/b's h_058ec9f0: `portrait none`); `Game::feral_meancast_portraits` gives
/// them this one, so a Feral Meancast's place on the radar shows a face instead of the "?". The
/// name is Reloaded's own (the product owner's request of 2026-12-18).
pub const FERAL_MEANCAST_FACE: &str = "demo_face_feral_meancast.tga";

/// The data's cut picture the Feral Meancast's portrait is cut from: `feral_meancast.tga`
/// (h_10b1e538, 128 x 128, in splash_screen's library: the gallery's select picture, a hunched
/// blue-scaled feral with a red crest and tail), the only Feral Meancast picture the data has.
pub const FERAL_MEANCAST_FACE_SOURCE: &str = "feral_meancast.tga";

/// The label of the data's Feral Meancast types: h_ff097f21, the string-table entry "Feral
/// Meancast" (the catalogue's hash; note it is not `h("Feral Meancast")`, 0xf8ad71ff: a type's
/// label is the data's own hash of its label name), the one e06's h_19d569c9, e10's h_ec828eed and
/// m01_a/b's h_058ec9f0 carry (`feral_meancast_portraits`).
const FERAL_MEANCAST_LABEL: u32 = 0xFF09_7F21;

/// The columns of `feral_meancast.tga`'s head the Feral Meancast's portrait is cut from, counted
/// from the picture's left: columns 42 - 73 (32 texels): the feral's blue-scaled head with its
/// yellow eye and cream chin, the red crest behind it at the right and the hump's edge at the left.
/// A fit by eye on the picture enlarged (`decompiled/textures/splash_screen/h_10b1e538.png`, flipped
/// upright; the head's own bounds: columns 45 - 70, picture rows 5 - 31).
const FERAL_MEANCAST_CROP_X: usize = 42;
/// The picture row from the top of `feral_meancast.tga` the portrait's top row is: rows 3 - 34 (32
/// texels, the crest's top at row 3); see `FERAL_MEANCAST_CROP_X`.
const FERAL_MEANCAST_CROP_TOP: usize = 3;

/// The Feral Meancast's portrait, Reloaded's own derived image, in two steps from the data's
/// select picture (`FERAL_MEANCAST_FACE_SOURCE`, RGBA8 as `Game::texture_rgba` gives it, `width`
/// texels a row, the picture's bottom row first):
///  1. **the cut**: a 32 x 32 texel tile, `FERAL_MEANCAST_CROP_X` columns from the picture's left
///     and `FERAL_MEANCAST_CROP_TOP` rows from its top, in the picture's own texels (the feral's
///     blue-scaled head with its yellow eye and cream chin, the red crest and hump round it), the
///     picture's alpha (its transparent background) kept; texels beyond a smaller source are left
///     clear;
///  2. **the fit**: the tile's opaque art scaled down into the same box as `mutant_face`'s (#401:
///     `fit_face`, `MUTANT_FIT_WIDTH` x `MUTANT_FIT_HEIGHT`, 24 x 24 texels `MUTANT_FIT_TOP` rows
///     below the top, centred across the picture, bilinear), 32 texels to 24 here, so the feral
///     fills the box as the other portraits' art does and nothing touches the 32 x 32 texture's
///     border.
/// Reloaded's own image, not the data's; the cut is a fit by eye on the picture enlarged.
pub fn feral_meancast_face(rgba: &[u8], width: usize) -> Vec<u8> {
    let w = width.max(1);
    let rows = rgba.len() / 4 / w;
    // 1. the cut, in library order: row 0 is the picture's bottom row
    let mut cut = vec![[0u8; 4]; 32 * 32];
    for y in 0..32 {
        // (the cut's row y from the bottom is picture row `from_top` from the top)
        let from_top = FERAL_MEANCAST_CROP_TOP + 31 - y;
        let Some(sy) = rows.checked_sub(1 + from_top) else { continue };
        for x in 0..32 {
            let sx = FERAL_MEANCAST_CROP_X + x;
            if sx < w {
                let si = (sy * w + sx) * 4;
                cut[y * 32 + x] = [rgba[si], rgba[si + 1], rgba[si + 2], rgba[si + 3]];
            }
        }
    }
    // 2. the fit: into the portraits' box, as the mutants' faces sit
    fit_face(&cut, 32, 32)
}

/// The Lesser Priest's HUD portrait, Reloaded's own derived texture (as the Feral Meancast's),
/// **not one of the data's**: `Game::texture_rgba` makes it from `LESSER_PRIEST_FACE_SOURCE`
/// (`lesser_priest_face`) when it is asked for, and the Seer Zealots' tuned Lesser Priest carries
/// it as its portrait (`LESSER_PRIEST_ZEALOT_TYPE`). The data's m02_a Lesser Priest h_e95d12ff has
/// `portrait none, skull none`, and no texture of the data is his face; the cut select picture is
/// the only picture the data has of him. The name is Reloaded's own.
pub const LESSER_PRIEST_FACE: &str = "demo_face_lesser_priest.tga";

/// The data's cut select picture the Lesser Priest's portrait is cut from: `lesserpriest.tga`
/// (h_e1555c19, 128 x 128, in splash_screen's library: the gallery's cut character, a bald man in
/// a red-and-gold robe with his arms wide).
pub const LESSER_PRIEST_FACE_SOURCE: &str = "lesserpriest.tga";

/// The crop of `lesserpriest.tga` the Lesser Priest's portrait is cut from
/// (`(column, picture row from the top, width, height)`): columns 51 - 76 and picture rows 5 - 24
/// (26 x 20 texels), the head's own bounds columns 57 - 68 and rows 8 - 24 (12 x 17: a bald head,
/// no neck above the collar, which widens from row 25); chosen by eye on the picture enlarged.
const LESSER_PRIEST_CROP: (usize, usize, usize, usize) = (51, 5, 26, 20);

/// The Lesser Priest's portrait, Reloaded's own derived image (`LESSER_PRIEST_FACE`), cut from
/// the data's select picture `lesserpriest.tga` (`LESSER_PRIEST_FACE_SOURCE`, RGBA8 as
/// `Game::texture_rgba` gives it, `width` texels a row, the picture's bottom row first): the
/// bald head (`LESSER_PRIEST_CROP`, 12 x 17 texels of the 128), enlarged and fitted into the
/// portraits' 24 x 24 box by `picture_face`.
pub fn lesser_priest_face(rgba: &[u8], width: usize) -> Vec<u8> {
    picture_face(rgba, width, LESSER_PRIEST_CROP)
}

/// The Seer Slave's HUD portrait, Reloaded's own derived texture, **not one of the data's**:
/// `Game::texture_rgba` makes it from `SEER_SLAVE_FACE_SOURCE` (`seer_slave_face`) when it is
/// asked for, and the Seer Zealots' tuned Seer Slave carries it as its portrait
/// (`SEER_SLAVE_ZEALOT_TYPE`). The data's m02_a Seer Slave h_ec929d4c has `portrait none, skull
/// none`; its cut select picture is the only picture the data has of it. The name is Reloaded's
/// own.
pub const SEER_SLAVE_FACE: &str = "demo_face_seer_slave.tga";

/// The data's cut select picture the Seer Slave's portrait is cut from: `slave.tga` (h_e848500e,
/// 128 x 128, in splash_screen's library: the gallery's cut character, the thin bald figure).
pub const SEER_SLAVE_FACE_SOURCE: &str = "slave.tga";

/// The crop of `slave.tga` the Seer Slave's portrait is cut from
/// (`(column, picture row from the top, width, height)`): columns 51 - 76 and picture rows 5 - 28
/// (26 x 24 texels), the head's columns 57 - 68 and rows 8 - 24 with the neck's rows 25 - 28
/// (12 x 21); chosen by eye on the picture enlarged.
const SEER_SLAVE_CROP: (usize, usize, usize, usize) = (51, 5, 26, 24);

/// The Seer Slave's portrait, Reloaded's own derived image (`SEER_SLAVE_FACE`), cut from the
/// data's select picture `slave.tga` (`SEER_SLAVE_FACE_SOURCE`, RGBA8 as `Game::texture_rgba`
/// gives it, `width` texels a row, the picture's bottom row first): the head and neck
/// (`SEER_SLAVE_CROP`, 12 x 21 texels of the 128), enlarged and fitted into the portraits'
/// 24 x 24 box by `picture_face`.
pub fn seer_slave_face(rgba: &[u8], width: usize) -> Vec<u8> {
    picture_face(rgba, width, SEER_SLAVE_CROP)
}

/// The head of a cut select picture as a 32 x 32 HUD portrait (`lesser_priest_face`,
/// `seer_slave_face`): `crop` is (column, picture row from the top, width, height) in the source
/// picture; the crop is copied into a 32 x 32 tile in library order (texels beyond a smaller
/// source left clear) and fitted into the portraits' 24 x 24 box by `fit_face_in` with
/// enlargement, so a head smaller than the box fills it as the other portraits' art does,
/// bilinear on premultiplied colour (its edge fades into the clear padding). Reloaded's own
/// image, not the data's.
fn picture_face(rgba: &[u8], width: usize, crop: (usize, usize, usize, usize)) -> Vec<u8> {
    let w = width.max(1);
    let rows = rgba.len() / 4 / w;
    let (cx, top, cw, ch) = crop;
    let (cw, ch) = (cw.min(32), ch.min(32));
    let mut cut = vec![[0u8; 4]; 32 * 32];
    for y in 0..ch {
        let Some(sy) = rows.checked_sub(1 + top + y) else { continue };
        for x in 0..cw {
            let sx = cx + x;
            if sx < w {
                let si = (sy * w + sx) * 4;
                // (the cut's row y from the bottom is picture row `top + y` from the top)
                cut[(ch - 1 - y) * 32 + x] = [rgba[si], rgba[si + 1], rgba[si + 2], rgba[si + 3]];
            }
        }
    }
    fit_face_in(&cut, 32, 32, true)
}

/// A portrait Reloaded's own derives instead of the data keeping it: its texture name, the texture
/// it is made from and that texture's library, its size and how (`Game::texture_rgba` makes it
/// when it is asked for, the HUD caches it as an image like any face).
pub struct DerivedFace {
    /// Reloaded's own texture name (`RED_HAND_FACE` ...)
    pub name: &'static str,
    /// the data's texture it is made from
    pub source: &'static str,
    /// the texture library (archive) `source` is in: "common" for the data's faces, "splash_screen"
    /// for the cut select pictures `feral_meancast.tga`, `lesserpriest.tga` and `slave.tga`, which
    /// only that library holds (`Game::load_derived_face_sources` loads that library's textures for
    /// its source)
    pub source_library: &'static str,
    /// the image's width and height in texels: 32 x 32, the portraits' box (play_hud.rs
    /// `PORTRAIT_BOX`), whatever the source's size (the select pictures are 128 x 128)
    pub size: u32,
    /// the image: the source's RGBA8 and its width in texels, the picture's bottom row first
    pub make: fn(&[u8], usize) -> Vec<u8>,
}

/// The portraits Reloaded's own derives (#400, #401, the Feral Meancast's of 2026-12-18 and the
/// Seer Zealots' Lesser Priest's and Seer Slave's of 2026-12-19): the Red Hand's from the
/// Terrorist's, the three mutants' from the shared mutant face, the Feral Meancast's cut from
/// `feral_meancast.tga`, and the Lesser Priest's and the Seer Slave's cut from their cut select
/// pictures `lesserpriest.tga` and `slave.tga`.
pub const DERIVED_FACES: [DerivedFace; 7] = [
    DerivedFace { name: RED_HAND_FACE, source: RED_HAND_FACE_SOURCE, source_library: "common", size: 32, make: red_hand_face },
    DerivedFace { name: MUTANT_FILTHY_FACE, source: MUTANT_FACE_SOURCE, source_library: "common", size: 32, make: |p, w| mutant_face(p, w, Some(&FILTHY_SKIN)) },
    DerivedFace { name: MUTANT_MOLOTOV_FACE, source: MUTANT_FACE_SOURCE, source_library: "common", size: 32, make: |p, w| mutant_face(p, w, Some(&MOLOTOV_SKIN)) },
    DerivedFace { name: MUTANT_UGLY_FACE, source: MUTANT_FACE_SOURCE, source_library: "common", size: 32, make: |p, w| mutant_face(p, w, None) },
    DerivedFace { name: FERAL_MEANCAST_FACE, source: FERAL_MEANCAST_FACE_SOURCE, source_library: "splash_screen", size: 32, make: feral_meancast_face },
    DerivedFace { name: LESSER_PRIEST_FACE, source: LESSER_PRIEST_FACE_SOURCE, source_library: "splash_screen", size: 32, make: lesser_priest_face },
    DerivedFace { name: SEER_SLAVE_FACE, source: SEER_SLAVE_FACE_SOURCE, source_library: "splash_screen", size: 32, make: seer_slave_face },
];

/// The derived portrait whose texture has the name hash `name`, if it is one.
pub fn derived_face(name: u32) -> Option<&'static DerivedFace> {
    DERIVED_FACES.iter().find(|d| h(d.name) == name)
}

/// The Orbital Beam the Red Hand carries (#407, demo-own: the product owner's request; the
/// Red Hand's campaign type has skill-set 0): CSKILL_ORBITAL_BEAM 9 with the dm Confed Marine's
/// cost 55 and recovery 2.3 (objecttypes-dm.xml, h_048b8580; `play_effect_skills.rs`
/// MARINE_COST / MARINE_RECOVERY) and max-stamina 100.
pub const ORBITAL_BEAM_DEMO: SkillOverride = SkillOverride { skill_set: 9, cost: 55.0, recovery: 2.3, max_stamina: 100.0, sounds: Some((0, 0)) };

/// Tex's Berserker, CSKILL_TEX 3, as the deathmatch Tex carries it (#407, demo-own: the product
/// owner's request for Edward Kingman, in place of his CSKILL_KINGMAN 5, with the deathmatch
/// numbers by his choice): `mp_common/objecttypes-dm.xml` line 51, the combat-skill of the
/// character entry whose `<base name="mp_tex">`: `skill-set="3"`, stamina-cost h_105c13aa 6.5,
/// stamina-recovery h_f2a2beb9 1.2, `<sounds start-skill="h_ed7492f4" end-skill="h_e00d91fa">` (the
/// campaign Tex's, `<base name="tex">` h_fc310d72, has 2.2 / 1.8 and the same sounds) and max-stamina 100.
pub const BERSERKER_DEMO: SkillOverride = SkillOverride { skill_set: 3, cost: 6.5, recovery: 1.2, max_stamina: 100.0, sounds: Some((0xED74_92F4, 0xE00D_91FA)) };

/// Gunthar Ghent's Cloak, CSKILL_CLOAK 8, as the deathmatch Gunthar Ghent carries it (#205, demo-own:
/// the product owner's request for the Terrorist, whose campaign type has skill-set 0):
/// `mp_common/objecttypes-dm.xml` line 415, the combat-skill of the character entry whose `<base
/// name="h_1dc1aa6d">` (the Ferguson Platoon's h_e714d929, objecttypes-sdm_ferg.xml line 235, has the
/// same): `skill-set="8"`, stamina-cost h_105c13aa 6, stamina-recovery h_f2a2beb9 1.5, `<sounds
/// start-skill="" end-skill="">` (none) and max-stamina 100.
pub const CLOAK_DEMO: SkillOverride = SkillOverride { skill_set: 8, cost: 6.0, recovery: 1.5, max_stamina: 100.0, sounds: Some((0, 0)) };

/// The Seers' Phase, CSKILL_PHASE 10, as the deathmatch Seer Priest carries it (2026-12-19, the
/// product owner's request that the Seer Zealots' Lesser Priest and Seer Slave have the teleport
/// skill; the campaign's m02_a types h_e95d12ff and h_ec929d4c have skill-set 0):
/// `mp_common/objecttypes-dm.xml` line 839, the combat-skill of the character entry whose `<base
/// name="h_1a552c2a">` (sdm_seers' Seer Priest h_0126470f, objecttypes-sdm_seers.xml line 117,
/// has the same): `skill-set="10"`, stamina-cost h_105c13aa 16, stamina-recovery h_f2a2beb9 1.07,
/// `<sounds start-skill="" end-skill="">` (none) and max-stamina 100. The same numbers are
/// `play_effect_skills.rs`'s `phase::PRIEST_COST` / `PRIEST_RECOVERY` (the game's give_defaults
/// for CSKILL_PHASE; the Seer Follower's block is 12 / 0.8, the Shadoon's 25 / 1.67).
pub const PHASE_SEER: SkillOverride = SkillOverride { skill_set: 10, cost: 16.0, recovery: 1.07, max_stamina: 100.0, sounds: Some((0, 0)) };

/// The m03 Filthy Mutants' corpse eater, CSKILL_CORPSE_EATER 16, as the demo's Filthy and Ugly Mutant
/// classes carry it (#210, demo-own: the product owner's design, 2026-11-09; the Ugly Mutant's too,
/// 2026-11-09, as he shares the mutants' motion set and so the eat clips). e23's copy (the class's base
/// type) has skill-set 0; m03's carry 16 as the AI's set dressing, and the cost 3 and recovery 1.5
/// are theirs (`<combat-skill skill-set="16" h_105c13aa="3" h_f2a2beb9="1.5">`,
/// objecttypes-m03_a.xml's h_1662a599), max-stamina 100, no sounds (the type's are empty).
pub const CORPSE_EATER_DEMO: SkillOverride = SkillOverride { skill_set: 16, cost: 3.0, recovery: 1.5, max_stamina: 100.0, sounds: Some((0, 0)) };

/// The Supermutant's ground pound, CSKILL_BOSS_SUPERMUTANT 17, with the campaign type's recovery
/// 1.5, max-stamina 100 and start and end sounds kept and a demo-own stamina cost of 6 a second
/// (#212: the product owner's choice, 2026-11-09). The campaign type's 1 a second took about 2 of
/// the 100 over the clip's 1.97 s, which the 1.5 a second recovery refilled in a second and a bit,
/// so the HUD's bar never showed the pound; 6 takes about 12 a pound, a visible slice (the cost
/// Gunthar Ghent's Cloak has, `CLOAK_DEMO`), and the gate the game's own toggle asks
/// (`animation-duration` 3 x the cost) is 18 to start one.
pub const GROUND_POUND_DEMO: SkillOverride = SkillOverride { skill_set: 17, cost: 6.0, recovery: 1.5, max_stamina: 100.0, sounds: None };

/// The Red Hand, the Terrorist Cell's heavy fighter: e05's campaign type (31 hp; e13's 128, the
/// tutorial's 23), with hit points 75 (Reloaded's own, the product owner's choice of 2026-12-20, Brutus's tier), home
/// slot 3, Brutus's place at the bottom (rule: the heavy fighter's), Tex's speeds (rule), the
/// Saryl-45 with 100 Particle Ammo (guess: demo-own, the product owner's request of 2026-11-09, in
/// place of the base's Confed LZR-23) and the demo's own derived portrait `RED_HAND_FACE` (#400: the data has
/// no face for the Red Hand, so the ring shows the cut Terrorist's face with the armour below the helmet recoloured tan and red). The key
/// is the demo's own (guess: the data has no cut name for it).
/// Its camera is 3.2 m at 1 degree alive, 3.5 m dead (rule: the sdm Militia's block h_1563301d, the same
/// ms_militia model and the common set, as their speeds), not the campaign type's 1.55 m at 10.
pub const RED_HAND: Class = Class {
    key: "mp_red_hand",
    base: "red hand@e05",
    library: "terrorist_cell",
    hitpoints: 75.0,
    slot: 3,
    face: Some(RED_HAND_FACE),
    name: "Red Hand",
    picture: h(RED_HAND_PICTURE),
    speeds: Some(MILITIA_SPEEDS),
    ammo: Some((PARTICLE_AMMO, 100)),
    extra_gun: None,
    guns: Some(&[SARYL_45]),
    camera: CAMERA_COMMON,
    skill: Some(ORBITAL_BEAM_DEMO),
    why: &[
        ("name", Origin::Guess, "mp_red_hand h_ebefd26c: the demo's, the data has no cut name for it"),
        ("gun", Origin::Guess, "the Saryl-45 h_1c8e42e0 and 100 Particle Ammo h_fc0d262e, in place of the base type's Confed LZR-23 (which has no ammo item): demo-own, the product owner's request of 2026-11-09"),
        ("hitpoints", Origin::Rule, "75: Reloaded's own, the product owner's choice of 2026-12-20, Brutus's tier for the Terrorist Cell's heavy fighter"),
        ("face", Origin::Guess, "the demo's own derived portrait, not the data's (the data has none for the Red Hand): face_terrorist.tga h_0be444b1 with everything below the helmet recoloured to the Red Hand's own tan and red (its skin texture h_e2aebd26, `red_hand_face`, made when the texture is asked for), except the Terrorist's own skin under the visor, kept as it is (#402)"),
        ("skill", Origin::Guess, "the Orbital Beam, CSKILL_ORBITAL_BEAM 9, cost 55, recovery 2.3, max-stamina 100: demo-own, the product owner's request (#407), the dm Confed Marine's skill. The game's Red Hand has skill-set 0, no skill"),
        ("speeds", Origin::Rule, "Tex's 3 / 3.6 / 7.8 / 8.5: the Ferguson four's, on the same ms_militia"),
        ("camera", Origin::Rule, "3.2 1 0 alive, dead 3.5 5 0, copied from the sdm Militia h_1563301d: the same ms_militia model (the Ferguson four all carry it)"),
        ("picture", Origin::Guess, "Reloaded's own `RED_HAND_PICTURE`, the cut Terrorist's select picture terrorist.tga with his armour in the Red Hand's colours part by part, as the Red Hand's model (the Terrorist's mesh with its armour's skin h_e2aebd26 for his h_14ccc6cc) has them: the hood, shoulder pads, forearms, thighs and shins red-brown with brass trim (the pads' emblem brass too), the chest, abdomen and knee pads brass, the helmet, the black under-suit, the gloves and the boots kept (`red_hand_picture`, `RED_HAND_PARTS`: the parts drawn by eye, the colours the skin's): the data has no picture of the Red Hand"),
    ],
};

/// The Terrorist, the Terrorist Cell's grunt: m03_c's campaign type (25 hp, the lowest of the
/// three), with hit points 65 (Reloaded's own, the product owner's choice of 2026-12-20, between Hawk's 50 and Tex's 70; 65 is not a game tier), home slot 2,
/// Flint's place at the right (guess: the product owner's seat, #400, which swapped the two cut
/// troopers' seats), face_terrorist.tga (real: a cut face), Tex's
/// speeds (rule) and the MK-ASLT with 120 High ROF Ammo (guess: demo-own, the product owner's
/// request of 2026-12-17, in place of the Ion Beamer with 100 Energy Ammo it had by the request
/// of 2026-11-09 and the base's Confed LZR-23). Gunthar Ghent's Cloak, cost 6, recovery 1.5 (guess:
/// demo-own, the product owner's request, #205; the campaign type has skill-set 0).
/// Its camera is 3.2 m at 1 degree alive, 3.5 m dead (rule: the sdm Militia's block h_1563301d, the same
/// ms_militia model and the common set, as their speeds), not the campaign type's 1.55 m at 10.
pub const TERRORIST: Class = Class {
    key: "mp_terrorist",
    base: "terrorist@m03_c",
    library: "terrorist_cell",
    hitpoints: 65.0,
    slot: 2,
    face: Some("face_terrorist.tga"),
    name: "Terrorist",
    picture: h("terrorist.tga"),
    speeds: Some(MILITIA_SPEEDS),
    ammo: Some((HIGH_ROF_AMMO, 120)),
    extra_gun: None,
    guns: Some(&[MK_ASLT]),
    camera: CAMERA_COMMON,
    skill: Some(CLOAK_DEMO),
    why: &[
        ("name", Origin::Real, "mp_terrorist h_03589fbb: the cut roster's unlock flag"),
        ("gun", Origin::Guess, "the MK-ASLT h_0c3db625 and 120 High ROF Ammo h_02735ad0, in place of the Ion Beamer h_ea241276 and 100 Energy Ammo h_15c866a4 it had by the product owner's request of 2026-11-09 (and the base type's Confed LZR-23, which has no ammo item): demo-own, the product owner's request of 2026-12-17; 120 is the sdm Hawk's, McTavish's, Gunthar Ghent's and Shrike Soldier's High ROF Ammo count, the rule's, as Kingman's"),
        ("hitpoints", Origin::Guess, "65: Reloaded's own, the product owner's choice of 2026-12-20, between Hawk's 50 and Tex's 70; 65 is not a game tier"),
        ("face", Origin::Real, "face_terrorist.tga h_0be444b1: a cut face in common's textures"),
        ("skill", Origin::Guess, "Gunthar Ghent's Cloak, CSKILL_CLOAK 8, cost 6, recovery 1.5, max-stamina 100, no sounds: demo-own, the product owner's request (#205), the dm Gunthar Ghent's skill. The game's Terrorist has skill-set 0, no skill"),
        ("speeds", Origin::Rule, "Tex's 3 / 3.6 / 7.8 / 8.5: the Ferguson four's, on the same ms_militia"),
        ("camera", Origin::Rule, "3.2 1 0 alive, dead 3.5 5 0, copied from the sdm Militia h_1563301d: the same ms_militia model (the Ferguson four all carry it)"),
        ("picture", Origin::Real, "terrorist.tga h_e0e368d2: the cut roster's select picture, in splash_screen"),
    ],
};

/// The Supermutant, the Mutant Horde's boss (his home) and a Kingman Posse member: e23's
/// campaign type (669 hp), with hit points 95 (rule: the boss tier), home slot 2, Flint's place at
/// the right (guess: the product owner's seat, #401: his portrait fits a side slot; the rule's boss-at-
/// the-top seat went to the Molotov Mutant), face_supermutant.tga (real: a cut face), the skill CSKILL_BOSS_SUPERMUTANT 17,
/// recovery 1.5 (real: the campaign type's) and cost 6 a second (guess: demo-own, the product
/// owner's choice of 2026-11-09, #212, as the campaign type's 1 left the bar all but still; the
/// ground pound is built in play_ground_pound.rs), the
/// MNR-7 Bio, 5 Energy grenades and its death effect h_e19a8348 (real), 60 Bio Ammo (rule: the
/// gun's ammo-type 8 item; guess: 60, 0.3 of its stack of 200, about the share the sdm types
/// carry) and speeds 0 / 2.3 / 5 / 7 kept (guess: the sdm bosses run 5 - 5.5 and dash 7 - 7.2,
/// the Hunter Lord and the Shadoon).
/// Its camera is the common 3.2 m at 1 degree alive, 3.5 m dead (rule: `CAMERA_COMMON`, no sdm type is of the mutants'
/// model; the product owner chose it over the sdm Hunter Lord's 4 m at 5), not the campaign type's 1.55 m at 10.
pub const SUPERMUTANT: Class = Class {
    key: "mp_supermutant",
    base: "supermutant@e23",
    library: "mutant_horde",
    hitpoints: 95.0,
    slot: 2,
    face: Some("face_supermutant.tga"),
    name: "Supermutant",
    picture: h("supermutant.tga"),
    speeds: None,
    ammo: Some((BIO_AMMO, 60)),
    extra_gun: None,
    guns: None,
    camera: CAMERA_COMMON,
    skill: Some(GROUND_POUND_DEMO),
    why: &[
        ("name", Origin::Real, "mp_supermutant h_16122b66: the cut roster's unlock flag"),
        ("hitpoints", Origin::Rule, "95: the boss tier"),
        ("face", Origin::Real, "face_supermutant.tga h_f05a2afc: a cut face in common's textures"),
        ("skill", Origin::Guess, "CSKILL_BOSS_SUPERMUTANT 17, cost 6, recovery 1.5, max-stamina 100: demo-own, the product owner's choice of 2026-11-09 (#212, the ground pound built in play_ground_pound.rs); the campaign type's 1 a second took about 2 of the 100 over the clip's 1.97 s, which the 1.5 a second recovery refilled in a second and a bit, so the HUD's bar never showed the pound"),
        ("speeds", Origin::Guess, "the campaign type's 0 / 2.3 / 5 / 7 kept: the sdm bosses run 5 - 5.5 and dash 7 - 7.2"),
        ("camera", Origin::Rule, "3.2 1 0 alive, dead 3.5 5 0: the common set, carried by 9 of the 20 sdm types; no sdm type is of the mutants' model. The product owner chose it over the sdm Hunter Lord's 4 5 0 (h_0959b0fc, the boss of the nearest body: capsule r 0.45 x 2.1 against his 0.5 x 1.9)"),
        ("ammo", Origin::Guess, "Bio Ammo for the MNR-7 Bio (rule); 60, about the share of its stack the sdm types carry"),
        ("picture", Origin::Real, "supermutant.tga h_f890957c: the cut roster's select picture, in splash_screen"),
    ],
};

/// The Molotov Mutant, the Mutant Horde's specialist: e23's campaign type (55 hp), with hit
/// points 65 (Reloaded's own, the product owner's choice of 2026-12-20, between Flint's 55 and Tex's 70; 65 is not a game tier), home
/// slot 1, Tex's place at the top (guess: the product owner's seat, #401; #394 had it at the right,
/// where #365 put it), the demo's own derived mutant face `MUTANT_MOLOTOV_FACE` (#401: the data has
/// one mutant face, `face_mutant.tga`, shared and boxed in black), the skill
/// CSKILL_MOLOTOV_MUTANT 20, cost 3, recovery 1.5 (real: the campaign type's, whose AI-only bottle and lunge the
/// demo gives a player by the product owner's design, #211: play_molotov_mutant.rs), the Confed LZR-10 and 2
/// Gas grenades (real), speeds kept
/// (guess, as the Supermutant's). **Its Self-Destruct's cloud is an instant kill** (guess:
/// demo-own, the product owner's request of 2026-12-17; play_molotov_mutant.rs `lethal_blast`):
/// every character it reaches loses its hit points in one tick, where the game's and the campaign
/// types' cloud deals 78 FLAME a second. The key is the demo's own (guess).
/// Its camera is the common 3.2 m at 1 degree alive, 3.5 m dead (rule: `CAMERA_COMMON`, no sdm type is of the mutants'
/// model), not the campaign type's 1.55 m at 10.
pub const MOLOTOV: Class = Class {
    key: "mp_mutant_molotov",
    base: "molotov mutant@e23",
    library: "mutant_horde",
    hitpoints: 65.0,
    slot: 1,
    face: Some(MUTANT_MOLOTOV_FACE),
    name: "Molotov Mutant",
    picture: h(MUTANT_PICTURE),
    speeds: None,
    ammo: None,
    extra_gun: None,
    guns: None,
    camera: CAMERA_COMMON,
    skill: None,
    why: &[
        ("name", Origin::Guess, "mp_mutant_molotov h_02f7069a: the demo's, the cut roster names two of the three mutants at most"),
        ("hitpoints", Origin::Guess, "65: Reloaded's own, the product owner's choice of 2026-12-20, between Flint's 55 and Tex's 70; 65 is not a game tier"),
        ("face", Origin::Guess, "the demo's own derived portrait, not the data's (the data has one mutant face for all three, face_mutant.tga h_fc5f519f, with an opaque black box): that face with the box cleared, recoloured from the skin texture h_fe8edd48 of its model's material h_09083c5f (e23, the hair and fur, tan and cream; the Filthy's model and textures are the same, so the choice of this texture over his h_1ac02ad3 is the demo's, to tell the two apart), fitted to the slot (`mutant_face`, made when the texture is asked for)"),
        ("skill", Origin::Real, "CSKILL_MOLOTOV_MUTANT 20, cost 3, recovery 1.5: the campaign type's, kept (built as the product owner's design for a player, #211: a lit bottle held in his left hand, put away by a press, a lunge, 500 FLAME to himself and a cloud within 5 m of a hostile; the game's version is AI-only). **The class's cloud is an instant kill**: demo-own, the product owner's request of 2026-12-17 (play_molotov_mutant.rs `lethal_blast`: play_effects.rs `area_damage` gives the cloud's ticks `enemies::lethal` in place of 78 FLAME a second; the campaign types keep the game's cloud)"),
        ("speeds", Origin::Guess, "the campaign type's 0 / 2.3 / 5 / 7 kept, as the Supermutant's"),
        ("camera", Origin::Rule, "3.2 1 0 alive, dead 3.5 5 0: the common set, carried by 9 of the 20 sdm types (the Ferguson four, Flint, the Shrike Heavy and Soldier, the two hounds); no sdm type is of the mutants' model"),
        ("picture", Origin::Real, "mutant2.tga h_ef8b9f92: the cut roster's picture of the bald mutant model h_18f5f8dc, which the Molotov and Filthy Mutants share"),
    ],
};

/// The Ugly Mutant, the Mutant Horde's big one (his home) and the Kingman Posse's mutant (#667: the
/// haired one of its group picture): e23's campaign type (55 hp; his own mesh h_0544f25a, dark hair
/// and a pink torso with a shoulder strap, on the motion archetype ms_mutant, the Supermutant's motion
/// set, whose mesh h_eb502ca9 is another), with hit points 75 (rule: Brutus's tier, the heavier
/// mutant on the Supermutant's motion set), home slot 3, Brutus's place at the bottom (rule), the
/// data's mutant face with its black box cleared,
/// `MUTANT_UGLY_FACE` (the demo's own derived image, #401), the Foley 356 Tact with 25 11mm Ammo
/// (guess: demo-own, the product owner's request of 2026-11-09, in place of the base's Confed LZR-10) and
/// 2 of the grenade item h_fd437c4d (real: an item of its own, stack-limit 999, whose pickup is
/// the Frag's h_060f95f7; the analyst's draft calls them Frag), speeds kept (guess). The corpse eater, CSKILL_CORPSE_EATER 16 (`CORPSE_EATER_DEMO`, demo-own: the product owner's, #210),
/// cost 3, recovery 1.5 (the campaign type's skill-set is 0). The key is the demo's own (guess).
/// Its camera is the common 3.2 m at 1 degree alive, 3.5 m dead (rule: `CAMERA_COMMON`, no sdm type is of the mutants'
/// model), not the campaign type's 1.55 m at 10.
pub const UGLY: Class = Class {
    key: "mp_mutant_ugly",
    base: "ugly mutant@e23",
    library: "mutant_horde",
    hitpoints: 75.0,
    slot: 3,
    face: Some(MUTANT_UGLY_FACE),
    name: "Ugly Mutant",
    picture: h("mutant1.tga"),
    speeds: None,
    ammo: Some((AMMO_11MM, 25)),
    extra_gun: None,
    guns: Some(&[FOLEY_356]),
    camera: CAMERA_COMMON,
    skill: Some(CORPSE_EATER_DEMO),
    why: &[
        ("name", Origin::Guess, "mp_mutant_ugly h_0ca8ee04: the demo's"),
        ("gun", Origin::Guess, "the Foley 356 Tact h_e93533d1 and 25 11mm Ammo h_12302d03, in place of the base type's Confed LZR-10: demo-own, the product owner's request of 2026-11-09"),
        ("hitpoints", Origin::Rule, "75: Brutus's tier; the heavier mutant, on the Supermutant's motion set ms_mutant (his own mesh h_0544f25a)"),
        ("face", Origin::Guess, "the demo's own derived portrait: face_mutant.tga h_fc5f519f, the data's one mutant face, in its own colours but with its opaque black box cleared and the whole art fitted inside the slot (`mutant_face`, made when the texture is asked for)"),
        ("skill", Origin::Guess, "the corpse eater, CSKILL_CORPSE_EATER 16, cost 3, recovery 1.5, max-stamina 100: demo-own, the product owner's design (#210), given to this class too (2026-11-09), as he shares the mutants' motion set and so the eat clips. The cost and recovery are m03's Filthy Mutants' (objecttypes-m03_a.xml's h_1662a599); the class's own base type, e23's copy, has skill-set 0, and the game's eating is an AI set piece the level's script plays"),
        ("speeds", Origin::Guess, "the campaign type's 0 / 2.3 / 5 / 7 kept, as the Supermutant's"),
        ("camera", Origin::Rule, "3.2 1 0 alive, dead 3.5 5 0: the common set, carried by 9 of the 20 sdm types (the Ferguson four, Flint, the Shrike Heavy and Soldier, the two hounds); no sdm type is of the mutants' model"),
        ("picture", Origin::Real, "mutant1.tga h_e3730562: the cut roster's picture of the haired mutant model h_0544f25a (#667)"),
    ],
};

/// The Filthy Mutant, the Mutant Horde's common one (his home; the bald one, mesh h_18f5f8dc as the
/// Molotov's, not the Kingman Posse's mutant since #667): e23's campaign type (55 hp; m03's copies
/// carry the corpse-eater skill, #210), with hit points 70 (rule: the standard tier, the ferals'
/// 70 - 75), home slot 4, Hawk's place at the left (rule: the lightest, on the motion set ms_mutant2), the demo's own derived mutant face `MUTANT_FILTHY_FACE` (#401), the Jax-iP with
/// 100 Sonic Ammo (guess: demo-own, the product owner's request of 2026-11-09, in place of the base's Confed LZR-10) and 2 Gas
/// grenades (real), speeds kept (guess). The corpse eater, CSKILL_CORPSE_EATER 16 (`CORPSE_EATER_DEMO`,
/// demo-own: the product owner's design, #210; e23's copy has skill-set 0), cost 3, recovery 1.5.
/// The key is the demo's own (guess).
/// Its camera is the common 3.2 m at 1 degree alive, 3.5 m dead (rule: `CAMERA_COMMON`, no sdm type is of the mutants'
/// model), not the campaign type's 1.55 m at 10.
pub const FILTHY: Class = Class {
    key: "mp_mutant_filthy",
    base: "filthy mutant@e23",
    library: "mutant_horde",
    hitpoints: 70.0,
    slot: 4,
    face: Some(MUTANT_FILTHY_FACE),
    name: "Filthy Mutant",
    picture: h(MUTANT_PICTURE),
    speeds: None,
    ammo: Some((SONIC_AMMO, 100)),
    extra_gun: None,
    guns: Some(&[JAX_IP]),
    camera: CAMERA_COMMON,
    skill: Some(CORPSE_EATER_DEMO),
    why: &[
        ("name", Origin::Guess, "mp_mutant_filthy h_fa73c507: the demo's"),
        ("gun", Origin::Guess, "the Jax-iP h_fc8af8aa and 100 Sonic Ammo h_ef0c4c1e, in place of the base type's Confed LZR-10: demo-own, the product owner's request of 2026-11-09"),
        ("hitpoints", Origin::Rule, "70: the standard tier, the ferals' 70 - 75"),
        ("face", Origin::Guess, "the demo's own derived portrait, not the data's (the data has one mutant face for all three, face_mutant.tga h_fc5f519f, with an opaque black box): that face with the box cleared, recoloured from the skin texture h_1ac02ad3 of its model's materials h_ed6ca9fc and h_000f0cc9 (e23, the head and hands' skin; the Molotov Mutant's model and textures are the same), fitted to the slot (`mutant_face`, made when the texture is asked for)"),
        ("skill", Origin::Guess, "the corpse eater, CSKILL_CORPSE_EATER 16, cost 3, recovery 1.5, max-stamina 100: demo-own, the product owner's design (#210). The cost and recovery are m03's Filthy Mutants' (objecttypes-m03_a.xml's h_1662a599); the class's own base type, e23's copy, has skill-set 0, and the game's eating is an AI set piece the level's script plays"),
        ("speeds", Origin::Guess, "the campaign type's 0 / 2.3 / 5 / 7 kept, as the Supermutant's"),
        ("camera", Origin::Rule, "3.2 1 0 alive, dead 3.5 5 0: the common set, carried by 9 of the 20 sdm types (the Ferguson four, Flint, the Shrike Heavy and Soldier, the two hounds); no sdm type is of the mutants' model"),
        ("picture", Origin::Real, "mutant2.tga h_ef8b9f92: the cut roster's picture of the bald mutant model h_18f5f8dc, which the Filthy and Molotov Mutants share"),
    ],
};

/// Sgt. Gonzales, the V-Squad's sergeant (Reloaded's own squad, the product owner's request of
/// 2026-12-17): e01's campaign type h_ef8787e4, one of the V-squad's marines of
/// `common/campaign-bf.xmb` h_1f45a087 (Sgt. Gonzales, Private Cogburn, Corporal Stout;
/// `docs/campaign.md`), with:
///  - hit points 90 (real: the campaign type's own, inside the sdm types' band of 45 - 95);
///  - home slot 2, Flint's place at the right (real: the campaign type's HUD slot h_072ab4af 2);
///  - its portrait kept (real: the campaign type's h_f9d94425 h_ff145ed2, a 32 x 32 face in
///    common's textures; face None keeps the base type's);
///  - the L-Shot-75 and 25 11mm Ammo h_12302d03 (guess: the product owner's request of 2026-12-17,
///    in place of the campaign type's Confed LZR-23; the count is half the ammo item's stack of
///    50, as the Ugly Mutant's), his 2 frag grenades h_060f95f7 kept (real: the base's inventory),
///    speeds 3 / 3.6 / 7.8 / 8.5 kept (real: the same ms_militia values the Ferguson four carry)
///    and the Orbital Beam of its skill block (real: CSKILL_ORBITAL_BEAM 9, cost 99, recovery 0,
///    one beam a life; docs/skills/other-characters-skills.md);
///  - the camera `CAMERA_COMMON` (3.2 m at 1 degree alive, 3.5 m dead), not the campaign type's
///    1.55 m at 10 (rule: the common set, as every class).
/// Its key is Reloaded's own (guess: the data has no mp_ name for the marine).
pub const GONZALES: Class = Class {
    key: "mp_sgt_gonzales",
    base: "sgt. gonzales@e01",
    library: "v_squad",
    hitpoints: 90.0,
    slot: 2,
    face: None,
    name: "Sgt. Gonzales",
    picture: h(MARINE_PICTURE),
    speeds: None,
    ammo: Some((AMMO_11MM, 25)),
    extra_gun: None,
    guns: Some(&[L_SHOT_75]),
    camera: CAMERA_COMMON,
    skill: None,
    why: &[
        ("name", Origin::Guess, "mp_sgt_gonzales h_184cf5ca: Reloaded's own, the data has no mp_ name for him"),
        ("hitpoints", Origin::Real, "90: his e01 campaign type's own (h_ef8787e4), inside the sdm types' band"),
        ("face", Origin::Real, "the campaign type's own portrait kept, h_ff145ed2 (32 x 32, common's textures): face None"),
        ("gun", Origin::Guess, "the L-Shot-75 h_f14691fc and 25 11mm Ammo h_12302d03, in place of the campaign type's Confed LZR-23 (the 2 frag grenades h_060f95f7 kept): the product owner's request of 2026-12-17; the count is a guess, half the ammo item's stack of 50, as the Ugly Mutant's"),
        ("skill", Origin::Real, "the Orbital Beam, CSKILL_ORBITAL_BEAM 9, cost 99, recovery 0: his campaign type's block kept (one beam a life, docs/skills/other-characters-skills.md)"),
        ("speeds", Origin::Real, "3 / 3.6 / 7.8 / 8.5, his campaign type's kept: the Ferguson four's values on the same ms_militia"),
        ("camera", Origin::Rule, "3.2 1 0 alive, dead 3.5 5 0: the common set, carried by 9 of the 20 sdm types (the Ferguson four); not the campaign type's 1.55 m at 10"),
        ("picture", Origin::Real, "vsquad.tga h_0a6b0f31: the game-options Confed Marine's select picture, of the marine model h_15cfea1e Sgt. Gonzales's e01 type wears too"),
    ],
};

/// Corporal Stout, the V-Squad's corporal (Reloaded's own squad, the product owner's request of
/// 2026-12-17): e05's campaign type h_fd89e6c8, one of the V-squad's marines (`common/campaign-bf.xmb`
/// h_1f45a087), with:
///  - hit points 90 (real: the campaign type's own, inside the sdm types' band of 45 - 95);
///  - home slot 3, Brutus's place at the bottom (real: the campaign type's HUD slot h_072ab4af 3);
///  - its portrait kept (real: the campaign type's h_f9d94425 h_e4b07fde, a 32 x 32 face in
///    common's textures; face None keeps the base type's);
///  - the MK-ASLT and 120 High ROF Ammo h_02735ad0 (guess: the product owner's request of 2026-12-17,
///    in place of the campaign type's Confed LZR-23; the count is the sdm types' 120, as the
///    Terrorist's), his 6 frag grenades h_060f95f7 kept (real: the base's inventory), speeds
///    3 / 3.6 / 7.8 / 8.5 kept (real) and the Orbital Beam of its skill block (real:
///    CSKILL_ORBITAL_BEAM 9, cost 99, recovery 0, one beam a life);
///  - the camera `CAMERA_COMMON` (3.2 m at 1 degree alive, 3.5 m dead), not the campaign type's
///    1.55 m at 10 (rule: the common set, as every class).
/// Its key is Reloaded's own (guess: the data has no mp_ name for the marine).
pub const STOUT: Class = Class {
    key: "mp_corporal_stout",
    base: "corporal stout@e05",
    library: "v_squad",
    hitpoints: 90.0,
    slot: 3,
    face: None,
    name: "Corporal Stout",
    picture: h(MARINE_PICTURE),
    speeds: None,
    ammo: Some((HIGH_ROF_AMMO, 120)),
    extra_gun: None,
    guns: Some(&[MK_ASLT]),
    camera: CAMERA_COMMON,
    skill: None,
    why: &[
        ("name", Origin::Guess, "mp_corporal_stout h_0d7c89ef: Reloaded's own, the data has no mp_ name for the marine"),
        ("hitpoints", Origin::Real, "90: the e05 campaign type's own (h_fd89e6c8), inside the sdm types' band"),
        ("face", Origin::Real, "the campaign type's own portrait kept, h_e4b07fde (32 x 32, common's textures): face None"),
        ("gun", Origin::Guess, "the MK-ASLT h_0c3db625 and 120 High ROF Ammo h_02735ad0, in place of the campaign type's Confed LZR-23 (the 6 frag grenades h_060f95f7 kept): the product owner's request of 2026-12-17; the count is a guess, the sdm types' 120 (the Hawk, McTavish, Gunthar Ghent and Shrike Soldier carry it), as the Terrorist's"),
        ("skill", Origin::Real, "the Orbital Beam, CSKILL_ORBITAL_BEAM 9, cost 99, recovery 0: the campaign type's block kept (one beam a life, docs/skills/other-characters-skills.md)"),
        ("speeds", Origin::Real, "3 / 3.6 / 7.8 / 8.5, the campaign type's kept: the Ferguson four's values on the same ms_militia"),
        ("camera", Origin::Rule, "3.2 1 0 alive, dead 3.5 5 0: the common set, carried by 9 of the 20 sdm types (the Ferguson four); not the campaign type's 1.55 m at 10"),
        ("picture", Origin::Real, "vsquad.tga h_0a6b0f31: the game-options Confed Marine's select picture, of the marine model h_15cfea1e Corporal Stout's e05 type wears too"),
    ],
};

/// Private Cogburn, the V-Squad's private (Reloaded's own squad, the product owner's request of
/// 2026-12-17): e01's campaign type h_f48ed65e, one of the V-squad's marines (`common/campaign-bf.xmb`
/// h_1f45a087), with:
///  - hit points 90 (real: the campaign type's own, inside the sdm types' band of 45 - 95);
///  - home slot 4, Hawk's place at the left (real: the campaign type's HUD slot h_072ab4af 4);
///  - its portrait kept (real: the campaign type's h_f9d94425 h_e94f5603, a 32 x 32 face in
///    common's textures; face None keeps the base type's);
///  - the Jax-iR and 100 Sonic Ammo h_ef0c4c1e (guess: the product owner's request of 2026-12-17,
///    in place of the campaign type's Confed LZR-23; the count is half the ammo item's stack of
///    200, as the Filthy Mutant's), his 2 frag grenades h_060f95f7 kept (real: the base's
///    inventory), speeds 3 / 3.6 / 7.8 / 8.5 kept (real) and the Orbital Beam of its skill block
///    (real: CSKILL_ORBITAL_BEAM 9, cost 99, recovery 0, one beam a life);
///  - the camera `CAMERA_COMMON` (3.2 m at 1 degree alive, 3.5 m dead), not the campaign type's
///    1.55 m at 10 (rule: the common set, as every class).
/// Its key is Reloaded's own (guess: the data has no mp_ name for the marine).
pub const COGBURN: Class = Class {
    key: "mp_private_cogburn",
    base: "private cogburn@e01",
    library: "v_squad",
    hitpoints: 90.0,
    slot: 4,
    face: None,
    name: "Private Cogburn",
    picture: h(MARINE_PICTURE),
    speeds: None,
    ammo: Some((SONIC_AMMO, 100)),
    extra_gun: None,
    guns: Some(&[JAX_IR]),
    camera: CAMERA_COMMON,
    skill: None,
    why: &[
        ("name", Origin::Guess, "mp_private_cogburn h_ebc25f13: Reloaded's own, the data has no mp_ name for him"),
        ("hitpoints", Origin::Real, "90: his e01 campaign type's own (h_f48ed65e), inside the sdm types' band"),
        ("face", Origin::Real, "the campaign type's own portrait kept, h_e94f5603 (32 x 32, common's textures): face None"),
        ("gun", Origin::Guess, "the Jax-iR h_fa1e9bc8 and 100 Sonic Ammo h_ef0c4c1e, in place of the campaign type's Confed LZR-23 (the 2 frag grenades h_060f95f7 kept): the product owner's request of 2026-12-17; the count is a guess, half the ammo item's stack of 200, as the Filthy Mutant's"),
        ("skill", Origin::Real, "the Orbital Beam, CSKILL_ORBITAL_BEAM 9, cost 99, recovery 0: his campaign type's block kept (one beam a life, docs/skills/other-characters-skills.md)"),
        ("speeds", Origin::Real, "3 / 3.6 / 7.8 / 8.5, his campaign type's kept: the Ferguson four's values on the same ms_militia"),
        ("camera", Origin::Rule, "3.2 1 0 alive, dead 3.5 5 0: the common set, carried by 9 of the 20 sdm types (the Ferguson four); not the campaign type's 1.55 m at 10"),
        ("picture", Origin::Real, "vsquad.tga h_0a6b0f31: the game-options Confed Marine's select picture, of the marine model h_15cfea1e Private Cogburn's e01 type wears too"),
    ],
};

/// The V-Squad's Confed Marine (Reloaded's own squad, the product owner's request of 2026-12-17):
/// the Ferguson Platoon's generic marine, the squad deathmatch type h_fe5ef6c4 of mp_common's
/// sdm_ferg library (game-options' `<character archetype-name="h_048b8580" h_fa8c572a="h_fe5ef6c4">`),
/// with:
///  - hit points 80 (real: the sdm_ferg type's, the Ferguson four's all 80);
///  - home slot 1, Tex's place at the top (guess: the one place free beside the three V-squad
///    marines' own slots 2, 3 and 4; the campaign's V-squad has Tex at slot 1);
///  - face_marine.tga (real: the sdm_ferg type's portrait h_f6754bb8, the name recovered by
///    hashing);
///  - the Saryl-45 and 60 Particle Ammo h_fc0d262e (real: the base's inventory), speeds
///    3 / 3.6 / 7.8 / 8.5 kept (real) and the Orbital Beam of its skill block (real:
///    CSKILL_ORBITAL_BEAM 9, cost 55, recovery 2.3, the deathmatch Confed Marine's);
///  - the camera `CAMERA_COMMON` (real: the sdm_ferg type's own block, the common set).
/// Its base is a deathmatch type, not a campaign type: the class is that type with the seat's slot
/// (h_072ab4af 1, Tex's skull and footsteps) in Reloaded's library "reloaded/v_squad". The key is
/// Reloaded's own (guess: "mp_confed_marine" hashes to h_048b8580, the dm Confed Marine's own type
/// key, so the class takes the squad's name to stay clear of it).
pub const CONFED_MARINE: Class = Class {
    key: "mp_vsquad_marine",
    base: "confed marine@mp_common/sdm_ferg",
    library: "v_squad",
    hitpoints: 80.0,
    slot: 1,
    face: Some("face_marine.tga"),
    name: "Confed Marine",
    picture: h(MARINE_PICTURE),
    speeds: None,
    ammo: None,
    extra_gun: None,
    guns: None,
    camera: CAMERA_COMMON,
    skill: None,
    why: &[
        ("name", Origin::Guess, "mp_vsquad_marine h_186ff89d: Reloaded's own; \"mp_confed_marine\" is the data's mp_ name of the Confed Marine (h_048b8580, the dm type's own key), so the class takes the squad's name"),
        ("damage-multiplier", Origin::Real, "1: the sdm_ferg type's own (the sdm types' 1, 19 of the 20: the Shrike Hound's 1.8)"),
        ("hitpoints", Origin::Real, "80: the sdm_ferg type's (h_fe5ef6c4), the Ferguson four's all 80"),
        ("face", Origin::Real, "face_marine.tga h_f6754bb8: the sdm_ferg type's portrait in common's textures, the name recovered by hashing"),
        ("gun", Origin::Real, "the Saryl-45 and 60 Particle Ammo (h_fc0d262e), the sdm_ferg type's inventory kept"),
        ("skill", Origin::Real, "the Orbital Beam, CSKILL_ORBITAL_BEAM 9, cost 55, recovery 2.3: the sdm_ferg type's block kept (the deathmatch Confed Marine's)"),
        ("speeds", Origin::Real, "3 / 3.6 / 7.8 / 8.5, the sdm_ferg type's kept (the Ferguson four's)"),
        ("camera", Origin::Real, "3.2 1 0 alive, dead 3.5 5 0: the sdm_ferg type's own block, the common set"),
        ("picture", Origin::Real, "vsquad.tga h_0a6b0f31: the game-options Confed Marine's select picture (`<character>` mp_confed_marine's h_1b561f3f)"),
    ],
};

/// Every class (the Terrorist Cell's four, the Mutant Horde's four, then the V-Squad's four in seat
/// order): the types of their own keys, Reloaded's first deathmatch characters in this order
/// (own_types.rs `DEATHMATCH`, #832), but for the Confed Marine, whose deathmatch character is the
/// game's dm Confed Marine and whose key names its V-Squad member type (own_types.rs
/// `GAME_DM_TWINS`, `OLD_KEYS`, #843). `Game::add_classes` adds those whose base type is loaded, and
/// a member type of its own for each seat a squad gives it (own_types.rs `own_types`).
pub const CLASSES: [&Class; 12] = [&KINGMAN, &SUBVERSIVE, &RED_HAND, &TERRORIST, &SUPERMUTANT, &MOLOTOV, &UGLY, &FILTHY, &CONFED_MARINE, &GONZALES, &STOUT, &COGBURN];

/// What the classes carry of the ammo of `ammo_type`, as (ammo item, rounds): the first class ammo
/// item (`Class::ammo`, in `CLASSES`' order; every class that carries an item carries the same
/// count) that `type_of` gives that type (an item's h_e5f51266, from its record). 11mm 25, High ROF
/// 120, Sonic 100, Particle 100, Shotgun 40 and Bio 60; None for a type no class carries (Rail,
/// Cutter, Rocket, Energy). What Reloaded tops its own squads' stores up with (play_inventory.rs
/// `top_up_dry_guns`, #813).
pub fn class_ammo(ammo_type: i64, type_of: impl Fn(u32) -> Option<i64>) -> Option<(u32, i64)> {
    CLASSES.iter().filter_map(|c| c.ammo).find(|&(item, _)| type_of(item) == Some(ammo_type))
}

/// A class's seat in a squad (`Squad::members`): the place round the radar it takes there, and
/// why. The slot is the squad's, not the class's: the same character may sit at the top of one
/// squad and at the right of another, so a seat that isn't the class's home is a type of its own
/// with that slot (the footsteps and the skull follow it), made by `Class::apply_seated`.
#[derive(Clone, Copy, Debug)]
pub struct Seat {
    /// who sits there
    pub class: &'static Class,
    /// its HUD slot 1 - 4 in this squad: 1 Tex's place at the top, 2 Flint's at the right, 3
    /// Brutus's at the bottom, 4 Hawk's at the left
    pub slot: i64,
    /// where the seat came from, with `why`
    pub origin: Origin,
    /// why it sits there
    pub why: &'static str,
}

/// One of the demo's own squads of classes: its name, its library (the place "reloaded/<library>"
/// and the name a hook may call it by), the names a hook may also use, and its four seats. The game has
/// none of these (the data keeps the name "Kingman Posse" and six cut characters, no `<squad>`).
#[derive(Clone, Copy, Debug)]
pub struct Squad {
    /// its name in the menu when the data's string table has none for it: the demo's
    pub name: &'static str,
    /// the string-table id of its name where the data has one ("Kingman Posse" is h_0f3ad7a9, which
    /// the table keeps between "Ferguson Platoon" and "Seer Coven" with no squad behind it)
    pub name_id: Option<u32>,
    /// the library its members' types carry (`CharacterType::library`, the place
    /// "reloaded/<library>"), and the name a hook may call it by
    pub library: &'static str,
    /// other names a hook may call it by: #365's hook words and names, and the words of its own
    pub aliases: &'static [&'static str],
    /// its four members, one to each HUD slot
    pub members: [Seat; 4],
}

/// The Terrorist Cell: Edward Kingman, a Terrorist, a Red Hand and a Subversive, #365's "Kingman's
/// squad" renamed by the product owner (2026-11-07; demo-own: neither the name nor the squad is in
/// the data). The roster is #365's; the boss at the top and the Red Hand at the bottom are the
/// rule's seats, as the real squads' (Tex's place at slot 1 holds the Shadoon, the Hunter Lord, the
/// Militia); the two troopers' seats, the Terrorist right and the Subversive left, are the product
/// owner's (#400), demo-own. Its members sit in their classes' home seats (this is their home
/// squad), each a member type of its own (`mp_edward_kingman@terrorist_cell` ..., #832).
pub const TERRORIST_CELL: Squad = Squad {
    name: "Terrorist Cell",
    name_id: None,
    library: "terrorist_cell",
    aliases: &["kingman", "kingman's squad", "terrorist cell", "cell"],
    members: [
        Seat { class: &KINGMAN, slot: 1, origin: Origin::Rule, why: "the boss at the top, Tex's place: the real squads' boss at slot 1; the product owner's choice" },
        Seat { class: &TERRORIST, slot: 2, origin: Origin::Guess, why: "Flint's place at the right: demo-own, the product owner's seat (#400 swapped the two troopers; #394 had the Subversive here)" },
        Seat { class: &RED_HAND, slot: 3, origin: Origin::Rule, why: "Brutus's place at the bottom, the heavy fighter's" },
        Seat { class: &SUBVERSIVE, slot: 4, origin: Origin::Guess, why: "Hawk's place at the left: demo-own, the product owner's seat (#400; #394 had the Terrorist here)" },
    ],
};

/// The real Kingman Posse: the name is the string table's (h_0f3ad7a9, between "Ferguson Platoon"
/// and "Seer Coven", the six squad names kept alphabetically), the roster the cut squad's group
/// picture h_19f9d1f0 of the front end's `splash_screen` library: a black-armoured trooper with a
/// rifle, the Supermutant, a crouching pink mutant with dark hair (`mutant1.tga`'s: the Ugly Mutant,
/// #667, matched by its look, the only haired mutant model h_0544f25a; the Filthy and Molotov share
/// the bald h_18f5f8dc) and Kingman in his grey suit. The trooper is the Subversive (the product owner, #400:
/// both cut select pictures, `terrorist.tga` and `subversive.tga`, show black-armoured troopers
/// that look alike in the group picture, so which one it is stays a guess). **The data
/// has no seats for it** (no `<squad>` entry, no mp types, no library): Kingman at the top follows
/// the real squads' boss-at-slot-1 rule, the rest are the demo's own, the product owner's. Its
/// members are types of their own in this library, `<class key>@kingman_posse`, whose slot, skull
/// and footsteps follow the seat (each of the four is at the slot of his home squad here too).
pub const KINGMAN_POSSE: Squad = Squad {
    name: "Kingman Posse",
    name_id: Some(0x0F3A_D7A9),
    library: "kingman_posse",
    aliases: &["posse", "kingman posse"],
    members: [
        Seat { class: &KINGMAN, slot: 1, origin: Origin::Rule, why: "the boss at the top, Tex's place: the real squads' boss-at-slot-1 rule (the data has no seats for the Posse)" },
        Seat { class: &SUPERMUTANT, slot: 2, origin: Origin::Guess, why: "the right, Flint's place: demo-own, the product owner's seat for the picture's Supermutant" },
        Seat { class: &UGLY, slot: 3, origin: Origin::Guess, why: "the bottom, Brutus's place: demo-own; the picture's crouching mutant is mutant1.tga's pink one with dark hair, matched by its look to the Ugly Mutant, the only haired mutant model (h_0544f25a; the Filthy and Molotov share the bald h_18f5f8dc): the product owner's choice (#667; #394 had taken him for the Filthy)" },
        Seat { class: &SUBVERSIVE, slot: 4, origin: Origin::Guess, why: "the left, Hawk's place: demo-own; the picture's black-armoured trooper is the Subversive (the product owner's reading, #400; #394 took him for the Terrorist: both cut troopers look alike in the picture, so the label is a guess)" },
    ],
};

/// The Mutant Horde: the Supermutant and the three mutant variants of the data (Molotov, Ugly and
/// Filthy), #365's "Monsters" renamed by the product owner (2026-11-07; demo-own, in the real
/// squads' faction + group-noun style; the briefings call them "Mutants"). The roster is #365's;
/// the seats are the product owner's (#401: the Molotov Mutant at the top, the Supermutant at the
/// right, whose portrait fits a side slot, the Ugly at the bottom and the Filthy at the left),
/// demo-own: the real squads' rule puts the boss at the top. Its members sit in their classes'
/// home seats (this is their home squad), each a member type of its own (#832).
pub const MUTANT_HORDE: Squad = Squad {
    name: "Mutant Horde",
    name_id: None,
    library: "mutant_horde",
    aliases: &["monsters"],
    members: [
        Seat { class: &MOLOTOV, slot: 1, origin: Origin::Guess, why: "Tex's place at the top: demo-own, the product owner's seat (#401; #394 had the Supermutant here, the boss at the top as the real squads)" },
        Seat { class: &SUPERMUTANT, slot: 2, origin: Origin::Guess, why: "Flint's place at the right: demo-own, the product owner's seat (#401: the Supermutant's portrait fits a side slot)" },
        Seat { class: &UGLY, slot: 3, origin: Origin::Rule, why: "Brutus's place at the bottom" },
        Seat { class: &FILTHY, slot: 4, origin: Origin::Rule, why: "Hawk's place at the left, the lightest model's (ms_mutant2)" },
    ],
};

/// The V-Squad: the campaign's V-squad marines Sgt. Gonzales, Private Cogburn and Corporal Stout
/// (`common/campaign-bf.xmb`'s `<h_1f45a087>`, the tutorial's and the missions' extra members;
/// `docs/campaign.md`) and the Ferguson Platoon's Confed Marine, the product owner's request of
/// 2026-12-17 (Reloaded's own: the data has no `<squad>` entry, library or name for it). The three
/// marines sit in their campaign HUD slots (real: h_072ab4af 2, 3 and 4 of their e01 and e05 types:
/// Gonzales at Flint's place, Stout at Brutus's, Cogburn at Hawk's); the Confed Marine takes
/// Tex's place at the top (guess: the one slot free; in the campaign's V-squad Tex stands there).
/// The name is Reloaded's own, in the real squads' style; the library and the hook names are
/// "v_squad".
pub const V_SQUAD: Squad = Squad {
    name: "V-Squad",
    name_id: None,
    library: "v_squad",
    aliases: &["v squad", "vsquad"],
    members: [
        Seat { class: &CONFED_MARINE, slot: 1, origin: Origin::Guess, why: "Tex's place at the top: the one place free beside the three V-squad marines' own campaign slots (2, 3 and 4); the campaign's V-squad has Tex there (the player's place)" },
        Seat { class: &GONZALES, slot: 2, origin: Origin::Real, why: "Flint's place at the right: Sgt. Gonzales's own HUD slot (h_072ab4af 2) on his e01 campaign type" },
        Seat { class: &STOUT, slot: 3, origin: Origin::Real, why: "Brutus's place at the bottom: Corporal Stout's own HUD slot (h_072ab4af 3) on the e05 campaign type" },
        Seat { class: &COGBURN, slot: 4, origin: Origin::Real, why: "Hawk's place at the left: Private Cogburn's own HUD slot (h_072ab4af 4) on his e01 campaign type" },
    ],
};

/// Reloaded's own squads of classes, in the order of the squad menu's rows after the real squads.
pub const SQUADS: [&Squad; 4] = [&TERRORIST_CELL, &KINGMAN_POSSE, &MUTANT_HORDE, &V_SQUAD];

impl Squad {
    /// The key of the member type of `seat` in this squad (#832): the hash of `type_name`.
    pub fn type_key(&self, seat: &Seat) -> u32 {
        h(&self.type_name(seat))
    }

    /// The name of that type (own_types.rs `member_type_name`): `<class key>@<library>`, its home
    /// squad's too ("mp_supermutant@mutant_horde", "mp_supermutant@kingman_posse"), with `:<slot>`
    /// after it for a class the squad seats twice.
    pub fn type_name(&self, seat: &Seat) -> String {
        let twice = self.members.iter().filter(|m| m.class.key == seat.class.key).count() > 1;
        super::own_types::member_type_name(seat.class.key, self.library, seat.slot, twice)
    }
}

/// The squad of classes and seat whose member type has key `type_key` (#832: every seat's, the home
/// squads' too; a class's own key is its deathmatch type's, no seat's), if there is one.
pub fn member_of(type_key: u32) -> Option<(&'static Squad, &'static Seat)> {
    SQUADS.iter().copied().find_map(|s| s.members.iter().find(|m| s.type_key(m) == type_key).map(|m| (s, m)))
}

/// The class whose type has key `type_key` (#832, own_types.rs `own_type`): its deathmatch type's
/// (its own key), or a squad's member type whose member is a class (a class squad's seat, a preset's
/// Terrorist).
pub fn class_of(type_key: u32) -> Option<&'static Class> {
    super::own_types::own_type(type_key).and_then(|t| t.class())
}

// ---------------------------------------------------------------------------------------------
// Reloaded's own squads, one list for every menu (#795)

/// The places (play.rs `CHARACTERS` indices: Brutus 0, Flint 1, Hawk 2, Tex 3) of the HUD slots 1 -
/// 4 in order: Tex's place at the top (1), Flint's at the right (2), Brutus's at the bottom (3) and
/// Hawk's at the left (4), where the game's squad list puts a character by its type's h_072ab4af
/// (FUN_000c84e0; play_squad_menu.rs `SLOT_ORDER` is the same table). Every Reloaded squad lists its
/// members in this order, its leader first (`ReloadedSquad::members`): a class squad's seats are
/// in their slots' order, a preset's members in its places'.
pub const OWN_PLACES: [usize; 4] = [3, 1, 0, 2];

/// Who a member of one of Reloaded's own presets is (`OwnMember`), a class squad's seat too, and
/// one of Reloaded's own deathmatch characters (#832: own_types.rs `ReloadedSquad::seats`,
/// `OwnType::who`).
#[derive(Clone, Copy, Debug)]
pub enum Who {
    /// a deathmatch class: the request's kinds of soldier (the Terrorist, the Subversive, the Red
    /// Hand), each seat of a class squad
    Class(&'static Class),
    /// a type of the data, as `Game::find_character_type` names it ("mctavish@mp_common/sdm_ferg")
    /// with its name and select picture for the front end's squad pages, where its type isn't
    /// loaded: the type's display name, and the game-options character's picture of that name
    /// (`<character h_1b561f3f>`), or the cut roster's (`feral_meancast.tga`)
    Type { kind: &'static str, name: &'static str, picture: u32 },
    /// a type Reloaded's own makes from a type of the data, with the product owner's values
    /// (`TunedType`)
    Tuned(&'static TunedType),
}

/// A type Reloaded's own makes from a type of the data for a member of one of its presets
/// (`Who::Tuned`): the base type with `hitpoints`, `face` (its portrait, where given) and `skill`
/// in place of the base's, under its own key in the archive `CLASS_ARCHIVE` and its squad's
/// library, the rest kept. `Game::add_classes` adds it beside the classes so the data's type keeps
/// its own values (the data's Feral Meancasts keep their own hit points and no skill; m02_a's
/// Lesser Priest and Seer Slave keep skill-set 0 and no portrait).
#[derive(Clone, Copy, Debug)]
pub struct TunedType {
    /// its key, as `Game::find_character_type` and the hooks name it: a name of Reloaded's own
    /// ("feral meancast@feral_outcast_pack")
    pub key: &'static str,
    /// the type of the data it starts from, as `Game::find_character_type` names it
    /// ("feral meancast@e06")
    pub base: &'static str,
    /// its squad's library: its place reads "reloaded/<library>"
    pub library: &'static str,
    /// its name on the front end's squad pages (the base type's display name)
    pub name: &'static str,
    /// its select picture's texture
    pub picture: u32,
    /// its portrait's texture in place of the base's, where Reloaded's own gives it one (the
    /// Seer Zealots' Lesser Priest and Seer Slave: `LESSER_PRIEST_FACE` and `SEER_SLAVE_FACE`, cut
    /// from their cut select pictures); None for the base's portrait kept (the Feral Meancast's
    /// derived face is given by `Game::feral_meancast_portraits`)
    pub face: Option<&'static str>,
    /// its hit points in place of the base's
    pub hitpoints: f32,
    /// its skill in place of the base's (`SkillOverride`: the skill-set, cost, recovery,
    /// max-stamina and sounds, with the stamina update on), None for the base's skill block kept
    pub skill: Option<SkillOverride>,
}

/// The tuning of the type whose key is `type_key` (#832, own_types.rs `own_type`): a squad's member
/// type of a `Who::Tuned` member, or a deathmatch character's made with one (`TunedDm`), if it is
/// one of them.
pub fn tuned_of(type_key: u32) -> Option<&'static TunedType> {
    super::own_types::own_type(type_key).and_then(|t| t.tuned())
}

/// Writes a skill override into `t`'s skill block: its skill-set, cost, recovery, max-stamina and
/// sounds, with the stamina update on, the rest of the block kept (`SkillOverride`).
fn apply_skill_override(t: &mut CharacterType, o: SkillOverride) {
    let mut skill = t.skill.take().unwrap_or_default();
    (skill.skill_set, skill.cost, skill.recovery, skill.max_stamina) = (o.skill_set, o.cost, o.recovery, o.max_stamina);
    if let Some(sounds) = o.sounds {
        (skill.start_sound, skill.end_sound) = sounds;
    }
    skill.stamina_update = true;
    t.skill = Some(skill);
    t.max_stamina = o.max_stamina;
}

impl TunedType {
    /// The type it makes from `base`: the base cloned under its own key in `CLASS_ARCHIVE` and its
    /// library, with its hit points, its portrait (`face`, where given) and its skill in place of
    /// the base's (the stamina update on, so a squad member drains and refills the stamina), the
    /// rest kept (its label, mesh, motion set, speeds, camera, weapons, radar range and the other
    /// skill fields). The base is untouched.
    pub fn apply(&self, base: &CharacterType) -> CharacterType {
        let mut t = base.clone();
        t.key = h(self.key);
        t.archive = CLASS_ARCHIVE.to_string();
        t.library = self.library.to_string();
        t.hitpoints = self.hitpoints;
        if let Some(face) = self.face {
            t.portrait = h(face);
        }
        if let Some(o) = self.skill {
            apply_skill_override(&mut t, o);
        }
        t
    }
}

/// The member of one of Reloaded's own presets (`OWN_SQUADS`).
#[derive(Clone, Copy, Debug)]
pub struct OwnMember {
    /// who it is: a class, a type of the data or a tuned type
    pub who: Who,
    /// the guns it carries in place of its type's own, in the inventory's order (the gun keys
    /// above); None for its type's own guns (the Outcast Shaman's Feral Cutter and RVG50 Minigun)
    pub guns: Option<&'static [u32]>,
}

impl OwnMember {
    /// Its type as `Game::find_character_type` takes it: a class's key ("mp_terrorist"), a tuned
    /// type's key ("feral meancast@feral_outcast_pack") or the data's type's name
    /// ("mctavish@mp_common/sdm_ferg").
    pub fn kind(&self) -> &'static str {
        match self.who {
            Who::Class(c) => c.key,
            Who::Type { kind, .. } => kind,
            Who::Tuned(t) => t.key,
        }
    }

    /// Its name on the front end's squad pages (`Class::name`, or the type's).
    pub fn name(&self) -> &'static str {
        match self.who {
            Who::Class(c) => c.name,
            Who::Type { name, .. } => name,
            Who::Tuned(t) => t.name,
        }
    }

    /// Its select picture's texture (`Class::picture`, or the type's).
    pub fn picture(&self) -> u32 {
        match self.who {
            Who::Class(c) => c.picture,
            Who::Type { picture, .. } => picture,
            Who::Tuned(t) => t.picture,
        }
    }

    /// What a match loads it from, as play.rs `load_match_squads` reads a class's base: its class's
    /// base ("terrorist@m03_c": the campaign type the class is made from, whose archive loads), a
    /// tuned type's base ("feral meancast@e06"), else its own kind ("mctavish@mp_common/sdm_ferg":
    /// the squad library).
    pub fn source(&self) -> &'static str {
        match self.who {
            Who::Class(c) => c.base,
            Who::Type { kind, .. } => kind,
            Who::Tuned(t) => t.base,
        }
    }
}

/// One of Reloaded's own presets: a squad of types the data has (or, for the Feral Outcast Pack's
/// Feral Meancast and the Seer Zealots' Lesser Priest and Seer Slave, Reloaded's own tuned copy of
/// a type of the data), each with the guns it carries (the product owner's requests of 2026-12-18
/// and 2026-12-19, the squad menu's alone until #795 put them on SELECT SQUAD too).
#[derive(Clone, Copy, Debug)]
pub struct OwnSquad {
    /// its name as the request gives it (Reloaded's own: the data has no such squads)
    pub name: &'static str,
    /// the name a hook may call it by, in the library's place (the squad menu's `Preset::library`),
    /// and the name of its picture (`ReloadedSquad::picture`)
    pub library: &'static str,
    /// other names a hook may call it by (the squad menu's `Preset::aliases`)
    pub aliases: &'static [&'static str],
    /// its four members in `OWN_PLACES`' order: Tex's place (the leader, the top of the radar),
    /// Flint's (the right), Brutus's (the bottom) and Hawk's (the left). The request's order was
    /// the first seating (a guess: the request lists the members without places); the McTavish
    /// Clan, the Feral Colonist Pack and the Feral Outcast Pack are reseated as the product owner
    /// asked (their bullets in `OWN_SQUADS`).
    pub members: [OwnMember; 4],
}

/// The game-options McTavish's select picture (`<character>` mp_mctavish's h_1b561f3f, splash_screen).
const MCTAVISH_PICTURE: u32 = 0x0A3F_B84C;
/// The game-options Militia's select picture (mp_militia's h_1b561f3f).
const MILITIA_PICTURE: u32 = 0x0109_73F3;
/// The game-options Gunthar Ghent's select picture (h_1b561f3f).
const GHENT_PICTURE: u32 = 0x1EF5_BFA4;
/// The game-options Outcast Shaman's select picture (h_1b561f3f).
const OUTCAST_SHAMAN_PICTURE: u32 = 0xEB50_1D6B;
/// The game-options Feral Outcast's select picture (h_1b561f3f).
const FERAL_OUTCAST_PICTURE: u32 = 0x0EDC_BC9A;
/// The game-options Feral Colonist's select picture (h_1b561f3f).
const FERAL_COLONIST_PICTURE: u32 = 0x17D9_93BD;
/// The game-options Brutus's select picture (mp_brutus's h_1b561f3f).
const BRUTUS_PICTURE: u32 = 0xF319_E17D;
/// The game-options Hunter Lord's select picture (game-options-en.xml line 83, its `<character>`'s
/// h_1b561f3f).
const HUNTER_LORD_PICTURE: u32 = 0x020F_7FFD;
/// The game-options Shrike Hound's select picture (game-options-en.xml line 80, h_1b561f3f).
const SHRIKE_HOUND_PICTURE: u32 = 0xE392_72CC;
/// The game-options Shrike Heavy's select picture (game-options-en.xml line 82, h_1b561f3f).
const SHRIKE_HEAVY_PICTURE: u32 = 0xF16D_2763;
/// The game-options Shrike Soldier's select picture (game-options-en.xml line 81, h_1b561f3f).
const SHRIKE_SOLDIER_PICTURE: u32 = 0x1CD9_2A67;
/// The game-options Seer Priest's select picture (game-options-en.xml line 77, h_1b561f3f).
const SEER_PRIEST_PICTURE: u32 = 0x05FF_4302;
/// The game-options Seer Follower's select picture (game-options-en.xml line 76, h_1b561f3f).
const SEER_FOLLOWER_PICTURE: u32 = 0x0F7B_0488;

/// The McTavish Clan: McTavish (sdm_ferg's, 80 hp) with the Rail RVR; two Subversives, one with the
/// Jax-iR and one with the MK-ASLT; a Terrorist with the Confed LZR-23. The request's Subversives
/// and terrorists are the deathmatch classes `mp_subversive_marine` and `mp_terrorist`; the Rail
/// RVR is the gun m08_b's McTavish carries. Its seats, as the product owner asked ("move the
/// terrorist portrait to the right and move the subversive to the left"): the Terrorist at Flint's
/// place (the right), the Subversive with the Jax-iR at Hawk's place (the left), the Subversive
/// with the MK-ASLT at Brutus's place.
pub const MCTAVISH_CLAN: OwnSquad = OwnSquad {
    name: "McTavish Clan", library: "mctavish_clan", aliases: &["mctavish"],
    members: [
        OwnMember { who: Who::Type { kind: "mctavish@mp_common/sdm_ferg", name: "McTavish", picture: MCTAVISH_PICTURE }, guns: Some(&[RAIL_RVR]) },
        OwnMember { who: Who::Class(&TERRORIST), guns: Some(&[CONFED_LZR_23]) },
        OwnMember { who: Who::Class(&SUBVERSIVE), guns: Some(&[MK_ASLT]) },
        OwnMember { who: Who::Class(&SUBVERSIVE), guns: Some(&[JAX_IR]) },
    ],
};

/// The Red Hand: four Red Hands (`mp_red_hand`) with the Confed LZR-23, two MK-ASLTs and the
/// Saryl-45, in the request's order.
pub const RED_HAND_SQUAD: OwnSquad = OwnSquad {
    name: "The Red Hand", library: "red_hand", aliases: &["red hand"],
    members: [
        OwnMember { who: Who::Class(&RED_HAND), guns: Some(&[CONFED_LZR_23]) },
        OwnMember { who: Who::Class(&RED_HAND), guns: Some(&[MK_ASLT]) },
        OwnMember { who: Who::Class(&RED_HAND), guns: Some(&[MK_ASLT]) },
        OwnMember { who: Who::Class(&RED_HAND), guns: Some(&[SARYL_45]) },
    ],
};

/// The game-options Militia's type in sdm_ferg, as the presets name it.
const MILITIA: Who = Who::Type { kind: "militia@mp_common/sdm_ferg", name: "Militia", picture: MILITIA_PICTURE };

/// Ferguson Militias: four Militias (sdm_ferg's, 80 hp) with the Confed LZR-23, two MK-ASLTs and the
/// Saryl-45 (the Bower 20 at first: the product owner asked for the Saryl-45 in its place, the
/// Militia at Hawk's place, the left).
pub const FERGUSON_MILITIAS: OwnSquad = OwnSquad {
    name: "Ferguson Militias", library: "ferguson_militias", aliases: &[],
    members: [
        OwnMember { who: MILITIA, guns: Some(&[CONFED_LZR_23]) },
        OwnMember { who: MILITIA, guns: Some(&[MK_ASLT]) },
        OwnMember { who: MILITIA, guns: Some(&[MK_ASLT]) },
        OwnMember { who: MILITIA, guns: Some(&[SARYL_45]) },
    ],
};

/// Ghent's Crew: Gunthar Ghent (sdm_ferg's, 80 hp) with the MK-ASLT and three Terrorists
/// (`mp_terrorist`) with the MK-ASLT, the A10 Bioreactive and the Sweeper V. The request's "(He can
/// only carry cannons)" goes with the Sweeper V: it is a cannon (weapon-type 2, `SWEEPER_V`), the
/// only cannon in the request; the gun chosen is the one the member holds (play_gun_choice.rs: a
/// member's type limits aren't checked).
pub const GHENTS_CREW: OwnSquad = OwnSquad {
    name: "Ghent's Crew", library: "ghents_crew", aliases: &["ghents crew", "ghent's crew"],
    members: [
        OwnMember { who: Who::Type { kind: "gunthar ghent@mp_common/sdm_ferg", name: "Gunthar Ghent", picture: GHENT_PICTURE }, guns: Some(&[MK_ASLT]) },
        OwnMember { who: Who::Class(&TERRORIST), guns: Some(&[MK_ASLT]) },
        OwnMember { who: Who::Class(&TERRORIST), guns: Some(&[A10_BIOREACTIVE]) },
        OwnMember { who: Who::Class(&TERRORIST), guns: Some(&[SWEEPER_V]) },
    ],
};

/// The sdm_feral Feral Outcast, as the presets name it.
const FERAL_OUTCAST: Who = Who::Type { kind: "feral outcast@mp_common/sdm_feral", name: "Feral Outcast", picture: FERAL_OUTCAST_PICTURE };

/// The key of the Feral Outcast Pack's Feral Meancast type, Reloaded's own: e06's `feral meancast@e06`
/// with the product owner's hit points and Tracking skill, kept apart from the data's type.
pub const FERAL_MEANCAST_PACK_KEY: &str = "feral meancast@feral_outcast_pack";

/// The Feral Outcast Pack's Feral Meancast type (`FERAL_MEANCAST_PACK_KEY`): e06's
/// `feral meancast@e06` (h_19d569c9) with **75 hit points** (the product owner's request of
/// 2026-12-18; the data's 37) and **McTavish's Tracking skill** (CSKILL_TRACKING 12, cost 10,
/// recovery 1.1, max-stamina 100, no sounds: the deathmatch McTavish's h_1e04e3d4, objecttypes-dm.xml
/// line 475), the rest of the base type's data kept. The base type and the data's other Feral
/// Meancasts (e10's and m01_a/b's) keep their own hit points and skill; the tuned type's portrait
/// is Reloaded's own `FERAL_MEANCAST_FACE`, which `Game::feral_meancast_portraits` gives it at load.
pub const FERAL_MEANCAST_PACK_TYPE: TunedType = TunedType {
    key: FERAL_MEANCAST_PACK_KEY,
    base: "feral meancast@e06",
    library: "feral_outcast_pack",
    name: "Feral Meancast",
    picture: h(FERAL_MEANCAST_FACE_SOURCE),
    face: None,
    hitpoints: 75.0,
    skill: Some(SkillOverride { skill_set: 12, cost: 10.0, recovery: 1.1, max_stamina: 100.0, sounds: Some((0, 0)) }),
};

/// The Feral Outcast Pack: the Outcast Shaman (sdm_feral's, 70 hp) at Tex's place (the top, the
/// leader) with its type's own guns (the request gives it no gun: its Feral Cutter and RVG50
/// Minigun); a Feral Outcast (sdm_feral's, 75 hp) with the Bower 20 alone at Flint's place (the
/// right: the product owner's request, one Feral Cutter swapped for a Bower 20) and a Feral Outcast
/// with the Feral Cutter alone (no secondary) at Hawk's place (the left); the Feral Meancast with
/// the Sweeper V alone at Brutus's place (the bottom: Reloaded's own tuned copy of e06's
/// h_19d569c9, 75 hp with McTavish's Tracking skill, `FERAL_MEANCAST_PACK_TYPE`). The Feral
/// Meancast's picture is the cut roster's `feral_meancast.tga` (its portrait is derived from it:
/// `FERAL_MEANCAST_FACE`).
pub const FERAL_OUTCAST_PACK: OwnSquad = OwnSquad {
    name: "Feral Outcast Pack", library: "feral_outcast_pack", aliases: &["feral outcasts"],
    members: [
        OwnMember { who: Who::Type { kind: "outcast shaman@mp_common/sdm_feral", name: "Outcast Shaman", picture: OUTCAST_SHAMAN_PICTURE }, guns: None },
        OwnMember { who: FERAL_OUTCAST, guns: Some(&[BOWER_20]) },
        OwnMember { who: Who::Tuned(&FERAL_MEANCAST_PACK_TYPE), guns: Some(&[SWEEPER_V]) },
        OwnMember { who: FERAL_OUTCAST, guns: Some(&[FERAL_CUTTER]) },
    ],
};

/// The sdm_feral Feral Colonist, as the presets name it.
const FERAL_COLONIST: Who = Who::Type { kind: "feral colonist@mp_common/sdm_feral", name: "Feral Colonist", picture: FERAL_COLONIST_PICTURE };

/// The Feral Colonist Pack: Brutus with the Feral Cutter in his hand and the Bower 20 on his back
/// (the loadout's order: the first gun is the one the member holds, play.rs `inventory_of`; the
/// deathmatch sdm_bf Brutus, 75 hp, as the Feral Hunting Pack's and Brute Force's own; the campaign
/// Brutus is 105 hp); three Feral Colonists (sdm_feral's, 75 hp) with the Feral Cutter alone. Its
/// seats, as the product owner asked: Brutus at Brutus's place (the bottom) and a Feral Colonist at
/// Tex's place (the top, the leader), the other two Colonists at Flint's and Hawk's places (the
/// first pass had Brutus at Tex's place).
pub const FERAL_COLONIST_PACK: OwnSquad = OwnSquad {
    name: "Feral Colonist Pack", library: "feral_colonist_pack", aliases: &["feral colonists"],
    members: [
        OwnMember { who: FERAL_COLONIST, guns: Some(&[FERAL_CUTTER]) },
        OwnMember { who: FERAL_COLONIST, guns: Some(&[FERAL_CUTTER]) },
        OwnMember { who: Who::Type { kind: "brutus@mp_common/sdm_bf", name: "Brutus", picture: BRUTUS_PICTURE }, guns: Some(&[FERAL_CUTTER, BOWER_20]) },
        OwnMember { who: FERAL_COLONIST, guns: Some(&[FERAL_CUTTER]) },
    ],
};

/// The sdm_shrike Hunter Lord, as the presets name it.
const HUNTER_LORD: Who = Who::Type { kind: "hunter lord@mp_common/sdm_shrike", name: "Hunter Lord", picture: HUNTER_LORD_PICTURE };
/// The sdm_shrike Shrike Hound.
const SHRIKE_HOUND: Who = Who::Type { kind: "shrike hound@mp_common/sdm_shrike", name: "Shrike Hound", picture: SHRIKE_HOUND_PICTURE };
/// The sdm_shrike Shrike Heavy.
const SHRIKE_HEAVY: Who = Who::Type { kind: "shrike heavy@mp_common/sdm_shrike", name: "Shrike Heavy", picture: SHRIKE_HEAVY_PICTURE };
/// The sdm_shrike Shrike Soldier.
const SHRIKE_SOLDIER: Who = Who::Type { kind: "shrike soldier@mp_common/sdm_shrike", name: "Shrike Soldier", picture: SHRIKE_SOLDIER_PICTURE };
/// The sdm_seers Seer Priest.
const SEER_PRIEST: Who = Who::Type { kind: "seer priest@mp_common/sdm_seers", name: "Seer Priest", picture: SEER_PRIEST_PICTURE };
/// The sdm_seers Seer Follower.
const SEER_FOLLOWER: Who = Who::Type { kind: "seer follower@mp_common/sdm_seers", name: "Seer Follower", picture: SEER_FOLLOWER_PICTURE };

/// The Hunter Lodge (the product owner's request of 2026-12-19): the Hunter Lord (sdm_shrike's,
/// 80 hp) with the PU Cutter, and three Shrike Hounds (sdm_shrike's, 45 hp) with their type's
/// own guns (the request gives them none: the hounds' Breath Attack). The request lists the
/// Hunter Lord first, the leader at Tex's place, and the hounds after it at Flint's, Brutus's and
/// Hawk's places.
pub const HUNTER_LODGE: OwnSquad = OwnSquad {
    name: "Hunter Lodge", library: "hunter_lodge", aliases: &["lodge"],
    members: [
        OwnMember { who: HUNTER_LORD, guns: Some(&[PU_CUTTER]) },
        OwnMember { who: SHRIKE_HOUND, guns: None },
        OwnMember { who: SHRIKE_HOUND, guns: None },
        OwnMember { who: SHRIKE_HOUND, guns: None },
    ],
};

/// The Shrike Assault Team (the product owner's request of 2026-12-19): two Shrike Heavies
/// (sdm_shrike's, 55 hp), the first with the Therm Sweeper and the second with the Rail CLVR;
/// two Shrike Soldiers (sdm_shrike's, 50 hp), the first with the Rail RVR and the second with the
/// Jax-iR. The request's "Heavy Shrike" is the data's Shrike Heavy; in its order the Heavy with
/// the Therm Sweeper is the leader at Tex's place and the other three sit at Flint's, Brutus's
/// and Hawk's places.
pub const SHRIKE_ASSAULT_TEAM: OwnSquad = OwnSquad {
    name: "Shrike Assault Team", library: "shrike_assault_team", aliases: &["assault team", "shrike assault"],
    members: [
        OwnMember { who: SHRIKE_HEAVY, guns: Some(&[THERM_SWEEPER]) },
        OwnMember { who: SHRIKE_HEAVY, guns: Some(&[RAIL_CLVR]) },
        OwnMember { who: SHRIKE_SOLDIER, guns: Some(&[RAIL_RVR]) },
        OwnMember { who: SHRIKE_SOLDIER, guns: Some(&[JAX_IR]) },
    ],
};

/// The key of the Seer Zealots' Lesser Priest type, Reloaded's own: m02_a's `lesser priest@m02_a`
/// with the Seers' Phase skill and Reloaded's own portrait, kept apart from the data's type.
pub const LESSER_PRIEST_ZEALOT_KEY: &str = "lesser priest@seer_zealots";

/// The Seer Zealots' Lesser Priest type (`LESSER_PRIEST_ZEALOT_KEY`): m02_a's `lesser priest@m02_a`
/// (h_e95d12ff) with **the Seers' Phase skill** (CSKILL_PHASE 10, the deathmatch Seer Priest's
/// h_1a552c2a numbers: cost 16, recovery 1.07, max-stamina 100, no sounds; `PHASE_SEER`), the
/// product owner's request of 2026-12-19 (the campaign type has skill-set 0), and Reloaded's own
/// portrait `LESSER_PRIEST_FACE` cut from its cut select picture (`lesserpriest.tga`; the data's
/// type has `portrait none`). Its **70 hit points** are Reloaded's own, the product owner's choice
/// of 2026-12-19 in place of the campaign type's 47: set against sdm_seers' own
/// (mp_common/objecttypes-sdm_seers.xml: the Shadoon 95, the Seer Priest 85, the Seer Follower 75,
/// the Fire Hound 45) and inside the deathmatch band (`HITPOINT_BAND`, 45 - 95), the bottom of the
/// standard tier (Tex's 70), under the Follower. The rest of the base type is kept: its model,
/// motion set (`ms_priest`, whose teleport clips the Phase uses), speeds, Psionic Blast and
/// vulnerabilities.
pub const LESSER_PRIEST_ZEALOT_TYPE: TunedType = TunedType {
    key: LESSER_PRIEST_ZEALOT_KEY,
    base: "lesser priest@m02_a",
    library: "seer_zealots",
    name: "Lesser Priest",
    picture: h(LESSER_PRIEST_FACE_SOURCE),
    face: Some(LESSER_PRIEST_FACE),
    hitpoints: 70.0,
    skill: Some(PHASE_SEER),
};

/// The key of the Seer Zealots' Seer Slave type, Reloaded's own: m02_a's `seer slave@m02_a` with
/// the Seers' Phase skill and Reloaded's own portrait, kept apart from the data's type.
pub const SEER_SLAVE_ZEALOT_KEY: &str = "seer slave@seer_zealots";

/// The Seer Zealots' Seer Slave type (`SEER_SLAVE_ZEALOT_KEY`): m02_a's `seer slave@m02_a`
/// (h_ec929d4c) with **the Seers' Phase skill** (`PHASE_SEER`: CSKILL_PHASE 10, cost 16, recovery
/// 1.07, max-stamina 100, no sounds; Reloaded's own choice of block for it too, though its body
/// ms_follower is the Seer Follower's, whose block is 12 / 0.8), the product owner's request of
/// 2026-12-19 (the campaign type has skill-set 0), and Reloaded's own portrait `SEER_SLAVE_FACE` cut from the cut select
/// picture `slave.tga` (`SEER_SLAVE_FACE_SOURCE`; the data's type has `portrait none`). Its **65 hit points** are Reloaded's own, the product owner's choice of 2026-12-20,
/// between Hawk's 50 and Tex's 70. 65 is not a game tier. The campaign type has 23. The rest of the base type is kept: its model (h_094be47c, the thin seer), motion set
/// (`ms_follower`, whose teleport clips the Phase uses), speeds, Psionic Blast and vulnerabilities.
pub const SEER_SLAVE_ZEALOT_TYPE: TunedType = TunedType {
    key: SEER_SLAVE_ZEALOT_KEY,
    base: "seer slave@m02_a",
    library: "seer_zealots",
    name: "Seer Slave",
    picture: h(SEER_SLAVE_FACE_SOURCE),
    face: Some(SEER_SLAVE_FACE),
    hitpoints: 65.0,
    skill: Some(PHASE_SEER),
};

/// The Seer Zealots (the product owner's request of 2026-12-19): the Seer Priest (sdm_seers's, 85
/// hp) and the Seer Follower (sdm_seers's, 75 hp), both with their type's own Phase skill
/// (CSKILL_PHASE 10: the data's sdm_seers types carry it) and Psionic Blast, and the two campaign
/// types of m02_a tuned to carry the Phase, Reloaded's own portraits and Reloaded's own hit points
/// (the product owner's choices of 2026-12-19 and 2026-12-20): the Lesser Priest (70 hp, the
/// campaign's 47) and the Seer Slave (65 hp, the campaign's 23) (`LESSER_PRIEST_ZEALOT_TYPE`, `SEER_SLAVE_ZEALOT_TYPE`). The
/// request gives no guns: each keeps its type's own. In its order the Seer Priest is the leader
/// at Tex's place and the others sit at Flint's, Brutus's and Hawk's places.
pub const SEER_ZEALOTS: OwnSquad = OwnSquad {
    name: "Seer Zealots", library: "seer_zealots", aliases: &["zealots"],
    members: [
        OwnMember { who: SEER_PRIEST, guns: None },
        OwnMember { who: Who::Tuned(&LESSER_PRIEST_ZEALOT_TYPE), guns: None },
        OwnMember { who: SEER_FOLLOWER, guns: None },
        OwnMember { who: Who::Tuned(&SEER_SLAVE_ZEALOT_TYPE), guns: None },
    ],
};

/// Reloaded's own nine presets (the product owner's requests of 2026-12-18 and 2026-12-19, moved
/// here from the test map's squad menu by #795, so SELECT SQUAD and a match read them too), by the
/// request's member order (`OwnSquad`): a guess, the request giving no places, its order of
/// members is the HUD's slots' order, its first the leader in Tex's place (the McTavish Clan and
/// the Feral Colonist Pack seated otherwise, and two guns changed, as the product owner asked
/// after the first pass; the Feral Outcast Pack's seating and one Feral Outcast's gun as they
/// asked next: each squad's notes). Where the request leaves a member's type or gun open, the
/// data's own.
pub const OWN_SQUADS: [&OwnSquad; 9] = [&MCTAVISH_CLAN, &RED_HAND_SQUAD, &FERGUSON_MILITIAS, &GHENTS_CREW, &FERAL_OUTCAST_PACK, &FERAL_COLONIST_PACK, &HUNTER_LODGE, &SHRIKE_ASSAULT_TEAM, &SEER_ZEALOTS];

/// One of Reloaded's own squads as the menus offer them after game-options' five
/// (`RELOADED_SQUADS`): a squad of deathmatch classes (`Squad`: each member its seat's type, #394)
/// or a preset of types the data has, with the guns each carries (`OwnSquad`).
#[derive(Clone, Copy, Debug)]
pub enum ReloadedSquad {
    Classes(&'static Squad),
    Preset(&'static OwnSquad),
}

/// Reloaded's own squads, the one list every menu reads after game-options' five (#795): the front
/// end's SELECT SQUAD (play_menu.rs `gather`), a match's teams (play_bots.rs `team_squad`, play.rs
/// `load_match_squads`) and the test map's squad menu (play_testsquad.rs `presets`): the four squads
/// of classes, then the nine presets (the product owner's "include all presets", 2026-12-18: they
/// were the squad menu's alone; the Hunter Lodge, the Shrike Assault Team and the Seer Zealots
/// are 2026-12-19's).
pub const RELOADED_SQUADS: [ReloadedSquad; 13] = [
    ReloadedSquad::Classes(&TERRORIST_CELL),
    ReloadedSquad::Classes(&KINGMAN_POSSE),
    ReloadedSquad::Classes(&MUTANT_HORDE),
    ReloadedSquad::Classes(&V_SQUAD),
    ReloadedSquad::Preset(&MCTAVISH_CLAN),
    ReloadedSquad::Preset(&RED_HAND_SQUAD),
    ReloadedSquad::Preset(&FERGUSON_MILITIAS),
    ReloadedSquad::Preset(&GHENTS_CREW),
    ReloadedSquad::Preset(&FERAL_OUTCAST_PACK),
    ReloadedSquad::Preset(&FERAL_COLONIST_PACK),
    ReloadedSquad::Preset(&HUNTER_LODGE),
    ReloadedSquad::Preset(&SHRIKE_ASSAULT_TEAM),
    ReloadedSquad::Preset(&SEER_ZEALOTS),
];

/// The cut Kingman Posse's group picture (h_19f9d1f0, 128 x 128 in the front end's `splash_screen`
/// library: a trooper with a rifle, mutant1, the Supermutant and Kingman; its name isn't known):
/// the one Reloaded squad the data has a picture for (`KINGMAN_POSSE`).
pub const KINGMAN_POSSE_PICTURE: u32 = 0x19F9_D1F0;

/// How the type of a squad's member is named (`SquadMember::kind`, `SquadMember::fallback`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemberKind {
    /// a type by its key: a squad's member type (#832, own_types.rs `ReloadedSquad::
    /// member_type_names`), a class's deathmatch type (`Class::type_key`)
    Key(u32),
    /// a type as `Game::find_character_type` takes it (`OwnMember::kind`: the data's)
    Named(&'static str),
}

/// A member of one of Reloaded's own squads as the menus and a match read it
/// (`ReloadedSquad::members`).
#[derive(Clone, Copy, Debug)]
pub struct SquadMember {
    /// its type: the squad's member type for its seat (#832, "reloaded/<library>": its slot, and a
    /// preset's loadout as its guns; `Game::member_type` finds it among the loaded)
    pub kind: MemberKind,
    /// its name on the front end's squad pages (`Class::name`, `OwnMember::name`)
    pub name: &'static str,
    /// its select picture's texture (`Class::picture`, `OwnMember::picture`)
    pub picture: u32,
    /// the guns it carries in place of its type's own (a preset's loadout), None for its own
    pub guns: Option<&'static [u32]>,
    /// what a match loads it from (`OwnMember::source`: a class's base, else its kind)
    pub source: &'static str,
    /// the type whose guns it carries where its loadout can't be held (play_bots.rs `own_team`; it
    /// keeps its own type, so its seat's slot and skull), one carrying the character's own guns, as
    /// a match armed every member before #832: a class's own key (its deathmatch type; for the
    /// V-Squad's Confed Marine, which has none since #843, its V-Squad member type's copy under that
    /// key, own_types.rs `OLD_KEYS`, with the same guns), the data's type, a tuned
    /// member's deathmatch type (own_types.rs `DEATHMATCH`: its tuning with the character's own
    /// guns, the Feral Meancast's Confed LZR-50, e06's type's own too), else its member type again
    pub fallback: MemberKind,
}

impl ReloadedSquad {
    /// Its name in the menus: a class squad's the string table's where the data has one ("Kingman
    /// Posse", h_0f3ad7a9), else Reloaded's own (`Squad::name`, `OwnSquad::name`).
    pub fn name(&self, strings: &std::collections::HashMap<u32, String>) -> String {
        match self {
            ReloadedSquad::Classes(s) => s.name_id.and_then(|id| strings.get(&id).cloned()).unwrap_or_else(|| s.name.to_string()),
            ReloadedSquad::Preset(s) => s.name.to_string(),
        }
    }

    /// Its library (the name a hook may call it by; a class squad's types carry it).
    pub fn library(&self) -> &'static str {
        match self {
            ReloadedSquad::Classes(s) => s.library,
            ReloadedSquad::Preset(s) => s.library,
        }
    }

    /// The other names a hook may call it by.
    pub fn aliases(&self) -> &'static [&'static str] {
        match self {
            ReloadedSquad::Classes(s) => s.aliases,
            ReloadedSquad::Preset(s) => s.aliases,
        }
    }

    /// Its four members in `OWN_PLACES`' order, the leader (Tex's place) first: a class squad's
    /// seats (in their slots' order, no loadout), a preset's members, each the squad's member type
    /// for its seat (#832, own_types.rs `member_type_names`).
    pub fn members(&self) -> [SquadMember; 4] {
        let names = self.member_type_names();
        let member_type = |i: usize| MemberKind::Key(h(&names[i]));
        match self {
            ReloadedSquad::Classes(s) => std::array::from_fn(|i| SquadMember {
                kind: member_type(i), name: s.members[i].class.name, picture: s.members[i].class.picture, guns: None, source: s.members[i].class.base,
                fallback: MemberKind::Key(s.members[i].class.type_key()),
            }),
            ReloadedSquad::Preset(s) => std::array::from_fn(|i| SquadMember {
                kind: member_type(i), name: s.members[i].name(), picture: s.members[i].picture(), guns: s.members[i].guns, source: s.members[i].source(),
                fallback: match s.members[i].who {
                    Who::Class(c) => MemberKind::Key(c.type_key()),
                    Who::Type { kind, .. } => MemberKind::Named(kind),
                    Who::Tuned(t) => super::own_types::DEATHMATCH.iter().find(|d| matches!(d, super::own_types::DmCharacter::Tuned(k) if k.tuning.key == t.key))
                        .map_or(member_type(i), |d| MemberKind::Key(d.type_key())),
                },
            }),
        }
    }

    /// Its picture's texture (128 x 128, SELECT SQUAD's box, as the game's `<squad image>`s are):
    /// the cut Kingman Posse's group picture (`KINGMAN_POSSE_PICTURE`); for the other twelve,
    /// Reloaded's own group picture of its members' select pictures (`group_picture`, #795), named
    /// `reloaded_squad_<library>.tga` (`squad_picture_name`), the data having none.
    pub fn picture(&self) -> u32 {
        match self {
            ReloadedSquad::Classes(s) if s.library == KINGMAN_POSSE.library => KINGMAN_POSSE_PICTURE,
            _ => h(&squad_picture_name(self.library())),
        }
    }
}

/// The name of Reloaded's own group picture of the squad of `library` (`ReloadedSquad::picture`):
/// `reloaded_squad_<library>.tga`, a name of Reloaded's own, **not one of the data's** textures.
pub fn squad_picture_name(library: &str) -> String {
    format!("reloaded_squad_{library}.tga")
}

impl Game {
    /// The loaded type of a squad's member (`SquadMember::kind`), if it is loaded.
    pub fn member_type(&self, m: &SquadMember) -> Option<u32> {
        match m.kind {
            MemberKind::Key(k) => self.character_types.contains_key(&k).then_some(k),
            MemberKind::Named(s) => self.find_character_type(s),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Reloaded's own pictures (#795)

/// The name of Reloaded's own select picture of the Red Hand (#795), **not one of the data's**:
/// `Game::texture_rgba` makes it from `RED_HAND_PICTURE_SOURCE` (`red_hand_picture`), as the Red
/// Hand's portrait is made from the Terrorist's face (`RED_HAND_FACE`). The name is Reloaded's own.
pub const RED_HAND_PICTURE: &str = "reloaded_select_red_hand.tga";
/// The cut Terrorist's select picture the Red Hand's is derived from (`terrorist.tga`, h_e0e368d2,
/// 128 x 128 in splash_screen): the same armoured trooper (the Red Hand's model h_11ddb853 is the
/// Terrorist's h_ee26d1bb with its armour's skin changed: `RedHandPart`), the data having no picture
/// of the Red Hand.
pub const RED_HAND_PICTURE_SOURCE: &str = "terrorist.tga";
/// The cut roster's picture of the bald mutant model h_18f5f8dc (`mutant2.tga`, h_ef8b9f92, 128 x
/// 128 in splash_screen), which the Molotov and the Filthy Mutant share (#667: the haired one is
/// mutant1's, the Ugly's): both classes' select picture, as the data's own picture of their model.
pub const MUTANT_PICTURE: &str = "mutant2.tga";
/// The game-options Confed Marine's select picture (`vsquad.tga`, h_0a6b0f31, `<character>`
/// mp_confed_marine's h_1b561f3f): the marine model h_15cfea1e, which the V-Squad's three marines'
/// campaign types wear too (e01's Sgt. Gonzales and Private Cogburn, e05's Corporal Stout): the four
/// V-Squad classes' select picture.
pub const MARINE_PICTURE: &str = "vsquad.tga";

/// What a part of the Terrorist's armour is on the Red Hand (`RED_HAND_PARTS`). The two models are
/// one mesh with one skin changed: the Red Hand's h_11ddb853 (e05) draws its armour with h_e2aebd26
/// (material h_f442845f, colour constant 1 1 1: no tint) where the Terrorist's h_ee26d1bb (e16)
/// draws it with h_14ccc6cc (h_102611fc); their other three materials are the same (h_f0b4fda2's
/// h_1c7e6cf8, h_01e23a28's glow h_fb7fd9a7, h_022870d0's h_0b618930: the helmet's visor, the
/// black under-suit, the gloves and boots). The two skins line up texel for texel: the Terrorist's
/// black plates with grey trim are red-brown plates with brass trim on the Red Hand, and its chest,
/// abdomen and knee pads are brass; the shoulder pads are red-brown round a brass disc (the skin's
/// band with the Red Hand's red glyph where the Terrorist's has his three dots) with brass edges (the
/// two models rendered in Reloaded from the front side by side, sdm_e34, BF_TEST_SQUAD_SLOT as
/// mp_terrorist and mp_red_hand).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RedHandPart {
    /// a red-brown plate: the hood beside the helmet, the shoulder pads, the forearms, the thighs and
    /// the shins, the lighter texels of which are the brass trim (`RED_HAND_TRIM`; on a shoulder pad
    /// the emblem's disc and the edges)
    Red,
    /// a brass plate: the chest, the abdomen and the knee pads
    Brass,
}

/// The armour parts of the Terrorist's select picture and what each is on the Red Hand
/// (`RedHandPart`): polygons of (column, row from the picture's top) corners in its 128 x 128
/// texels, a texel taking the part of the last polygon its middle is in. What no polygon has is the
/// same on both models and kept: the helmet (its visor and dome from the front), the black under-suit
/// (the neck, the upper arms, the belt), the gloves, the boots and the gun. Drawn by eye on the
/// picture enlarged, against the two models rendered side by side (`RedHandPart`).
const RED_HAND_PARTS: [(RedHandPart, &[(f32, f32)]); 14] = [
    // (the hood: left and right of the helmet)
    (RedHandPart::Red, &[(50.0, 16.0), (56.0, 16.0), (56.0, 25.0), (50.0, 25.0)]),
    (RedHandPart::Red, &[(70.0, 13.0), (77.0, 13.0), (80.0, 19.0), (79.0, 25.0), (70.0, 24.0)]),
    // (the chest; the two shoulder pads, red-brown with their lighter texels brass: of the pads'
    // red-brown and brass pixels in a close render of the Red Hand from the front, 37 and 54 percent
    // are brass, and of the picture's pads' texels 33 and 48 percent are over `RED_HAND_TRIM`;
    // the abdomen)
    (RedHandPart::Brass, &[(52.0, 21.0), (74.0, 21.0), (75.0, 40.0), (52.0, 41.0)]),
    (RedHandPart::Red, &[(39.0, 20.0), (52.0, 19.0), (53.0, 31.0), (40.0, 33.0)]),
    (RedHandPart::Red, &[(73.0, 19.0), (87.0, 21.0), (88.0, 35.0), (75.0, 34.0)]),
    (RedHandPart::Brass, &[(53.0, 40.0), (75.0, 40.0), (75.0, 58.0), (53.0, 58.0)]),
    // (the forearms)
    (RedHandPart::Red, &[(35.0, 36.0), (43.0, 34.0), (53.0, 44.0), (49.0, 50.0), (36.0, 44.0)]),
    (RedHandPart::Red, &[(79.0, 40.0), (87.0, 42.0), (84.0, 52.0), (72.0, 56.0), (70.0, 50.0)]),
    // (the thighs, the knee pads, the shins: the right leg the longer, forward)
    (RedHandPart::Red, &[(50.0, 61.0), (64.0, 61.0), (64.0, 83.0), (50.0, 83.0)]),
    (RedHandPart::Red, &[(64.0, 60.0), (78.0, 60.0), (77.0, 80.0), (64.0, 80.0)]),
    (RedHandPart::Brass, &[(50.0, 83.0), (63.0, 83.0), (63.0, 92.0), (52.0, 92.0)]),
    (RedHandPart::Brass, &[(64.0, 80.0), (77.0, 80.0), (77.0, 88.0), (65.0, 88.0)]),
    (RedHandPart::Red, &[(52.0, 92.0), (64.0, 92.0), (64.0, 100.0), (53.0, 100.0)]),
    (RedHandPart::Red, &[(65.0, 88.0), (78.0, 88.0), (78.0, 112.0), (65.0, 112.0)]),
];

/// The Red Hand's red-brown by value: (value, red, green, blue). Each stop is the mean colour of the
/// red texels of his armour's skin h_e2aebd26 (saturation over 0.3, hue under 25 or over 340
/// degrees, of the texels where it differs from the Terrorist's h_14ccc6cc by 30 or more in the sum
/// of the channels: the armour, not the bare background the two share) in a band of value 0.15
/// wide (0 - 0.15 ... 0.75 - 1: 1,534, 6,775, 4,614, 1,365, 391 and 216 texels), at that mean's own
/// value, so a texel recoloured keeps its value; black at 0.
const RED_HAND_RED: [(f32, [f32; 3]); 7] = [
    (0.0, [0.0, 0.0, 0.0]),
    (0.102, [26.0, 9.0, 6.0]),
    (0.231, [59.0, 26.0, 18.0]),
    (0.361, [92.0, 44.0, 30.0]),
    (0.502, [128.0, 66.0, 47.0]),
    (0.671, [171.0, 98.0, 78.0]),
    (0.831, [212.0, 135.0, 113.0]),
];
/// The Red Hand's brass by value, as `RED_HAND_RED` of the skin's brass texels (saturation over
/// 0.25, hue 25 - 65 degrees: 2,032, 2,925, 2,780, 2,083, 1,245 and 668 texels a band).
const RED_HAND_BRASS: [(f32, [f32; 3]); 7] = [
    (0.0, [0.0, 0.0, 0.0]),
    (0.09, [23.0, 16.0, 6.0]),
    (0.224, [57.0, 42.0, 18.0]),
    (0.373, [95.0, 78.0, 46.0]),
    (0.51, [130.0, 112.0, 73.0]),
    (0.663, [169.0, 150.0, 107.0]),
    (0.855, [218.0, 199.0, 148.0]),
];

/// How much lighter the Red Hand's red-brown and brass are than the Terrorist's black where one is
/// the other (`RedHandPart`), as a picture of each shows them: the median ratio of the two models'
/// values pixel by pixel, in Reloaded's renders of both in the same pose, light and view from the
/// front (`RedHandPart`'s). Of the pixels where the two differ by 40 or more in the sum of the
/// channels and the Terrorist's value is 0.04 or more, sorted by the Red Hand's hue as `RED_HAND_RED`
/// and `RED_HAND_BRASS` sort the skin's texels (saturation over 0.35 and 0.2): 8,035 red, 5,041
/// brass. The skins' own medians, texel by texel, are 1.84 and 1.41 (the brass the lower for its
/// trim, grey on the Terrorist). The red's, then the brass's.
const RED_HAND_GAIN: [f32; 2] = [1.71, 1.75];

/// The value (0 - 1) over which a texel of a red part (`RedHandPart::Red`) of the Terrorist's
/// picture is the plate's trim (on a shoulder pad, its emblem's disc and its edges too), and drawn
/// brass: his trim is a lighter grey than his plates, and
/// 0.25 is the Terrorist's skin's value that best tells the Red Hand's brass texels from its red ones
/// (17,542 of the 26,628 texels of the two kinds told right; the picture's own values are taken as
/// they are). A fit.
const RED_HAND_TRIM: f32 = 0.25;

/// The rows (from the picture's top) and columns of the Terrorist's select picture that hold his
/// gun, a silver rifle across his body, kept as it is where its texels are brighter than
/// `RED_HAND_GUN_VALUE` (the armour's darker texels inside the box take the part's colour). Read off
/// the picture enlarged; a fit by eye.
const RED_HAND_GUN_ROWS: std::ops::Range<usize> = 40..64;
/// See `RED_HAND_GUN_ROWS`.
const RED_HAND_GUN_COLUMNS: std::ops::Range<usize> = 44..82;
/// See `RED_HAND_GUN_ROWS`: the value (0 - 1) over which a texel in the gun's box is the gun's.
const RED_HAND_GUN_VALUE: f32 = 0.35;

/// Whether the point (`x`, `y`) is inside `polygon` (its corners in order; the even-odd rule).
fn in_polygon(polygon: &[(f32, f32)], x: f32, y: f32) -> bool {
    let mut inside = false;
    for (i, &(x1, y1)) in polygon.iter().enumerate() {
        let (x2, y2) = polygon[(i + 1) % polygon.len()];
        if (y1 > y) != (y2 > y) && x < x1 + (y - y1) / (y2 - y1) * (x2 - x1) {
            inside = !inside;
        }
    }
    inside
}

/// The Red Hand's select picture (#795): the cut Terrorist's (`RED_HAND_PICTURE_SOURCE`, RGBA8 as
/// `Game::texture_rgba` gives it, `width` texels a row, the picture's bottom row first) with his
/// armour's parts in the Red Hand's colours (`RED_HAND_PARTS`): each opaque texel of a part, its value
/// raised by the part's `RED_HAND_GAIN`, takes the colour of that value in the part's ramp
/// (`RED_HAND_RED`, or `RED_HAND_BRASS` for a brass part and a red part's trim, `RED_HAND_TRIM`), so
/// the shading is the picture's and the colours the Red Hand's skin's. The rest (the helmet, the black
/// under-suit, the gloves, the boots), the gun's bright texels (`RED_HAND_GUN_ROWS` x
/// `RED_HAND_GUN_COLUMNS`) and every alpha are kept. Reloaded's own derived image, not the data's.
/// (Before, every texel but the gun's took a maroon ramp, and the whole figure was red: the product
/// owner's review of #795.)
pub fn red_hand_picture(rgba: &[u8], width: usize) -> Vec<u8> {
    let w = width.max(1);
    let rows = rgba.len() / 4 / w;
    rgba.chunks_exact(4).enumerate().flat_map(|(i, p)| {
        let (x, from_top) = (i % w, rows - 1 - i / w);
        let v = p[0].max(p[1]).max(p[2]) as f32 / 255.0;
        let gun = RED_HAND_GUN_ROWS.contains(&from_top) && RED_HAND_GUN_COLUMNS.contains(&x) && v > RED_HAND_GUN_VALUE;
        // (the part the texel's middle is in, the last polygon that has it)
        let (cx, cy) = (x as f32 + 0.5, from_top as f32 + 0.5);
        let part = RED_HAND_PARTS.iter().rev().find(|(_, poly)| in_polygon(poly, cx, cy)).map(|&(part, _)| part);
        let Some(part) = part.filter(|_| p[3] > 0 && !gun) else {
            return [p[0], p[1], p[2], p[3]];
        };
        let brass = part == RedHandPart::Brass || v > RED_HAND_TRIM;
        let (ramp, gain) = if brass { (&RED_HAND_BRASS, RED_HAND_GAIN[1]) } else { (&RED_HAND_RED, RED_HAND_GAIN[0]) };
        let c = ramp_colour(ramp, (v * gain).min(1.0));
        [c[0].round() as u8, c[1].round() as u8, c[2].round() as u8, p[3]]
    }).collect()
}

/// The side of Reloaded's own squad pictures (`group_picture`): 128 texels, as the game's `<squad
/// image>` textures are and SELECT SQUAD's picture box (play_multiplayer_menu.rs `SQUAD_PICTURE`).
pub const GROUP_SIZE: usize = 128;

/// Where `group_picture` draws each member's select picture, in drawing order: (the member's place
/// in `ReloadedSquad::members`, 0 the leader at Tex's place, 1 Flint's at the right, 2 Brutus's at
/// the bottom, 3 Hawk's at the left; the centre of its picture across, in texels from the left; the
/// row its picture's bottom edge (the feet) comes to, from the top; its scale). The two side places
/// first, behind and higher, as the radar has them (Hawk's at the left, Flint's at the right), then
/// the leader and Brutus's place in the middle, in front, the leader left of centre. The game's own
/// group pictures (Brute Force's h_1ac9ea02, the Ferguson Platoon's h_1233a84c, the Kingman Posse's)
/// stand four figures in a row, overlapping, about 100 - 120 texels tall in the 128; the select
/// pictures' figures fill about 0.95 of theirs, so 0.78 and 0.88 give 95 and 107. A fit by eye.
const GROUP_LAYOUT: [(usize, f32, f32, f32); 4] = [(3, 24.0, 120.0, 0.78), (1, 104.0, 120.0, 0.78), (0, 49.0, 128.0, 0.88), (2, 79.0, 128.0, 0.88)];

/// A squad's picture (#795), Reloaded's own: its four members' select pictures (`pictures`, in
/// `ReloadedSquad::members`' order, each (width, height, RGBA8 as `Game::texture_rgba` gives it, the
/// bottom row first)) scaled and stood in a row by `GROUP_LAYOUT`, each drawn over those before it
/// (bilinear on premultiplied colour, so their edges fade), on a clear `GROUP_SIZE` square, the
/// bottom row first. A member with no picture is left out.
pub fn group_picture(pictures: &[Option<(u32, u32, Vec<u8>)>]) -> Vec<u8> {
    let n = GROUP_SIZE;
    // (premultiplied colour and alpha, 0 - 1, the picture's rows from the top)
    let mut out = vec![[0.0f32; 4]; n * n];
    for &(place, centre, feet, scale) in &GROUP_LAYOUT {
        let Some(Some((w, hh, px))) = pictures.get(place) else { continue };
        let (w, hh) = (*w as usize, *hh as usize);
        if w == 0 || hh == 0 || px.len() < w * hh * 4 {
            continue;
        }
        // (a source texel, the picture's rows from the top, premultiplied; clear outside)
        let at = |x: i64, y: i64| -> [f32; 4] {
            if x < 0 || y < 0 || x >= w as i64 || y >= hh as i64 {
                return [0.0; 4];
            }
            let i = ((hh - 1 - y as usize) * w + x as usize) * 4;
            let a = px[i + 3] as f32 / 255.0;
            [px[i] as f32 / 255.0 * a, px[i + 1] as f32 / 255.0 * a, px[i + 2] as f32 / 255.0 * a, a]
        };
        let (left, top) = (centre - w as f32 * scale * 0.5, feet - hh as f32 * scale);
        for oy in 0..n {
            for ox in 0..n {
                // (where the texel's centre falls in the source, in texels)
                let sx = (ox as f32 + 0.5 - left) / scale - 0.5;
                let sy = (oy as f32 + 0.5 - top) / scale - 0.5;
                if sx < -1.0 || sy < -1.0 || sx > w as f32 || sy > hh as f32 {
                    continue;
                }
                let (x0, y0) = (sx.floor(), sy.floor());
                let (fx, fy) = (sx - x0, sy - y0);
                let (x0, y0) = (x0 as i64, y0 as i64);
                let (a, b, c, d) = (at(x0, y0), at(x0 + 1, y0), at(x0, y0 + 1), at(x0 + 1, y0 + 1));
                let s: [f32; 4] = std::array::from_fn(|j| (a[j] * (1.0 - fx) + b[j] * fx) * (1.0 - fy) + (c[j] * (1.0 - fx) + d[j] * fx) * fy);
                let o = &mut out[oy * n + ox];
                for j in 0..4 {
                    o[j] = s[j] + o[j] * (1.0 - s[3]);
                }
            }
        }
    }
    // (back to straight colour, the bottom row first)
    (0..n).rev().flat_map(|y| (0..n).map(move |x| (x, y))).flat_map(|(x, y)| {
        let p = out[y * n + x];
        let a = p[3].clamp(0.0, 1.0);
        let c = |v: f32| if a > 0.0 { (v / a * 255.0).round().clamp(0.0, 255.0) as u8 } else { 0 };
        [c(p[0]), c(p[1]), c(p[2]), (a * 255.0).round() as u8]
    }).collect()
}

/// How `Game::texture_rgba` makes one of Reloaded's own derived pictures (`derived_picture`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DerivedPicture {
    /// the Red Hand's select picture, from this texture (`red_hand_picture`)
    RedHand(u32),
    /// a squad's picture, from its members' select pictures (`group_picture`)
    Group([u32; 4]),
}

/// The derived picture whose texture has the id `id` (#795), if it is one: the Red Hand's select
/// picture (`RED_HAND_PICTURE`) or the group picture of one of Reloaded's squads but the Kingman
/// Posse (`ReloadedSquad::picture`).
pub fn derived_picture(id: u32) -> Option<DerivedPicture> {
    if id == h(RED_HAND_PICTURE) {
        return Some(DerivedPicture::RedHand(h(RED_HAND_PICTURE_SOURCE)));
    }
    RELOADED_SQUADS.iter().find(|s| s.picture() == id && id != KINGMAN_POSSE_PICTURE)
        .map(|s| DerivedPicture::Group(s.members().map(|m| m.picture)))
}

impl Class {
    /// Its own type's key: the hash of its name, what `Game::character_types` and the hooks know it
    /// by.
    pub fn type_key(&self) -> u32 {
        h(self.key)
    }

    /// The class as its deathmatch character's type (own_types.rs `DEATHMATCH`, #832; the V-Squad's
    /// Confed Marine has none, #843, `GAME_DM_TWINS`):
    /// `apply_seated` under its own key (`type_key`) in "reloaded/dm" (`DM_LIBRARY`) at its home
    /// slot (`Class::slot`), with its own guns, whatever a squad gives it.
    pub fn apply(&self, base: &CharacterType) -> CharacterType {
        self.apply_seated(base, self.type_key(), super::own_types::DM_LIBRARY, self.slot)
    }

    /// The class as a character type under `key` in the library `library` at HUD slot `slot` (its
    /// deathmatch type, `apply`, or a squad's member type, own_types.rs `OwnType::make`): `base`
    /// with the rule's columns applied (damage-multiplier 1, the player flag, no vulnerabilities or
    /// shield, kill reward 0, radar-range `RADAR_RANGE`, the stamina update on, the squad AI
    /// personalities where the base names none: `SQUAD_PERSONALITIES`) and the class's own
    /// values (hit points, the slot as `footstep_type`, which is the footstep set too, with the
    /// slot's skull, the face, speeds, the camera block, the ammo item, the second gun `extra_gun`
    /// and its ammo item, and the guns `guns` in place of the base type's), in the archive
    /// `CLASS_ARCHIVE`. The skill block is the base's with the stamina update on and, for a class
    /// with a `skill` override (#407), that skill-set, cost, recovery, sounds and max-stamina;
    /// everything else is the base's.
    pub fn apply_seated(&self, base: &CharacterType, key: u32, library: &str, slot: i64) -> CharacterType {
        let mut t = base.clone();
        t.key = key;
        t.archive = CLASS_ARCHIVE.to_string();
        t.library = library.to_string();
        t.hitpoints = self.hitpoints;
        t.damage_multiplier = 1.0;
        t.player_type = true;
        t.vulnerabilities.clear();
        t.shield = None;
        t.award.amount = 0.0;
        // (#712: its squad AI personalities, the sdm types' for the modes the base type names none of)
        for (p, &rule) in t.ai.personalities.iter_mut().zip(&SQUAD_PERSONALITIES) {
            if *p == 0 {
                *p = rule;
            }
        }
        t.footstep_type = slot;
        t.skull = usize::try_from(slot - 1).ok().and_then(|i| SKULLS.get(i)).copied().unwrap_or(0);
        t.portrait = self.face.map_or(t.portrait, h);
        t.camera = Some(self.camera);
        if let Some(speeds) = self.speeds {
            t.speeds = speeds;
        }
        if let Some(gun) = self.extra_gun {
            // (an inventory has two weapon slots: a class made again from a made type adds none)
            if t.weapons.len() < 2 {
                t.weapons.push(gun.weapon);
            }
            if let Some(ammo) = gun.ammo.filter(|a| !t.items.iter().any(|&(i, _)| i == a.0)) {
                t.items.push(ammo);
            }
        }
        if let Some(guns) = self.guns {
            t.weapons = guns.to_vec();
        }
        if let Some((item, count)) = self.ammo {
            if !t.items.iter().any(|&(i, _)| i == item) {
                t.items.push((item, count));
            }
        }
        if let Some(o) = self.skill {
            apply_skill_override(&mut t, o);
        }
        let mut skill = t.skill.take().unwrap_or_default();
        skill.radar_range = RADAR_RANGE;
        skill.stamina_update = true;
        t.skill = Some(skill);
        t
    }

    /// The log's lines for this class as made (`t` is `apply_seated`'s result, `slot_why` where its
    /// slot came from, if it was given one: own_types.rs `OwnType::slot_why`, a seat's or its home
    /// seat's): its values on the first, then one line for each value of its own, for the slot and
    /// for each column of the rule with where it came from.
    pub fn report(&self, t: &CharacterType, slot_why: Option<(Origin, &'static str)>) -> Vec<String> {
        let skill = t.skill.clone().unwrap_or_default();
        let items: Vec<String> = t.items.iter().map(|(i, n)| format!("{n} x h_{i:08x}")).collect();
        let camera = t.camera.map_or("none".to_string(), |c| format!("{} m at {} deg (dead {} m)", c.walk[0], c.walk[1], c.dead[0]));
        let mut out = vec![format!(
            "hp {}, slot {}, face {}, skull h_{:08x}, skill-set {} cost {} recovery {}, speeds {:?}, camera {camera}, items [{}], damage-multiplier {}, player flag {}, vulnerabilities {}, shield {}, radar-range {}, kill reward {}",
            t.hitpoints, t.footstep_type, if t.portrait == 0 { "none".to_string() } else { format!("h_{:08x}", t.portrait) }, t.skull,
            skill.skill_set, skill.cost, skill.recovery, t.speeds, items.join(", "), t.damage_multiplier, t.player_type, t.vulnerabilities.len(),
            t.shield.as_ref().map_or("none".to_string(), |s| format!("type {}", s.kind)), skill.radar_range, t.award.amount)];
        let seat_why = slot_why.map(|(origin, why)| ("slot", origin, why));
        // (a column of the rule the class gives a row of its own, like the Confed Marine's
        // damage-multiplier, is listed there only)
        let own: Vec<&str> = self.why.iter().map(|w| w.0).collect();
        for (name, origin, why) in self.why.iter().copied().chain(seat_why).chain(RULE.iter().copied().filter(|r| !own.contains(&r.0))) {
            out.push(format!("    {name}: {} ({why})", origin.word()));
        }
        out
    }
}

/// The columns of the rule a type does NOT satisfy (empty: it fits), for a class and for the 20
/// sdm types and the 20 `dm` ones alike: the player flag, damage-multiplier 1, no vulnerabilities, no
/// shield, kill reward 0, radar-range of `RADAR_RANGE` or more, a HUD slot 1 - 4 with that slot's
/// skull, hit points in `HITPOINT_BAND`, max-stamina 100, a camera whose walk boom and dead camera
/// are in `CAMERA_BOOM_BAND` and `CAMERA_DEAD_BAND`. The sdm types that deviate do so with a
/// species trait (the Shrike Hound's 1.8, the Shrikes' stamina shields and factors, the hounds'
/// factors), which `character_type_report` prints beside them.
pub fn rule_gaps(t: &CharacterType) -> Vec<&'static str> {
    let mut gaps = vec![];
    if !t.player_type {
        gaps.push("player flag");
    }
    if t.damage_multiplier != 1.0 {
        gaps.push("damage-multiplier");
    }
    if !t.vulnerabilities.is_empty() {
        gaps.push("vulnerabilities");
    }
    if t.shield.is_some() {
        gaps.push("shield");
    }
    if t.award.amount != 0.0 {
        gaps.push("kill reward");
    }
    if t.skill.as_ref().is_none_or(|s| s.radar_range < RADAR_RANGE) {
        gaps.push("radar-range");
    }
    match usize::try_from(t.footstep_type - 1).ok().and_then(|i| SKULLS.get(i)) {
        None => gaps.push("HUD slot"),
        Some(&skull) if t.skull != skull => gaps.push("skull"),
        Some(_) => {}
    }
    if !(HITPOINT_BAND.0..=HITPOINT_BAND.1).contains(&t.hitpoints) {
        gaps.push("hit points");
    }
    if t.max_stamina != 100.0 {
        gaps.push("max-stamina");
    }
    let (boom, dead) = (CAMERA_BOOM_BAND.0..=CAMERA_BOOM_BAND.1, CAMERA_DEAD_BAND.0..=CAMERA_DEAD_BAND.1);
    if !t.camera.is_some_and(|c| boom.contains(&c.walk[0]) && dead.contains(&c.dead[0])) {
        gaps.push("camera");
    }
    gaps
}

impl Game {
    /// Adds Reloaded's own types (#832, own_types.rs `own_types`) whose base type is loaded with its
    /// model, each a type of its own after every type of the data (`OwnType::make`; a name lookup
    /// without an archive still finds the data's first): its deathmatch characters (`DEATHMATCH`:
    /// each class under its own key but the V-Squad's Confed Marine, the Feral Meancast, the Lesser
    /// Priest and the Seer Slave) in "reloaded/dm", then each squad's four member types
    /// (`RELOADED_SQUADS`) in "reloaded/<library>", then the copies under old keys (`OLD_KEYS`:
    /// `mp_vsquad_marine`, the V-Squad's marine, #843). One already added is left as it is, so a second call adds nothing. For
    /// each its name and its key, or why there is none.
    pub fn add_classes(&mut self) -> Vec<(String, Result<u32, String>)> {
        self.add_classes_with(Game::has_model)
    }

    /// Gives the data's Feral Meancast types (the label `FERAL_MEANCAST_LABEL`, "Feral Meancast":
    /// e06's h_19d569c9, e10's h_ec828eed and m01_a/b's h_058ec9f0) and Reloaded's tuned copies of
    /// e06's type (the Feral Outcast Pack's member type and the deathmatch Feral Meancast, #832)
    /// Reloaded's own derived portrait `FERAL_MEANCAST_FACE` where their portrait is none, so a
    /// Feral Meancast's place on the radar shows a face instead of the "?" of a type without one
    /// (play_hud.rs `Face::Unknown`). The type-loading sites call it beside `Game::add_classes`:
    /// play.rs's match squads (`load_match_squads`) and `BF_DUMP_TYPES`, and play_testmap.rs's
    /// `add_classes` wrapper. The data's Feral Meancast types all have `portrait none`, and no
    /// skull: a dead one's place stays blank, as the data has it (Reloaded's copies take their
    /// slot's skull, #832). How many took it.
    pub fn feral_meancast_portraits(&mut self) -> usize {
        let face = h(FERAL_MEANCAST_FACE);
        let mut gave = 0;
        for t in self.character_types.values_mut() {
            if t.label == FERAL_MEANCAST_LABEL && t.portrait == 0 {
                t.portrait = face;
                gave += 1;
            }
        }
        gave
    }

    /// The camera block a player controlling the type `key` gets, and where it came from. The game
    /// reads the follow camera's boom from the controlled character's type (its offset-walk, which
    /// the type loader turns into a distance and a direction, FUN_0012eca0 at 0x12f129-0x12f1c5,
    /// read through the character's vtable +0x12c, 0x128280), and puts only the 40 deathmatch types,
    /// the squad's four and the squad's extra members in a player's hands, all with player cameras
    /// of 2.9 - 4 m. The extra members are the V-squad marines the tutorial puts in the squad
    /// (`common/campaign-bf.xmb`'s `<h_1f45a087>`): Sgt. Gonzales h_ef8787e4 and Private Cogburn
    /// h_f48ed65e (e01's types) and Corporal Stout h_fd89e6c8 (e05's), whose own blocks are the
    /// common set `3.2 1 0`, which they keep (`CameraFit::Own`). Every other type of the data carries
    /// the campaign enemies' `1.55 10 0` (137 of the 198 blocks), a block no player ever looked
    /// through: at 1.55 m and 10 degrees the body fills the lower half of the picture (the Feral
    /// Meancast's on sdm_e34). So, in this order (Reloaded's own rule, #795):
    ///  - the type's own block where it is a player's already (`CameraFit::Own`);
    ///  - else the block of a player type of the same character, the same display name (the
    ///    campaign's Shrikes, hounds, priests, ferals and militia take their deathmatch twins', the
    ///    terrorists, mutants and Kingman their classes');
    ///  - else of a player type of the same body, the same motion set (the Feral Meancast takes the
    ///    deathmatch ferals' `3.4 7 0`, the same ms_feral_colonist body and head height, 1.554 m);
    ///  - else Reloaded's own guess from `head_height`, the body's head over its feet
    ///    (`guessed_camera`).
    ///
    /// Of the data's 128 types (`BF_DUMP_TYPES=all`, the classes added) 48 have a player's block of
    /// their own, 72 take one by character, 7 by body (the three Feral Meancasts, m02_a's Lesser
    /// Priest, the Seer Slaves and m02_b's Seer Spy) and one the guess (m02_c's h_115268fc, the
    /// Shadoon's head on ms_shadoon_head).
    ///
    /// A player type is a deathmatch type of mp_common (`is_deathmatch`) or a class, with a player's
    /// block; the first of the load order that matches gives it (mp_common's twins agree: every
    /// label and motion set of theirs has one camera; `camera_donor` is the test). A squad
    /// deathmatch loads its squads' types, so a Reloaded squad's tuned member finds its donor among
    /// them; a deathmatch as one of Reloaded's own characters loads the donors its camera needs
    /// (play.rs `load_camera_donors`, #832: the Feral Meancast's, the Lesser Priest's and the Seer
    /// Slave's of `own_types::DEATHMATCH`).
    pub fn player_camera(&self, key: u32, head_height: f32) -> (CameraOffsets, CameraFit) {
        let Some(t) = self.character_types.get(&key) else { return (guessed_camera(head_height), CameraFit::Guess) };
        if let Some(own) = player_camera_of(t) {
            return (own, CameraFit::Own);
        }
        let donor = |same: &dyn Fn(&CharacterType) -> bool| self.character_type_order.iter().copied().find_map(|k| {
            let d = &self.character_types[&k];
            (k != key && (is_deathmatch(d) || d.is_class()) && same(d)).then(|| player_camera_of(d).map(|c| (c, k))).flatten()
        });
        if let Some((c, k)) = donor(&|d| same_character(t, d)) {
            return (c, CameraFit::Character(k));
        }
        if let Some((c, k)) = donor(&|d| same_body(t, d)) {
            return (c, CameraFit::Body(k));
        }
        (guessed_camera(head_height), CameraFit::Guess)
    }

    /// The camera a player on the type `key` gets (`player_camera`), in words for the type dump
    /// (`character_type_report`) and `BF_CAMERA_LOG`: its walk offset and where it came from; a
    /// guess says its rule, the head's height being measured on the body at spawn.
    pub fn camera_fit_words(&self, key: u32) -> String {
        let (c, fit) = self.player_camera(key, 0.0);
        let from = |k: u32, how: &str| {
            let t = &self.character_types[&k];
            format!("{:?}, {how} h_{k:08x} [{}] \"{}\"", c.walk, t.place(), self.type_label(k))
        };
        match fit {
            CameraFit::Own => format!("{:?}, its own", c.walk),
            CameraFit::Character(k) => from(k, "the same character's:"),
            CameraFit::Body(k) => from(k, &format!("the same body's ({}):", self.character_types[&k].motion_archetype)),
            CameraFit::Guess => format!("Reloaded's own guess, {GUESS_BOOM_PER_HEAD} x its head's height (2.9 - 4 m) at {GUESS_ELEVATION} degree"),
        }
    }

    /// Loads the textures of each derived face's source library (`DerivedFace::source_library`,
    /// through `Game::load_textures_for`) when its source isn't loaded yet, so `Game::texture_rgba`
    /// can make every derived face: common's textures come with `Game::load`, but the Feral
    /// Meancast's select picture `feral_meancast.tga` is splash_screen's, which the pending
    /// archives would reach only after about 50 others. The HUD's setup (play_hud.rs) and
    /// `BF_DUMP_FACES` (play.rs) call it before they ask for a derived face.
    pub fn load_derived_face_sources(&mut self, data_dir: &std::path::Path) {
        for face in &DERIVED_FACES {
            self.load_textures_for(data_dir, face.source_library, h(face.source));
        }
    }

    /// Loads the front end's `splash_screen` textures, where the select pictures are, when they
    /// aren't loaded yet (`Game::load_textures_for`), so `Game::texture_rgba` can make Reloaded's own
    /// squad pictures and give the Kingman Posse's (#795): the front end has them, a map's data
    /// hasn't. The test map's squad lists (play_testsquad.rs `SquadPictures`) call it before they
    /// ask for a squad's picture.
    pub fn load_picture_sources(&mut self, data_dir: &std::path::Path) {
        self.load_textures_for(data_dir, "splash_screen", KINGMAN_POSSE_PICTURE);
    }

    /// `add_classes` with the test of a base type's model given (`Game::has_model`: its compound
    /// archetype is loaded), so that the rest can be tried without the data's objects.
    fn add_classes_with(&mut self, has_model: impl Fn(&Game, &CharacterType) -> bool) -> Vec<(String, Result<u32, String>)> {
        let mut out = vec![];
        for own in super::own_types::own_types() {
            let (name, key) = (own.name.clone(), own.key);
            if let Some(t) = self.character_types.get(&key) {
                // (added already; a type of the data with the same name would be in its way)
                let r = if t.is_own() { Ok(key) } else { Err(format!("a type of the data is named {name}")) };
                out.push((name, r));
                continue;
            }
            let base_name = own.base();
            let made = match self.find_character_type(base_name).and_then(|k| self.character_types.get(&k)) {
                None => Err(format!("its base type {base_name} isn't loaded")),
                Some(base) if !has_model(self, base) => Err(format!("its base type {base_name} has no model loaded")),
                Some(base) => Ok(own.make(base)),
            };
            out.push((name, made.map(|t| {
                self.add_character_type(t);
                key
            })));
        }
        out
    }

    /// The classes and the deathmatch types of the loaded data (mp_common's `dm` library and the
    /// squad deathmatch `sdm_*` ones) with the columns of the rule each doesn't satisfy
    /// (`rule_gaps`), one line each, for `character_type_report`: how the 40 shipped types fit the
    /// rule the classes are made by, and that the classes do. An old key's copy of a member type
    /// (own_types.rs `OLD_KEYS`, #843) says so and names the member type it copies.
    pub fn class_report(&self) -> Vec<String> {
        let mut out = vec![];
        for &k in &self.character_type_order {
            let t = &self.character_types[&k];
            let class = class_of(k).filter(|_| t.is_class());
            let deathmatch = is_deathmatch(t);
            if class.is_none() && !deathmatch {
                continue;
            }
            let gaps = rule_gaps(t);
            // (an old key's copy names the member type it copies, #843: own_types.rs `OLD_KEYS`)
            let copy = super::own_types::own_type(k).filter(|o| !o.listed()).map_or(String::new(), |o| {
                let of = super::own_types::own_type(super::own_types::listed_key(k)).map_or("?", |m| m.name.as_str());
                format!(" (old key {}: a copy of {of}, unlisted)", o.name)
            });
            out.push(format!("{} h_{k:08x} [{}] \"{}\"{}{copy}: hp {}, slot {}, damage-multiplier {}, vulnerabilities {}, shield {}, radar-range {}, kill reward {} | rule gaps: {}",
                if class.is_some() { "class" } else if t.library == "dm" { "dm type" } else { "sdm type" }, t.place(), self.type_label(k),
                class.map_or(String::new(), |c| format!(" (from {})", c.base)),
                t.hitpoints, t.footstep_type, t.damage_multiplier, t.vulnerabilities.len(),
                t.shield.as_ref().map_or("none".to_string(), |s| format!("type {}", s.kind)),
                t.skill.as_ref().map_or(0.0, |s| s.radar_range), t.award.amount,
                if gaps.is_empty() { "none".to_string() } else { gaps.join(", ") }));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bf::archive::Archive;
    use crate::bf::bxml::{self, SchemaSet};
    use crate::bf::character::SkillData;
    use crate::bf::character_type::{Award, Shield};
    use crate::bf::personality::{parse_personalities, Personality};

    /// The campaign enemies' camera block: `1.55 10 0` in all seven modes but the snipe's `0.001 0 0`
    /// (the eight bases').
    fn campaign_camera() -> CameraOffsets {
        let c = [1.55, 10.0, 0.0];
        CameraOffsets { walk: c, run: c, dash: c, ready: c, h_e42d50a5: c, dead: c, snipe: [0.001, 0.0, 0.0] }
    }

    /// A campaign enemy of the Kingman kind: 311 hp, vulnerabilities, a reward, the radar's 30 m,
    /// no portrait, the campaign's speeds and camera and a gun with 5 grenades. m03_c's Kingman has
    /// no shield (shield-type 0) and the multiplier 1: the energy shield and the 0.62 multiplier
    /// here are made up for the test, so as to see the rule clear them.
    fn campaign() -> CharacterType {
        CharacterType {
            key: 0xFFDC_629E,
            archive: "m03_c".into(),
            library: "m03_c".into(),
            label: 7,
            mesh: 11,
            motion_set: 12,
            chatter: "edward_kingman_chatter".into(),
            hitpoints: 311.0,
            vulnerabilities: vec![(3, 0.5), (5, 0.8), (11, 0.042)],
            shield: Some(Shield { kind: 1, ..Default::default() }),
            damage_multiplier: 0.62,
            max_stamina: 100.0,
            weapons: vec![0xEAE7_F2E3],
            items: vec![(0xE8C6_7904, 5)],
            speeds: [0.0, 1.40755, 4.532335, 6.2],
            camera: Some(campaign_camera()),
            footstep_type: 0,
            award: Award { amount: 3500.0, to_squad: true, kind: 2, ..Default::default() },
            skill: Some(SkillData { skill_set: 5, max_stamina: 100.0, cost: 3.0, recovery: 1.5, radar_range: 30.0, ..Default::default() }),
            ..Default::default()
        }
    }

    #[test]
    fn the_rule_makes_a_campaign_type_a_class() {
        let base = campaign();
        assert_eq!(rule_gaps(&base), vec!["player flag", "damage-multiplier", "vulnerabilities", "shield", "kill reward", "radar-range", "HUD slot", "hit points", "camera"]);
        let t = KINGMAN.apply(&base);
        assert!(rule_gaps(&t).is_empty(), "{:?}", rule_gaps(&t));
        // the class's own values (its deathmatch type, in "reloaded/dm": #832)
        assert_eq!((t.key, t.archive.as_str(), t.library.as_str(), t.place().as_str()), (h("mp_edward_kingman"), "reloaded", "dm", "reloaded/dm"));
        assert_eq!((t.hitpoints, t.footstep_type, t.skull, t.portrait), (95.0, 1, h("skull_tex.tga"), h("face_kingman.tga")));
        assert!(t.is_class());
        // the rule's columns
        assert_eq!((t.damage_multiplier, t.player_type, t.award.amount), (1.0, true, 0.0));
        assert!(t.vulnerabilities.is_empty() && t.shield.is_none());
        let skill = t.skill.as_ref().expect("a skill block");
        assert_eq!((skill.radar_range, skill.stamina_update), (60.0, true));
        // the skill is the demo's Berserker (#407); the model and the rest are the campaign type's, and the
        // gun is its gun with the demo's second one after it
        assert_eq!((skill.skill_set, skill.cost, skill.recovery, skill.max_stamina), (3, 6.5, 1.2, 100.0));
        assert_eq!((skill.start_sound, skill.end_sound), (0xED74_92F4, 0xE00D_91FA));
        assert_eq!(t.weapons, vec![base.weapons[0], KMAN_AUTO]);
        assert_eq!((t.label, t.mesh, t.motion_set, t.chatter.as_str(), t.speeds), (7, 11, 12, "edward_kingman_chatter", base.speeds));
        // the camera is the class's, the common set for Kingman as for every class: 3.2 m at 1 degree in the live modes, 3.5 dead
        let cam = t.camera.expect("a camera block");
        let live = [3.2, 1.0, 0.0];
        assert_eq!((cam.walk, cam.run, cam.dash, cam.ready, cam.h_e42d50a5), (live, live, live, live, live));
        assert_eq!((cam.dead, cam.snipe), ([3.5, 5.0, 0.0], [0.001, 0.0, 0.0]));
        // the ammo item joins the grenades
        assert_eq!(t.items, vec![(0xE8C6_7904, 5), (HIGH_ROF_AMMO, 120)]);
        // the base is untouched
        assert_eq!((base.hitpoints, base.player_type, base.is_class()), (311.0, false, false));
    }

    /// The game's personalities (common.tgz's ai/personality.xmb, as `Game::load` reads it), if its data is there (BF_DATA_DIR, else
    /// ../Brute Force/data); the test that needs them passes without it. A folder BF_DATA_DIR names must hold them (so a run that means
    /// to test them doesn't pass by skipping).
    fn game_personalities() -> Option<std::collections::HashMap<u32, Personality>> {
        let named = std::env::var_os("BF_DATA_DIR");
        let dir = named.clone().map_or_else(|| std::path::PathBuf::from("../Brute Force/data"), std::path::PathBuf::from);
        let read = || -> Result<std::collections::HashMap<u32, Personality>, String> {
            let ar = Archive::open(&dir.join("common.tgz"), |n: &str| n.ends_with(".xsb") || n == "personality.xmb")?;
            let mut schemas = SchemaSet::default();
            for n in ar.find("", ".xsb") {
                schemas.add(ar.get(&n).ok_or("an empty schema")?).map_err(|e| format!("{n}: {e}"))?;
            }
            Ok(parse_personalities(&bxml::parse(ar.get("personality.xmb").ok_or("no personality.xmb")?, &schemas).map_err(|e| e.to_string())?))
        };
        match named {
            Some(_) => Some(read().expect("the personalities in BF_DATA_DIR's common.tgz")),
            None => read().ok(),
        }
    }

    /// #712: every class made from a campaign enemy's type, which names its freewill personality alone, names the squad's for its
    /// command modes, the sdm types', its base's freewill one kept; one whose base names its own (the V-Squad's marines) keeps them.
    /// With the game's data, the FOLLOW one (and GUARD's and WINGMAN's) answers EVT_TURRET (95) with GOAL_ATTACK_GUARD (14).
    #[test]
    fn every_class_names_a_follow_personality_that_answers_a_turret() {
        let mut enemy = campaign();
        enemy.ai.personalities = [0x1111_1111, 0, 0, 0, 0, 0];
        for class in CLASSES {
            let t = class.apply(&enemy);
            assert_eq!(t.ai.personalities, [0x1111_1111, 0x169B_2725, 0x1633_4A37, 0x155E_52D6, 0xF1F9_FD24, 0x0F69_B8B2], "{}", class.key);
        }
        let mut marine = campaign();
        marine.ai.personalities = [1, 2, 3, 4, 5, 6];
        assert_eq!(GONZALES.apply(&marine).ai.personalities, [1, 2, 3, 4, 5, 6], "its own, kept");
        let Some(personalities) = game_personalities() else { return };
        let mut game = Game::empty(SchemaSet::default());
        game.personalities = personalities;
        for class in CLASSES {
            let t = class.apply(&enemy);
            for (mode, p) in [(1, "FOLLOW"), (3, "GUARD"), (4, "WINGMAN")] {
                let e = game.personality_entry(t.ai.personalities[mode], 95)
                    .unwrap_or_else(|| panic!("{}: its {p} personality h_{:08x} has no EVT_TURRET entry", class.key, t.ai.personalities[mode]));
                assert!(e.priority > 0.0 && e.goals.iter().any(|g| g.0 == 14), "{}: {p}'s EVT_TURRET draws {:?} at {}", class.key, e.goals, e.priority);
            }
            assert!(game.personality_entry(t.ai.personalities[5], 95).is_none(), "{}: Move To's answers no turret, as the four's", class.key);
        }
    }

    #[test]
    fn a_class_with_a_derived_face_or_speeds_of_its_own_says_so() {
        let t = RED_HAND.apply(&campaign());
        assert_eq!((t.portrait, t.speeds, t.footstep_type, t.skull), (h("demo_face_red_hand.tga"), MILITIA_SPEEDS, 3, h("skull_brutus.tga")));
        // (the Saryl-45's Particle Ammo joins the grenades)
        assert_eq!(t.items, vec![(0xE8C6_7904, 5), (PARTICLE_AMMO, 100)]);
        assert!(rule_gaps(&t).is_empty());
        // a class doesn't add its ammo item twice
        let twice = KINGMAN.apply(&KINGMAN.apply(&campaign()));
        assert_eq!(twice.items.iter().filter(|&&(i, _)| i == HIGH_ROF_AMMO).count(), 1);
    }

    #[test]
    fn the_red_hand_the_subversive_kingman_the_terrorist_and_the_mutants_carry_a_skill_of_the_demos_choosing() {
        // the Red Hand and the Subversive: the Orbital Beam (9), cost 55, recovery 2.3, stamina 100 (#407), the rest of the block kept
        for class in [&RED_HAND, &SUBVERSIVE] {
            let t = class.apply(&campaign());
            let skill = t.skill.as_ref().expect("a skill block");
            assert_eq!((skill.skill_set, skill.cost, skill.recovery, skill.max_stamina, t.max_stamina), (9, 55.0, 2.3, 100.0, 100.0), "{}", class.key);
            assert_eq!((skill.radar_range, skill.stamina_update), (60.0, true));
            assert!(class.why.iter().any(|w| w.0 == "skill" && w.1 == Origin::Guess && w.2.contains("demo-own")), "{}", class.key);
        }
        // Edward Kingman: Tex's Berserker (3), the dm Tex's cost 6.5, recovery 1.2, in place of CSKILL_KINGMAN 5
        assert_eq!(KINGMAN.skill, Some(BERSERKER_DEMO));
        assert!(KINGMAN.why.iter().any(|w| w.0 == "skill" && w.1 == Origin::Guess && w.2.contains("demo-own")));
        // the Terrorist: Gunthar Ghent's Cloak (8), the dm Gunthar's cost 6, recovery 1.5, no sounds (#205), the rest of the block kept
        assert_eq!(TERRORIST.skill, Some(CLOAK_DEMO));
        let t = TERRORIST.apply(&campaign());
        let skill = t.skill.as_ref().expect("a skill block");
        assert_eq!((skill.skill_set, skill.cost, skill.recovery, skill.max_stamina, t.max_stamina), (8, 6.0, 1.5, 100.0, 100.0));
        assert_eq!((skill.start_sound, skill.end_sound, skill.radar_range, skill.stamina_update), (0, 0, 60.0, true));
        assert!(TERRORIST.why.iter().any(|w| w.0 == "skill" && w.1 == Origin::Guess && w.2.contains("demo-own")));
        // the Filthy and Ugly Mutants: the corpse eater (16), the m03 Filthy Mutants' cost 3 and recovery 1.5, stamina 100 (#210; the Ugly Mutant's too, 2026-11-09, as he shares the mutants' motion set)
        for class in [&FILTHY, &UGLY] {
            assert_eq!(class.skill, Some(CORPSE_EATER_DEMO), "{}", class.key);
            let t = class.apply(&campaign());
            let skill = t.skill.as_ref().expect("a skill block");
            assert_eq!((skill.skill_set, skill.cost, skill.recovery, skill.max_stamina, t.max_stamina), (16, 3.0, 1.5, 100.0, 100.0), "{}", class.key);
            assert_eq!((skill.start_sound, skill.end_sound, skill.radar_range, skill.stamina_update), (0, 0, 60.0, true), "{}", class.key);
            assert!(class.why.iter().any(|w| w.0 == "skill" && w.1 == Origin::Guess && w.2.contains("demo-own")), "{}", class.key);
        }
        // the Supermutant: its ground pound (17), the demo's cost 6 a second (#212), the campaign type's recovery, max-stamina and sounds kept
        assert_eq!(SUPERMUTANT.skill, Some(GROUND_POUND_DEMO));
        let t = SUPERMUTANT.apply(&campaign());
        let skill = t.skill.as_ref().expect("a skill block");
        assert_eq!((skill.skill_set, skill.cost, skill.recovery, skill.max_stamina, t.max_stamina), (17, 6.0, 1.5, 100.0, 100.0));
        assert!(SUPERMUTANT.why.iter().any(|w| w.0 == "skill" && w.1 == Origin::Guess && w.2.contains("demo-own")));
        // every other class keeps its base's block
        for class in CLASSES.iter().filter(|c| !["mp_red_hand", "mp_subversive_marine", "mp_edward_kingman", "mp_terrorist", "mp_supermutant", "mp_mutant_filthy", "mp_mutant_ugly"].contains(&c.key)) {
            assert_eq!(class.skill, None, "{}", class.key);
        }
        // only Kingman carries a second gun, a second Kman Auto, demo-own
        for class in CLASSES.iter().filter(|c| c.key != "mp_edward_kingman") {
            assert_eq!(class.extra_gun, None, "{}", class.key);
        }
        assert_eq!(KINGMAN.extra_gun.map(|g| g.weapon), Some(KMAN_AUTO));
        assert!(KINGMAN.why.iter().any(|w| w.0 == "second gun" && w.1 == Origin::Guess && w.2.contains("demo-own")));
        // (a class applied twice doesn't double it)
        let twice = KINGMAN.apply(&KINGMAN.apply(&campaign()));
        assert_eq!(twice.weapons, vec![KMAN_AUTO, KMAN_AUTO]);
    }

    #[test]
    fn a_seat_in_a_squad_is_a_member_type_with_that_slot_its_skull_and_its_footsteps() {
        // the Supermutant is at the right of the Mutant Horde (slot 2, his home) and of the Kingman
        // Posse (slot 2): a member type of its own in each squad's library (#832), besides his
        // deathmatch type in "reloaded/dm" under his own key
        let (posse, seat) = (&KINGMAN_POSSE, &KINGMAN_POSSE.members[1]);
        assert_eq!(seat.class.key, "mp_supermutant");
        assert_eq!(posse.type_name(seat), "mp_supermutant@kingman_posse");
        assert_eq!(posse.type_key(seat), h("mp_supermutant@kingman_posse"));
        assert_ne!(posse.type_key(seat), SUPERMUTANT.type_key());
        let base = campaign();
        let at_home = SUPERMUTANT.apply(&base);
        let seated = SUPERMUTANT.apply_seated(&base, posse.type_key(seat), posse.library, seat.slot);
        assert_eq!((at_home.key, at_home.footstep_type, at_home.skull, at_home.place().as_str()), (h("mp_supermutant"), 2, h("skull_flint.tga"), "reloaded/dm"));
        assert_eq!((seated.key, seated.footstep_type, seated.skull, seated.place().as_str()), (h("mp_supermutant@kingman_posse"), 2, h("skull_flint.tga"), "reloaded/kingman_posse"));
        // everything but the seat is the class's: the same hit points, face and rule
        assert_eq!((seated.hitpoints, seated.portrait), (at_home.hitpoints, at_home.portrait));
        assert!(rule_gaps(&seated).is_empty() && rule_gaps(&at_home).is_empty());
        // a seat that is the class's home is a member type of its squad too (#832: the class's own
        // key is its deathmatch type's)
        assert_eq!(MUTANT_HORDE.type_key(&MUTANT_HORDE.members[0]), h("mp_mutant_molotov@mutant_horde"));
        assert_eq!(MUTANT_HORDE.type_key(&MUTANT_HORDE.members[1]), h("mp_supermutant@mutant_horde"));
        assert_eq!(MUTANT_HORDE.type_key(&MUTANT_HORDE.members[3]), h("mp_mutant_filthy@mutant_horde"));
        assert_ne!(MUTANT_HORDE.type_key(&MUTANT_HORDE.members[1]), SUPERMUTANT.type_key());
        // the Ugly Mutant seated at the bottom of the Posse (#667; slot 3, his home's too): a type of its own, Brutus's skull and footsteps
        let ugly = &KINGMAN_POSSE.members[2];
        assert_eq!((KINGMAN_POSSE.type_name(ugly), ugly.slot, UGLY.slot), ("mp_mutant_ugly@kingman_posse".to_string(), 3, 3));
        let there = UGLY.apply_seated(&base, KINGMAN_POSSE.type_key(ugly), "kingman_posse", ugly.slot);
        assert_eq!((there.footstep_type, there.skull, there.portrait, there.hitpoints), (3, h("skull_brutus.tga"), h(MUTANT_UGLY_FACE), 75.0));
        assert!(member_of(h("mp_mutant_filthy@kingman_posse")).is_none());
        // a seat at a slot other than the home one takes that slot's skull and footsteps (no squad does now:
        // the Filthy Mutant, home the left, 4, seated at the bottom as the Posse had him before #667)
        let moved = FILTHY.apply_seated(&base, h("mp_mutant_filthy@kingman_posse"), "kingman_posse", 3);
        assert_eq!((moved.footstep_type, moved.skull, moved.portrait), (3, h("skull_brutus.tga"), h(MUTANT_FILTHY_FACE)));
        assert_eq!(TERRORIST_CELL.type_key(&TERRORIST_CELL.members[1]), h("mp_terrorist@terrorist_cell"));
        assert_eq!(TERRORIST_CELL.type_key(&TERRORIST_CELL.members[3]), h("mp_subversive_marine@terrorist_cell"));
        // the Subversive seated at the left of the Posse is a type of its own, at the slot of his home squad
        let trooper = &KINGMAN_POSSE.members[3];
        assert_eq!(KINGMAN_POSSE.type_name(trooper), "mp_subversive_marine@kingman_posse");
        assert_eq!((trooper.class.key, trooper.slot), ("mp_subversive_marine", SUBVERSIVE.slot));
        assert!(member_of(h("mp_terrorist@kingman_posse")).is_none());
        // and the squad and seat of any of the sixteen types are found by their key
        let (squad, member) = member_of(h("mp_supermutant@kingman_posse")).expect("the Posse's Supermutant");
        assert_eq!((squad.library, member.slot, member.class.key), ("kingman_posse", 2, "mp_supermutant"));
        assert!(class_of(h("mp_supermutant@kingman_posse")).is_some_and(|c| c.key == "mp_supermutant"));
        assert!(member_of(h("mp_tex")).is_none());
        // (a class's deathmatch type is no squad's seat, and is its class's)
        assert!(member_of(SUPERMUTANT.type_key()).is_none());
        assert!(class_of(SUPERMUTANT.type_key()).is_some_and(|c| c.key == "mp_supermutant"));
    }

    #[test]
    fn the_red_hands_face_keeps_the_helmet_and_takes_the_armour_from_the_red_hands_skin() {
        // a column of 32 texels, the library's bottom row first: the picture's rows 31 .. 17 are the body (indexes 0 - 14), 16 .. 0 the helmet
        let texel = |v: u8, a: u8| [v, v, v, a];
        let src: Vec<u8> = (0..32usize).flat_map(|i| texel(if i == 3 { 20 } else if i == 6 { 55 } else if i == 9 { 190 } else { 110 }, if i == 11 { 0 } else { 255 })).collect();
        let out = red_hand_face(&src, 1);
        assert_eq!(out.len(), src.len());
        // the helmet's texels (picture rows 0 - 16, indexes 15 - 31) and every alpha are the face's own
        assert_eq!(out[15 * 4..], src[15 * 4..]);
        assert!((0..32).all(|i| out[i * 4 + 3] == src[i * 4 + 3]));
        // the body's are the Red Hand's: a shadow dark brown, a mid-dark tone red, the mid-tones tan, a highlight light tan
        let at = |i: usize| [out[i * 4], out[i * 4 + 1], out[i * 4 + 2]];
        assert!(at(3)[0] < 90 && at(3)[0] > at(3)[1], "{:?}", at(3));
        assert!(at(6)[0] > at(6)[1] + 40 && at(6)[0] > at(6)[2] + 50, "{:?}", at(6));
        assert!(at(0)[0] > 150 && at(0)[0] > at(0)[2] + 40 && at(0)[1] > 110, "{:?}", at(0));
        assert!(at(9)[0] > 200, "{:?}", at(9));
        // no body texel is grey any more
        assert!((0..15).all(|i| at(i)[0] > at(i)[2]));
        // the Terrorist's own skin under the visor (#402, the demo's own): a 32 x 32 face of mauve texels (74, 52, 57) with a clear texel at
        // (6, 18); the patch (picture rows 17 - 20, columns 3 - 11) stays as it is, the ring round it is half armour, the rest armour
        let skin = [74u8, 52, 57, 255];
        let face: Vec<u8> = (0..32usize * 32).flat_map(|i| if i % 32 == 6 && 31 - i / 32 == 18 { [74, 52, 57, 0] } else { skin }).collect();
        let out = red_hand_face(&face, 32);
        let px = |x: usize, from_top: usize| {
            let i = ((31 - from_top) * 32 + x) * 4;
            [out[i], out[i + 1], out[i + 2], out[i + 3]]
        };
        for x in 3..12 {
            for r in 17..21 {
                if (x, r) != (6, 18) {
                    assert_eq!(px(x, r), skin, "the patch's ({x}, {r}) is the Terrorist's own");
                }
            }
        }
        // (a clear texel stays clear: no skin shows through)
        assert_eq!(px(6, 18)[3], 0);
        // far from the patch the same texel is armour, and the ring round the patch is the mean of the two (to a rounding)
        let armour = px(20, 28);
        assert_ne!(armour[..3], skin[..3]);
        for (x, r) in [(2, 19), (12, 19), (6, 21), (2, 21), (12, 20)] {
            let c = px(x, r);
            assert!((0..3).all(|j| (c[j] as i32 * 2 - (skin[j] as i32 + armour[j] as i32)).abs() <= 2), "the ring's ({x}, {r}): {c:?}");
        }
        assert_eq!(px(0, 24)[..3], armour[..3]);
        // the helmet rows (16 and up) are the Terrorist's own, row 16 included
        assert!([(5, 16), (10, 3)].iter().all(|&(x, r)| px(x, r) == skin));
        // it is named for the demo and made from the Terrorist's face
        assert_eq!(RED_HAND_FACE_SOURCE, "face_terrorist.tga");
        assert_eq!(h(RED_HAND_FACE_SOURCE), 0x0BE4_44B1);
        assert!(RED_HAND.why.iter().any(|w| w.0 == "face" && w.1 == Origin::Guess && w.2.contains("demo's own") && w.2.contains("h_e2aebd26")));
    }

    /// A 32 x 32 face in the layout of the data's mutant face, the picture's bottom row first: 27
    /// columns and 21 rows of opaque art at the picture's top left (columns 0 - 26, rows 11 - 31; the
    /// left part value 60, the right part value 200, grey), a pure-black box at its right edge
    /// (columns 20 - 26, rows 22 - 31) and a single pure-black texel inside the head (5, 19) that the box
    /// doesn't reach, the rest clear.
    fn mutant_source() -> Vec<u8> {
        (0..32usize * 32).flat_map(|i| {
            let (x, y) = (i % 32, i / 32);
            let inside = x < 27 && y >= 11;
            let v = if (20..27).contains(&x) && y >= 22 || (x, y) == (5, 19) { 0 } else if x < 13 { 60 } else { 200 };
            [v, v, v, if inside { 255 } else { 0 }]
        }).collect()
    }

    /// The texel (x, y) of a 32-wide image, bottom row first.
    fn texel(img: &[u8], x: usize, y: usize) -> [u8; 4] {
        let i = (y * 32 + x) * 4;
        [img[i], img[i + 1], img[i + 2], img[i + 3]]
    }

    #[test]
    fn the_mutant_faces_lose_the_black_box_keep_the_black_inside_the_head_and_fit_whole_inside_the_slot() {
        let src = mutant_source();
        // the texture is the data's: no skin, the art in its own colours
        let ugly = mutant_face(&src, 32, None);
        assert_eq!(ugly.len(), src.len());
        // the art is 27 x 21 (the box cleared leaves its bounding box alone: the box is at the art's edge but the head's
        // texels reach column 26 below it), so it is scaled by 24 / 27 to 24 x 18.7: columns 4 - 27, rows 3 - 21 from the top
        // (buffer rows 28 down to 10)
        // the box is clear (its centre, the art's (23, picture row 4), lands at column 24.9, row 7 from the top, buffer row 24)
        assert_eq!(texel(&ugly, 24, 24)[3], 0);
        assert_eq!(texel(&ugly, 25, 24)[3], 0);
        // a black texel the box's flood doesn't reach is the face's own shadow and stays opaque (darker than its neighbours' 60)
        let inner = texel(&ugly, 8, 17);
        assert!(inner[3] > 200 && inner[0] < 55, "{inner:?}");
        // the grey of the art keeps its colours, left dark and right light
        assert_eq!((texel(&ugly, 6, 15)[0], texel(&ugly, 22, 15)[0]), (60, 200));
        // nothing is cut and nothing touches the texture's border: the art stays inside columns 3 - 28 and rows 2 - 23 from the top
        let opaque: Vec<(usize, usize)> = (0..32 * 32).filter(|&i| ugly[i * 4 + 3] > 0).map(|i| (i % 32, 31 - i / 32)).collect();
        assert!(!opaque.is_empty());
        assert!(opaque.iter().all(|&(x, top)| (3..=28).contains(&x) && (2..=23).contains(&top)), "{opaque:?}");
        // and it is centred across the texture and the box's height and width are used: the width is the box's 24 (columns 4 - 27)
        let (lo, hi) = (opaque.iter().map(|p| p.0).min().expect("a texel"), opaque.iter().map(|p| p.0).max().expect("a texel"));
        assert_eq!((lo + hi) as i64 - 31, 0, "{lo} {hi}");
        assert!(hi - lo >= 23);
        // the art is never enlarged: an art smaller than the box keeps its size (the fixture's, cut to 8 x 8)
        let small: Vec<u8> = (0..32usize * 32).flat_map(|i| { let (x, y) = (i % 32, i / 32); [90, 90, 90, if x < 8 && y >= 24 { 255 } else { 0 }] }).collect();
        let fitted = mutant_face(&small, 32, None);
        let n = (0..32 * 32).filter(|&i| fitted[i * 4 + 3] > 128).count();
        assert!((60..=64).contains(&n), "{n}");
    }

    #[test]
    fn a_mutant_face_with_a_skin_takes_the_skins_colours_by_the_faces_own_shading() {
        let src = mutant_source();
        let filthy = mutant_face(&src, 32, Some(&FILTHY_SKIN));
        let molotov = mutant_face(&src, 32, Some(&MOLOTOV_SKIN));
        // the same shading: the dark left half darker than the light right half in both, in the skin's reds and browns
        let (dark_f, light_f) = (texel(&filthy, 6, 15), texel(&filthy, 22, 15));
        let (dark_m, light_m) = (texel(&molotov, 6, 15), texel(&molotov, 22, 15));
        for t in [dark_f, light_f, dark_m, light_m] {
            assert!(t[0] > t[1] && t[1] > t[2] || t[0] > t[2], "{t:?}");
            assert_eq!(t[3], 255);
        }
        assert!(dark_f[0] < light_f[0] && dark_m[0] < light_m[0]);
        // the two skins differ: the Molotov's fur is the lighter and more orange tan, the Filthy's the darker brown
        assert!(light_m[1] > light_f[1] + 30 && dark_m[0] > dark_f[0], "{light_m:?} {light_f:?} {dark_m:?} {dark_f:?}");
        assert_ne!(light_f, light_m);
        // the alpha is the cleared art's, the box clear in both
        assert_eq!((texel(&filthy, 24, 24)[3], texel(&molotov, 24, 24)[3]), (0, 0));
        // each ramp is eight colours from dark to light, the data's quantile means
        for skin in [&FILTHY_SKIN, &MOLOTOV_SKIN] {
            assert!(skin.windows(2).all(|w| w[0][0] <= w[1][0]));
        }
        // the portraits are named for the demo, derived from the data's mutant face, and said to be the demo's own
        assert_eq!(h(MUTANT_FACE_SOURCE), 0xFC5F_519F);
        for d in &DERIVED_FACES[1..4] {
            assert_eq!(d.source, "face_mutant.tga");
            assert!(d.name.starts_with("demo_face_mutant_"));
            assert!(derived_face(h(d.name)).is_some_and(|f| f.name == d.name));
        }
        assert_eq!(derived_face(h("demo_face_red_hand.tga")).map(|f| f.source), Some("face_terrorist.tga"));
        assert!(derived_face(h("face_mutant.tga")).is_none());
        for c in [&MOLOTOV, &FILTHY, &UGLY] {
            assert!(c.why.iter().any(|w| w.0 == "face" && w.1 == Origin::Guess && w.2.contains("demo's own")), "{}", c.key);
            assert!(c.face.is_some_and(|f| derived_face(h(f)).is_some()), "{}", c.key);
        }
        assert!(FILTHY.why.iter().any(|w| w.0 == "face" && w.2.contains("h_1ac02ad3")));
        assert!(MOLOTOV.why.iter().any(|w| w.0 == "face" && w.2.contains("h_fe8edd48")));
        // the Supermutant's face is still the data's own, and the Posse's mutant is the Ugly's (#667)
        assert!(KINGMAN_POSSE.members[2].class.face == Some(MUTANT_UGLY_FACE));
        assert_eq!(SUPERMUTANT.face, Some("face_supermutant.tga"));
    }

    #[test]
    fn a_type_with_no_skill_block_gets_one_for_the_radar() {
        let mut base = campaign();
        base.skill = None;
        let t = TERRORIST.apply(&base);
        assert_eq!(t.skill.as_ref().map(|s| (s.radar_range, s.stamina_update)), Some((60.0, true)));
    }

    #[test]
    fn the_names_are_the_datas_hashes() {
        // the cut roster's unlock flags of default-global-gameflags.xml, three of them written as
        // hashes there (recovered by hashing the archetype names)
        assert_eq!(KINGMAN.type_key(), 0x1B39_DEA1);
        assert_eq!(SUBVERSIVE.type_key(), 0x1F33_0430);
        // the cut faces of common's texture library, and the slots' skulls (the sdm types' h_00c51907)
        assert_eq!(h("face_kingman.tga"), 0x1CC0_787C);
        assert_eq!(h("face_subversive.tga"), 0xF7F1_ACFF);
        assert_eq!(h("face_terrorist.tga"), 0x0BE4_44B1);
        assert_eq!(h("face_supermutant.tga"), 0xF05A_2AFC);
        assert_eq!(h("face_mutant.tga"), 0xFC5F_519F);
        // the sdm_ferg Confed Marine's portrait, the name recovered by hashing
        assert_eq!(h("face_marine.tga"), 0xF675_4BB8);
        assert_eq!(SKULLS, [0xFE6F_A2AF, 0x1834_3E47, 0x19DA_7869, 0x17BD_5B5C]);
        // the item hashes of the ammo boxes (ammo-type 2 and 8)
        assert_eq!((HIGH_ROF_AMMO, BIO_AMMO), (0x0273_5AD0, 0x01C1_965B));
    }

    #[test]
    fn the_classes_are_the_product_owners() {
        // (hit points by the owner's choices, most recently 2026-12-20, the home seats by the rule: the boss at slot 1, but the Mutant
        // Horde's the owner's, #401: the Molotov Mutant at the top, the Supermutant at the right; the V-Squad's four
        // (2026-12-17) keep the marines' 90 hp and the Confed Marine's 80, in their seats' slots)
        let table: Vec<(&str, f32, i64, Option<&str>)> = CLASSES.iter().map(|c| (c.key, c.hitpoints, c.slot, c.face)).collect();
        assert_eq!(table, vec![
            ("mp_edward_kingman", 95.0, 1, Some("face_kingman.tga")),
            ("mp_subversive_marine", 70.0, 4, Some("face_subversive.tga")),
            ("mp_red_hand", 75.0, 3, Some("demo_face_red_hand.tga")),
            ("mp_terrorist", 65.0, 2, Some("face_terrorist.tga")),
            ("mp_supermutant", 95.0, 2, Some("face_supermutant.tga")),
            ("mp_mutant_molotov", 65.0, 1, Some("demo_face_mutant_molotov.tga")),
            ("mp_mutant_ugly", 75.0, 3, Some("demo_face_mutant_ugly.tga")),
            ("mp_mutant_filthy", 70.0, 4, Some("demo_face_mutant_filthy.tga")),
            ("mp_vsquad_marine", 80.0, 1, Some("face_marine.tga")),
            ("mp_sgt_gonzales", 90.0, 2, None),
            ("mp_corporal_stout", 90.0, 3, None),
            ("mp_private_cogburn", 90.0, 4, None),
        ]);
        // every class tells where its values came from; its home slots are taken once in each home squad
        for library in ["terrorist_cell", "mutant_horde", "v_squad"] {
            let mut slots: Vec<i64> = CLASSES.iter().filter(|c| c.library == library).map(|c| c.slot).collect();
            slots.sort();
            assert_eq!(slots, vec![1, 2, 3, 4], "{library}");
        }
        let mut keys: Vec<u32> = CLASSES.iter().map(|c| c.type_key()).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), CLASSES.len());
        for c in CLASSES {
            assert!(c.why.iter().any(|w| w.0 == "hitpoints") && c.why.iter().any(|w| w.0 == "face"), "{}", c.key);
            assert!(c.why.iter().all(|w| w.0 != "slot"), "{}: the slot's reason is the seat's", c.key);
            assert!(c.base.contains('@'), "{}", c.key);
            assert!(class_of(c.type_key()).is_some_and(|k| k.key == c.key));
        }
        assert!(class_of(h("mp_tex")).is_none());
        // most hit points are sdm tiers; the owner's three 65 hp choices are inside the band
        assert!(CLASSES.iter().all(|c| (HITPOINT_BAND.0..=HITPOINT_BAND.1).contains(&c.hitpoints)));
    }

    #[test]
    fn the_squads_are_the_product_owners_rosters_and_seats() {
        let roster = |s: &Squad| s.members.iter().map(|m| (m.class.key, m.slot, m.class.hitpoints)).collect::<Vec<_>>();
        assert_eq!(roster(&TERRORIST_CELL), vec![("mp_edward_kingman", 1, 95.0), ("mp_terrorist", 2, 65.0), ("mp_red_hand", 3, 75.0), ("mp_subversive_marine", 4, 70.0)]);
        // the Posse's picture: Kingman top, the Supermutant right, the haired Ugly Mutant bottom (#667), the Subversive left
        assert_eq!(roster(&KINGMAN_POSSE), vec![("mp_edward_kingman", 1, 95.0), ("mp_supermutant", 2, 95.0), ("mp_mutant_ugly", 3, 75.0), ("mp_subversive_marine", 4, 70.0)]);
        // the Horde's ring (#401, the owner's): the Molotov Mutant top, the Supermutant right, the Ugly bottom, the Filthy left
        assert_eq!(roster(&MUTANT_HORDE), vec![("mp_mutant_molotov", 1, 65.0), ("mp_supermutant", 2, 95.0), ("mp_mutant_ugly", 3, 75.0), ("mp_mutant_filthy", 4, 70.0)]);
        assert_eq!(MUTANT_HORDE.members.map(|m| m.origin), [Origin::Guess, Origin::Guess, Origin::Rule, Origin::Rule]);
        // the V-Squad: the campaign's three marines at their own HUD slots (Gonzales 2, Stout 3, Cogburn 4), the
        // Ferguson Platoon's Confed Marine at Tex's place (1), the one slot free
        assert_eq!(roster(&V_SQUAD), vec![("mp_vsquad_marine", 1, 80.0), ("mp_sgt_gonzales", 2, 90.0), ("mp_corporal_stout", 3, 90.0), ("mp_private_cogburn", 4, 90.0)]);
        assert_eq!(V_SQUAD.members.map(|m| m.origin), [Origin::Guess, Origin::Real, Origin::Real, Origin::Real]);
        // the squad menu's order, the names, the data's string for the Posse's, the libraries and the aliases
        assert_eq!(SQUADS.map(|s| s.name), ["Terrorist Cell", "Kingman Posse", "Mutant Horde", "V-Squad"]);
        assert_eq!(SQUADS.map(|s| s.name_id), [None, Some(0x0F3A_D7A9), None, None]);
        assert_eq!(SQUADS.map(|s| s.library), ["terrorist_cell", "kingman_posse", "mutant_horde", "v_squad"]);
        assert!(TERRORIST_CELL.aliases.contains(&"kingman") && TERRORIST_CELL.aliases.contains(&"kingman's squad"));
        assert!(TERRORIST_CELL.aliases.contains(&"terrorist cell") && TERRORIST_CELL.aliases.contains(&"cell"));
        assert!(KINGMAN_POSSE.aliases.contains(&"posse") && KINGMAN_POSSE.aliases.contains(&"kingman posse"));
        assert!(MUTANT_HORDE.aliases.contains(&"monsters"));
        assert!(V_SQUAD.aliases.contains(&"vsquad") && V_SQUAD.aliases.contains(&"v squad"));
        for s in SQUADS {
            // each squad has the four slots once, and every seat says why
            let mut slots: Vec<i64> = s.members.iter().map(|m| m.slot).collect();
            slots.sort();
            assert_eq!(slots, vec![1, 2, 3, 4], "{}", s.name);
            assert!(s.members.iter().all(|m| !m.why.is_empty()), "{}", s.name);
        }
        // a class's home seat: its slot (its deathmatch type's) in its home squad, `Class::library`
        for c in CLASSES {
            let home = SQUADS.iter().find(|s| s.library == c.library).expect("a home squad");
            assert!(home.members.iter().any(|m| m.class.key == c.key && m.slot == c.slot), "{} at home", c.key);
        }
        // sixteen types, one for each seat, with keys of their own
        let mut keys: Vec<u32> = SQUADS.iter().flat_map(|s| s.members.iter().map(|m| s.type_key(m))).collect();
        assert_eq!(keys.len(), 16);
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), 16);
        // the Posse's Kingman at the top follows the real squads' rule (the data has no seats for it), the rest are demo-own
        assert_eq!(KINGMAN_POSSE.members.map(|m| m.origin), [Origin::Rule, Origin::Guess, Origin::Guess, Origin::Guess]);
        assert!(KINGMAN_POSSE.members[0].why.contains("boss-at-slot-1") && KINGMAN_POSSE.members[0].why.contains("no seats"));
        assert!(KINGMAN_POSSE.members[2].why.contains("mutant1.tga") && KINGMAN_POSSE.members[2].why.contains("Ugly") && KINGMAN_POSSE.members[2].why.contains("h_0544f25a"));
    }

    #[test]
    fn every_class_has_the_common_sdm_camera() {
        // the common set: 3.2 m at 1 degree alive, 3.5 dead, snipe 0.001, the five live modes one value (as on all 40
        // deathmatch types), inside the bands of the 40
        let c = CAMERA_COMMON;
        assert_eq!((c.walk, c.dead, c.snipe), ([3.2, 1.0, 0.0], [3.5, 5.0, 0.0], [0.001, 0.0, 0.0]));
        assert!([c.run, c.dash, c.ready, c.h_e42d50a5].iter().all(|m| *m == c.walk));
        assert!((CAMERA_BOOM_BAND.0..=CAMERA_BOOM_BAND.1).contains(&c.walk[0]) && (CAMERA_DEAD_BAND.0..=CAMERA_DEAD_BAND.1).contains(&c.dead[0]));
        // by class: all twelve the common set, by the rule (the bosses too, the product owner's choice over the Hunter Lord's
        // 4 m at 5), each saying so in its why; the V-Squad's Confed Marine's is its sdm_ferg base type's own block, the
        // same set, so real
        let table: Vec<(&str, f32, Origin)> = CLASSES.iter().map(|c| (c.key, c.camera.walk[0], c.why.iter().find(|w| w.0 == "camera").expect("a camera reason").1)).collect();
        assert_eq!(table, vec![
            ("mp_edward_kingman", 3.2, Origin::Rule),
            ("mp_subversive_marine", 3.2, Origin::Rule),
            ("mp_red_hand", 3.2, Origin::Rule),
            ("mp_terrorist", 3.2, Origin::Rule),
            ("mp_supermutant", 3.2, Origin::Rule),
            ("mp_mutant_molotov", 3.2, Origin::Rule),
            ("mp_mutant_ugly", 3.2, Origin::Rule),
            ("mp_mutant_filthy", 3.2, Origin::Rule),
            ("mp_vsquad_marine", 3.2, Origin::Real),
            ("mp_sgt_gonzales", 3.2, Origin::Rule),
            ("mp_corporal_stout", 3.2, Origin::Rule),
            ("mp_private_cogburn", 3.2, Origin::Rule),
        ]);
        assert!(CLASSES.iter().all(|k| k.camera.walk == c.walk && k.camera.dead == c.dead && k.camera.snipe == c.snipe));
        // the bosses' reason names the block they weren't given, the militia terrorists' the Militia they copy
        assert!(KINGMAN.why.iter().any(|w| w.0 == "camera" && w.2.contains("chose it over the sdm Hunter Lord")));
        assert!(SUPERMUTANT.why.iter().any(|w| w.0 == "camera" && w.2.contains("chose it over the sdm Hunter Lord")));
        assert!(TERRORIST.why.iter().any(|w| w.0 == "camera" && w.2.contains("Militia h_1563301d")));
        // a class made from a campaign type takes its camera, whatever the base's was, in every seat
        let base = campaign();
        for c in CLASSES {
            assert_eq!(c.apply(&base).camera.map(|k| k.walk), Some(c.camera.walk), "{}", c.key);
            assert_eq!(c.apply_seated(&base, h("seated"), "kingman_posse", 2).camera.map(|k| k.dead), Some(c.camera.dead), "{}", c.key);
        }
    }

    #[test]
    fn a_squad_deathmatch_type_fits_the_rule() {
        // the sdm Militia (Ferguson Platoon, Tex's place): 80 hp, the player flag, slot 1, no
        // factors, radar 60, kill reward 0, Tex's speeds
        let militia = CharacterType {
            hitpoints: 80.0,
            damage_multiplier: 1.0,
            player_type: true,
            footstep_type: 1,
            skull: h("skull_tex.tga"),
            portrait: 0x0B2E_FE60,
            max_stamina: 100.0,
            speeds: MILITIA_SPEEDS,
            camera: Some(CAMERA_COMMON),
            skill: Some(SkillData { skill_set: 6, max_stamina: 100.0, cost: 20.0, recovery: 1.0, radar_range: 60.0, stamina_update: true, ..Default::default() }),
            ..Default::default()
        };
        assert!(rule_gaps(&militia).is_empty());
        // a Shrike Hound's species: 1.8, factors and 180 m radar (the radar is above the rule's 60: no gap)
        let hound = CharacterType { damage_multiplier: 1.8, vulnerabilities: vec![(4, 0.1)], skill: Some(SkillData { radar_range: 180.0, ..Default::default() }), ..militia.clone() };
        assert_eq!(rule_gaps(&hound), vec!["damage-multiplier", "vulnerabilities"]);
        // a slot out of 1 - 4 and a skull that isn't the slot's
        assert!(rule_gaps(&CharacterType { footstep_type: 0, ..militia.clone() }).contains(&"HUD slot"));
        assert!(rule_gaps(&CharacterType { skull: h("skull_hawk.tga"), ..militia.clone() }).contains(&"skull"));
        // a camera under the sdm types' 2.9 m, or none, or a dead camera outside theirs
        assert_eq!(rule_gaps(&CharacterType { camera: Some(campaign_camera()), ..militia.clone() }), vec!["camera"]);
        assert_eq!(rule_gaps(&CharacterType { camera: None, ..militia.clone() }), vec!["camera"]);
        assert_eq!(rule_gaps(&CharacterType { camera: Some(CameraOffsets { dead: [1.55, 10.0, 0.0], ..CAMERA_COMMON }), ..militia }), vec!["camera"]);
    }

    #[test]
    fn the_report_says_where_each_value_came_from() {
        let t = KINGMAN.apply(&campaign());
        let cell = TERRORIST_CELL.members[0];
        let lines = KINGMAN.report(&t, Some((cell.origin, cell.why)));
        assert!(lines[0].starts_with("hp 95, slot 1, face h_1cc0787c, skull h_fe6fa2af, skill-set 3 cost 6.5 recovery 1.2"), "{}", lines[0]);
        assert!(lines[0].contains("radar-range 60") && lines[0].contains("damage-multiplier 1") && lines[0].contains("kill reward 0"), "{}", lines[0]);
        assert!(lines.iter().any(|l| l.starts_with("    hitpoints: rule (")));
        assert!(lines.iter().any(|l| l.starts_with("    slot: rule (the boss at the top")));
        assert!(lines.iter().any(|l| l.starts_with("    face: real (")));
        assert!(lines.iter().any(|l| l.starts_with("    speeds: guess (")));
        assert!(lines.iter().any(|l| l.starts_with("    radar-range: rule (")));
        // (one line a value of the class's, one for the seat, one for each column of the rule)
        assert_eq!(lines.len(), 1 + KINGMAN.why.len() + 1 + RULE.len());
        // a class with no seat reports none of the seat's
        assert_eq!(KINGMAN.report(&t, None).len(), 1 + KINGMAN.why.len() + RULE.len());
        // the Posse's seat for the Subversive is a guess, and says so
        let posse = KINGMAN_POSSE.members[3];
        let lines = SUBVERSIVE.report(&SUBVERSIVE.apply_seated(&campaign(), KINGMAN_POSSE.type_key(&posse), "kingman_posse", 4), Some((posse.origin, posse.why)));
        assert!(lines.iter().any(|l| l.starts_with("    slot: guess (the left, Hawk's place")), "{lines:?}");
    }

    /// The Feral Meancast's derived portrait: a 32 x 32 texel cut of the select picture's head,
    /// fitted into the portraits' 24 x 24 box as the mutants' faces are (#401), and the data's
    /// Feral Meancast types take it, only where their portrait is none.
    #[test]
    fn the_feral_meancast_face_is_the_select_pictures_head_and_its_types_take_it() {
        // a 128 x 128 source where each texel holds its column, its picture row from the top and a
        // fixed blue: the cut is at columns 42 - 73, picture rows 3 - 34, bottom row first
        let mut source = vec![0u8; 128 * 128 * 4];
        for r in 0..128 {
            let y = 127 - r; // (texel row: the picture's bottom row first)
            for x in 0..128 {
                let i = (y * 128 + x) * 4;
                source[i..i + 4].copy_from_slice(&[x as u8, r as u8, 200, 255]);
            }
        }
        // the cut as the function cuts it, built directly, then fitted as the mutants' are
        let mut cut = vec![[0u8; 4]; 32 * 32];
        for y in 0..32 {
            for x in 0..32 {
                cut[y * 32 + x] = [42 + x as u8, 3 + 31 - y as u8, 200, 255];
            }
        }
        let face = feral_meancast_face(&source, 128);
        assert_eq!(face, fit_face(&cut, 32, 32));
        assert_eq!(face.len(), 32 * 32 * 4);
        // the art fills the 24 x 24 box, columns 4 - 27 and picture rows 3 - 26 from the top, and
        // nothing touches the texture's border
        let (mut x_lo, mut x_hi, mut y_lo, mut y_hi) = (usize::MAX, 0, usize::MAX, 0);
        for y in 0..32 {
            for x in 0..32 {
                if face[(y * 32 + x) * 4 + 3] > 0 {
                    (x_lo, x_hi) = (x_lo.min(x), x_hi.max(x));
                    (y_lo, y_hi) = (y_lo.min(31 - y), y_hi.max(31 - y));
                }
            }
        }
        assert_eq!((x_lo, x_hi, y_lo, y_hi), (4, 27, 3, 26));
        // (a source smaller than the cut leaves clear texels; so does none at all)
        assert_eq!(feral_meancast_face(&[255u8; 16 * 4], 4), vec![0u8; 32 * 32 * 4]);
        assert_eq!(feral_meancast_face(&[], 0), vec![0u8; 32 * 32 * 4]);
        // the entry: named for Reloaded's own, cut from the select picture's library, 32 x 32 texels
        assert_eq!((FERAL_MEANCAST_FACE_SOURCE, h(FERAL_MEANCAST_FACE_SOURCE)), ("feral_meancast.tga", 0x10B1_E538));
        assert_eq!(DERIVED_FACES.len(), 7);
        let d = derived_face(h(FERAL_MEANCAST_FACE)).expect("a derived face");
        assert_eq!((d.source, d.source_library, d.size), (FERAL_MEANCAST_FACE_SOURCE, "splash_screen", 32));
        assert!(FERAL_MEANCAST_FACE.starts_with("demo_face_feral_meancast"));
        assert!(DERIVED_FACES.iter().all(|f| f.size == 32));
        assert!(DERIVED_FACES[..4].iter().all(|f| f.source_library == "common"));
        assert!(DERIVED_FACES[4..].iter().all(|f| f.source_library == "splash_screen"));
        // the data's Feral Meancast types ("Feral Meancast" h_ff097f21) take the face where they
        // have none; a type of another label, and one with a portrait of its own, keep theirs
        assert_eq!(FERAL_MEANCAST_LABEL, 0xFF09_7F21);
        let mut game = game_with_kingman();
        let mut fm = campaign();
        fm.key = 0x19D5_69C9;
        fm.label = FERAL_MEANCAST_LABEL;
        fm.portrait = 0;
        fm.skull = 0;
        game.add_character_type(fm);
        let mut owned = campaign();
        owned.key = 0x1234_5678;
        owned.label = FERAL_MEANCAST_LABEL;
        owned.portrait = 0x1111_2222;
        game.add_character_type(owned);
        assert_eq!(game.feral_meancast_portraits(), 1);
        let t = game.character_type(0x19D5_69C9).expect("the Feral Meancast");
        assert_eq!((t.portrait, t.skull), (h(FERAL_MEANCAST_FACE), 0));
        assert_eq!(game.character_type(0x1234_5678).unwrap().portrait, 0x1111_2222, "its own portrait kept");
        assert_eq!(game.character_type(0xFFDC_629E).unwrap().portrait, 0, "another label keeps its none");
        assert_eq!(game.feral_meancast_portraits(), 0, "a second call gives nothing more");
    }

    /// The Feral Outcast Pack's Feral Meancast is Reloaded's own tuned copy of e06's type: 75 hp,
    /// McTavish's Tracking skill (12, cost 10, recovery 1.1, max-stamina 100, the stamina update
    /// on), in the archive `reloaded` and the pack's library (not a class, not in the NPC menu's
    /// type list), its portrait Reloaded's own derived face; the data's type stays 37 hp with no
    /// skill, and a second add_classes adds nothing.
    #[test]
    fn the_pack_feral_meancast_is_e06_with_75_hp_and_mctavishs_tracking() {
        let mut game = Game::empty(crate::bf::bxml::SchemaSet::default());
        game.strings.insert(FERAL_MEANCAST_LABEL, "Feral Meancast".into());
        let mut fm = campaign();
        fm.key = 0x19D5_69C9;
        fm.archive = "e06".into();
        fm.library = "e06".into();
        fm.label = FERAL_MEANCAST_LABEL;
        fm.hitpoints = 37.0;
        fm.portrait = 0;
        fm.skull = 0;
        fm.player_type = false;
        fm.skill = Some(SkillData { skill_set: 0, max_stamina: 100.0, radar_range: 30.0, ..Default::default() });
        game.add_character_type(fm);
        // (the pack's member is its member type, the tuned key (#832: `<name>@<library>`), loaded
        // from e06's archive)
        let member = RELOADED_SQUADS[8].members()[2];
        assert_eq!((member.kind, member.source, member.name), (MemberKind::Key(h(FERAL_MEANCAST_PACK_KEY)), "feral meancast@e06", "Feral Meancast"));
        assert_eq!(game.member_type(&member), None, "not added before add_classes");
        // (only the tuned types are added, the pack's and the deathmatch one; the data's e06 type keeps
        // its values)
        let made = game.add_classes_with(|_, _| true);
        assert_eq!(game.member_type(&member), Some(h(FERAL_MEANCAST_PACK_KEY)));
        assert_eq!(game.find_character_type("feral meancast@e06"), Some(0x19D5_69C9));
        let t = game.character_type(h(FERAL_MEANCAST_PACK_KEY)).expect("the tuned type");
        assert_eq!((t.key, t.archive.as_str(), t.library.as_str(), t.place().as_str()), (h(FERAL_MEANCAST_PACK_KEY), "reloaded", "feral_outcast_pack", "reloaded/feral_outcast_pack"));
        assert_eq!((t.is_class(), t.is_tuned()), (false, true));
        assert_eq!((t.hitpoints, t.portrait, t.player_type), (75.0, 0, false));
        let s = t.skill.as_ref().expect("its skill block");
        assert_eq!((s.skill_set, s.cost, s.recovery, s.max_stamina, t.max_stamina), (12, 10.0, 1.1, 100.0, 100.0));
        assert_eq!((s.stamina_update, s.radar_range, s.start_sound, s.end_sound), (true, 30.0, 0, 0));
        let base = game.character_type(0x19D5_69C9).unwrap();
        assert_eq!((base.hitpoints, base.skill.as_ref().map(|s| (s.skill_set, s.stamina_update))), (37.0, Some((0, false))));
        // (the derived face is given to the three types at load: the data's, the pack's and the
        // deathmatch one)
        assert_eq!(game.feral_meancast_portraits(), 3);
        assert_eq!(game.character_type(h(FERAL_MEANCAST_PACK_KEY)).unwrap().portrait, h(FERAL_MEANCAST_FACE));
        // (a second add_classes makes no duplicate)
        let order = game.character_type_order.clone();
        game.add_classes_with(|_, _| true);
        assert_eq!(game.character_type_order, order);
        assert_eq!(made.iter().filter(|r| r.1.is_ok()).map(|r| r.0.as_str()).collect::<Vec<_>>(), ["mp_feral_meancast", FERAL_MEANCAST_PACK_KEY], "no class's base is loaded, only the tuned types are made");
    }

    /// The Seer Zealots' Lesser Priest and Seer Slave are Reloaded's own tuned copies of m02_a's
    /// types: the Seer Priest's Phase skill (CSKILL_PHASE 10, cost 16, recovery 1.07, max-stamina
    /// 100, the stamina update on, no sounds), Reloaded's own portraits cut from their cut select
    /// pictures and the product owner's hit points (70 and 65, the campaign's 47 and 23), the rest
    /// of the base types kept (radar range and the other skill fields); the data's types keep
    /// skill-set 0, no portrait and their hit points, and a second add_classes adds nothing. Each is its seat's member type under its tuning's key (#832, own_types.rs
    /// `member_type_name`: "lesser priest@seer_zealots"), with the seat's slot and its skull, as the
    /// game's squad deathmatch types have theirs (the Lesser Priest at the right, Flint's place,
    /// slot 2; the Seer Slave at the left, Hawk's, slot 4; the data's types have no skull).
    #[test]
    fn the_seer_zealots_lesser_priest_and_seer_slave_carry_the_phase_and_their_own_faces() {
        let m02 = |key: u32, label: u32, hp: f32| CharacterType {
            key, archive: "m02_a".into(), library: "m02_a".into(), label, hitpoints: hp, portrait: 0, skull: 0, player_type: false,
            skill: Some(SkillData { skill_set: 0, max_stamina: 100.0, radar_range: 30.0, ..Default::default() }), ..campaign()
        };
        let mut game = Game::empty(crate::bf::bxml::SchemaSet::default());
        game.add_character_type(m02(0xE95D_12FF, 0x1111_0001, 47.0));
        game.add_character_type(m02(0xEC92_9D4C, 0x1111_0002, 23.0));
        game.strings.insert(0x1111_0001, "Lesser Priest".into());
        game.strings.insert(0x1111_0002, "Seer Slave".into());
        // (the squad's members: the two sdm_seers types, then the two tuned copies)
        let zealots = RELOADED_SQUADS[12].members();
        assert_eq!(zealots.map(|m| m.name), ["Seer Priest", "Lesser Priest", "Seer Follower", "Seer Slave"]);
        assert_eq!((zealots[1].kind, zealots[1].source), (MemberKind::Key(h(LESSER_PRIEST_ZEALOT_KEY)), "lesser priest@m02_a"));
        assert_eq!((zealots[3].kind, zealots[3].source), (MemberKind::Key(h(SEER_SLAVE_ZEALOT_KEY)), "seer slave@m02_a"));
        assert_eq!((zealots[1].picture, zealots[3].picture), (h(LESSER_PRIEST_FACE_SOURCE), h(SEER_SLAVE_FACE_SOURCE)));
        assert_eq!((game.member_type(&zealots[1]), game.member_type(&zealots[3])), (None, None), "not added before add_classes");
        // (the data's types are untouched; the tuned copies take the Phase and the faces)
        game.add_classes_with(|_, _| true);
        assert_eq!((game.member_type(&zealots[1]), game.member_type(&zealots[3])), (Some(h(LESSER_PRIEST_ZEALOT_KEY)), Some(h(SEER_SLAVE_ZEALOT_KEY))));
        for (key, label, (hp, data_hp), face, base_key, slot) in [
            (LESSER_PRIEST_ZEALOT_KEY, "Lesser Priest", (70.0, 47.0), LESSER_PRIEST_FACE, 0xE95D_12FF, 2),
            (SEER_SLAVE_ZEALOT_KEY, "Seer Slave", (65.0, 23.0), SEER_SLAVE_FACE, 0xEC92_9D4C, 4),
        ] {
            let t = game.character_type(h(key)).unwrap_or_else(|| panic!("{key}"));
            assert_eq!((t.key, t.archive.as_str(), t.library.as_str(), t.place().as_str()), (h(key), "reloaded", "seer_zealots", "reloaded/seer_zealots"), "{key}");
            assert_eq!(game.strings.get(&t.label).map(String::as_str), Some(label), "{key}: its name kept");
            assert_eq!((t.is_class(), t.is_tuned()), (false, true), "{key}");
            assert_eq!((t.hitpoints, t.portrait, t.player_type), (hp, h(face), false), "{key}");
            assert_eq!((t.footstep_type, t.skull), (slot, SKULLS[slot as usize - 1]), "{key}: its seat's slot and skull");
            let s = t.skill.as_ref().expect("its skill block");
            assert_eq!((s.skill_set, s.cost, s.recovery, s.max_stamina, t.max_stamina), (10, 16.0, 1.07, 100.0, 100.0), "{key}");
            assert_eq!((s.stamina_update, s.radar_range, s.start_sound, s.end_sound), (true, 30.0, 0, 0), "{key}");
            let base = game.character_type(base_key).unwrap();
            assert_eq!((base.hitpoints, base.portrait, base.skill.as_ref().map(|s| (s.skill_set, s.stamina_update))), (data_hp, 0, Some((0, false))), "{key}: the data's own kept");
            assert!((HITPOINT_BAND.0..=HITPOINT_BAND.1).contains(&t.hitpoints), "{key}: inside the deathmatch band");
        }
        assert_eq!(PHASE_SEER, SkillOverride { skill_set: 10, cost: 16.0, recovery: 1.07, max_stamina: 100.0, sounds: Some((0, 0)) });
        // (a second add_classes makes no duplicate)
        let order = game.character_type_order.clone();
        game.add_classes_with(|_, _| true);
        assert_eq!(game.character_type_order, order);
    }

    /// The Lesser Priest's and the Seer Slave's portraits are Reloaded's own: 32 x 32 texels cut
    /// from the heads of their cut select pictures (`lesserpriest.tga`, `slave.tga`), enlarged into
    /// the portraits' 24 x 24 box (their heads are 12 x 17 and 12 x 21 texels of 128), each named
    /// for Reloaded's own and registered in splash_screen's library.
    #[test]
    fn the_seer_zealots_faces_are_cut_from_the_cut_select_pictures_heads() {
        // (128 x 128 sources with opaque texels only in the box of columns `x` and picture rows `y`,
        // from the top, in library order)
        let source = |y: std::ops::RangeInclusive<usize>, x: std::ops::RangeInclusive<usize>| {
            let mut src = vec![0u8; 128 * 128 * 4];
            for r in y {
                for c in x.clone() {
                    let i = ((127 - r) * 128 + c) * 4;
                    src[i..i + 4].copy_from_slice(&[c as u8, r as u8, 200, 255]);
                }
            }
            src
        };
        let bbox = |face: &[u8]| {
            let (mut x_lo, mut x_hi, mut y_lo, mut y_hi) = (usize::MAX, 0, usize::MAX, 0);
            for y in 0..32 {
                for x in 0..32 {
                    if face[(y * 32 + x) * 4 + 3] > 0 {
                        (x_lo, x_hi) = (x_lo.min(x), x_hi.max(x));
                        (y_lo, y_hi) = (y_lo.min(31 - y), y_hi.max(31 - y));
                    }
                }
            }
            (x_lo, x_hi, y_lo, y_hi)
        };
        // (the Lesser Priest: the head 12 x 17, scaled by 24 / 17 = 1.41 to 17 x 24, centred: its
        // solid art fills the 24 rows of the box and the fit's fade adds a row or two outside)
        let lp = lesser_priest_face(&source(8..=24, 57..=68), 128);
        assert_eq!(lp.len(), 32 * 32 * 4);
        let (x_lo, x_hi, y_lo, y_hi) = bbox(&lp);
        assert!(y_lo <= 3 && y_hi >= 26 && y_lo >= 1 && y_hi <= 28, "fills the 24 rows of the box: {y_lo} - {y_hi}");
        assert!((17..=20).contains(&(x_hi - x_lo + 1)) && x_lo >= 4 && x_hi <= 27, "17 wide and centred: {x_lo} - {x_hi}");
        assert!(!lp.chunks_exact(4).any(|p| p[3] > 0 && p[0] == 0 && p[1] == 0), "only the crop's texels");
        // (the Seer Slave: head and neck 12 x 21, scaled by 24 / 21 = 1.14 to 14 x 24, centred)
        let slave = seer_slave_face(&source(8..=28, 57..=68), 128);
        assert_eq!(slave.len(), 32 * 32 * 4);
        let (x_lo, x_hi, y_lo, y_hi) = bbox(&slave);
        assert!(y_lo <= 3 && y_hi >= 26 && y_lo >= 1 && y_hi <= 28, "fills the 24 rows of the box: {y_lo} - {y_hi}");
        assert!((13..=16).contains(&(x_hi - x_lo + 1)) && x_lo >= 7 && x_hi <= 24, "14 wide and centred: {x_lo} - {x_hi}");
        // (nothing outside the crop is cut: the crops' picture rows are 5 - 24 and 5 - 28, columns 51 - 76)
        assert_eq!(lesser_priest_face(&source(0..=4, 57..=68), 128), vec![0u8; 32 * 32 * 4]);
        assert_eq!(lesser_priest_face(&source(25..=30, 57..=68), 128), vec![0u8; 32 * 32 * 4]);
        assert_eq!(seer_slave_face(&source(29..=30, 57..=68), 128), vec![0u8; 32 * 32 * 4]);
        assert_eq!(seer_slave_face(&source(8..=24, 40..=50), 128), vec![0u8; 32 * 32 * 4]);
        // (smaller sources and none at all are clear)
        assert_eq!(lesser_priest_face(&[], 0), vec![0u8; 32 * 32 * 4]);
        assert_eq!(seer_slave_face(&[255u8; 8 * 4], 4), vec![0u8; 32 * 32 * 4]);
        // (the entries)
        assert_eq!((LESSER_PRIEST_FACE_SOURCE, h(LESSER_PRIEST_FACE_SOURCE)), ("lesserpriest.tga", 0xE155_5C19));
        assert_eq!((SEER_SLAVE_FACE_SOURCE, h(SEER_SLAVE_FACE_SOURCE)), ("slave.tga", 0xE848_500E));
        for (name, source) in [(LESSER_PRIEST_FACE, LESSER_PRIEST_FACE_SOURCE), (SEER_SLAVE_FACE, SEER_SLAVE_FACE_SOURCE)] {
            let d = derived_face(h(name)).unwrap_or_else(|| panic!("{name}"));
            assert_eq!((d.source, d.source_library, d.size), (source, "splash_screen", 32));
            assert!(name.starts_with("demo_face_") && name.ends_with(".tga"));
        }
    }

    /// A data-less game holding the campaign Kingman as m03_c defines it (label string 7 "Edward
    /// Kingman").
    fn game_with_kingman() -> Game {
        let mut game = Game::empty(crate::bf::bxml::SchemaSet::default());
        game.strings.insert(7, "Edward Kingman".into());
        game.add_character_type(campaign());
        game
    }

    #[test]
    fn the_classes_whose_bases_are_loaded_are_added_once_after_the_data() {
        let mut game = game_with_kingman();
        let made = game.add_classes_with(|_, _| true);
        // every type of Reloaded's own (#832): the fourteen deathmatch characters, then four member
        // types to each squad, then the old keys' copies (#843)
        assert_eq!(made.len(), crate::bf::own_types::own_types().len());
        // only Kingman's base is loaded: his deathmatch type and his seats in the Terrorist Cell and
        // the Posse are made, the rest say so
        let ok: Vec<&str> = made.iter().filter(|r| r.1.is_ok()).map(|r| r.0.as_str()).collect();
        assert_eq!(ok, vec!["mp_edward_kingman", "mp_edward_kingman@terrorist_cell", "mp_edward_kingman@kingman_posse"]);
        assert!(made.iter().filter(|r| r.1.is_err()).all(|r| r.1.as_ref().is_err_and(|e| e.contains("isn't loaded"))));
        let t = game.character_type(h("mp_edward_kingman")).expect("added");
        assert!(t.is_class() && t.player_type && t.hitpoints == 95.0 && rule_gaps(t).is_empty());
        let there = game.character_type(h("mp_edward_kingman@kingman_posse")).expect("seated in the Posse");
        assert_eq!((there.place().as_str(), there.footstep_type, there.hitpoints), ("reloaded/kingman_posse", 1, 95.0));
        // they come after the data's types: a name without an archive finds the data's first, `@reloaded` the class
        assert_eq!(game.character_type_order, vec![0xFFDC_629E, h("mp_edward_kingman"), h("mp_edward_kingman@terrorist_cell"), h("mp_edward_kingman@kingman_posse")]);
        assert_eq!(game.find_character_type("edward kingman"), Some(0xFFDC_629E));
        assert_eq!(game.find_character_type("edward kingman@m03_c"), Some(0xFFDC_629E));
        assert_eq!(game.find_character_type("edward kingman@reloaded"), Some(h("mp_edward_kingman")));
        assert_eq!(game.find_character_type("edward kingman@kingman_posse"), Some(h("mp_edward_kingman@kingman_posse")));
        assert_eq!(game.find_character_type("mp_edward_kingman"), Some(h("mp_edward_kingman")));
        assert_eq!(game.find_character_type("mp_edward_kingman@kingman_posse"), Some(h("mp_edward_kingman@kingman_posse")));
        assert_eq!(game.type_label(h("mp_edward_kingman")), "Edward Kingman");
        // a second call adds nothing and still reports them
        let again = game.add_classes_with(|_, _| true);
        assert_eq!(game.character_type_order.len(), 4);
        assert!(again.iter().any(|r| r.0 == "mp_edward_kingman" && r.1 == Ok(h("mp_edward_kingman"))));
        // the dump's report lists the classes (and no deathmatch type: none is loaded)
        let lines = game.class_report();
        assert_eq!(lines.len(), 3);
        assert!(lines[0].starts_with("class h_1b39dea1 [reloaded/dm] \"Edward Kingman\" (from edward kingman@m03_c): hp 95, slot 1"), "{}", lines[0]);
        assert!(lines[1].starts_with("class h_") && lines[1].contains("[reloaded/terrorist_cell]"), "{}", lines[1]);
        assert!(lines[2].starts_with("class h_") && lines[2].contains("[reloaded/kingman_posse]"), "{}", lines[2]);
        assert!(lines.iter().all(|l| l.ends_with("rule gaps: none")), "{lines:?}");
    }

    #[test]
    fn the_v_squad_classes_keep_the_marines_data_and_take_the_free_top_place() {
        // a campaign marine as e01 and e05 have them: 90 hp, the campaign's 0.62 multiplier, its own
        // portrait, the Confed LZR-23 with 2 frag grenades and the Orbital Beam 99 / 0 (one beam a life)
        let mut marine = campaign();
        marine.hitpoints = 90.0;
        marine.damage_multiplier = 0.62;
        marine.player_type = true;
        marine.portrait = 0xFF14_5ED2;
        marine.vulnerabilities.clear();
        marine.shield = None;
        marine.award.amount = 0.0;
        marine.weapons = vec![0x197B_FB0E];
        marine.items = vec![(0x060F_95F7, 2)];
        marine.speeds = MILITIA_SPEEDS;
        marine.skill = Some(SkillData { skill_set: 9, max_stamina: 100.0, cost: 99.0, recovery: 0.0, radar_range: 30.0, ..Default::default() });
        for (class, slot, gun, ammo, count) in [
            (&GONZALES, 2, L_SHOT_75, AMMO_11MM, 25),
            (&STOUT, 3, MK_ASLT, HIGH_ROF_AMMO, 120),
            (&COGBURN, 4, JAX_IR, SONIC_AMMO, 100),
        ] {
            let t = class.apply(&marine);
            assert!(rule_gaps(&t).is_empty(), "{}: {:?}", class.key, rule_gaps(&t));
            // the data's: 90 hp, the portrait kept (face None), the seat's slot and its skull, the
            // grenades, the beam 99 / 0 and Tex's speeds; the rule's: multiplier 1, radar 60; the
            // product owner's request of 2026-12-17: the gun in place of the LZR-23 and its ammo
            assert_eq!((t.hitpoints, t.portrait, t.footstep_type, t.skull), (90.0, 0xFF14_5ED2, slot, SKULLS[slot as usize - 1]), "{}", class.key);
            assert_eq!((t.weapons.clone(), t.items.clone()), (vec![gun], vec![(0x060F_95F7, 2), (ammo, count)]), "{}", class.key);
            assert!(class.why.iter().any(|w| w.0 == "gun" && w.1 == Origin::Guess && w.2.contains("product owner's request of 2026-12-17")), "{}", class.key);
            let s = t.skill.as_ref().expect("a skill block");
            assert_eq!((s.skill_set, s.cost, s.recovery, s.radar_range, s.stamina_update), (9, 99.0, 0.0, 60.0, true), "{}", class.key);
            assert_eq!((t.damage_multiplier, t.player_type, t.award.amount, t.speeds), (1.0, true, 0.0, MILITIA_SPEEDS));
        }
        // the Ferguson Platoon's Confed Marine: 80 hp, Saryl-45 with 60 Particle Ammo, the beam 55 / 2.3, face_marine.tga
        let mut ferg = marine.clone();
        ferg.hitpoints = 80.0;
        ferg.damage_multiplier = 1.0;
        ferg.portrait = h("face_marine.tga");
        ferg.weapons = vec![0x1C8E_42E0];
        ferg.items = vec![(0xFC0D_262E, 60)];
        ferg.skill = Some(SkillData { skill_set: 9, max_stamina: 100.0, cost: 55.0, recovery: 2.3, radar_range: 60.0, ..Default::default() });
        let t = CONFED_MARINE.apply(&ferg);
        assert!(rule_gaps(&t).is_empty(), "{:?}", rule_gaps(&t));
        assert_eq!((t.hitpoints, t.portrait, t.footstep_type, t.skull), (80.0, h("face_marine.tga"), 1, h("skull_tex.tga")));
        assert_eq!((t.weapons.clone(), t.items.clone()), (vec![0x1C8E_42E0], vec![(0xFC0D_262E, 60)]));
        let s = t.skill.as_ref().expect("a skill block");
        assert_eq!((s.skill_set, s.cost, s.recovery, s.radar_range), (9, 55.0, 2.3, 60.0));
        assert!(CONFED_MARINE.why.iter().any(|w| w.0 == "skill" && w.1 == Origin::Real));
        // face None keeps the base's portrait where it has one, and the "?" (0) where it has none
        assert_eq!(GONZALES.apply(&campaign()).portrait, 0);
        assert!(GONZALES.why.iter().any(|w| w.0 == "face" && w.1 == Origin::Real && w.2.contains("h_ff145ed2")));
        // the Confed Marine's base is a deathmatch type: its damage-multiplier is the sdm_ferg type's
        // own row, in place of the rule's campaign-type one (one row, no duplicate)
        let lines = CONFED_MARINE.report(&t, None);
        let dm: Vec<&String> = lines.iter().filter(|l| l.starts_with("    damage-multiplier:")).collect();
        assert_eq!(dm.len(), 1, "{lines:?}");
        assert!(dm[0].starts_with("    damage-multiplier: real (1: the sdm_ferg type's own"), "{dm:?}");
        assert_eq!(lines.len(), 1 + CONFED_MARINE.why.len() + RULE.len() - 1, "{lines:?}");
        // the rule's radar-range row reads for the twelve classes of the record
        let lines = GONZALES.report(&GONZALES.apply(&campaign()), None);
        assert!(lines.iter().any(|l| l.starts_with("    radar-range: rule (60 m:") && l.contains("kept for the V-Squad's four")), "{lines:?}");
    }

    #[test]
    fn every_armed_classes_gun_names_an_archive() {
        // each gun the classes carry (the armed classes' `guns` and Kingman's `extra_gun`) and the
        // presets' loadouts (#795: a match plays them) has an archive to load it from where a match's
        // data lacks it (`load_match_squads`)
        let mut guns: Vec<u32> = CLASSES.iter().flat_map(|c| c.guns.unwrap_or(&[]).iter().copied().chain(c.extra_gun.map(|g| g.weapon)))
            .chain(OWN_SQUADS.iter().flat_map(|s| s.members.iter().flat_map(|m| m.guns.unwrap_or(&[]).iter().copied()))).collect();
        guns.sort_unstable();
        let mut want = guns.clone();
        want.dedup();
        let mut listed: Vec<u32> = GUN_ARCHIVES.iter().map(|&(w, _)| w).collect();
        listed.sort_unstable();
        assert_eq!(listed, want);
        assert!(GUN_ARCHIVES.iter().all(|&(_, archive)| !archive.is_empty()));
    }

    #[test]
    fn the_armed_classes_carry_their_gun_in_place_of_the_base_types() {
        for (class, gun, ammo, count) in [
            (&TERRORIST, MK_ASLT, HIGH_ROF_AMMO, 120),
            (&RED_HAND, SARYL_45, PARTICLE_AMMO, 100),
            (&SUBVERSIVE, BOWER_20, SHOTGUN_AMMO, 40),
            (&UGLY, FOLEY_356, AMMO_11MM, 25),
            (&FILTHY, JAX_IP, SONIC_AMMO, 100),
            (&GONZALES, L_SHOT_75, AMMO_11MM, 25),
            (&STOUT, MK_ASLT, HIGH_ROF_AMMO, 120),
            (&COGBURN, JAX_IR, SONIC_AMMO, 100),
        ] {
            let base = campaign();
            let t = class.apply(&base);
            // the base's Kman Auto is gone, the class's gun in its place, with its ammo after the grenades
            assert_eq!(t.weapons, vec![gun], "{}", class.key);
            assert_eq!(t.items.last(), Some(&(ammo, count)), "{}", class.key);
            assert_eq!(class.guns, Some(&[gun][..]));
            // the base is untouched
            assert_eq!(base.weapons, vec![KMAN_AUTO]);
        }
    }

    #[test]
    fn the_report_compares_the_dm_library_with_the_rule_too() {
        // (#395's cut characters will be compared with the 20 types of mp_common's dm library as well)
        let mut game = Game::empty(crate::bf::bxml::SchemaSet::default());
        game.strings.insert(1, "Tex".into());
        let dm = CharacterType { key: 1, archive: "mp_common".into(), library: "dm".into(), label: 1, hitpoints: 70.0, damage_multiplier: 1.0, player_type: true,
                                 footstep_type: 1, skull: h("skull_tex.tga"), max_stamina: 100.0, camera: Some(camera(3.9, 0.9, 3.5)),
                                 skill: Some(SkillData { radar_range: 60.0, ..Default::default() }), ..Default::default() };
        let other = CharacterType { key: 2, archive: "mp_common".into(), library: "objects-dm".into(), ..dm.clone() };
        game.add_character_type(dm);
        game.add_character_type(other);
        let lines = game.class_report();
        assert_eq!(lines.len(), 1);
        assert!(lines[0].starts_with("dm type h_00000001 [mp_common/dm] \"Tex\": hp 70, slot 1") && lines[0].ends_with("rule gaps: none"), "{}", lines[0]);
    }

    #[test]
    fn a_base_without_its_model_or_a_type_in_the_way_is_skipped_with_a_reason() {
        let mut game = game_with_kingman();
        let made = game.add_classes_with(|_, _| false);
        let why = made.iter().find(|r| r.0 == "mp_edward_kingman").and_then(|r| r.1.clone().err()).expect("skipped");
        assert!(why.contains("no model") && why.contains("edward kingman@m03_c"), "{why}");
        assert_eq!(game.character_types.len(), 1);
        // a type of the data named like a class (none is, in the data) is not overwritten
        game.add_character_type(CharacterType { key: h("mp_terrorist"), archive: "e01".into(), ..Default::default() });
        let made = game.add_classes_with(|_, _| true);
        let terrorist = made.iter().find(|r| r.0 == "mp_terrorist").expect("listed");
        assert!(terrorist.1.as_ref().is_err_and(|e| e.contains("a type of the data is named")), "{:?}", terrorist.1);
        assert!(!game.character_type(h("mp_terrorist")).is_some_and(|t| t.is_class()));
    }


    /// The nine presets' members sit at `OWN_PLACES`: Tex's place (the leader), then Flint's (1),
    /// Brutus's (0) and Hawk's (2). The request's order was the first seating; the McTavish Clan (the
    /// Terrorist at Flint's, the Subversive with the Jax-iR at Hawk's), the Feral Colonist Pack
    /// (Brutus at Brutus's, a Feral Colonist at Tex's) and the Feral Outcast Pack (the Feral Meancast
    /// at Brutus's, the Outcast Shaman at Tex's, the Feral Outcasts at Flint's and Hawk's) are
    /// reseated as the product owner asked; the three presets of 2026-12-19 are in their request's
    /// order.
    #[test]
    fn the_own_squads_seat_their_members_by_their_places() {
        let placed = |s: &OwnSquad| {
            let mut slots = [None; 4];
            for (m, &p) in s.members.iter().zip(&OWN_PLACES) {
                slots[p] = Some(m.kind());
            }
            slots
        };
        assert_eq!(OWN_PLACES, [3, 1, 0, 2]);
        assert_eq!(OWN_SQUADS.map(|s| s.name), ["McTavish Clan", "The Red Hand", "Ferguson Militias", "Ghent's Crew", "Feral Outcast Pack", "Feral Colonist Pack",
                                               "Hunter Lodge", "Shrike Assault Team", "Seer Zealots"]);
        assert_eq!(OWN_SQUADS.map(|s| s.library), ["mctavish_clan", "red_hand", "ferguson_militias", "ghents_crew", "feral_outcast_pack", "feral_colonist_pack",
                                                 "hunter_lodge", "shrike_assault_team", "seer_zealots"]);
        assert_eq!(OWN_SQUADS.map(|s| s.aliases), [&["mctavish"][..], &["red hand"][..], &[][..], &["ghents crew", "ghent's crew"][..], &["feral outcasts"][..],
                                                  &["feral colonists"][..], &["lodge"][..], &["assault team", "shrike assault"][..], &["zealots"][..]]);
        // (by place: Brutus's, Flint's, Hawk's, Tex's)
        assert_eq!(placed(OWN_SQUADS[0]), [Some("mp_subversive_marine"), Some("mp_terrorist"), Some("mp_subversive_marine"), Some("mctavish@mp_common/sdm_ferg")]);
        assert_eq!(placed(OWN_SQUADS[1]), [Some("mp_red_hand"); 4]);
        assert_eq!(placed(OWN_SQUADS[2]), [Some("militia@mp_common/sdm_ferg"); 4]);
        assert_eq!(placed(OWN_SQUADS[3]), [Some("mp_terrorist"), Some("mp_terrorist"), Some("mp_terrorist"), Some("gunthar ghent@mp_common/sdm_ferg")]);
        assert_eq!(placed(OWN_SQUADS[4]), [Some(FERAL_MEANCAST_PACK_KEY), Some("feral outcast@mp_common/sdm_feral"), Some("feral outcast@mp_common/sdm_feral"), Some("outcast shaman@mp_common/sdm_feral")]);
        assert_eq!(placed(OWN_SQUADS[5]), [Some("brutus@mp_common/sdm_bf"), Some("feral colonist@mp_common/sdm_feral"), Some("feral colonist@mp_common/sdm_feral"), Some("feral colonist@mp_common/sdm_feral")]);
        // (the guns, by place; the Outcast Shaman alone keeps its type's own)
        let guns = |s: &OwnSquad| {
            let mut out: [Option<&[u32]>; 4] = [None; 4];
            for (m, &p) in s.members.iter().zip(&OWN_PLACES) {
                out[p] = m.guns;
            }
            out
        };
        assert_eq!(guns(OWN_SQUADS[0]), [Some(&[MK_ASLT][..]), Some(&[CONFED_LZR_23][..]), Some(&[JAX_IR][..]), Some(&[RAIL_RVR][..])]);
        assert_eq!(guns(OWN_SQUADS[1]), [Some(&[MK_ASLT][..]), Some(&[MK_ASLT][..]), Some(&[SARYL_45][..]), Some(&[CONFED_LZR_23][..])]);
        assert_eq!(guns(OWN_SQUADS[2]), [Some(&[MK_ASLT][..]), Some(&[MK_ASLT][..]), Some(&[SARYL_45][..]), Some(&[CONFED_LZR_23][..])]);
        assert_eq!(guns(OWN_SQUADS[3]), [Some(&[A10_BIOREACTIVE][..]), Some(&[MK_ASLT][..]), Some(&[SWEEPER_V][..]), Some(&[MK_ASLT][..])]);
        assert_eq!(guns(OWN_SQUADS[4]), [Some(&[SWEEPER_V][..]), Some(&[BOWER_20][..]), Some(&[FERAL_CUTTER][..]), None]);
        assert_eq!(guns(OWN_SQUADS[5]), [Some(&[FERAL_CUTTER, BOWER_20][..]), Some(&[FERAL_CUTTER][..]), Some(&[FERAL_CUTTER][..]), Some(&[FERAL_CUTTER][..])]);
        // (the three of 2026-12-19: the Hunter Lodge's leader alone carries a gun; the Shrike Assault
        // Team's four; the Seer Zealots keep their types' own)
        assert_eq!(placed(OWN_SQUADS[6]), [Some("shrike hound@mp_common/sdm_shrike"), Some("shrike hound@mp_common/sdm_shrike"), Some("shrike hound@mp_common/sdm_shrike"), Some("hunter lord@mp_common/sdm_shrike")]);
        assert_eq!(guns(OWN_SQUADS[6]), [None, None, None, Some(&[PU_CUTTER][..])]);
        assert_eq!(placed(OWN_SQUADS[7]), [Some("shrike soldier@mp_common/sdm_shrike"), Some("shrike heavy@mp_common/sdm_shrike"), Some("shrike soldier@mp_common/sdm_shrike"), Some("shrike heavy@mp_common/sdm_shrike")]);
        assert_eq!(guns(OWN_SQUADS[7]), [Some(&[RAIL_RVR][..]), Some(&[RAIL_CLVR][..]), Some(&[JAX_IR][..]), Some(&[THERM_SWEEPER][..])]);
        assert_eq!(placed(OWN_SQUADS[8]), [Some("seer follower@mp_common/sdm_seers"), Some(LESSER_PRIEST_ZEALOT_KEY), Some(SEER_SLAVE_ZEALOT_KEY), Some("seer priest@mp_common/sdm_seers")]);
        assert_eq!(guns(OWN_SQUADS[8]), [None; 4]);
    }

    /// The one list (#795): the four class squads, then the nine presets, each member in the HUD
    /// slots' order: a class squad's seats are in their slots' order 1 - 4, so its members' places
    /// are `OWN_PLACES` as a preset's are; a member's name and picture are its class's.
    #[test]
    fn reloaded_squads_are_the_class_squads_then_the_presets() {
        let names: Vec<String> = RELOADED_SQUADS.iter().map(|s| s.name(&std::collections::HashMap::new())).collect();
        assert_eq!(names, ["Terrorist Cell", "Kingman Posse", "Mutant Horde", "V-Squad", "McTavish Clan", "The Red Hand", "Ferguson Militias", "Ghent's Crew",
                           "Feral Outcast Pack", "Feral Colonist Pack", "Hunter Lodge", "Shrike Assault Team", "Seer Zealots"]);
        // (the string table's name for the Posse where it has one)
        let strings = std::collections::HashMap::from([(0x0F3A_D7A9, "KINGMAN POSSE".to_string())]);
        assert_eq!(RELOADED_SQUADS[1].name(&strings), "KINGMAN POSSE");
        for s in SQUADS {
            assert_eq!(s.members.map(|m| m.slot), [1, 2, 3, 4], "{}", s.name);
        }
        // (each member is its seat's member type, #832; its fallback, whose guns it carries where its
        // loadout can't be held, is its class's deathmatch type)
        let cell = RELOADED_SQUADS[0].members();
        assert_eq!(cell.map(|m| m.kind), [MemberKind::Key(h("mp_edward_kingman@terrorist_cell")), MemberKind::Key(h("mp_terrorist@terrorist_cell")),
                                          MemberKind::Key(h("mp_red_hand@terrorist_cell")), MemberKind::Key(h("mp_subversive_marine@terrorist_cell"))]);
        assert_eq!(cell.map(|m| m.fallback), [MemberKind::Key(h("mp_edward_kingman")), MemberKind::Key(h("mp_terrorist")), MemberKind::Key(h("mp_red_hand")),
                                              MemberKind::Key(h("mp_subversive_marine"))]);
        assert_eq!(cell.map(|m| m.name), ["Edward Kingman", "Terrorist", "Red Hand", "Subversive"]);
        assert_eq!(cell.map(|m| m.source), ["edward kingman@m03_c", "terrorist@m03_c", "red hand@e05", "subversive@m03_c"]);
        assert!(cell.iter().all(|m| m.guns.is_none()));
        // (a seat in another squad's library is its own type)
        assert_eq!(RELOADED_SQUADS[1].members()[3].kind, MemberKind::Key(h("mp_subversive_marine@kingman_posse")));
        let clan = RELOADED_SQUADS[4].members();
        assert_eq!(clan.map(|m| m.kind), [MemberKind::Key(h("mctavish@mctavish_clan")), MemberKind::Key(h("mp_terrorist@mctavish_clan")),
                                          MemberKind::Key(h("mp_subversive_marine@mctavish_clan:3")), MemberKind::Key(h("mp_subversive_marine@mctavish_clan:4"))]);
        assert_eq!(clan.map(|m| m.name), ["McTavish", "Terrorist", "Subversive", "Subversive"]);
        assert_eq!(clan.map(|m| m.source), ["mctavish@mp_common/sdm_ferg", "terrorist@m03_c", "subversive@m03_c", "subversive@m03_c"]);
        assert_eq!(clan[0].guns, Some(&[RAIL_RVR][..]));
        assert_eq!(clan[1].picture, TERRORIST.picture);
        // (the three of 2026-12-19: each member its seat's member type, #832, falling back on the
        // data's type; a tuned member on its deathmatch type, its tuning with its own guns)
        let lodge = RELOADED_SQUADS[10].members();
        assert_eq!(lodge.map(|m| m.kind), [MemberKind::Key(h("hunter lord@hunter_lodge")), MemberKind::Key(h("shrike hound@hunter_lodge:2")),
                                           MemberKind::Key(h("shrike hound@hunter_lodge:3")), MemberKind::Key(h("shrike hound@hunter_lodge:4"))]);
        assert_eq!(lodge.map(|m| m.fallback), [MemberKind::Named("hunter lord@mp_common/sdm_shrike"), MemberKind::Named("shrike hound@mp_common/sdm_shrike"),
                                               MemberKind::Named("shrike hound@mp_common/sdm_shrike"), MemberKind::Named("shrike hound@mp_common/sdm_shrike")]);
        assert_eq!(lodge.map(|m| m.name), ["Hunter Lord", "Shrike Hound", "Shrike Hound", "Shrike Hound"]);
        assert_eq!(lodge.map(|m| m.guns), [Some(&[PU_CUTTER][..]), None, None, None]);
        let assault = RELOADED_SQUADS[11].members();
        assert_eq!(assault.map(|m| m.kind), [MemberKind::Key(h("shrike heavy@shrike_assault_team:1")), MemberKind::Key(h("shrike heavy@shrike_assault_team:2")),
                                             MemberKind::Key(h("shrike soldier@shrike_assault_team:3")), MemberKind::Key(h("shrike soldier@shrike_assault_team:4"))]);
        assert_eq!(assault.map(|m| m.fallback), [MemberKind::Named("shrike heavy@mp_common/sdm_shrike"), MemberKind::Named("shrike heavy@mp_common/sdm_shrike"),
                                                 MemberKind::Named("shrike soldier@mp_common/sdm_shrike"), MemberKind::Named("shrike soldier@mp_common/sdm_shrike")]);
        assert_eq!(assault.map(|m| m.name), ["Shrike Heavy", "Shrike Heavy", "Shrike Soldier", "Shrike Soldier"]);
        assert_eq!(assault.map(|m| m.guns), [Some(&[THERM_SWEEPER][..]), Some(&[RAIL_CLVR][..]), Some(&[RAIL_RVR][..]), Some(&[JAX_IR][..])]);
        let zealots = RELOADED_SQUADS[12].members();
        assert_eq!(zealots.map(|m| m.kind), [MemberKind::Key(h("seer priest@seer_zealots")), MemberKind::Key(h(LESSER_PRIEST_ZEALOT_KEY)),
                                             MemberKind::Key(h("seer follower@seer_zealots")), MemberKind::Key(h(SEER_SLAVE_ZEALOT_KEY))]);
        assert_eq!(zealots.map(|m| m.fallback), [MemberKind::Named("seer priest@mp_common/sdm_seers"), MemberKind::Key(h("mp_lesser_priest")),
                                                 MemberKind::Named("seer follower@mp_common/sdm_seers"), MemberKind::Key(h("mp_seer_slave"))]);
        assert_eq!(zealots.map(|m| m.name), ["Seer Priest", "Lesser Priest", "Seer Follower", "Seer Slave"]);
        assert_eq!(zealots.map(|m| m.source), ["seer priest@mp_common/sdm_seers", "lesser priest@m02_a", "seer follower@mp_common/sdm_seers", "seer slave@m02_a"]);
        assert_eq!(zealots.map(|m| m.picture), [0x05FF_4302, 0xE155_5C19, 0x0F7B_0488, 0xE848_500E]);
        assert!(zealots.iter().all(|m| m.guns.is_none()));
    }

    /// Each class's select picture: the cut roster's by name where the data keeps one (the names'
    /// hashes are the splash_screen textures' ids), the Red Hand's Reloaded's own.
    #[test]
    fn each_class_has_a_select_picture() {
        assert_eq!(KINGMAN.picture, 0xFB53_F8EB);
        assert_eq!(SUBVERSIVE.picture, 0xE1A1_9B31);
        assert_eq!(TERRORIST.picture, 0xE0E3_68D2);
        assert_eq!(SUPERMUTANT.picture, 0xF890_957C);
        assert_eq!(UGLY.picture, 0xE373_0562);
        assert_eq!((MOLOTOV.picture, FILTHY.picture), (0xEF8B_9F92, 0xEF8B_9F92));
        assert!([GONZALES, STOUT, COGBURN, CONFED_MARINE].iter().all(|c| c.picture == 0x0A6B_0F31));
        assert_eq!(h(FERAL_MEANCAST_FACE_SOURCE), 0x10B1_E538);
        assert_eq!(RED_HAND.picture, h(RED_HAND_PICTURE));
        assert_eq!(derived_picture(RED_HAND.picture), Some(DerivedPicture::RedHand(0xE0E3_68D2)));
        assert!(CLASSES.iter().all(|c| !c.name.is_empty() && c.picture != 0 && c.why.iter().any(|w| w.0 == "picture")));
    }

    /// Every Reloaded squad has a picture: the Kingman Posse the data's group picture, the other
    /// twelve Reloaded's own group pictures of their members' select pictures, each its own name.
    #[test]
    fn every_reloaded_squad_has_a_picture() {
        let pictures: Vec<u32> = RELOADED_SQUADS.iter().map(|s| s.picture()).collect();
        assert_eq!(pictures[1], KINGMAN_POSSE_PICTURE);
        assert_eq!(derived_picture(KINGMAN_POSSE_PICTURE), None, "the data's own");
        let mut unique = pictures.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), RELOADED_SQUADS.len());
        for s in RELOADED_SQUADS.iter().filter(|s| s.picture() != KINGMAN_POSSE_PICTURE) {
            assert_eq!(s.picture(), h(&format!("reloaded_squad_{}.tga", s.library())));
            assert_eq!(derived_picture(s.picture()), Some(DerivedPicture::Group(s.members().map(|m| m.picture))), "{}", s.library());
        }
        // (the Feral Outcast Pack's: the Outcast Shaman, a Feral Outcast, the Feral Meancast, a Feral Outcast)
        assert_eq!(derived_picture(RELOADED_SQUADS[8].picture()), Some(DerivedPicture::Group([0xEB50_1D6B, 0x0EDC_BC9A, 0x10B1_E538, 0x0EDC_BC9A])));
        // (the Hunter Lodge's: the Hunter Lord and three Shrike Hounds; the Shrike Assault Team's: two
        // Shrike Heavies and two Shrike Soldiers; the Seer Zealots': the Seer Priest, the Lesser
        // Priest, the Seer Follower and the Seer Slave, the last two from their cut select pictures)
        assert_eq!(derived_picture(RELOADED_SQUADS[10].picture()), Some(DerivedPicture::Group([0x020F_7FFD, 0xE392_72CC, 0xE392_72CC, 0xE392_72CC])));
        assert_eq!(derived_picture(RELOADED_SQUADS[11].picture()), Some(DerivedPicture::Group([0xF16D_2763, 0xF16D_2763, 0x1CD9_2A67, 0x1CD9_2A67])));
        assert_eq!(derived_picture(RELOADED_SQUADS[12].picture()), Some(DerivedPicture::Group([0x05FF_4302, 0xE155_5C19, 0x0F7B_0488, 0xE848_500E])));
    }

    /// A 128 x 128 select picture of one colour, opaque in the box of columns `x` and picture rows
    /// `y` (from the top), clear elsewhere, in library order (the bottom row first).
    fn figure(colour: [u8; 3], x: std::ops::Range<usize>, y: std::ops::Range<usize>) -> (u32, u32, Vec<u8>) {
        let px = (0..128 * 128).flat_map(|i| {
            let (col, from_top) = (i % 128, 127 - i / 128);
            if x.contains(&col) && y.contains(&from_top) { [colour[0], colour[1], colour[2], 255] } else { [0; 4] }
        }).collect();
        (128, 128, px)
    }

    /// The group picture stands the four in a row: the left place's (Hawk's) figure at the left, the
    /// right place's (Flint's) at the right, the leader and the bottom place's (Brutus's) in the middle
    /// in front of them; the top corners stay clear, and the front pair's feet reach the bottom row.
    #[test]
    fn a_group_picture_stands_the_four_in_a_row() {
        let body = |c: [u8; 3]| Some(figure(c, 44..84, 8..128));
        let out = group_picture(&[body([255, 0, 0]), body([0, 255, 0]), body([0, 0, 255]), body([255, 255, 0])]);
        assert_eq!(out.len(), 128 * 128 * 4);
        // (a texel at column x, picture row y from the top)
        let at = |x: usize, y: usize| { let i = ((127 - y) * 128 + x) * 4; [out[i], out[i + 1], out[i + 2], out[i + 3]] };
        assert_eq!(at(10, 70), [255, 255, 0, 255], "the left place's, Hawk's");
        assert_eq!(at(118, 70), [0, 255, 0, 255], "the right place's, Flint's");
        assert_eq!(at(42, 80), [255, 0, 0, 255], "the leader, in front");
        assert_eq!(at(86, 80), [0, 0, 255, 255], "the bottom place's, in front");
        assert_eq!(at(0, 0)[3], 0);
        assert_eq!(at(127, 0)[3], 0);
        assert!((30..100).any(|x| at(x, 127)[3] > 0), "the feet on the bottom row");
        // (a member with no picture is left out)
        let out = group_picture(&[None, None, None, body([255, 255, 0])]);
        assert!(out.chunks_exact(4).any(|p| p[3] > 0), "Hawk's place drawn");
        let at = |x: usize, y: usize| { let i = ((127 - y) * 128 + x) * 4; out[i + 3] };
        assert_eq!(at(86, 80), 0);
    }

    /// The Red Hand's picture recolours only the Terrorist's armour parts, as the Red Hand's model
    /// has them: the hood, shoulder pads, forearms, thighs and shins red-brown with brass trim, the
    /// chest, abdomen and knee pads brass; the helmet, the under-suit, the boots, the background, the
    /// gun's bright texels and every alpha are kept.
    #[test]
    fn the_red_hand_picture_recolours_the_terrorists_armour() {
        // (a dark grey figure, value 0.16, over the whole picture but its top rows)
        let mut src = figure([40, 40, 40], 0..128, 2..128).2;
        let texel = |x: usize, y: usize| ((127 - y) * 128 + x) * 4;
        // (a bright gun texel at column 60, picture row 50, inside the abdomen; a light grey trim
        // texel on the left thigh at column 56, row 70)
        src[texel(60, 50)..texel(60, 50) + 3].copy_from_slice(&[200, 200, 210]);
        src[texel(56, 72)..texel(56, 72) + 3].copy_from_slice(&[90, 90, 90]);
        let out = red_hand_picture(&src, 128);
        assert_eq!(out.len(), src.len());
        assert!(out.iter().skip(3).step_by(4).eq(src.iter().skip(3).step_by(4)), "alpha kept");
        let at = |x: usize, y: usize| [out[texel(x, y)], out[texel(x, y) + 1], out[texel(x, y) + 2]];
        assert_eq!(at(60, 50), [200, 200, 210], "the gun kept");
        // (the helmet, the upper arm's under-suit, a boot and the background stay the Terrorist's)
        for (x, y) in [(63, 8), (84, 37), (70, 120), (10, 60)] {
            assert_eq!(at(x, y), [40, 40, 40], "kept at {x}, {y}");
        }
        let v = 40.0 / 255.0;
        let red = ramp_colour(&RED_HAND_RED, v * RED_HAND_GAIN[0]).map(|c| c.round() as u8);
        let brass = ramp_colour(&RED_HAND_BRASS, v * RED_HAND_GAIN[1]).map(|c| c.round() as u8);
        // (a thigh, a forearm, a shin and a shoulder pad red-brown, the chest, the abdomen and a knee
        // pad brass)
        for (x, y) in [(56, 66), (40, 40), (70, 100), (45, 25)] {
            assert_eq!(at(x, y), red, "red at {x}, {y}");
        }
        for (x, y) in [(63, 30), (60, 55), (70, 84)] {
            assert_eq!(at(x, y), brass, "brass at {x}, {y}");
        }
        assert!(red[0] as f32 > red[1] as f32 * 2.0 && red[1] >= red[2], "red-brown: {red:?}");
        assert!(brass[0] > brass[1] && brass[1] as f32 > brass[2] as f32 * 1.5, "brass: {brass:?}");
        // (a red part's light trim is brass)
        let trim = ramp_colour(&RED_HAND_BRASS, (90.0 / 255.0 * RED_HAND_GAIN[1]).min(1.0)).map(|c| c.round() as u8);
        assert_eq!(at(56, 72), trim);
    }

    /// A deathmatch type of mp_common's `dm` library with a camera block, for the camera fit's tests.
    fn player_type(key: u32, label: u32, motion_set: u32, camera: CameraOffsets) -> CharacterType {
        CharacterType { key, archive: "mp_common".into(), library: "dm".into(), label, motion_set, camera: Some(camera), ..Default::default() }
    }

    /// A player on a type gets its own block where it is a player's (2.9 - 4 m), else a player type's
    /// of the same character (label), else of the same body (motion set), else the guess from its
    /// head's height; a campaign type is no donor, and a class is one.
    #[test]
    fn a_player_camera_comes_from_the_type_its_character_its_body_or_a_guess() {
        let mut game = Game::empty(crate::bf::bxml::SchemaSet::default());
        let campaign_type = |key: u32, label: u32, motion_set: u32| CharacterType {
            key, archive: "e06".into(), library: "e06".into(), label, motion_set, camera: Some(campaign_camera()), ..Default::default()
        };
        // (a deathmatch Feral Colonist, ms 50, and a Shrike Soldier, label 60)
        game.add_character_type(player_type(1, 40, 50, camera(3.4, 7.0, 3.5)));
        game.add_character_type(player_type(2, 60, 70, CAMERA_COMMON));
        // (the campaign: a Feral Meancast of the ferals' body, a Shrike Soldier, a body of its own and
        // a campaign donor that isn't a player's)
        game.add_character_type(campaign_type(10, 41, 50));
        game.add_character_type(campaign_type(11, 60, 71));
        game.add_character_type(campaign_type(12, 80, 90));
        game.add_character_type(campaign_type(13, 81, 91));
        game.add_character_type(campaign_type(14, 81, 91));
        let walk = |game: &Game, k: u32, head: f32| { let (c, fit) = game.player_camera(k, head); (c.walk, fit) };
        assert_eq!(walk(&game, 1, 1.5), ([3.4, 7.0, 0.0], CameraFit::Own));
        assert_eq!(walk(&game, 10, 1.554), ([3.4, 7.0, 0.0], CameraFit::Body(1)), "the same motion set");
        assert_eq!(walk(&game, 11, 1.72), ([3.2, 1.0, 0.0], CameraFit::Character(2)), "the same label");
        // (no player type of its character or body: 1.95 x its head, at 1 degree; the band holds it)
        assert_eq!(walk(&game, 12, 1.8).1, CameraFit::Guess);
        assert!((walk(&game, 12, 1.8).0[0] - 3.51).abs() < 1e-4 && walk(&game, 12, 1.8).0[1] == 1.0);
        assert_eq!(walk(&game, 12, 1.0).0[0], CAMERA_BOOM_BAND.0);
        assert_eq!(walk(&game, 12, 2.6).0[0], CAMERA_BOOM_BAND.1);
        assert_eq!(walk(&game, 13, 1.6).1, CameraFit::Guess, "a campaign type of its body is no donor");
        assert_eq!(walk(&game, 99, 1.6).1, CameraFit::Guess, "a type not loaded");
        // (a class of its character is a donor: its block, the common set; a class's type is one of
        // Reloaded's own made as a class, here the Terrorist's deathmatch type, #832)
        let class = CharacterType { key: TERRORIST.type_key(), archive: CLASS_ARCHIVE.into(), library: "dm".into(), label: 80, motion_set: 92, camera: Some(CAMERA_COMMON),
                                    ..Default::default() };
        assert!(class.is_class());
        game.add_character_type(class);
        assert_eq!(walk(&game, 12, 1.8), ([3.2, 1.0, 0.0], CameraFit::Character(TERRORIST.type_key())));
        // (the guess keeps the dead and snipe offsets every deathmatch type has)
        let g = guessed_camera(1.645);
        assert!((g.walk[0] - 3.2).abs() < 0.01, "Flint's head gives Flint's boom: {:?}", g.walk);
        assert_eq!((g.dead, g.snipe), ([3.5, 5.0, 0.0], [0.001, 0.0, 0.0]));
    }

    /// `camera_donor`, the test play.rs `load_camera_donors` loads mp_common's types by (#832), is
    /// `Game::player_camera`'s: a player type of the same character or the same body gives, and a
    /// player type of neither, a campaign type of the same body and a deathmatch type whose block
    /// isn't a player's don't.
    #[test]
    fn a_camera_donor_is_a_player_type_of_the_same_character_or_body() {
        // (the deathmatch Feral Meancast's tuned type: a campaign block, label 41, the ferals' body 50)
        let meancast = CharacterType { key: 10, archive: CLASS_ARCHIVE.into(), library: "dm".into(), label: 41, motion_set: 50,
                                       camera: Some(campaign_camera()), ..Default::default() };
        assert!(camera_donor(&meancast, &player_type(1, 40, 50, camera(3.4, 7.0, 3.5))), "the ferals' body");
        assert!(camera_donor(&meancast, &player_type(2, 41, 70, CAMERA_COMMON)), "its character");
        assert!(!camera_donor(&meancast, &player_type(3, 60, 70, CAMERA_COMMON)), "neither");
        assert!(!camera_donor(&meancast, &player_type(4, 40, 50, campaign_camera())), "not a player's block");
        let campaign = CharacterType { library: "e06".into(), archive: "e06".into(), ..player_type(5, 40, 50, camera(3.4, 7.0, 3.5)) };
        assert!(!camera_donor(&meancast, &campaign), "a campaign type");
        // (an unknown label or body matches nothing)
        let blank = CharacterType { label: 0, motion_set: 0, ..meancast.clone() };
        assert!(!camera_donor(&blank, &player_type(6, 0, 0, CAMERA_COMMON)));
    }
}
