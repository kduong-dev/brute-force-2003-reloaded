//! The DNA unlocks (#739, of the saving epic #27; viewer/docs/pickups/dna-canisters.md, viewer/docs/saves.md):
//! a DNA canister unlocks its character for deathmatch, for good. The game keeps the unlocks in a flag tree of
//! the console's own, `unlocked/characters/<type>` (h_1d604469/h_f2389f68: common's
//! default-global-gameflags.xmb, 26 bools, mp_tex, mp_flint, mp_brutus and mp_hawk true and the rest false),
//! in the file `t:\global-gameflags`. Reloaded keeps them in the install file's `[global-gameflags]`
//! (play_saves.rs `GlobalFlags`; the product owner's decision 1 of 2026-12-13: per install).
//!
//! **Where an unlock counts** (#740, `Unlocks::locked`: S.vt+0x154, 0x7faf0): JOIN DEATHMATCH's Select
//! Character (a locked character's portrait greyed under the padlock, A refused with "This character is
//! locked.") and SELECT SQUAD (a squad with a locked member greyed under its padlock, A refused with "Unlock
//! all members to use squad."): play_multiplayer_menu.rs. Squad deathmatch's Select Character and the
//! campaign's JOIN don't ask (S.vt+0x158 by the mode, FUN_0007fdb0). Reloaded's own fourteen deathmatch
//! characters aren't locked until they have canisters of their own (#848).
//!
//! **The character cheat** (#740, `CharacterCheat`): S+0x5bc bit 5, which 0x7faf0 tests first (and
//! FUN_000f2d50 for a squad), so with it every deathmatch character and squad is open. SELECT PROFILE's A sets
//! it to whether the profile taken is named GARNER (FUN_000f55b0 runs FUN_000f5510 at 0xf55f3, for every row:
//! play_campaign_menus.rs `profile_input`), and on GARNER says "Character cheat enabled!" on the status line
//! for 4 s (S.vt+0x78's +8, 0xff280, as FUN_000f4380's refusal: a line, not a box) while the page goes on to
//! SELECT CAMPAIGN as on any profile (todo/27-saving-progress/ take22, take23: the line 0.08-0.14 s after the
//! press, 4.00 s; S+0x5bc 0x07 to 0x27). It holds through the menus and into the versus pages (take23,
//! take24) until A takes another profile (take25: DEFAULT, then INVERTED, the bit clear and the padlocks
//! back), and it is never saved (take25's reset: the byte at its boot value), so it is a resource of the
//! run's, in no save and no setting. A profile made as GARNER: Y on SELECT PROFILE (0xf66b0) runs the
//! controller's A with the New Profile row, which has no profile and clears the bit, and sets New Profile's
//! flag [0x469a04] (0xf5613); PROFILE OPTIONS' A (Accept) leaves the flag, so SELECT PROFILE's return handler
//! (0xf6700) checks the new profile at 0xf6732 and the cheat comes on (play_campaign_menus.rs `sheet_input`;
//! the code's reading, not filmed), while its B (0x1060d0, the options controller's) clears the flag at
//! 0x1060f6 and the return skips the check: take18 and take19 typed GARNER, left with B and saw nothing,
//! one press short of take22's A on the row. The OPTIONS path's list (take18's) is the options controller's,
//! which has no check (Reloaded's OPTIONS has no SELECT PROFILE). `BF_TEST_UNLOCK=all` opens every character
//! without it (as the bit set by hand did: take20, take21).
//!
//! **As Reloaded starts** (`plugin`, after play_saves.rs's; in the front end `install`, once the boot has read
//! common.tgz on its thread, #872): the defaults from common.tgz, then the install
//! file's unlocks over them (`Saves::load`, once: the game read `t:\global-gameflags` once, at its start,
//! FUN_0007bef0, into the tree at session+0x64c that FUN_0007bc40 makes), into the `Unlocks` the run keeps.
//! No file (a new install; a test run, which has no saves folder unless BF_SAVES_DIR names one) or one that
//! can't be read: the defaults (`GlobalFlags::new`). A file that can't be read is never written by that run
//! (play_saves.rs's rule; the game's B to its "Unable to load unlocked character progress.", h_0e57e2bf, plays
//! on without saving), so the file's unlocks stay as they are and the run's pickups aren't kept.
//!
//! **At the pickup** (`Unlocks::picked`, from play_pickups.rs `take_pickups`): the walk-over's pickup
//! (FUN_0014a490), for a character with a squad (its +0x59c) and a type whose h_0bd1ac53 (+0x1cc) isn't 0,
//! adds that amount to the type's flag (FUN_00077e80 reads it, FUN_00077eb0 writes it as the record's type
//! keeps it: a bool true): its `campaign-gameflag` path, in the install's tree for gameflag-database 1
//! (FUN_00146370: the session's vt+0x214, 0x78d70, its +0x64c; database 0 is the campaign slot's tree,
//! vt+0x210, 0x78d60). Every canister has 1, so its character is unlocked in memory at once, in the pickup's
//! frame. The end screen's DNA line is play_endmenu.rs's (`DnaFound`), as before.
//!
//! **Kept at a zone's end and at a mission's end** (`Keep::save`, from play_mission.rs `frame` and
//! play_endmenu.rs `build`): FUN_0007ba50 writes the tree to `t:\global-gameflags`, and it has two callers,
//! the session's zone end 0x7ed30 (S.vt+0x1f4, called from the level-over trigger's next-zone path at
//! 0x2080aa, in the frame its 0.5 s fade starts) and its mission end 0x7ec40 (S.vt+0x1f8, called at 0x106e98
//! at the end of FUN_00106d10, a successful mission's results, as the end screen opens). Not at the pickup,
//! not at a restart's save (0x7ede0 doesn't call it), not at a quit: **a run stopped before keeps nothing**.
//! Both of the game's calls come after its campaign save (S.vt+0x1f0, 0x7ee90) and are made only when that
//! wrote (0x7ece3, 0x7ed90). Reloaded has no campaign save yet (#741), so it keeps the unlocks at each: #741
//! puts its save first and keeps them only when its own is written. The map editor's test sessions never
//! reach either moment (play_mission.rs `editor_flow`), and their pickups unlock nothing (Reloaded's own
//! rule, not the game's: a canister placed in the editor would otherwise unlock its character).
//!
//! **An unlocked character's canister is still there** (`spawns`, `Unlocks::placed`, from play_pickups.rs
//! `find_pickups`): an item's first update (0x14a2f0, the item vtable 0x39b508's +0x6c) reads its type's
//! flag once (it sets +0x1bc bit 0 first) and, with the session in play (vt+0x24, 0x806f0: +0x5bc bit 3),
//! removes the item as its gameflag-action says (the INV_GFA_ names at 0x3be504: 1 SPAWN_ONLY_IF_NONZERO,
//! gone while the flag is 0; 2 SPAWN_ONLY_IF_ZERO, gone once it isn't, every canister's; 0x14a33c-0x14a387),
//! **but only for an item with a holder** (+0x1b0 not 0, 0x14a32f-0x14a337: an inventory's stack). The item
//! constructor FUN_00149f10 leaves +0x1b0 0, a holder's set-item (0x14ad90, the holders' vtable +0x2c) sets
//! it and FUN_0014ae30 clears it, and the walk-over takes only an item out of a holder (FUN_0011c170 wants
//! +0x1b0 0). So a level's placed canister is there whatever its flag says, and taken again it shows its
//! line again, the flag staying 1: take12 of todo/27-saving-progress/ (D2: the tutorial with the Confed
//! Marine's unlock written 1 before the level loaded, its canister in its place, "Confed Marine DNA
//! unlocked!" at its pickup; the unlock was a memory write, not an earlier pickup and save). The gate is for
//! the items in a character's starting inventory (m14_a's and m14_b's Flint carries h_eb58ff31, a
//! campaign-database action-2 item); Reloaded has no such inventories, so it removes nothing.
//!
//! **Test hooks** (viewer/docs/pickups/dna-canisters.md):
//!  * `BF_FLAG_LOG=1` (play_flags.rs's too): as Reloaded starts, where the unlocks came from and the 26
//!    values; each canister of a level as it starts (its flag, and what the gate would do with a held one);
//!    each unlock at a pickup (`t 1.60: flag unlocked/characters/h_048b8580 false -> true (FUN_0014a490:
//!    ...)`); each save.
//!  * `BF_TEST_UNLOCK=<type|all>[,<type>...]`: these characters unlocked as Reloaded starts, in memory, as a
//!    pickup would (`TEST_HOOK`).
//!  * play_saves.rs's `BF_SAVES_DIR=<folder>` (a test run's only saves folder) and `BF_SAVE_LOG=1`.
//!
//! The plugin adds no system: the loads happen as the app is built, the pickup, the gate and the saves in
//! play_pickups.rs's, play_mission.rs's and play_endmenu.rs's systems, the cheat in the front end's (it puts
//! `CharacterCheat` in, off), so the schedule is the one Reloaded had without it.

use std::collections::HashMap;

use bevy::ecs::system::SystemParam;
use bevy::prelude::{App, Res, ResMut, Resource, World};
use bf_viewer::bf::character::ItemType;
use bf_viewer::bf::gameflags::{hash_text, name_of, FlagValue, GameFlags};
use bf_viewer::bf::hash::h;

use super::saves::{GlobalFlags, Record, SaveDefaults, Saves, INSTALL};
use super::settings::Env;

/// The unlocks' folder, `unlocked/characters` (h_1d604469/h_f2389f68): default-global-gameflags' two folders,
/// where every canister's `campaign-gameflag` path goes (the tutorial's h_1d604469/characters/h_048b8580).
pub const CHARACTERS: [u32; 2] = [h("unlocked"), h("characters")];
/// `gameflag-database` 1, GFLAGDB_GLOBAL (the GFLAGDB_ names at 0x3be534: CAMPAIGN 0, GLOBAL 1): the type's
/// flag is in the install's tree (FUN_00146370 takes the session's vt+0x214, 0x78d70: its +0x64c), not the
/// campaign slot's (vt+0x210, 0x78d60). The 16 canister types (19 placements) have it, no other type (#739's
/// survey of the objecttypes).
pub const GFLAGDB_GLOBAL: i64 = 1;
/// `gameflag-action` 1, INV_GFA_SPAWN_ONLY_IF_NONZERO (the INV_GFA_ names at 0x3be504's second): the item
/// goes at its first update while its flag is 0 (0x14a350-0x14a365). No type of the game's has it.
pub const SPAWN_ONLY_IF_NONZERO: i64 = 1;
/// `gameflag-action` 2, INV_GFA_SPAWN_ONLY_IF_ZERO (0x3be504's third): the item goes at its first update once
/// its flag isn't 0 (0x14a372-0x14a387): every canister, and m14's "Tech Upgrade OrgSen!" h_eb58ff31.
pub const SPAWN_ONLY_IF_ZERO: i64 = 2;
/// `BF_TEST_UNLOCK=<type|all>[,<type>...]`: these characters unlocked as Reloaded starts, in memory, as a
/// canister's pickup would (`unlocked/characters/<type>` written 1): a type by its name hash (`h_048b8580`,
/// the Confed Marine) or its flag's name (`mp_mutant`), or `all` for the 26; between `,` or `;`. Kept by the
/// next save in a run with a saves folder (BF_SAVES_DIR), as a pickup is.
pub const TEST_HOOK: &str = "BF_TEST_UNLOCK";
/// `BF_FLAG_LOG`: play_flags.rs's flag log, which says the unlocks too (the module notes). Set to anything.
const LOG_HOOK: &str = "BF_FLAG_LOG";
/// "GARNER" (h_f0068d51, string-table-en.xml; #756): the profile name FUN_000f5510 compares with the profile
/// taken (FUN_001e97c0 looks it up, then `wcscmp`).
pub const S_GARNER: u32 = 0xF006_8D51;
/// "Character cheat enabled!" (h_e0f733fd): FUN_000f5510's line on a match (todo/27-saving-progress/ take22).
pub const S_CHEAT_ENABLED: u32 = 0xE0F7_33FD;

/// A flag's path for the logs, its names joined by `/` (`unlocked/characters/h_048b8580`): each the name
/// `gameflags::name_of` knows, else `h_xxxxxxxx`, as play_flags.rs's log writes a path.
fn path_name(path: &[u32]) -> String {
    path.iter().map(|&n| name_of(n).map_or_else(|| format!("h_{n:08x}"), str::to_string)).collect::<Vec<_>>().join("/")
}

/// 0x14a2f0's gate, at the first update of an item with a holder (+0x1b0) with the session in play: whether
/// the item stays, by its type's gameflag-action and its flag's value (None: FUN_00146370 found no record).
/// The flag is read as a float (FUN_00077e80) against 0.0 (0x3a4f88): 1 (`SPAWN_ONLY_IF_NONZERO`) goes when
/// it is 0, 2 (`SPAWN_ONLY_IF_ZERO`) when it isn't. No record or another action (0 REQUIRE_TO_PURCHASE: the
/// store's, not this gate's): it stays. A level's placed item has no holder, so the gate never tests it
/// (`Unlocks::placed`, take12): only the log asks what it would do with a held one.
pub fn spawns(action: i64, value: Option<FlagValue>) -> bool {
    let Some(value) = value else { return true };
    // (the game's fcomp, then `test ah, 0x44; jp`, takes a NaN as not 0, as this does; a bool record is
    // never one)
    let zero = value.as_f32() == 0.0;
    match action {
        SPAWN_ONLY_IF_NONZERO => !zero,
        SPAWN_ONLY_IF_ZERO => zero,
        _ => true,
    }
}

/// The install's unlocks for the run (a resource, `plugin`; the module notes): read once as Reloaded starts,
/// written into by the pickups, saved from at a zone's and a mission's end.
#[derive(Resource)]
pub struct Unlocks {
    /// the unlocks' tree: the install file's over the defaults (or the defaults), and this run's pickups
    record: GlobalFlags,
    /// common's default-global-gameflags.xmb, what the record is read over and saved against; None when it
    /// couldn't be read (said as Reloaded starts): then nothing is unlocked, read or saved
    defaults: Option<GameFlags>,
    /// BF_FLAG_LOG
    log: bool,
}

impl Unlocks {
    /// The run's unlocks: the install file's (`Saves::load` of its `GlobalFlags`, the only load of them this run;
    /// play_saves.rs's plugin has read its `GlobalData` just before, #744) over `defaults`, else the defaults
    /// (a file another program holds past the retries too: `load` marks it, as the run takes them, #860);
    /// then `BF_TEST_UNLOCK`'s, and with `BF_FLAG_LOG` the 26 values listed.
    fn new(saves: &mut Saves, defaults: Result<GameFlags, String>, env: &Env) -> Unlocks {
        let log = env.get(LOG_HOOK).is_some();
        let defaults = match defaults {
            Ok(tree) => Some(tree),
            Err(why) => {
                eprintln!("unlocks: common's default-global-gameflags.xmb couldn't be read ({why}): no canister unlocks a character this run, and the install file's unlocks aren't read or saved");
                None
            }
        };
        let (record, from) = match &defaults {
            None => (GlobalFlags::new(&GameFlags::default()), "nothing: the defaults couldn't be read".to_string()),
            Some(tree) => match saves.load::<GlobalFlags>(INSTALL, tree) {
                Ok(Some(record)) => (record, "the install file's, over common's default-global-gameflags.xmb".to_string()),
                Ok(None) if saves.folder().is_none() => (GlobalFlags::new(tree), "the defaults (common's default-global-gameflags.xmb): the run has no saves folder".to_string()),
                Ok(None) => (GlobalFlags::new(tree), "the defaults (common's default-global-gameflags.xmb): no install file yet".to_string()),
                // (the store has said why, once; it never writes the file this run)
                Err(why) => (GlobalFlags::new(tree), format!("the defaults: the install file can't be read ({why}), and this run doesn't write it")),
            },
        };
        let mut unlocks = Unlocks { record, defaults, log };
        if let Some(list) = env.get(TEST_HOOK) {
            unlocks.test_unlocks(list);
        }
        if log {
            let records = unlocks.record.flags.records(&[]);
            println!("unlocks: {} flags, from {from}", records.len());
            for (path, value, default) in records {
                let default = unlocks.defaults.as_ref().and_then(|d| d.value(&path)).unwrap_or(default);
                let note = if value == default { String::new() } else { format!(" (the default {default})") };
                println!("unlocks:   {} = {value}{note}", path_name(&path));
            }
        }
        unlocks
    }

    /// The front end's unlocks before the boot has read common.tgz (`plugin`): no defaults, so nothing is
    /// locked, and the install file not read, until `install` (#872).
    fn unread(env: &Env) -> Unlocks {
        Unlocks { record: GlobalFlags::new(&GameFlags::default()), defaults: None, log: env.get(LOG_HOOK).is_some() }
    }

    /// `BF_TEST_UNLOCK`'s list (`TEST_HOOK`): each character's flag written 1, as a pickup writes it.
    fn test_unlocks(&mut self, list: &str) {
        for part in list.split([',', ';']).map(str::trim).filter(|p| !p.is_empty()) {
            let paths: Vec<Vec<u32>> = if part.eq_ignore_ascii_case("all") {
                self.record.flags.records(&CHARACTERS).into_iter().map(|(path, _, _)| path).collect()
            } else {
                vec![[CHARACTERS.as_slice(), &[hash_text(part).unwrap_or_else(|| h(part))]].concat()]
            };
            for path in paths {
                match self.record.flags.write(&path, 1.0) {
                    Some((old, new)) if self.log => println!("unlocks: {TEST_HOOK}: {} {old} -> {new}", path_name(&path)),
                    Some(_) => {}
                    None => eprintln!("unlocks: {TEST_HOOK}: {part}: no flag {} in the unlocks: nothing set", path_name(&path)),
                }
            }
        }
    }

    /// Whether the deathmatch character `archetype` (a game-options `<character archetype-name>`, mp_tex) is
    /// still locked: S.vt+0x154 (0x7faf0) gives 2, locked, unless its flag `unlocked/characters/<archetype>`
    /// (the path it builds from [0x402040] h_1d604469, [0x402044] h_f2389f68 and the type, found with
    /// FUN_000782c0 in the install's tree, vt+0x214) reads true as a bool (FUN_00077e40); a path the tree
    /// hasn't is locked too (`setne; dec; and 2` gives 2 for "not found"). The character cheat it tests first
    /// (vt+0x160, S+0x5bc bit 5) is `CharacterCheat::locks`'s, which asks this after it. Reloaded's own rule:
    /// with no defaults (common.tgz couldn't be read, so the tree is empty) nothing is locked, where the game's
    /// rule would lock every character, Tex too.
    pub fn locked(&self, archetype: u32) -> bool {
        self.defaults.is_some() && !self.record.flags.value(&[CHARACTERS[0], CHARACTERS[1], archetype]).is_some_and(|v| v.as_bool())
    }

    /// The value of the flag an item type's first update and pickup use (FUN_00146370): a global-database
    /// type's, in the unlocks. None for a campaign-database type (the campaign's tree is play_flags.rs's:
    /// no item of the levels' that Reloaded lists has one with an action or an amount, the m14 OrgSen being
    /// a starting inventory's) or a path the unlocks haven't.
    fn flag_of(&self, item: &ItemType) -> Option<FlagValue> {
        (item.flag_database == GFLAGDB_GLOBAL).then(|| self.record.flags.value(&item.gameflag)).flatten()
    }

    /// 0x14a2f0's first update of a level's placed item of this type, `what` naming it for the log: it stays
    /// whatever its flag says, since the gate (`spawns`) is for an item with a holder and a placed one has
    /// none (the module notes; take12: the tutorial's canister there with the Confed Marine unlocked). With
    /// BF_FLAG_LOG, a line for each item whose type has a gameflag-action: its flag, and what the gate would
    /// do with a held one.
    pub fn placed(&self, item: &ItemType, what: impl FnOnce() -> String) {
        if !self.log || item.flag_action == 0 {
            return;
        }
        let value = self.flag_of(item);
        let action = match item.flag_action {
            SPAWN_ONLY_IF_NONZERO => "SPAWN_ONLY_IF_NONZERO",
            SPAWN_ONLY_IF_ZERO => "SPAWN_ONLY_IF_ZERO",
            _ => "an action 0x14a2f0 doesn't test",
        };
        let flag = value.map_or_else(|| "no flag in the unlocks".to_string(), |v| format!("{} is {v}", path_name(&item.gameflag)));
        let held = if spawns(item.flag_action, value) { "" } else { " (a held one would go: 0x14a2f0's gate is for an item with a holder, and a placed one has none)" };
        println!("unlocks: the level's {} (gameflag-database {}, gameflag-action {} {action}, adds {}): {flag}: it stays{held}",
                 what(), item.flag_database, item.flag_action, item.flag_amount);
    }

    /// FUN_0014a490's flag at a pickup of this type, by `by` (a squad's character: every taker of the walk-over),
    /// `t` s into the level for the log: a global-database type (`GFLAGDB_GLOBAL`) whose amount (h_0bd1ac53)
    /// isn't 0 has it added to its flag (read as a float, written as the record keeps it: FUN_00077eb0), at
    /// once. Kept only by the next save (`Keep::save`).
    pub fn picked(&mut self, item: &ItemType, by: &str, t: f32) {
        if item.flag_database != GFLAGDB_GLOBAL || item.flag_amount == 0.0 {
            return;
        }
        let path = &item.gameflag;
        let written = self.record.flags.value(path).and_then(|v| self.record.flags.write(path, v.as_f32() + item.flag_amount));
        if self.log {
            match written {
                Some((old, new)) => println!("t {t:.2}: flag {} {old} -> {new} (FUN_0014a490: {by} took {}, adding {})", path_name(path), item.label, item.flag_amount),
                None => println!("t {t:.2}: flag {}: no such flag in the unlocks, nothing written (FUN_0014a490: {by} took {})", path_name(path), item.label),
            }
        }
    }
}

/// What a zone's or a mission's end takes to keep the unlocks (`save`): the store and the unlocks, as one
/// system parameter. The campaign's save, which comes first (#741, play_campaign_saves.rs), writes through
/// its store (`saves`): a system holds one `ResMut<Saves>`.
#[derive(SystemParam)]
pub struct Keep<'w> {
    saves: ResMut<'w, Saves>,
    unlocks: Res<'w, Unlocks>,
}

impl Keep<'_> {
    /// FUN_0007ba50, at `why`'s moment (a zone's end, 0x7ed30; a mission's, 0x7ec40), `t` s into the level for
    /// the log: the unlocks written into the install file (`keep`). The game calls it only when the campaign's
    /// save wrote (0x7ed90, 0x7ece3: the caller's test). Whether it wrote (its "Saving..." for 0.5 s comes
    /// then, at 0x7bb17).
    pub fn save(&mut self, why: &str, t: f32) -> bool {
        keep(&mut self.saves, &self.unlocks, why, t).unwrap_or(false)
    }

    /// The store, for the campaign's save before the unlocks' (#741).
    pub fn saves(&mut self) -> &mut Saves {
        &mut self.saves
    }
}

/// FUN_0007ba50's write (`Keep::save`): the unlocks' `[global-gameflags]` saved into the install file
/// (`Saves::save`: the file made when it isn't there, its other section kept), whatever changed: the game
/// writes the whole tree at each call. Nothing without the defaults (`Unlocks::defaults`) or a saves folder
/// (a test run); refused, and said, for a file this run couldn't read. Whether it wrote, for the tests.
fn keep(saves: &mut Saves, unlocks: &Unlocks, why: &str, t: f32) -> Result<bool, String> {
    let Some(defaults) = &unlocks.defaults else {
        if unlocks.log {
            println!("t {t:.2}: unlocks not saved at {why}: their defaults couldn't be read");
        }
        return Ok(false);
    };
    let folder = saves.folder().is_some();
    let result = saves.save(&unlocks.record, defaults);
    if unlocks.log {
        match &result {
            Ok(()) if folder => println!("t {t:.2}: unlocks saved at {why} (FUN_0007ba50): {}", unlocks.record.describe(defaults)),
            Ok(()) => println!("t {t:.2}: unlocks not saved at {why} (FUN_0007ba50): the run has no saves folder"),
            Err(why_not) => println!("t {t:.2}: unlocks not saved at {why} (FUN_0007ba50): {why_not}"),
        }
    }
    result.map(|()| folder)
}

/// The session's character cheat (the module notes): S+0x5bc bit 5, which S.vt+0x15c sets and +0x160 reads
/// (0x7fa60, 0x7fa80). With it nothing is locked on the versus pages (0x7faf0 gives 0 at once, FUN_000f2d50 1:
/// `locks`). Off as Reloaded starts, as the game's byte is at its boot (take25's reset); set and cleared only
/// by SELECT PROFILE's A and New Profile's PROFILE OPTIONS' A (`choose`), and kept in memory alone.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CharacterCheat {
    /// the bit: every deathmatch character and squad open
    pub on: bool,
}

impl CharacterCheat {
    /// FUN_000f5510, run by SELECT PROFILE's A on any row (FUN_000f55b0 at 0xf55f3) and as SELECT PROFILE comes
    /// back from New Profile's PROFILE OPTIONS with A (0xf6700 at 0xf6732, on the profile made): the bit set to
    /// whether the profile is named the string table's "GARNER" (`S_GARNER`), compared exactly as `wcscmp`
    /// does; true when it is, for the caller's "Character cheat enabled!" (`S_CHEAT_ENABLED`). `name` is the
    /// made profile's, None on a built-in (DEFAULT and INVERTED, never GARNER) or New Profile's row (no
    /// profile: the bit cleared, as Y's New Profile clears it, 0xf66b0). So A on another profile turns it off
    /// (take25). Without the string table's id (a test's empty strings) it compares with the literal
    /// "GARNER", the table's own text.
    pub fn choose(&mut self, name: Option<&str>, strings: &HashMap<u32, String>) -> bool {
        let garner = strings.get(&S_GARNER).map_or("GARNER", String::as_str);
        self.on = name == Some(garner);
        self.on
    }

    /// Whether the deathmatch character `archetype` is locked, as S.vt+0x154 (0x7faf0) answers: not while the
    /// bit is set (its first test, vt+0x160), else by the unlocks (`Unlocks::locked`); with no unlocks (a run
    /// without the resource) nothing is. A squad is open when none of its members is (FUN_000f2d50, whose own
    /// first test is the same bit).
    pub fn locks(&self, unlocks: Option<&Unlocks>, archetype: u32) -> bool {
        !self.on && unlocks.is_some_and(|u| u.locked(archetype))
    }
}

/// Puts the unlocks in the app (after play_saves.rs's plugin, whose `Saves` it reads with): the defaults from
/// the data folder's common.tgz, the install file over them, BF_TEST_UNLOCK's; and the character cheat, off.
/// No system. In the front end (`front`, play.rs `main`'s `menu_first`) nothing is read here: the boot's
/// thread reads the defaults (play_menu.rs `boot_thread`) and `install` puts the unlocks over them, so a game
/// folder on a network share that can't be reached doesn't hold the window up (#872, #873).
pub fn plugin(app: &mut App, front: bool) {
    let env = Env::current();
    let unlocks = if front {
        Unlocks::unread(&env)
    } else {
        let defaults = SaveDefaults::unlocks(&super::data_dir());
        Unlocks::new(&mut app.world_mut().resource_mut::<Saves>(), defaults, &env)
    };
    app.insert_resource(unlocks).init_resource::<CharacterCheat>();
}

/// The boot has read common.tgz (play_menu.rs `booted`): the unlocks read over its `defaults`, the install
/// file's, once a run. Unlocks read already (at the start of a run that goes straight into a map, or on an
/// earlier boot) are kept (the module notes' "once"); a copy imported while Reloaded runs (#763) gets them on
/// the boot after it.
pub fn install(world: &mut World, defaults: Result<GameFlags, String>) {
    if world.get_resource::<Unlocks>().is_some_and(|u| u.defaults.is_some()) {
        return;
    }
    let unlocks = Unlocks::new(&mut world.resource_mut::<Saves>(), defaults, &Env::current());
    world.insert_resource(unlocks);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::bxml::{Element, Value as XmlValue};
    use std::path::{Path, PathBuf};

    /// The Confed Marine's type, the tutorial canister's flag's last name (h_048b8580).
    const CONFED_MARINE: u32 = 0x048B_8580;

    /// A fresh folder for a test's files, under the system's temporary one, that goes when the test ends.
    struct Scratch(PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Makes the folder (empty) for the test called `name`.
    fn scratch(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("bf_unlocks_test_{}_{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    /// A test run's environment (a capture: no saves folder of the player's) with `vars`, and BF_SAVES_DIR at
    /// `dir` if given.
    fn env(dir: Option<&Path>, vars: &[(&str, &str)]) -> Env {
        let mut all = vec![("BF_CAPTURE", "c:/caps")];
        let text = dir.map(|d| d.to_str().unwrap().to_string());
        if let Some(text) = &text {
            all.push(("BF_SAVES_DIR", text.as_str()));
        }
        all.extend_from_slice(vars);
        Env::of(&all, None)
    }

    /// A small unlocks tree in place of the game's: `unlocked/characters/{mp_tex true, h_048b8580 false,
    /// mp_mutant false}`.
    fn tree() -> GameFlags {
        let record = |name: u32, v: bool| Element { name, attrs: vec![(h("default"), XmlValue::Bool(v)), (h("value"), XmlValue::Bool(v))], ..Default::default() };
        let folder = |name: u32, children: Vec<Element>| Element { name, children, ..Default::default() };
        GameFlags::from_root(&folder(h("gameflags-file"), vec![folder(CHARACTERS[0], vec![folder(CHARACTERS[1], vec![
            record(h("mp_tex"), true), record(CONFED_MARINE, false), record(h("mp_mutant"), false),
        ])])]))
    }

    /// The tutorial's canister type as the objecttypes have it (h_f4933c12): database 1, action 2, adds 1,
    /// its flag the Confed Marine's.
    fn canister() -> ItemType {
        ItemType { label: "Alien Technology Acquired!".into(), group: bf_viewer::bf::character::IG_DNA_CANNISTER, gameflag: [CHARACTERS.as_slice(), &[CONFED_MARINE]].concat(),
                   flag_database: GFLAGDB_GLOBAL, flag_action: SPAWN_ONLY_IF_ZERO, flag_amount: 1.0, ..Default::default() }
    }

    /// The Confed Marine's value in a run's unlocks.
    fn confed(unlocks: &Unlocks) -> Option<FlagValue> {
        unlocks.record.flags.value(&canister().gameflag)
    }

    /// #872: the front end's unlocks lock nothing until the boot has read common.tgz, and `install` reads them
    /// once: a later boot's answer doesn't take the run's own.
    #[test]
    fn the_unlocks_wait_for_the_boot() {
        let mut world = World::new();
        world.insert_resource(Saves::new(&env(None, &[])));
        world.insert_resource(Unlocks::unread(&env(None, &[])));
        assert!(!world.resource::<Unlocks>().locked(CONFED_MARINE), "nothing is read yet");
        install(&mut world, Ok(tree()));
        assert!(world.resource::<Unlocks>().locked(CONFED_MARINE));
        assert!(!world.resource::<Unlocks>().locked(h("mp_tex")));
        install(&mut world, Err("common.tgz didn't read".into()));
        assert!(world.resource::<Unlocks>().locked(CONFED_MARINE), "the run's own are kept");
    }

    /// The names hash to the folders of default-global-gameflags.xml (h_1d604469, h_f2389f68).
    #[test]
    fn the_folders() {
        assert_eq!(CHARACTERS, [0x1D60_4469, 0xF238_9F68]);
        assert_eq!(path_name(&canister().gameflag), "unlocked/characters/h_048b8580");
    }

    /// 0x14a2f0's gate for an item with a holder: action 2 goes once its flag isn't 0, action 1 while it is,
    /// others stay, and none goes without a record.
    #[test]
    fn the_held_items_gate() {
        let (on, off) = (Some(FlagValue::Bool(true)), Some(FlagValue::Bool(false)));
        assert!(!spawns(SPAWN_ONLY_IF_ZERO, on));
        assert!(spawns(SPAWN_ONLY_IF_ZERO, off));
        assert!(spawns(SPAWN_ONLY_IF_NONZERO, on));
        assert!(!spawns(SPAWN_ONLY_IF_NONZERO, off));
        assert!(!spawns(SPAWN_ONLY_IF_ZERO, Some(FlagValue::Float(0.5))));
        assert!(spawns(0, on) && spawns(0, off));
        assert!(spawns(SPAWN_ONLY_IF_ZERO, None) && spawns(SPAWN_ONLY_IF_NONZERO, None));
    }

    /// A pickup unlocks in memory at once: a global type with an amount only. The level's canister is only
    /// logged, unlocked or not (with BF_FLAG_LOG on here, so the log's lines run too).
    #[test]
    fn a_pickup_unlocks() {
        let mut saves = Saves::new(&env(None, &[]));
        let mut unlocks = Unlocks::new(&mut saves, Ok(tree()), &env(None, &[(LOG_HOOK, "1")]));
        assert_eq!(confed(&unlocks), Some(FlagValue::Bool(false)));
        unlocks.placed(&canister(), || "test canister".into());
        // (a campaign type, or one with no amount, writes nothing here)
        unlocks.picked(&ItemType { flag_database: 0, ..canister() }, "Tex", 1.0);
        unlocks.picked(&ItemType { flag_amount: 0.0, ..canister() }, "Tex", 1.0);
        assert_eq!(confed(&unlocks), Some(FlagValue::Bool(false)));
        unlocks.picked(&canister(), "Tex", 1.6);
        assert_eq!(confed(&unlocks), Some(FlagValue::Bool(true)));
        // (a second is no change: a bool stays true)
        unlocks.picked(&canister(), "Tex", 2.0);
        assert_eq!(confed(&unlocks), Some(FlagValue::Bool(true)));
        unlocks.placed(&canister(), || "test canister".into());
        // (a path the unlocks haven't: nothing, no panic)
        unlocks.picked(&ItemType { gameflag: [CHARACTERS.as_slice(), &[0x1234_5678]].concat(), ..canister() }, "Tex", 3.0);
        assert_eq!(unlocks.record.flags.records(&[]).len(), 3);
    }

    /// 0x7faf0's lock: a character whose flag is true is open, false or missing locked; a pickup opens
    /// its character at once; `all` opens every one; without the defaults nothing is locked (Reloaded's
    /// own rule).
    #[test]
    fn the_locks() {
        let mut saves = Saves::new(&env(None, &[]));
        let mut unlocks = Unlocks::new(&mut saves, Ok(tree()), &env(None, &[]));
        assert!(!unlocks.locked(h("mp_tex")));
        assert!(unlocks.locked(CONFED_MARINE) && unlocks.locked(h("mp_mutant")));
        assert!(unlocks.locked(0x1234_5678), "a character the tree hasn't is locked");
        unlocks.picked(&canister(), "Tex", 1.6);
        assert!(!unlocks.locked(CONFED_MARINE));
        let all = Unlocks::new(&mut saves, Ok(tree()), &env(None, &[(TEST_HOOK, "all")]));
        assert!([h("mp_tex"), CONFED_MARINE, h("mp_mutant")].iter().all(|&a| !all.locked(a)));
        let none = Unlocks::new(&mut saves, Err("no common.tgz".into()), &env(None, &[]));
        assert!(!none.locked(CONFED_MARINE) && !none.locked(0x1234_5678));
    }

    /// The character cheat (#740, FUN_000f5510): A on a profile named GARNER sets it (the string table's
    /// "GARNER", exactly: `wcscmp`), and the line is to be said; any other row clears it, New Profile's (None)
    /// too, with no line; while set nothing is locked, the unlocks as they were (take22 to take25).
    #[test]
    fn the_character_cheat() {
        let mut saves = Saves::new(&env(None, &[]));
        let unlocks = Unlocks::new(&mut saves, Ok(tree()), &env(None, &[]));
        let strings: HashMap<u32, String> = [(S_GARNER, "GARNER".to_string())].into();
        let mut cheat = CharacterCheat::default();
        assert!(cheat.locks(Some(&unlocks), CONFED_MARINE) && !cheat.locks(Some(&unlocks), h("mp_tex")), "off as Reloaded starts");
        assert!(cheat.choose(Some("GARNER"), &strings) && cheat.on);
        assert!(!cheat.locks(Some(&unlocks), CONFED_MARINE) && !cheat.locks(Some(&unlocks), 0x1234_5678), "nothing locked");
        assert!(unlocks.locked(CONFED_MARINE), "the unlocks untouched");
        assert!(!cheat.choose(Some("DEFAULT"), &strings) && !cheat.on, "another profile clears it");
        assert!(cheat.locks(Some(&unlocks), CONFED_MARINE));
        assert!(cheat.choose(Some("GARNER"), &strings));
        assert!(!cheat.choose(None, &strings) && !cheat.on, "New Profile's row: no profile");
        for name in ["garner", "GARNER ", "GARNER2", ""] {
            assert!(!cheat.choose(Some(name), &strings), "{name:?}: not the name");
        }
        assert!(cheat.choose(Some("GARNER"), &HashMap::new()), "the name without the strings");
        assert!(!cheat.locks(None, CONFED_MARINE) && !CharacterCheat::default().locks(None, CONFED_MARINE), "no unlocks: nothing locked");
    }

    /// BF_TEST_UNLOCK: by hash, by name, `all`; an unknown one sets nothing.
    #[test]
    fn the_test_hook() {
        let mut saves = Saves::new(&env(None, &[]));
        let unlocks = Unlocks::new(&mut saves, Ok(tree()), &env(None, &[(TEST_HOOK, "h_048b8580; mp_nobody")]));
        assert_eq!(confed(&unlocks), Some(FlagValue::Bool(true)));
        assert_eq!(unlocks.record.flags.value(&[CHARACTERS.as_slice(), &[h("mp_mutant")]].concat()), Some(FlagValue::Bool(false)));
        let unlocks = Unlocks::new(&mut saves, Ok(tree()), &env(None, &[(TEST_HOOK, "mp_mutant")]));
        assert_eq!(confed(&unlocks), Some(FlagValue::Bool(false)));
        assert_eq!(unlocks.record.flags.value(&[CHARACTERS.as_slice(), &[h("mp_mutant")]].concat()), Some(FlagValue::Bool(true)));
        let unlocks = Unlocks::new(&mut saves, Ok(tree()), &env(None, &[(TEST_HOOK, "ALL")]));
        assert!(unlocks.record.flags.records(&[]).iter().all(|(_, v, _)| *v == FlagValue::Bool(true)));
    }

    /// Kept at a save and read back by the next run; nothing kept before one; nothing written without a
    /// folder (a test run).
    #[test]
    fn kept_by_a_save_only() {
        let dir = scratch("kept");
        let file = dir.0.join("install.toml");
        let mut saves = Saves::new(&env(Some(&dir.0), &[]));
        let mut unlocks = Unlocks::new(&mut saves, Ok(tree()), &env(Some(&dir.0), &[]));
        unlocks.picked(&canister(), "Tex", 1.6);
        // (a run stopped here keeps nothing: the pickup wrote no file)
        assert!(!file.exists());
        let again = Unlocks::new(&mut Saves::new(&env(Some(&dir.0), &[])), Ok(tree()), &env(Some(&dir.0), &[]));
        assert_eq!(confed(&again), Some(FlagValue::Bool(false)));
        assert_eq!(keep(&mut saves, &unlocks, "the zone's end", 3.1), Ok(true));
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains("[global-gameflags]") && text.contains("unlocked.characters.h_048b8580 = true"), "{text}");
        // (only what differs from the defaults)
        assert!(!text.contains("mp_tex") && !text.contains("mp_mutant"), "{text}");
        let again = Unlocks::new(&mut Saves::new(&env(Some(&dir.0), &[])), Ok(tree()), &env(Some(&dir.0), &[]));
        assert_eq!(confed(&again), Some(FlagValue::Bool(true)));
        // (the next save writes it again, unchanged)
        assert_eq!(keep(&mut saves, &unlocks, "the mission's end", 14.0), Ok(true));
        assert_eq!(std::fs::read_to_string(&file).unwrap(), text);
        // (no folder: nothing read, nothing written)
        let mut none = Saves::new(&env(None, &[]));
        let mut unlocks = Unlocks::new(&mut none, Ok(tree()), &env(None, &[]));
        unlocks.picked(&canister(), "Tex", 1.6);
        assert_eq!(keep(&mut none, &unlocks, "the zone's end", 3.1), Ok(false));
    }

    /// An install file that can't be read (a later build's version) gives the defaults, and the run never
    /// writes over it, its pickups lost; the other section of the file stays at a save.
    #[test]
    fn an_unreadable_file_is_left_alone() {
        let dir = scratch("unreadable");
        let file = dir.0.join("install.toml");
        let later = "version = 2\n\n[global-gameflags]\nunlocked.characters.mp_mutant = true\n";
        std::fs::write(&file, later).unwrap();
        let mut saves = Saves::new(&env(Some(&dir.0), &[]));
        let mut unlocks = Unlocks::new(&mut saves, Ok(tree()), &env(Some(&dir.0), &[]));
        assert_eq!(unlocks.record.flags.value(&[CHARACTERS.as_slice(), &[h("mp_mutant")]].concat()), Some(FlagValue::Bool(false)));
        unlocks.picked(&canister(), "Tex", 1.6);
        assert!(keep(&mut saves, &unlocks, "the zone's end", 3.1).is_err());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), later);
        // (a file of this build's, with the last campaign in its other section: kept as the unlocks save)
        std::fs::write(&file, "version = 1\n\n[global-data]\nlast_campaign = \"CAMP001\"\n").unwrap();
        let mut saves = Saves::new(&env(Some(&dir.0), &[]));
        let mut unlocks = Unlocks::new(&mut saves, Ok(tree()), &env(Some(&dir.0), &[]));
        unlocks.picked(&canister(), "Tex", 1.6);
        assert_eq!(keep(&mut saves, &unlocks, "the zone's end", 3.1), Ok(true));
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains("last_campaign = \"CAMP001\"") && text.contains("unlocked.characters.h_048b8580 = true"), "{text}");
    }

    /// No defaults (common.tgz unreadable): nothing unlocked, read or saved, and the file left alone.
    #[test]
    fn no_defaults() {
        let dir = scratch("no_defaults");
        let file = dir.0.join("install.toml");
        std::fs::write(&file, "version = 1\n\n[global-gameflags]\nunlocked.characters.h_048b8580 = true\n").unwrap();
        let mut saves = Saves::new(&env(Some(&dir.0), &[]));
        let mut unlocks = Unlocks::new(&mut saves, Err("no common.tgz".into()), &env(Some(&dir.0), &[]));
        assert_eq!(confed(&unlocks), None);
        unlocks.picked(&canister(), "Tex", 1.6);
        unlocks.placed(&canister(), || "test canister".into());
        assert_eq!(keep(&mut saves, &unlocks, "the zone's end", 3.1), Ok(false));
        assert!(std::fs::read_to_string(&file).unwrap().contains("h_048b8580 = true"));
    }

    /// The game's own defaults, when its data is there (BF_DATA_DIR, else ../Brute Force/data; a folder
    /// BF_DATA_DIR names must hold them): 26 bools under unlocked/characters, the four of the Brute Force
    /// squad true, the Confed Marine false.
    #[test]
    fn the_game_defaults() {
        let data = std::env::var_os("BF_DATA_DIR").map_or_else(|| PathBuf::from("../Brute Force/data"), PathBuf::from);
        let tree = match SaveDefaults::unlocks(&data) {
            Ok(tree) => tree,
            Err(e) if std::env::var_os("BF_DATA_DIR").is_some() => panic!("the unlocks' defaults in BF_DATA_DIR: {e}"),
            Err(_) => return,
        };
        let records = tree.records(&[]);
        assert_eq!(records.len(), 26);
        assert!(records.iter().all(|(path, v, _)| path[..2] == CHARACTERS && matches!(v, FlagValue::Bool(_))));
        let on: Vec<u32> = records.iter().filter(|(_, v, _)| v.as_bool()).map(|(path, _, _)| path[2]).collect();
        assert_eq!(on.len(), 4);
        for name in ["mp_tex", "mp_flint", "mp_brutus", "mp_hawk"] {
            assert!(on.contains(&h(name)), "{name}");
        }
        assert_eq!(tree.value(&canister().gameflag), Some(FlagValue::Bool(false)));
    }
}
