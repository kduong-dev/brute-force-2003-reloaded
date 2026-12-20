//! Reloaded's own deathmatch characters and squad member types (#832): the types Reloaded makes
//! beside the data's (`Game::add_classes`), each in "reloaded/dm" or "reloaded/<library>", as the
//! game keeps its deathmatch characters apart from its squads' members.
//!
//! **The game's split.** Each of its 20 deathmatch characters is one type of mp_common's `dm`
//! library (game-options' `<character archetype-name>`), and each squad deathmatch squad has four
//! types of its own in its `sdm_*` library (`<character h_fa8c572a>`), one to each HUD slot and no
//! type twice, so a character in both is two types (the dm McTavish h_1e04e3d4, sdm_ferg's
//! h_fac6fa93). objecttypes-dm.xml against the five objecttypes-sdm_*.xml of mp_common, each pair
//! by game-options: the twins agree in hit points, HUD slot and skull, motion set and camera, and in
//! their skill but for two of sdm_shrike's stamina recoveries (h_f2a2beb9: the Hunter Lord's sdm
//! h_0959b0fc 5 against the dm h_e49fda49's 4.3, the Shrike Soldier's sdm h_e08868ca 5.65 against
//! the dm h_1afb57b7's 5). They differ in their guns (10 of the 20: the dm Militia's MK-ASLT,
//! sdm_ferg's Saryl-45), their ammo items (15: all but the Seer Coven's four and the Shrike Hound),
//! the Medkit (each dm type carries one, no sdm type any: `DM_MEDKIT`), their chatter library (dm_
//! or sdm_, 19) and their AI block (all 20).
//!
//! **Reloaded's.** Its deathmatch characters (`DEATHMATCH`: the classes, then the Feral Meancast,
//! the Lesser Priest and the Seer Slave) are a type each in "reloaded/dm" (`DM_LIBRARY`), under the
//! class's own key (`mp_edward_kingman`), carrying its own guns (`Class::guns`, `extra_gun`; the
//! Feral Meancast's `FERAL_MEANCAST_DM_GUN`, the two Seers' Psionic Blasts) whatever a squad gives
//! it. A class whose deathmatch character is one of the game's own has none (`GAME_DM_TWINS`, #843:
//! the V-Squad's Confed Marine, made from sdm_ferg's Confed Marine, whose twin is the dm Confed
//! Marine of Select Character's twenty); its old key names its V-Squad member type (`OLD_KEYS`).
//! Each of its squads (character_class.rs
//! `RELOADED_SQUADS`: the four squads of classes and the presets) has a member type of its own for
//! each of its four seats in "reloaded/<library>" (`OwnType`, `own_types`), with the seat's slot
//! (its place on the radar, its skull and its footsteps: every member takes its seat's, the product
//! owner's decision of 2026-12-19) and the guns the squad gives that seat,
//! named `<who>@<library>`, or `<who>@<library>:<slot>` for a character the squad seats more than
//! once (`member_type_name`). The Supermutant at the right of both the Mutant Horde and the Kingman
//! Posse is so two member types, `mp_supermutant@mutant_horde` and `mp_supermutant@kingman_posse`,
//! besides his deathmatch `mp_supermutant`; The Red Hand's four are `mp_red_hand@red_hand:1` to `:4`,
//! the Hunter Lodge's three Shrike Hounds `shrike hound@hunter_lodge:2` to `:4`.
//! The keys the data or a saved map had before #832 stay: the classes' own (now their deathmatch
//! types), the Kingman Posse's four (`<class key>@kingman_posse`) and the tuned members' (the Feral
//! Outcast Pack's Feral Meancast, `FERAL_MEANCAST_PACK_KEY`, h_031a81b8; the Seer Zealots' Lesser
//! Priest and Seer Slave, `LESSER_PRIEST_ZEALOT_KEY` and `SEER_SLAVE_ZEALOT_KEY`), each its member
//! type's name.
//!
//! **Declaring one.** A new preset needs nothing here: an `OwnSquad` in `OWN_SQUADS` and its
//! `ReloadedSquad::Preset` in `RELOADED_SQUADS` give it its four member types, its group in the map
//! editor's NPC list and its place in the menus, as the Hunter Lodge, the Shrike Assault Team and
//! the Seer Zealots got theirs (a tuned member's `TunedType::key` is best named `<name>@<library>`,
//! its member type's name, as the Feral Meancast's and the two Seers' are, so the hooks' name for
//! it is its type's). A new deathmatch character is one entry of `DEATHMATCH`: a `Class`, or a
//! `TunedDm` (a tuning with a HUD slot and guns of its own).

use super::character::Game;
use super::character_class::{Class, MemberKind, Origin, ReloadedSquad, Seat, TunedType, Who, CLASS_ARCHIVE, COGBURN, CONFED_MARINE, FERAL_MEANCAST_PACK_TYPE,
                             FILTHY, GONZALES, KINGMAN, LESSER_PRIEST_ZEALOT_TYPE, MOLOTOV, RED_HAND, RELOADED_SQUADS, SEER_SLAVE_ZEALOT_TYPE, SKULLS, SQUADS,
                             STOUT, SUBVERSIVE, SUPERMUTANT, TERRORIST, UGLY};
use super::character_type::CharacterType;
use super::hash::h;

/// The library of Reloaded's own deathmatch characters' types (`DEATHMATCH`): their place reads
/// "reloaded/dm", as the game's 20 deathmatch characters are types of mp_common's `dm` library
/// (game-options' `<character archetype-name>`), apart from the four member types each squad
/// deathmatch squad has in its own `sdm_*` library (see the module notes).
pub const DM_LIBRARY: &str = "dm";

/// The HUD slots' places round the radar, in words, for the lists (slot 1 - 4: FUN_000c84e0's top,
/// right, bottom and left, Tex's, Flint's, Brutus's and Hawk's places): what tells apart a squad's
/// member types of one character with the same guns in the map editor's NPC list (play_testtools.rs
/// `npc_list`: The Red Hand's two MK-ASLTs, the Feral Colonist Pack's three Colonists).
pub const SLOT_WORDS: [&str; 4] = ["top", "right", "bottom", "left"];

/// A HUD slot's word (`SLOT_WORDS`), "slot n" for one out of 1 - 4.
pub fn slot_word(slot: i64) -> String {
    usize::try_from(slot - 1).ok().and_then(|i| SLOT_WORDS.get(i)).map_or_else(|| format!("slot {slot}"), |w| w.to_string())
}

/// The name of a squad's member type: `<who>@<library>` (`Who::type_name` of the member, the
/// squad's library), with `:<slot>` after it where the squad seats `who` more than once (`twice`),
/// so each of its seats is a type of its own, as each squad deathmatch library has one type to a
/// slot and none twice ("mp_edward_kingman@terrorist_cell", "mp_red_hand@red_hand:2").
pub fn member_type_name(who: &str, library: &str, slot: i64, twice: bool) -> String {
    if twice { format!("{who}@{library}:{slot}") } else { format!("{who}@{library}") }
}

/// The Confed LZR-50: the weapon entry h_e5721941 (e06's objecttypes-e06.xml line 3920, and every
/// campaign archive's with it: e10, e13, e23, e34, m02 - m09, m14; no multiplayer archive has it),
/// its stringtable-name h_01192e48 "Confed LZR-50" (string-table-en.xml line 180): weapon-type 2, a
/// cannon, 99 rounds a clip, ammo-type 11, which no ammo item has: its clip recharges by itself, a
/// round a second (h_1d1e0e9c 1, `WeaponDef::ammo_regen`), as the Confed LZR-23's. It is the gun
/// e06's Feral Meancast h_19d569c9 carries (its `<inventory weapon-name>`, line 49), so it comes with
/// the Feral Meancast's base (`Game::load_type_assets` loads the weapons of the types it adds).
pub const CONFED_LZR_50: u32 = 0xE572_1941;

/// The deathmatch Feral Meancast's gun (`FERAL_MEANCAST_DM`): the Confed LZR-50 (`CONFED_LZR_50`),
/// the product owner's choice of 2026-12-19 ("give the meancast Confed LZR-50 for deathmatch", over
/// the RVG50 Minigun they named first); its type's own gun too. The Feral Outcast Pack's Feral
/// Meancast keeps the Sweeper V its preset gives it (character_class.rs `FERAL_OUTCAST_PACK`).
pub const FERAL_MEANCAST_DM_GUN: u32 = CONFED_LZR_50;

/// The Medkit each deathmatch type carries (`DM_MEDKITS` of it): h_192d5337, the 80-point Medkit,
/// the store's (5, 0) stack (play_inventory.rs `MEDKIT_INDEX`; its record in mp_common's
/// objecttypes-dm.xml line 1875: function-type 5 IFSET_GENERIC_HEALING, group-type 5, h_e5f51266 0,
/// h_0a811e94 80, stack-limit 25; mp1 - mp4 and mp6 - mp8 define it the same). Each of the game's
/// 20 deathmatch types has `<item count="1" name="h_192d5337"/>` in its `<inventory>`, beside its
/// ammo (objecttypes-dm.xml line 44 mp_tex, 105 mp_flint, 164 mp_brutus, 225 mp_hawk, 286 the Confed
/// Marine h_048b8580, 468 McTavish h_1e04e3d4, 769 the Seer Follower h_ec4569c4, 831 the Seer Priest
/// h_1a552c2a ... 1202 the Hunter Lord h_e49fda49), and the game's deathmatch characters start with
/// it (todo/206-phase take01 at 1.0 s: both players' item boxes on mp1 read "Medkit"); no squad
/// deathmatch type carries one (no h_192d5337 in objecttypes-sdm_*.xml). So each of Reloaded's own
/// deathmatch types carries one and its squads' member types none (`OwnType::make`), and a
/// deathmatch start puts the character's in its store (play_inventory.rs `type_medkits`), the game's
/// twenty's from their own lines as Reloaded's fourteen's: all 34 (the product owner's decisions of
/// 2026-12-19).
pub const DM_MEDKIT: u32 = 0x192D_5337;

/// How many of `DM_MEDKIT` a deathmatch type carries: the count on each of the game's 20 dm types'
/// lines (objecttypes-dm.xml, `<item count="1" ...>`).
pub const DM_MEDKITS: i64 = 1;

/// A deathmatch character of Reloaded's own that isn't a class: a tuning of a type of the data
/// (`TunedType`: its base, hit points, skill, name and picture), its type under a key of its own in
/// "reloaded/dm", with a HUD slot and guns of its own. The game's deathmatch types carry guns of
/// their own apart from their squad twins' (the dm Militia the MK-ASLT, sdm_ferg's the Saryl-45), so
/// its guns are never a squad's loadout.
#[derive(Clone, Copy, Debug)]
pub struct TunedDm {
    /// its key's name, as `Game::find_character_type` and the hooks take it ("mp_feral_meancast")
    pub key: &'static str,
    /// the tuning it takes, a squad member's (it plays as that member does)
    pub tuning: &'static TunedType,
    /// its HUD slot 1 - 4: its place round the radar (play.rs `seat_deathmatch_type`), its skull and
    /// its footsteps
    pub slot: i64,
    /// the guns it carries in place of its base's, None for its base's own
    pub guns: Option<&'static [u32]>,
    /// an ammo item its guns draw on and how many of it it carries, added to its base's items; None
    /// for none
    pub ammo: Option<(u32, i64)>,
}

/// The Feral Meancast as a deathmatch character of Reloaded's own (the product owner's request of
/// 2026-12-19: one of Select Character's own beside the classes), `mp_feral_meancast`
/// (h_117c2935, Reloaded's own name in the classes' `mp_<name>` style: the data has no deathmatch
/// Feral Meancast and no unlock flag for one among default-global-gameflags.xml's 26, only the cut
/// `feral_meancast.tga` picture). It takes the Feral Outcast Pack's tuning, so it plays as the
/// pack's does (e06's `feral meancast@e06` with 75 hp and McTavish's Tracking skill:
/// `FERAL_MEANCAST_PACK_TYPE`), at the slot the pack seats it in, 3 (Brutus's place at the bottom,
/// his skull and footsteps; a guess taken from the pack's seating, itself Reloaded's own: the one
/// squad that seats it gives no other, and e06's type h_19d569c9 has slot 0 and no skull,
/// objecttypes-e06.xml line 14), with its own gun
/// (`FERAL_MEANCAST_DM_GUN`, the Confed LZR-50) and no ammo item: the LZR-50's clip recharges by
/// itself (ammo-type 11 has no item), so the classes' rule for ammo (half the item's stack,
/// character_class.rs `AMMO_11MM`) has nothing to count.
pub const FERAL_MEANCAST_DM: TunedDm = TunedDm {
    key: "mp_feral_meancast",
    tuning: &FERAL_MEANCAST_PACK_TYPE,
    slot: 3,
    guns: Some(&[FERAL_MEANCAST_DM_GUN]),
    ammo: None,
};

/// The Seer Zealots' Lesser Priest as a deathmatch character of Reloaded's own (#832, by
/// `DEATHMATCH`'s rule: every character a Reloaded squad seats has a deathmatch type; the product
/// owner's decision of 2026-12-19: Select Character's, after the Feral Meancast),
/// `mp_lesser_priest` (h_f32ff55a, Reloaded's own name in the classes' `mp_<name>` style: the data
/// has no deathmatch Lesser Priest, only m02_a's campaign type h_e95d12ff and the cut
/// `lesserpriest.tga` picture). It takes the Seer Zealots' tuning, so it plays as the squad's does
/// (m02_a's type with the Seers' Phase, Reloaded's own portrait and the product owner's 70 hp:
/// character_class.rs `LESSER_PRIEST_ZEALOT_TYPE`), at the slot the squad seats it in, 2 (Flint's
/// place at the right, his skull and footsteps; a guess taken from the Seer Zealots' seating,
/// itself Reloaded's own, as the Feral Meancast's is from its pack's: the one squad that seats it
/// gives no other, and the data's type has slot 0 and no skull, objecttypes-m02_a.xml line 137),
/// with its type's own gun, as the squad gives it none: the
/// Psionic Blast h_0e450a2e (weapon-type 7, stringtable name h_f7e5426c, objecttypes-m02_a.xml
/// line 6128), and no ammo item: its ammo-count is -1, an infinite clip, as every weapon-type 7's
/// (play.rs's firing, FUN_0022fe00), and no ammo box of the data is ammo-type 15 (the
/// IFSET_AMMO_BOX items' h_e5f51266, their ammo type, is 1 - 8, 10 or 12).
pub const LESSER_PRIEST_DM: TunedDm = TunedDm {
    key: "mp_lesser_priest",
    tuning: &LESSER_PRIEST_ZEALOT_TYPE,
    slot: 2,
    guns: None,
    ammo: None,
};

/// The Seer Zealots' Seer Slave as a deathmatch character of Reloaded's own (#832, as
/// `LESSER_PRIEST_DM`: Select Character's last), `mp_seer_slave` (h_e1248570, Reloaded's own name:
/// the data has only m02_a's campaign type h_ec929d4c and the cut `slave.tga` picture). It takes the
/// Seer Zealots' tuning (character_class.rs `SEER_SLAVE_ZEALOT_TYPE`: the Phase, Reloaded's own
/// portrait, the product owner's 65 hp as of 2026-12-20, between Hawk's 50 and Tex's 70; 65 is not a game tier), at the slot the squad seats it in, 4 (Hawk's place at the
/// left, his skull and footsteps; a guess taken from the Seer Zealots' seating, as the Lesser
/// Priest's: the data's type has slot 0 and no skull, objecttypes-m02_a.xml line 201), with its type's
/// own gun: its Psionic Blast h_e885930e (weapon-type 7, stringtable name h_f7e5426c,
/// objecttypes-m02_a.xml line 6208), with an infinite clip (ammo-count -1, ammo-type 14) and so no
/// ammo item, as the Lesser Priest's.
pub const SEER_SLAVE_DM: TunedDm = TunedDm {
    key: "mp_seer_slave",
    tuning: &SEER_SLAVE_ZEALOT_TYPE,
    slot: 4,
    guns: None,
    ammo: None,
};

/// One of Reloaded's own deathmatch characters (`DEATHMATCH`).
#[derive(Clone, Copy, Debug)]
pub enum DmCharacter {
    /// a class: its own key's type at its home slot with its own guns (`Class::apply`)
    Class(&'static Class),
    /// a tuned type of the data with a slot and guns of its own (`TunedDm`)
    Tuned(&'static TunedDm),
}

impl DmCharacter {
    /// Its type's key's name ("mp_edward_kingman", "mp_feral_meancast").
    pub fn key_name(&self) -> &'static str {
        match *self {
            DmCharacter::Class(c) => c.key,
            DmCharacter::Tuned(t) => t.key,
        }
    }

    /// Its type's key: the hash of `key_name`, what `Rules::character_type` carries (play_menu.rs).
    pub fn type_key(&self) -> u32 {
        h(self.key_name())
    }

    /// Who it is made as: its class, or its tuning.
    pub fn who(&self) -> Who {
        match *self {
            DmCharacter::Class(c) => Who::Class(c),
            DmCharacter::Tuned(t) => Who::Tuned(t.tuning),
        }
    }

    /// Its name on the join page's Select Character, where its type isn't loaded (`Who::name`).
    pub fn name(&self) -> &'static str {
        self.who().name()
    }

    /// Its select picture's texture (`Who::picture`: the Feral Meancast's the cut roster's
    /// `feral_meancast.tga`, h_10b1e538).
    pub fn picture(&self) -> u32 {
        self.who().picture()
    }
}

/// The deathmatch Confed Marine's type, h_048b8580: mp_common's `dm` type of game-options'
/// `<character archetype-name="h_048b8580" h_fa8c572a="h_fe5ef6c4">` (objecttypes-dm.xml: its
/// Medkit on line 286; the Bower 20), Select Character's fifth (value 4, play_multiplayer_menu.rs
/// `deathmatch_character`), "mp_confed_marine" by its hash. Its squad twin h_fe5ef6c4 of sdm_ferg is
/// what the V-Squad's Confed Marine class is made from (character_class.rs `CONFED_MARINE`). Read
/// through `GAME_DM_TWINS`: the V-Squad is locked on SELECT SQUAD until this character is unlocked
/// (#740, play_multiplayer_menu.rs `own_seat_characters`).
pub const CONFED_MARINE_DM: u32 = 0x048B_8580;

/// The classes whose deathmatch character is one of the game's own twenty, not one of Reloaded's
/// (#843, the product owner's decision of 2026-12-19: Select Character showed two Confed Marines),
/// each with the key of the game's `dm` type that is it: the V-Squad's Confed Marine, made from
/// sdm_ferg's Confed Marine h_fe5ef6c4, has the dm Confed Marine `CONFED_MARINE_DM`, that type's
/// twin by game-options (the module notes), as sdm_ferg's McTavish and Gunthar Ghent, the McTavish
/// Clan's and Ghent's Crew's leaders, have the dm McTavish h_1e04e3d4 and Gunthar Ghent h_1dc1aa6d.
/// Such a class has no type in "reloaded/dm" and isn't in `DEATHMATCH`; it keeps its seats in its
/// squads, and its own key names one of them (`OLD_KEYS`). Select Character lists the game's twenty and
/// `DEATHMATCH` by themselves; this records why the class isn't in `DEATHMATCH` (the test
/// `every_squad_character_has_a_deathmatch_type` checks the rule by it), and SELECT SQUAD's lock reads
/// it (`game_dm_twin`): a squad seating the class needs the game character unlocked (#740).
pub const GAME_DM_TWINS: [(&Class, u32); 1] = [(&CONFED_MARINE, CONFED_MARINE_DM)];

/// The game's own `dm` type that is the deathmatch character of `class` (`GAME_DM_TWINS`), if its
/// deathmatch character is one of the game's: the character whose unlock a squad seating the class needs
/// (#740, play_multiplayer_menu.rs `own_seat_characters`), and the tests' rule.
pub fn game_dm_twin(class: &Class) -> Option<u32> {
    GAME_DM_TWINS.iter().find(|(c, _)| c.key == class.key).map(|&(_, k)| k)
}

/// The keys of a class of `GAME_DM_TWINS` (#843), its deathmatch type's in "reloaded/dm" from #832
/// until #843 (`mp_vsquad_marine`, h_186ff89d, and before #832 the class's one type), each with the
/// name of the squad's member type it names now: the V-Squad's Confed Marine at Tex's place
/// (`mp_vsquad_marine@v_squad`, the class at its home slot 1 with its own guns, as its dm type was,
/// but in "reloaded/v_squad" and with no Medkit). So an editor map saved before #843, a hook
/// (`BF_TEST_NPC=mp_vsquad_marine`) and the V-Squad member's fallback (character_class.rs
/// `ReloadedSquad::members`: a class seat falls back to its class's own key) still make a type by
/// it: a copy of that member type under the old key (`OwnOf::Old`), which the lists leave out
/// (`OwnType::listed`: the NPC menu, the squad menu and the map editor's NPC tool,
/// play_testtools.rs `npc_list`), so they show the member type once, under its squad.
pub const OLD_KEYS: [(&str, &str); 1] = [(CONFED_MARINE.key, "mp_vsquad_marine@v_squad")];

/// Reloaded's own deathmatch characters, the join page's Select Character after the game's 20
/// (play_multiplayer_menu.rs `CLASS_CHOICE_FIRST` on, values 20 - 33): the classes in `CLASSES`'
/// order but for those whose deathmatch character is the game's (`GAME_DM_TWINS`: the V-Squad's
/// Confed Marine, #843), so eleven, then the Feral Meancast (the product owner's request of
/// 2026-12-19), the Lesser Priest and the Seer Slave. Each is one type in "reloaded/dm". The rule is
/// the game's: its 20 deathmatch characters are the 20 members of its five squads (each a type of
/// `dm` with a twin in the squad's `sdm_*` library: the module notes), so every character a Reloaded
/// squad seats has a deathmatch character, the game's own for a type of the game's squads (sdm_ferg's
/// McTavish has the dm McTavish h_1e04e3d4) and for a class made from one (the V-Squad's Confed
/// Marine, `GAME_DM_TWINS`), one of these for a class or a tuned type of Reloaded's (the Feral
/// Outcast Pack's Feral Meancast, the Seer Zealots' Lesser Priest and Seer Slave). A new one is one
/// entry here: a `Class`, or a `TunedDm` (the test `every_squad_character_has_a_deathmatch_type`
/// names a squad's character that has none).
pub const DEATHMATCH: [DmCharacter; 14] = [
    DmCharacter::Class(&KINGMAN),
    DmCharacter::Class(&SUBVERSIVE),
    DmCharacter::Class(&RED_HAND),
    DmCharacter::Class(&TERRORIST),
    DmCharacter::Class(&SUPERMUTANT),
    DmCharacter::Class(&MOLOTOV),
    DmCharacter::Class(&UGLY),
    DmCharacter::Class(&FILTHY),
    DmCharacter::Class(&GONZALES),
    DmCharacter::Class(&STOUT),
    DmCharacter::Class(&COGBURN),
    DmCharacter::Tuned(&FERAL_MEANCAST_DM),
    DmCharacter::Tuned(&LESSER_PRIEST_DM),
    DmCharacter::Tuned(&SEER_SLAVE_DM),
];

impl Who {
    /// The name its member types are named by in each squad that seats it (`member_type_name`): a
    /// class's key ("mp_terrorist"), a type of the data's name before its `@` ("militia"), a tuned
    /// type's key before its `@` ("feral meancast").
    pub fn type_name(&self) -> &'static str {
        let before_at = |s: &'static str| s.split('@').next().unwrap_or(s);
        match *self {
            Who::Class(c) => c.key,
            Who::Type { kind, .. } => before_at(kind),
            Who::Tuned(t) => before_at(t.key),
        }
    }

    /// Its name on the front end's pages (`Class::name`, or the type's).
    pub fn name(&self) -> &'static str {
        match *self {
            Who::Class(c) => c.name,
            Who::Type { name, .. } => name,
            Who::Tuned(t) => t.name,
        }
    }

    /// Its select picture's texture (`Class::picture`, or the type's).
    pub fn picture(&self) -> u32 {
        match *self {
            Who::Class(c) => c.picture,
            Who::Type { picture, .. } => picture,
            Who::Tuned(t) => t.picture,
        }
    }

    /// The type of the data its types are made from, as `Game::find_character_type` names it, and
    /// what a match loads for it (play.rs `load_match_squads`): a class's base ("terrorist@m03_c"),
    /// a tuned type's base ("feral meancast@e06"), else the data's type itself
    /// ("mctavish@mp_common/sdm_ferg": its squad library).
    pub fn source(&self) -> &'static str {
        match *self {
            Who::Class(c) => c.base,
            Who::Type { kind, .. } => kind,
            Who::Tuned(t) => t.base,
        }
    }
}

impl ReloadedSquad {
    /// Who sits at each of its four places in `OWN_PLACES`' order, with the HUD slot it takes there
    /// and the guns it carries in place of its own: a class squad's seats (in their slots' order,
    /// 1 - 4; no loadout: each class carries its own guns), a preset's members (the n-th at slot n,
    /// its loadout).
    pub fn seats(&self) -> [(Who, i64, Option<&'static [u32]>); 4] {
        match self {
            ReloadedSquad::Classes(s) => s.members.map(|seat| (Who::Class(seat.class), seat.slot, None)),
            ReloadedSquad::Preset(s) => std::array::from_fn(|i| (s.members[i].who, i as i64 + 1, s.members[i].guns)),
        }
    }

    /// The names of its four member types, in `OWN_PLACES`' order (`member_type_name`): a class
    /// squad's agree with `Squad::type_name`.
    pub fn member_type_names(&self) -> [String; 4] {
        let seats = self.seats();
        std::array::from_fn(|i| {
            let (who, slot, _) = seats[i];
            let twice = seats.iter().filter(|s| s.0.type_name() == who.type_name()).count() > 1;
            member_type_name(who.type_name(), self.library(), slot, twice)
        })
    }
}

impl Class {
    /// Its seat in its home squad (`Class::library`, at `Class::slot`), whose reason its deathmatch
    /// type's slot gives in the logs (`OwnType::slot_why`).
    pub fn home_seat(&self) -> Option<&'static Seat> {
        SQUADS.iter().find(|s| s.library == self.library)?.members.iter().find(|m| m.class.key == self.key && m.slot == self.slot)
    }
}

impl Game {
    /// The loaded type a `MemberKind` names (`SquadMember::fallback`, whose guns a member whose
    /// loadout can't be held carries: play_bots.rs `team_squad`), if it is loaded, as
    /// `Game::member_type` finds a member's.
    pub fn kind_type(&self, kind: MemberKind) -> Option<u32> {
        match kind {
            MemberKind::Key(k) => self.character_types.contains_key(&k).then_some(k),
            MemberKind::Named(s) => self.find_character_type(s),
        }
    }
}

/// What one of Reloaded's own types is (`OwnType::of`).
#[derive(Clone, Copy, Debug)]
pub enum OwnOf {
    /// a deathmatch character's (`DEATHMATCH`)
    Dm(DmCharacter),
    /// a squad's member type: the squad (a `RELOADED_SQUADS` index) and its place in `OWN_PLACES`'
    /// order (`ReloadedSquad::members`)
    Member(usize, usize),
    /// a copy of a squad's member type (as `Member`) under an old key (`OLD_KEYS`, #843), left out of
    /// the lists (`OwnType::listed`)
    Old(usize, usize),
}

/// One of the types Reloaded makes (`own_types`): a deathmatch character's, in "reloaded/dm", or a
/// squad's member type, in "reloaded/<library>". `Game::add_classes` makes each whose base is
/// loaded (`make`).
#[derive(Clone, Debug)]
pub struct OwnType {
    /// its key's name ("mp_edward_kingman", "mp_terrorist@ghents_crew:3")
    pub name: String,
    /// its key: the hash of `name`
    pub key: u32,
    /// what it is
    pub of: OwnOf,
}

impl OwnType {
    /// Whether the lists show it (the NPC menu, the squad menu and the map editor's NPC tool:
    /// play_testtools.rs `npc_list`): every one but an old key's copy of a member type (`OLD_KEYS`,
    /// #843), whose member type they show.
    pub fn listed(&self) -> bool {
        !matches!(self.of, OwnOf::Old(..))
    }

    /// Its squad (a member type's), else None.
    pub fn squad(&self) -> Option<ReloadedSquad> {
        match self.of {
            OwnOf::Member(s, _) | OwnOf::Old(s, _) => RELOADED_SQUADS.get(s).copied(),
            OwnOf::Dm(_) => None,
        }
    }

    /// Its library: `DM_LIBRARY` for a deathmatch character's, its squad's for a member type.
    pub fn library(&self) -> &'static str {
        self.squad().map_or(DM_LIBRARY, |s| s.library())
    }

    /// Who it is made as: its class, its tuning or its type of the data.
    pub fn who(&self) -> Who {
        match self.of {
            OwnOf::Dm(d) => d.who(),
            OwnOf::Member(s, i) | OwnOf::Old(s, i) => RELOADED_SQUADS[s].seats()[i].0,
        }
    }

    /// Its HUD slot 1 - 4: a class's home slot, a `TunedDm`'s, a member type's seat's.
    pub fn slot(&self) -> i64 {
        match self.of {
            OwnOf::Dm(DmCharacter::Class(c)) => c.slot,
            OwnOf::Dm(DmCharacter::Tuned(t)) => t.slot,
            OwnOf::Member(s, i) | OwnOf::Old(s, i) => RELOADED_SQUADS[s].seats()[i].1,
        }
    }

    /// The guns it carries in place of its base's: a `TunedDm`'s own, a member type's seat's
    /// loadout; None for a class's deathmatch type (its own guns, `Class::apply`), a class squad's
    /// seat (the class's own) and a seat with no loadout (its type's own).
    pub fn guns(&self) -> Option<&'static [u32]> {
        match self.of {
            OwnOf::Dm(DmCharacter::Class(_)) => None,
            OwnOf::Dm(DmCharacter::Tuned(t)) => t.guns,
            OwnOf::Member(s, i) | OwnOf::Old(s, i) => RELOADED_SQUADS[s].seats()[i].2,
        }
    }

    /// An ammo item it carries besides its base's (a `TunedDm`'s), and how many.
    pub fn ammo(&self) -> Option<(u32, i64)> {
        match self.of {
            OwnOf::Dm(DmCharacter::Tuned(t)) => t.ammo,
            _ => None,
        }
    }

    /// The type of the data it is made from, as `Game::find_character_type` names it (`Who::source`).
    pub fn base(&self) -> &'static str {
        self.who().source()
    }

    /// The class it is made as, if it is one's.
    pub fn class(&self) -> Option<&'static Class> {
        match self.who() {
            Who::Class(c) => Some(c),
            _ => None,
        }
    }

    /// The tuning it is made with, if it is a tuned type's.
    pub fn tuned(&self) -> Option<&'static TunedType> {
        match self.who() {
            Who::Tuned(t) => Some(t),
            _ => None,
        }
    }

    /// Where its slot came from, for `Class::report`: a class squad's seat's reason, the class's home
    /// seat's for its deathmatch type, the preset's places for a preset's member; None for a
    /// `TunedDm`.
    pub fn slot_why(&self) -> Option<(Origin, &'static str)> {
        match self.of {
            OwnOf::Dm(DmCharacter::Class(c)) => c.home_seat().map(|s| (s.origin, s.why)),
            OwnOf::Dm(DmCharacter::Tuned(_)) => None,
            OwnOf::Member(s, i) | OwnOf::Old(s, i) => match RELOADED_SQUADS[s] {
                ReloadedSquad::Classes(squad) => squad.members.get(i).map(|m| (m.origin, m.why)),
                ReloadedSquad::Preset(_) => Some((Origin::Guess, "its place in the preset (`OwnSquad::members`: the request's order, or the product owner's reseating)")),
            },
        }
    }

    /// The type it is, made from `base` (the type its `base` names, loaded): a class by the rule at
    /// its slot (`Class::apply_seated`), a tuned type with its hit points and skill
    /// (`TunedType::apply`), a type of the data as it is; each under its key in
    /// "reloaded/<library>" with its slot (`footstep_type`: its place round the radar and its
    /// footsteps) and the slot's skull (`SKULLS`), as each squad deathmatch type carries its slot's,
    /// then the guns it carries in place of the base's (`guns`) and its ammo item (`ammo`), and the
    /// Medkit as the game's types have it: one (`DM_MEDKIT`, `DM_MEDKITS`) to a deathmatch type,
    /// none to a member type, whatever the base carries. The rest is the base's.
    pub fn make(&self, base: &CharacterType) -> CharacterType {
        let (library, slot) = (self.library(), self.slot());
        let mut t = match self.who() {
            Who::Class(c) => c.apply_seated(base, self.key, library, slot),
            Who::Tuned(tuning) => tuning.apply(base),
            Who::Type { .. } => base.clone(),
        };
        t.key = self.key;
        t.archive = CLASS_ARCHIVE.to_string();
        t.library = library.to_string();
        t.footstep_type = slot;
        t.skull = usize::try_from(slot - 1).ok().and_then(|i| SKULLS.get(i)).copied().unwrap_or(0);
        if let Some(guns) = self.guns() {
            t.weapons = guns.to_vec();
        }
        if let Some(ammo) = self.ammo().filter(|a| !t.items.iter().any(|&(i, _)| i == a.0)) {
            t.items.push(ammo);
        }
        t.items.retain(|&(i, _)| i != DM_MEDKIT);
        if matches!(self.of, OwnOf::Dm(_)) {
            t.items.push((DM_MEDKIT, DM_MEDKITS));
        }
        t
    }
}

/// Every type Reloaded makes, in the order `Game::add_classes` adds them: its deathmatch characters'
/// (`DEATHMATCH`, under their own keys), then each squad's four member types (`RELOADED_SQUADS` in
/// order, each squad's in `OWN_PLACES`' order: `ReloadedSquad::member_type_names`), then the copies
/// of member types under the old keys (`OLD_KEYS`, #843). Made once.
pub fn own_types() -> &'static [OwnType] {
    static TYPES: std::sync::OnceLock<Vec<OwnType>> = std::sync::OnceLock::new();
    TYPES.get_or_init(|| {
        let mut out: Vec<OwnType> = DEATHMATCH.iter().map(|&d| OwnType { name: d.key_name().to_string(), key: d.type_key(), of: OwnOf::Dm(d) }).collect();
        for (s, squad) in RELOADED_SQUADS.iter().enumerate() {
            for (i, name) in squad.member_type_names().into_iter().enumerate() {
                out.push(OwnType { key: h(&name), name, of: OwnOf::Member(s, i) });
            }
        }
        for (old, member) in OLD_KEYS {
            let of = out.iter().find(|t| t.name == member).map(|t| t.of);
            if let Some(OwnOf::Member(s, i)) = of {
                out.push(OwnType { name: old.to_string(), key: h(old), of: OwnOf::Old(s, i) });
            }
        }
        out
    })
}

/// The key the lists show for the type `type_key` (`OwnType::listed`): an old key's copy's member
/// type (`OLD_KEYS`, #843: `mp_vsquad_marine` gives `mp_vsquad_marine@v_squad`), else `type_key`
/// itself. A hook naming the old key finds its row by it (play_testsquad.rs `BF_TEST_SQUAD_PICK`).
pub fn listed_key(type_key: u32) -> u32 {
    match own_type(type_key).map(|o| o.of) {
        Some(OwnOf::Old(s, i)) => h(&RELOADED_SQUADS[s].member_type_names()[i]),
        _ => type_key,
    }
}

/// The one of Reloaded's own types whose key is `type_key` (`own_types`), if one is.
pub fn own_type(type_key: u32) -> Option<&'static OwnType> {
    static INDEX: std::sync::OnceLock<std::collections::HashMap<u32, usize>> = std::sync::OnceLock::new();
    let index = INDEX.get_or_init(|| own_types().iter().enumerate().map(|(i, t)| (t.key, i)).collect());
    index.get(&type_key).map(|&i| &own_types()[i])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bf::character::SkillData;
    use crate::bf::character_class::*;

    /// A campaign type to make Reloaded's types from: 300 hp, no slot or skull, one gun and an item.
    fn base(key: u32) -> CharacterType {
        CharacterType {
            key, archive: "e06".into(), library: "e06".into(), label: 7, hitpoints: 300.0, weapons: vec![CONFED_LZR_50], items: vec![(0xE8C6_7904, 5)],
            footstep_type: 0, skull: 0, max_stamina: 100.0,
            skill: Some(SkillData { skill_set: 0, max_stamina: 100.0, radar_range: 30.0, ..Default::default() }),
            ..Default::default()
        }
    }

    /// Select Character's own fourteen: the classes in `CLASSES`' order but the V-Squad's Confed
    /// Marine (#843), each its own key, then the Feral Meancast, `mp_feral_meancast`, with the cut
    /// roster's picture, and the Seer Zealots' Lesser Priest and Seer Slave with theirs.
    #[test]
    fn the_deathmatch_characters_are_eleven_classes_then_the_tuned_ones() {
        let classes: Vec<&Class> = CLASSES.iter().copied().filter(|c| game_dm_twin(c).is_none()).collect();
        assert_eq!(classes.len(), 11);
        for (d, c) in DEATHMATCH.iter().zip(&classes) {
            assert!(matches!(d, DmCharacter::Class(k) if k.key == c.key), "{}", c.key);
            assert_eq!((d.type_key(), d.name(), d.picture()), (c.type_key(), c.name, c.picture));
        }
        let fm = DEATHMATCH[11];
        assert_eq!((fm.key_name(), fm.type_key(), fm.name(), fm.picture()), ("mp_feral_meancast", 0x117C_2935, "Feral Meancast", 0x10B1_E538));
        // (the product owner's gun of 2026-12-19: the Confed LZR-50, e06's h_e5721941)
        assert_eq!((FERAL_MEANCAST_DM_GUN, FERAL_MEANCAST_DM.guns, FERAL_MEANCAST_DM.ammo), (0xE572_1941, Some(&[CONFED_LZR_50][..]), None));
        let (priest, slave) = (DEATHMATCH[12], DEATHMATCH[13]);
        assert_eq!((priest.key_name(), priest.type_key(), priest.name(), priest.picture()), ("mp_lesser_priest", 0xF32F_F55A, "Lesser Priest", 0xE155_5C19));
        assert_eq!((slave.key_name(), slave.type_key(), slave.name(), slave.picture()), ("mp_seer_slave", 0xE124_8570, "Seer Slave", 0xE848_500E));
        assert_eq!(DEATHMATCH.len(), 14);
        assert!(DEATHMATCH.iter().all(|d| d.key_name() != CONFED_MARINE.key && d.name() != "Confed Marine"), "one Confed Marine: the game's");
    }

    /// The V-Squad's Confed Marine's deathmatch character is the game's dm Confed Marine (#843):
    /// "mp_confed_marine", h_048b8580, the twin of sdm_ferg's Confed Marine the class is made from.
    /// It has no type in "reloaded/dm"; its old key names a copy of its V-Squad member type, left out
    /// of the lists, and its seat in the V-Squad is as before.
    #[test]
    fn the_v_squads_confed_marine_is_the_games_dm_confed_marine() {
        assert_eq!(h("mp_confed_marine"), CONFED_MARINE_DM);
        assert_eq!(game_dm_twin(&CONFED_MARINE), Some(0x048B_8580));
        assert_eq!(CONFED_MARINE.base, "confed marine@mp_common/sdm_ferg");
        assert!(CLASSES.iter().filter(|c| c.key != CONFED_MARINE.key).all(|c| game_dm_twin(c).is_none()));
        // (no type of it in reloaded/dm)
        assert!(own_types().iter().filter(|o| o.library() == DM_LIBRARY).all(|o| o.class().is_none_or(|c| c.key != CONFED_MARINE.key)));
        // (its seat in the V-Squad: Tex's place, falling back to the class's own key)
        let v = ReloadedSquad::Classes(&V_SQUAD);
        let (members, names) = (v.members(), v.member_type_names());
        assert_eq!((names[0].as_str(), members[0].fallback), ("mp_vsquad_marine@v_squad", MemberKind::Key(h("mp_vsquad_marine"))));
        let member = own_type(h("mp_vsquad_marine@v_squad")).expect("the V-Squad's marine");
        assert!(member.listed() && matches!(member.of, OwnOf::Member(..)));
        assert_eq!((member.library(), member.slot(), member.guns()), ("v_squad", 1, None));
        // (the old key: the member type again under it, unlisted)
        assert_eq!(OLD_KEYS, [("mp_vsquad_marine", "mp_vsquad_marine@v_squad")]);
        let old = own_type(h("mp_vsquad_marine")).expect("the class's old key");
        assert!(!old.listed() && matches!(old.of, OwnOf::Old(..)));
        assert_eq!((old.library(), old.slot(), old.guns(), old.base(), old.class().map(|c| c.key)),
                   ("v_squad", 1, None, "confed marine@mp_common/sdm_ferg", Some(CONFED_MARINE.key)));
        let (a, b) = (old.make(&base(0x1111)), member.make(&base(0x1111)));
        assert_eq!((a.key, b.key), (h("mp_vsquad_marine"), h("mp_vsquad_marine@v_squad")));
        assert_eq!(format!("{:?}", CharacterType { key: 0, ..a.clone() }), format!("{:?}", CharacterType { key: 0, ..b }), "the same type but for its key");
        assert!(!a.items.iter().any(|&(i, _)| i == DM_MEDKIT), "no deathmatch type's Medkit");
        assert_eq!(own_types().iter().filter(|o| !o.listed()).count(), OLD_KEYS.len());
        // (the lists' key for it: the member type's; any other key is its own)
        assert_eq!(listed_key(h("mp_vsquad_marine")), h("mp_vsquad_marine@v_squad"));
        assert_eq!((listed_key(h("mp_vsquad_marine@v_squad")), listed_key(CONFED_MARINE_DM)), (h("mp_vsquad_marine@v_squad"), CONFED_MARINE_DM));
    }

    /// The game's rule (`DEATHMATCH`): every character a Reloaded squad seats has a deathmatch
    /// character, a class or a tuned type its own in Select Character, a type of the game's squad
    /// libraries the game's own (its twin in mp_common's `dm`: the 20 squad types and the 20
    /// deathmatch types are the same characters), and so a class made from one of those types (the
    /// V-Squad's Confed Marine, `GAME_DM_TWINS`, #843); each class is one or the other, never both.
    #[test]
    fn every_squad_character_has_a_deathmatch_type() {
        let listed = |c: &Class| DEATHMATCH.iter().any(|d| matches!(d, DmCharacter::Class(k) if k.key == c.key));
        for s in RELOADED_SQUADS {
            for (who, _, _) in s.seats() {
                let has = match who {
                    Who::Class(c) => listed(c) || game_dm_twin(c).is_some(),
                    Who::Tuned(t) => DEATHMATCH.iter().any(|d| matches!(d, DmCharacter::Tuned(k) if k.tuning.key == t.key)),
                    Who::Type { kind, .. } => kind.contains("@mp_common/sdm_"),
                };
                assert!(has, "{} of {} has no deathmatch type: one `DEATHMATCH` entry gives it one", who.name(), s.library());
            }
        }
        for c in CLASSES {
            assert_ne!(listed(c), game_dm_twin(c).is_some(), "{}: Select Character's or the game's", c.key);
        }
        for (c, _) in GAME_DM_TWINS {
            assert!(c.base.contains("@mp_common/sdm_"), "{}: the game's deathmatch character is its base's twin", c.key);
        }
    }

    /// Every type Reloaded makes has a name and a key of its own: the fourteen deathmatch types,
    /// then four member types to each squad, then the old keys' copies; the keys a saved map may hold
    /// from before #832 and #843 are still made (the classes' own, now their deathmatch types but the
    /// V-Squad's Confed Marine's, its V-Squad member type again; the Kingman Posse's four and the
    /// Feral Outcast Pack's Feral Meancast, h_031a81b8).
    #[test]
    fn every_own_type_has_a_name_and_a_key_of_its_own_and_the_old_keys_stay() {
        let all = own_types();
        assert_eq!(all.len(), DEATHMATCH.len() + 4 * RELOADED_SQUADS.len() + OLD_KEYS.len());
        let mut names: Vec<&str> = all.iter().map(|t| t.name.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), all.len(), "a name twice");
        let mut keys: Vec<u32> = all.iter().map(|t| t.key).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), all.len(), "a key twice");
        for t in all {
            assert_eq!(own_type(t.key).map(|o| o.name.as_str()), Some(t.name.as_str()));
            assert_eq!(t.key, h(&t.name));
        }
        // (the old keys)
        for c in CLASSES {
            let own = own_type(c.type_key()).expect("a class's own key");
            if game_dm_twin(c).is_some() {
                // (#843: the V-Squad's Confed Marine's, its member type again)
                assert!(matches!(own.of, OwnOf::Old(..)) && own.class().is_some_and(|k| k.key == c.key) && own.library() == c.library, "{}", c.key);
            } else {
                assert!(matches!(own.of, OwnOf::Dm(DmCharacter::Class(k)) if k.key == c.key) && own.library() == DM_LIBRARY, "{}", c.key);
            }
        }
        for (key, slot) in [("mp_edward_kingman@kingman_posse", 1), ("mp_supermutant@kingman_posse", 2), ("mp_mutant_ugly@kingman_posse", 3), ("mp_subversive_marine@kingman_posse", 4)] {
            let own = own_type(h(key)).unwrap_or_else(|| panic!("{key}"));
            assert_eq!((own.library(), own.slot()), ("kingman_posse", slot), "{key}");
        }
        assert_eq!(h(FERAL_MEANCAST_PACK_KEY), 0x031A_81B8);
        let pack = own_type(h(FERAL_MEANCAST_PACK_KEY)).expect("the pack's Feral Meancast");
        assert_eq!((pack.library(), pack.slot(), pack.guns()), ("feral_outcast_pack", 3, Some(&[SWEEPER_V][..])));
        for (key, slot) in [(LESSER_PRIEST_ZEALOT_KEY, 2), (SEER_SLAVE_ZEALOT_KEY, 4)] {
            let own = own_type(h(key)).unwrap_or_else(|| panic!("{key}"));
            assert_eq!((own.library(), own.slot(), own.guns(), own.tuned().map(|t| t.key)), ("seer_zealots", slot, None, Some(key)), "{key}");
        }
        // (the two Seers' deathmatch types, apart from their squad's)
        for (key, tuning, slot) in [("mp_lesser_priest", LESSER_PRIEST_ZEALOT_KEY, 2), ("mp_seer_slave", SEER_SLAVE_ZEALOT_KEY, 4)] {
            let own = own_type(h(key)).unwrap_or_else(|| panic!("{key}"));
            assert!(matches!(own.of, OwnOf::Dm(DmCharacter::Tuned(_))), "{key}");
            assert_eq!((own.library(), own.slot(), own.guns(), own.tuned().map(|t| t.key)), (DM_LIBRARY, slot, None, Some(tuning)), "{key}");
        }
        assert!(own_type(h("mp_tex")).is_none());
    }

    /// A squad's member types are named by who sits there and the squad's library, and by the slot
    /// too where the squad seats one character more than once.
    #[test]
    fn a_squad_seating_a_character_twice_names_each_seat_by_its_slot() {
        let names = |s: &ReloadedSquad| s.member_type_names().to_vec();
        assert_eq!(names(&ReloadedSquad::Classes(&TERRORIST_CELL)), ["mp_edward_kingman@terrorist_cell", "mp_terrorist@terrorist_cell", "mp_red_hand@terrorist_cell", "mp_subversive_marine@terrorist_cell"]);
        assert_eq!(names(&ReloadedSquad::Preset(&RED_HAND_SQUAD)), ["mp_red_hand@red_hand:1", "mp_red_hand@red_hand:2", "mp_red_hand@red_hand:3", "mp_red_hand@red_hand:4"]);
        assert_eq!(names(&ReloadedSquad::Preset(&GHENTS_CREW)), ["gunthar ghent@ghents_crew", "mp_terrorist@ghents_crew:2", "mp_terrorist@ghents_crew:3", "mp_terrorist@ghents_crew:4"]);
        assert_eq!(names(&ReloadedSquad::Preset(&FERAL_OUTCAST_PACK)), ["outcast shaman@feral_outcast_pack", "feral outcast@feral_outcast_pack:2", "feral meancast@feral_outcast_pack", "feral outcast@feral_outcast_pack:4"]);
        assert_eq!(names(&ReloadedSquad::Preset(&HUNTER_LODGE)), ["hunter lord@hunter_lodge", "shrike hound@hunter_lodge:2", "shrike hound@hunter_lodge:3", "shrike hound@hunter_lodge:4"]);
        assert_eq!(names(&ReloadedSquad::Preset(&SHRIKE_ASSAULT_TEAM)), ["shrike heavy@shrike_assault_team:1", "shrike heavy@shrike_assault_team:2", "shrike soldier@shrike_assault_team:3",
                                                                       "shrike soldier@shrike_assault_team:4"]);
        assert_eq!(names(&ReloadedSquad::Preset(&SEER_ZEALOTS)), ["seer priest@seer_zealots", LESSER_PRIEST_ZEALOT_KEY, "seer follower@seer_zealots", SEER_SLAVE_ZEALOT_KEY]);
        // (a tuned member's member type is named by its tuning's key, so the key the hooks and a
        // saved map name it by is its type's)
        for s in RELOADED_SQUADS {
            for ((who, _, _), n) in s.seats().iter().zip(s.member_type_names()) {
                if let Who::Tuned(t) = who {
                    assert_eq!(t.key, n, "{}", s.library());
                }
            }
        }
        // (a class squad's names are `Squad::type_name`'s)
        for s in SQUADS {
            assert_eq!(names(&ReloadedSquad::Classes(s)), s.members.map(|m| s.type_name(&m)).to_vec(), "{}", s.name);
        }
        // (each member plays its member type)
        for s in RELOADED_SQUADS {
            let (members, names) = (s.members(), s.member_type_names());
            for (m, n) in members.iter().zip(&names) {
                assert_eq!(m.kind, MemberKind::Key(h(n)), "{n}");
            }
        }
    }

    /// The product owner's #862 hit points reach both deathmatch and squad types through the same
    /// tuning, without changing their campaign bases.
    #[test]
    fn the_rebalanced_types_have_their_own_hit_points_in_both_modes() {
        for (dm, squad, hp) in [
            ("mp_red_hand", "mp_red_hand@terrorist_cell", 75.0),
            ("mp_mutant_molotov", "mp_mutant_molotov@mutant_horde", 65.0),
            ("mp_terrorist", "mp_terrorist@terrorist_cell", 65.0),
            ("mp_seer_slave", "seer slave@seer_zealots", 65.0),
        ] {
            let data = base(0x1111);
            for key in [dm, squad] {
                let t = own_type(h(key)).unwrap_or_else(|| panic!("{key}")).make(&data);
                assert_eq!(t.hitpoints, hp, "{key}");
            }
            assert_eq!(data.hitpoints, 300.0);
        }
    }

    /// A member type is the member made at its seat: the seat's slot, footsteps and skull, the
    /// squad's loadout for it, and the rest its class's or its type's; the deathmatch type of the
    /// same class keeps its own guns.
    #[test]
    fn a_member_type_takes_its_seats_slot_skull_and_loadout() {
        // Ghent's Crew's Terrorist with the A10 Bioreactive, at Brutus's place
        let own = own_type(h("mp_terrorist@ghents_crew:3")).expect("Ghent's Crew's third");
        let t = own.make(&base(0x1111));
        assert_eq!((t.key, t.place().as_str(), t.footstep_type, t.skull), (h("mp_terrorist@ghents_crew:3"), "reloaded/ghents_crew", 3, h("skull_brutus.tga")));
        assert_eq!((t.hitpoints, t.weapons.clone(), t.player_type), (TERRORIST.hitpoints, vec![A10_BIOREACTIVE], true));
        assert!(t.is_own() && t.is_class() && !t.is_tuned());
        // the Terrorist's deathmatch type carries the class's own guns, whatever a squad gives it
        let dm = own_type(TERRORIST.type_key()).expect("the Terrorist's own").make(&base(0x1111));
        assert_eq!((dm.place().as_str(), dm.footstep_type, dm.weapons.clone()), ("reloaded/dm", TERRORIST.slot, TERRORIST.apply(&base(0x1111)).weapons));
        assert!(dm.weapons.iter().all(|w| *w != A10_BIOREACTIVE));
        // a type of the data at a seat: the Ferguson Militias' Militia with the Saryl-45 at Hawk's
        // place, the data's hit points and the rest kept
        let militia = own_type(h("militia@ferguson_militias:4")).expect("the fourth Militia").make(&base(0x2222));
        assert_eq!((militia.place().as_str(), militia.footstep_type, militia.skull, militia.hitpoints), ("reloaded/ferguson_militias", 4, h("skull_hawk.tga"), 300.0));
        assert_eq!((militia.weapons.clone(), militia.items.clone(), militia.label), (vec![SARYL_45], vec![(0xE8C6_7904, 5)], 7));
        assert!(militia.is_own() && !militia.is_class() && !militia.is_tuned());
        // the Outcast Shaman keeps its type's guns (its preset gives none), as the Hunter Lodge's
        // hounds do; the Hunter Lord carries the PU Cutter at the top
        let shaman = own_type(h("outcast shaman@feral_outcast_pack")).expect("the pack's leader");
        assert_eq!((shaman.guns(), shaman.make(&base(0x3333)).weapons), (None, vec![CONFED_LZR_50]));
        let hound = own_type(h("shrike hound@hunter_lodge:3")).expect("a hound").make(&base(0x5555));
        assert_eq!((hound.footstep_type, hound.skull, hound.weapons.clone()), (3, h("skull_brutus.tga"), vec![CONFED_LZR_50]));
        let lord = own_type(h("hunter lord@hunter_lodge")).expect("the lord").make(&base(0x6666));
        assert_eq!((lord.place().as_str(), lord.footstep_type, lord.skull, lord.weapons.clone()), ("reloaded/hunter_lodge", 1, h("skull_tex.tga"), vec![PU_CUTTER]));
        // a class squad's seat: the Posse's Supermutant at the right, the class's own guns
        let posse = own_type(h("mp_supermutant@kingman_posse")).expect("the Posse's Supermutant").make(&base(0x4444));
        assert_eq!((posse.footstep_type, posse.skull, posse.weapons.clone()), (2, h("skull_flint.tga"), SUPERMUTANT.apply(&base(0x4444)).weapons));
    }

    /// The deathmatch Feral Meancast is the Feral Outcast Pack's tuning (75 hp, McTavish's Tracking)
    /// in "reloaded/dm" at Brutus's place, with the product owner's Confed LZR-50, no ammo item and
    /// a deathmatch type's one Medkit; the pack's own keeps the Sweeper V and carries no Medkit.
    #[test]
    fn the_deathmatch_feral_meancast_is_the_packs_tuning_with_the_confed_lzr_50() {
        let e06 = CharacterType { hitpoints: 37.0, items: vec![], ..base(0x19D5_69C9) };
        let dm = own_type(h("mp_feral_meancast")).expect("the deathmatch Feral Meancast");
        assert!(matches!(dm.of, OwnOf::Dm(DmCharacter::Tuned(_))));
        assert_eq!((dm.base(), dm.slot(), dm.guns(), dm.ammo()), ("feral meancast@e06", 3, Some(&[CONFED_LZR_50][..]), None));
        let t = dm.make(&e06);
        assert_eq!((t.key, t.archive.as_str(), t.place().as_str()), (0x117C_2935, "reloaded", "reloaded/dm"));
        assert_eq!((t.hitpoints, t.footstep_type, t.skull, t.weapons.clone(), t.items.clone()),
                   (75.0, 3, h("skull_brutus.tga"), vec![CONFED_LZR_50], vec![(DM_MEDKIT, DM_MEDKITS)]));
        let s = t.skill.as_ref().expect("its skill");
        assert_eq!((s.skill_set, s.cost, s.recovery, s.stamina_update), (12, 10.0, 1.1, true));
        assert!(t.is_own() && t.is_tuned() && !t.is_class());
        assert_eq!(tuned_of(t.key).map(|k| k.key), Some(FERAL_MEANCAST_PACK_KEY));
        // the pack's: the same tuning at the same slot, with the Sweeper V
        let pack = own_type(h(FERAL_MEANCAST_PACK_KEY)).expect("the pack's").make(&e06);
        assert_eq!((pack.place().as_str(), pack.hitpoints, pack.footstep_type, pack.weapons.clone(), pack.items.clone()),
                   ("reloaded/feral_outcast_pack", 75.0, 3, vec![SWEEPER_V], vec![]));
        assert_eq!((e06.hitpoints, e06.weapons.clone()), (37.0, vec![CONFED_LZR_50]), "the data's type untouched");
    }

    /// The deathmatch Lesser Priest and Seer Slave are the Seer Zealots' tunings (the Phase,
    /// Reloaded's own portraits, the product owner's 70 and 65 hp) in "reloaded/dm" at their squad's
    /// slots, with their types' own Psionic Blasts and a deathmatch type's one Medkit; the data's
    /// types keep theirs (47 and 23 hp, no Medkit).
    #[test]
    fn the_deathmatch_seers_are_the_seer_zealots_tunings_with_their_own_guns() {
        let m02 = |key: u32, hp: f32, gun: u32| CharacterType { hitpoints: hp, weapons: vec![gun], items: vec![], portrait: 0, ..base(key) };
        for (key, base_key, (hp, data_hp), gun, slot, skull, face) in [
            ("mp_lesser_priest", 0xE95D_12FF, (70.0, 47.0), 0x0E45_0A2E, 2, "skull_flint.tga", LESSER_PRIEST_FACE),
            ("mp_seer_slave", 0xEC92_9D4C, (65.0, 23.0), 0xE885_930E, 4, "skull_hawk.tga", SEER_SLAVE_FACE),
        ] {
            let data = m02(base_key, data_hp, gun);
            let t = own_type(h(key)).unwrap_or_else(|| panic!("{key}")).make(&data);
            assert_eq!((t.key, t.archive.as_str(), t.place().as_str()), (h(key), "reloaded", "reloaded/dm"), "{key}");
            assert_eq!((t.hitpoints, t.footstep_type, t.skull, t.portrait, t.weapons.clone()), (hp, slot, h(skull), h(face), vec![gun]), "{key}");
            assert_eq!(t.items, vec![(DM_MEDKIT, DM_MEDKITS)], "{key}: no ammo item, one Medkit");
            let s = t.skill.as_ref().expect("its skill");
            assert_eq!((s.skill_set, s.cost, s.recovery, s.stamina_update), (10, 16.0, 1.07, true), "{key}: the Phase");
            assert!(t.is_own() && t.is_tuned() && !t.is_class(), "{key}");
            assert_eq!((data.hitpoints, data.footstep_type, data.skull, data.portrait), (data_hp, 0, 0, 0), "{key}: the data's type untouched");
            assert!(data.items.is_empty(), "{key}: the data's type untouched");
        }
    }

    /// The Medkit as the game's types carry it (`DM_MEDKIT`: one on each of its 20 deathmatch types,
    /// none on its squad deathmatch types): one on each of Reloaded's fourteen deathmatch types, none
    /// on any squad's member type, whether the base carries none or three; the rest of the base's
    /// items kept.
    #[test]
    fn each_deathmatch_type_carries_one_medkit_and_each_member_type_none() {
        let gas = (0xE8C6_7904, 5);
        for own in own_types() {
            let dm = matches!(own.of, OwnOf::Dm(_));
            for carried in [0, 3] {
                let mut b = base(0x1111);
                if carried > 0 {
                    b.items.push((DM_MEDKIT, carried));
                }
                let t = own.make(&b);
                let medkits: Vec<i64> = t.items.iter().filter(|&&(i, _)| i == DM_MEDKIT).map(|&(_, n)| n).collect();
                assert_eq!(medkits, if dm { vec![DM_MEDKITS] } else { vec![] }, "{} from a base with {carried}", own.name);
                assert!(t.items.contains(&gas), "{}: the base's other items kept", own.name);
            }
        }
        assert_eq!(own_types().iter().filter(|o| matches!(o.of, OwnOf::Dm(_))).count(), DEATHMATCH.len());
        assert_eq!(DEATHMATCH.len(), 14);
    }

    /// `class_of` and `tuned_of` find every own type's class and tuning; a member's fallback, whose
    /// guns it carries where its loadout can't be held, is a type carrying the character's own guns: a
    /// class's deathmatch type, the data's type, a tuned member's deathmatch type.
    #[test]
    fn every_own_type_finds_its_class_or_tuning_and_each_member_its_fallback() {
        for t in own_types() {
            assert_eq!(class_of(t.key).map(|c| c.key), t.class().map(|c| c.key), "{}", t.name);
            assert_eq!(tuned_of(t.key).map(|k| k.key), t.tuned().map(|k| k.key), "{}", t.name);
        }
        let clan = ReloadedSquad::Preset(&MCTAVISH_CLAN).members();
        assert_eq!(clan.map(|m| m.fallback), [MemberKind::Named("mctavish@mp_common/sdm_ferg"), MemberKind::Key(TERRORIST.type_key()),
                                              MemberKind::Key(SUBVERSIVE.type_key()), MemberKind::Key(SUBVERSIVE.type_key())]);
        let pack = ReloadedSquad::Preset(&FERAL_OUTCAST_PACK).members();
        assert_eq!((pack[2].kind, pack[2].fallback), (MemberKind::Key(h(FERAL_MEANCAST_PACK_KEY)), MemberKind::Key(h("mp_feral_meancast"))));
        let cell = ReloadedSquad::Classes(&TERRORIST_CELL).members();
        assert_eq!(cell.map(|m| m.fallback), TERRORIST_CELL.members.map(|s| MemberKind::Key(s.class.type_key())));
        assert_eq!((slot_word(1), slot_word(3), slot_word(5)), ("top".to_string(), "bottom".to_string(), "slot 5".to_string()));
    }
}
