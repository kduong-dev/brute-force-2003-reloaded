//! Giving a character any gun (#629): the map editor's weapon option for a selected NPC, the NPC
//! tool's gun, the squad tool's gun for each slot, and BF_TEST_NPC_WEAPON. Demo tooling, not the
//! game (which has no editor): the lists, the buttons and the hooks are the demo's, but the gun a
//! character ends up with is a real one (`Game::weapons`), built, held, fired and aimed with as the
//! game's own are (`build_weapon`, play_shots.rs `FireState`, play_ammo.rs, the AI's `ai_fire`), so
//! its shots, sound, muzzle effect, rate, range and clip are that gun's data.
//!
//!  - **The gun** is a `Game::weapons` key: the guns the object tool lists (its "weapons" group,
//!    play_testmap.rs `hand_weapons`: every definition with a clip whose model loads, one a model),
//!    or, for a hook, any such definition `test_weapon_key` finds (BF_TEST_WEAPON's names: a label in
//!    any case or a hash, `h_` or `H_` first); one with no clip (a grenade, a natural weapon, a prop)
//!    is refused with a line (`not_a_gun`), as the lists don't offer it. It replaces the gun in the
//!    character's hand (`Player::weapon`'s slot), or fills slot 0 of a character that has none; the
//!    clip is full (`ammo`, as `spawn_unit` stocks one), the other slot is left as it is. "The type's
//!    own" (the first row of every gun list) takes the choice back: the slot's gun is what its
//!    placement or its type gave it (`inventory_of`).
//!  - **A character already in the world** (`put_gun`) is changed in place, as a weapon pickup's grab
//!    changes a slot (play_weapon_pickups.rs `grab`: FUN_0014ce00 makes the gun in the slot, FUN_0014d020
//!    puts it in the hand, FUN_0022daf0 loads its clip from the reserve and clears its burst counter): the
//!    new gun's model is built under its root (`build_weapon`: its muzzle flash and light, its hand and
//!    stow places, its stance by the type's pickup mode), the old one despawned, the switch clips redone,
//!    the slot's clip made full with nothing taken from the reserve (the demo's choice, the ticket's "ammo
//!    full": the grab's FUN_0022daf0 takes the clip from the reserve), its recharge, accuracy, tracer
//!    count and fire cooldown started afresh (a new weapon object starts so, FUN_0014ce00:
//!    `FireState::new_gun`) and its burst counter cleared (FUN_0022daf0's), and the gun placed in the hand
//!    next frame (`weapon_dirty`). Everything after that reads the gun's own data: the fire loop's rate,
//!    bursts and spread (play_shots.rs), the muzzle effect and casings, the reload's clip and time
//!    (play_ammo.rs; an NPC reloads from an endless reserve as it always has, the squad from the squad's),
//!    and the AI's reach and aim (`ai_fire`, `Skill`'s weapon range). **One not made yet** (an NPC just
//!    spawned, a squad member benched or yet to be made by F5) is given the choice as
//!    `enemy::State::gun`, which `spawn_unit` puts in its inventory when it builds the body
//!    (`inventory_of`).
//!  - **A give waits while the character is mid-swap** (`busy`: `Player::switching` or
//!    `Player::gun_use` under way), a frame at a time, as a weapon pickup waits for a switch to end
//!    (play_weapon_pickups.rs `step`): the switch's grab (play.rs, the weapons step) would put its
//!    target slot's gun in the hand over the new one and stow it, and its clip is read from the
//!    switch clips of the guns held, which a gun swapped under it would leave short; the pickup's clip
//!    swaps a slot of its own. A character that dies meanwhile is refused (`can_give`).
//!  - **A give that can't go in is refused whole** (`can_give`, asked before anything is kept): a dead
//!    character, a gun the data lacks, with no clip or whose model doesn't load (`gun_usable`:
//!    `WeaponModel::load` is the one thing `build_weapon` fails on; the lists hold only guns with a clip
//!    whose model loads, so only a hook's name can name one that doesn't), a type's own that the body's
//!    slot hasn't. The choice is written only after that:
//!    `enemy::State::gun` and the NPC's listing once `put_gun` returned Ok (`give_one`, `give_guns`); the
//!    selection's listing and history step once `can_give` passed (`Things::give`: its give is made later
//!    in the frame, so it can't wait for `put_gun`, which has nothing left to fail on).
//!  - **Where it's kept**: an NPC's in its listing (`Thing::Npc::weapon`, play_editor.rs), so one the
//!    selection's undo or redo makes again, or a paste copies, holds it; a squad slot's in `Guns::squad`
//!    (a map's, like the squad roster: play_testsquad.rs `Roster`), which F5 and a respawn on a
//!    campaign map dress the fresh squad with (`Guns::dress`: the editor's play keeps it like every other
//!    edit), and the squad menu's slot change dresses a new member with in play.
//!  - **A predefined squad's loadout**: Reloaded's own nine squads (`character_class::OWN_SQUADS`,
//!    play_testsquad.rs `Preset::guns`) give each member the guns the squad's request lists, in place of its type's own
//!    (the Outcast Shaman keeps its type's own). The slot's loadout is `Guns::squad_guns` (a
//!    `Vec<u32>` a slot, in the inventory's order: `enemy::State::weapons`, which `inventory_of`
//!    reads ahead of the type's guns), set with all four slots when the squad is put (`Ask::Squad`,
//!    the editor's single gun over it cleared), cleared when a slot is given a type of its own or
//!    emptied or "the type's own" in the gun list (`Guns::choose`), saved with the map
//!    (`play_editor_maps.rs`'s `squad` `weapons`, restored by `Hook::SquadGuns`) and dressed on a
//!    fresh squad as `Guns::squad` is. A gun the editor's gun list gives a slot overrides its slot
//!    0 (`enemy.gun`), as it does a type's own first gun; the slot's loadout stays. The editor's
//!    Gun button shows the slot's given gun, else its loadout's first gun (`Guns::slot_gun`).
//!  - **The entries**, all in edit mode's browser (play_editor_screen.rs, no new toolbar entry): the
//!    selection panel's "Give a weapon..." button on a selected NPC (play_editor_select.rs; the list
//!    opens in its browser, a row gives the gun, and it's a step of the history: `Step::Weapon`, so
//!    Ctrl+Z puts the old gun back), the NPC tool's "Gun" button (the next NPCs spawn with it, a click
//!    in the world as ever), and the squad tool's "Gun" button (the slot picked). Each opens the same
//!    list (`Guns::list`): "The type's own", then the guns by class (pistols, rifles, cannons: WTYPE_
//!    0, 1, 2), each with its thumbnail, clip size and hash to search by; a click on a row, or Enter on the
//!    pick (Up and Down move it), chooses it and goes back to the panel, "Back" goes back with no choice.
//!    The list closes with its tool.
//!  - **Hooks** (play_testtools.rs `read_hooks`, timed on the controlled character's clock like the
//!    NPC hooks'): BF_TEST_NPC_WEAPON=<s>,<who>,<weapon>[;...] where `who` is an NPC's number, `aim` (the
//!    NPC under the crosshair) or `all` (as BF_TEST_NPC_TEAM names them), or a squad name (`brutus`,
//!    `flint`, `hawk`, `tex`, or `me`, the controlled character's slot), and `weapon` a label or hash as
//!    BF_TEST_WEAPON takes one, or `own`; BF_TEST_NPC's ninth value is the gun the NPC it spawns holds
//!    (the same names). The selection's BF_EDITOR_EDIT has `weapon,<weapon>` and `weapons[,off]`.
//!    BF_TOOLS_LOG says what each gave, to whom, in which slot and how many rounds.
//!  - **What is a guess**: the pose a gun is held in. A gun goes in the hand the way the character's type
//!    holds a gun of its class (`stance_for`, its pickup mode, `HeldWeapon::in_hand`'s hardpoints), as a
//!    pickup's does, so a type the game never armed with that class (a monster with a cannon, a
//!    character whose model has no hand hardpoint) is held as the demo has always held a gun it picks
//!    up: where the model has no hand mount the gun is hidden (`weapon_fx` shows a gun only where it has
//!    a place, and `build_weapon` makes it hidden), so the character fires it unseen. No take shows it,
//!    since the game's AI never gives such a character that gun.
//!  - **The ammo** of a squad member's new gun is the squad's reserve of its ammo type
//!    (play_ammo.rs `Reserve`): a full stack of every type on the test map's floor and the maps with
//!    no squad placements, only what the squad carries on a campaign map, as for a gun picked up
//!    there. A type the squad carries none of can't be reloaded: the dry click and the switch hint.
//!
//! The systems run in the selection's schedule (play_editor_select.rs `SelectUpdate`), after the
//! selection: a system in `Update` moved the order of the others there (#187; docs/testtools/captures.md),
//! and the asks wait there a frame for the tools' systems the same way. Nothing here runs with no test
//! session, and with none of the entries or hooks used a session plays as it did.

use bevy::render::mesh::skinning::SkinnedMeshInverseBindposes;

use super::*;
use super::editor::Placements;
use super::editor_screen::{Ask, ListRow, ToolButton, ToolLists};
use super::editor_select::{SelectSet, SelectUpdate};
use super::shots::test_weapon_key;
use super::testsquad::slot_named;
use super::testtools::{title, Catalogue, Hook, Panel, Script, Tools, MESSAGE_TIME};
use super::thumbs::{Icon, Thumb};

/// Who a gun is given to: a test map NPC by its number (`Npc::id`), or a squad slot (`Roster`'s,
/// `Player::character`), the member in it now or the one F5 makes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Holder {
    Npc(u32),
    Slot(usize),
}

/// A gun to give (`Guns::give`): None is the type's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Give {
    to: Holder,
    gun: Option<u32>,
}

/// The gun list the three panels show: its keys (row 0 is None, "the type's own", then a
/// `Game::weapons` key each) and its rows, the same order.
#[derive(Default)]
struct GunList {
    keys: Vec<Option<u32>>,
    rows: Vec<ListRow>,
}

/// The guns the editor gave, and the gun list's state. A map's: play_editor.rs `start_map` makes it
/// anew, as it does the placements.
#[derive(Resource, Default)]
pub(super) struct Guns {
    /// each squad slot's gun (`Roster`'s slots, `Player::character`): None the type's own. Set by a give
    /// to a slot even while the squad is out of the world (edit mode), and dressed on by F5
    pub(super) squad: [Option<u32>; SQUAD],
    /// each squad slot's loadout, in place of its member's type's own guns (`enemy.weapons`, in the
    /// inventory's order): a predefined squad's own nine give it (play_testsquad.rs `Preset::guns`,
    /// `character_class::OWN_SQUADS`), and a loaded map restores it (`play_editor_maps.rs`); empty for its type's
    /// own. Kept as `squad` is (edit mode's for F5, a slot changed to a type of its own or emptied
    /// cleared, `squad_menu`, or its gun list's "the type's own" chosen, `Guns::choose`)
    pub(super) squad_guns: [Vec<u32>; SQUAD],
    /// the gun the NPC tool's next NPCs spawn with (None: their own)
    pub(super) npc: Option<u32>,
    /// the panel whose gun list is showing, if one is (`open`; `tidy` closes it with its tool)
    pub(super) open: Option<Panel>,
    /// the list's pick in the browser: Up and Down move it, a click chooses
    cursor: usize,
    /// the list the three panels show, made from the object tool's guns (`fill_list`, once the catalogue
    /// has them) and kept for the session: "the type's own", then the guns by class
    list: GunList,
    /// the guns to give: this frame's, and those `give_guns` kept for a character in the middle of a
    /// weapon switch or pickup (`busy`) until it's done
    asks: Vec<Give>,
}

impl Guns {
    /// Gives `to` that gun (None: its own) in the frame's `give_guns`.
    pub(super) fn give(&mut self, to: Holder, gun: Option<u32>) {
        self.asks.push(Give { to, gun });
    }

    /// The squad slots' guns put on a fresh squad (`leader` and its `members`): each slot's gun
    /// (`squad`) in slot 0 of the inventory it starts with, and its loadout (`squad_guns`) as its
    /// guns in place of its type's own (`enemy::State::weapons`, read by `inventory_of`): F5's
    /// (play_editor.rs `fresh_squad`), a campaign map's respawn and a slot changed or put by a squad
    /// in play (play_testsquad.rs `squad_menu`). A member already made keeps its own (`enemy::State::gun`
    /// and `weapons` are read when the body is built).
    pub(super) fn dress(&self, leader: &mut Player, members: &mut Squad) {
        for u in std::iter::once(leader).chain(members.0.iter_mut()) {
            if !u.in_squad() || u.loaded.is_some() {
                continue;
            }
            if let Some(g) = self.squad.get(u.character).copied().flatten() {
                u.enemy.gun = Some((0, g));
            }
            if let Some(list) = self.squad_guns.get(u.character).filter(|l| !l.is_empty()) {
                u.enemy.weapons = Some(list.clone());
            }
        }
    }

    /// The gun a slot's editor button and gun list show as the slot's: the gun given to the slot
    /// (`squad`), else the first gun of its loadout (`squad_guns`, a predefined squad's), else None
    /// (its type's own).
    pub(super) fn slot_gun(&self, c: usize) -> Option<u32> {
        self.squad.get(c).copied().flatten().or_else(|| self.squad_guns.get(c).and_then(|g| g.first().copied()))
    }

    /// A gun list's choice for slot `c` (`give_guns`): the slot's given gun becomes `gun`; for the
    /// type's own (None) the slot's loadout goes too (a predefined squad's guns were that choice),
    /// so the slot is its type's own again. A gun keeps the loadout under it (it replaces slot 0,
    /// `dress`). The caller also clears the loadout's record on the slot's loaded members
    /// (`enemy::State::weapons`), so `give_one` finds their type's own gun.
    pub(super) fn choose(&mut self, c: usize, gun: Option<u32>) {
        if let Some(s) = self.squad.get_mut(c) {
            *s = gun;
        }
        if gun.is_none() {
            if let Some(l) = self.squad_guns.get_mut(c) {
                l.clear();
            }
        }
    }

    /// Opens `panel`'s gun list with the pick on `current`'s row.
    pub(super) fn open(&mut self, panel: Panel, current: Option<u32>) {
        self.open = Some(panel);
        self.cursor = self.list.keys.iter().position(|k| *k == current).unwrap_or(0);
    }
}

/// WTYPE_ 0, 1 and 2 (character_type.rs `slot_classes`: 0 pistol, 1 rifle, 2 cannon): the gun
/// list's headings. The classes a hand weapon has; any other (none in the data) is under "guns".
fn class_word(weapon_type: Option<i64>) -> &'static str {
    match weapon_type {
        Some(0) => "pistols",
        Some(1) => "rifles",
        Some(2) => "cannons",
        _ => "guns",
    }
}

/// The gun list from the object tool's guns (`entries`: key, label, picture, as
/// play_testtools.rs `weapon_entries` has them) and the weapons' data: "the type's own" first, then
/// the guns by class (pistols, rifles, cannons) and label, each with its clip size and its hash and
/// class to search by.
fn build_list(entries: &[(u32, String, Thumb)], weapons: &HashMap<u32, WeaponDef>) -> GunList {
    let mut keys = vec![None];
    let mut rows = vec![ListRow { label: "The type's own".into(), category: String::new(), detail: String::new(), keys: "own default none".into(),
                                  thumb: Thumb::Icon(Icon::Off) }];
    let mut sorted: Vec<&(u32, String, Thumb)> = entries.iter().collect();
    sorted.sort_by(|a, b| {
        let class = |e: &(u32, String, Thumb)| weapons.get(&e.0).map_or(i64::MAX, |d| d.weapon_type);
        class(a).cmp(&class(b)).then_with(|| a.1.cmp(&b.1)).then(a.0.cmp(&b.0))
    });
    for (key, label, thumb) in sorted {
        let def = weapons.get(key);
        let class = class_word(def.map(|d| d.weapon_type));
        keys.push(Some(*key));
        rows.push(ListRow { label: label.clone(), category: class.into(), detail: def.map_or(String::new(), |d| format!("{} rds", d.ammo)),
                            keys: format!("h_{key:08x} {class}"), thumb: thumb.clone() });
    }
    GunList { keys, rows }
}

/// Why definition `def` isn't a gun a character can hold and fire, if it isn't: it has no clip
/// (`WeaponDef::ammo`, "ammo-count", 0 or less). That is the first test of the guns the lists offer
/// (play_testmap.rs `hand_weapons`: "every definition with a clip; the rest are pickups, props and level
/// objects"), and the grenades (Frag, Sonic, Sentry: a throw, no shots), the natural weapons (a clip of -1)
/// and the props' definitions have none. A hook's name could take one of them (`test_weapon_key` names any
/// definition), and the character would hold it and never fire.
fn not_a_gun(def: &WeaponDef) -> Option<String> {
    (def.ammo <= 0).then(|| format!("{} isn't a hand gun (no clip: a grenade, a natural weapon or a prop; the gun lists don't offer it)", def.label))
}

/// The gun a hook's name stands for: Ok(None) for `own` (also `none`, `default`, empty: the type's
/// own), Ok(Some(key)) for a weapon BF_TEST_WEAPON would take by that name (`test_weapon_key`; its hash
/// with an upper-case prefix too: `H_FA9E169D`) that is a gun (`not_a_gun`), else why not.
pub(super) fn weapon_named(weapons: &HashMap<u32, WeaponDef>, name: &str) -> Result<Option<u32>, String> {
    let n = name.trim();
    if n.is_empty() || ["own", "none", "default"].iter().any(|w| n.eq_ignore_ascii_case(w)) {
        return Ok(None);
    }
    // (`test_weapon_key` strips a lower-case "h_" only)
    let prefixed;
    let by = match n.get(..2) {
        Some(p) if p.eq_ignore_ascii_case("h_") => {
            prefixed = format!("h_{}", &n[2..]);
            prefixed.as_str()
        }
        _ => n,
    };
    let key = test_weapon_key(weapons, by).ok_or_else(|| format!("no weapon {n} in the loaded data"))?;
    match weapons.get(&key).and_then(not_a_gun) {
        Some(why) => Err(why),
        None => Ok(Some(key)),
    }
}

/// A gun in words, for the messages and the panels: its label, else its hash; "its own" for none.
pub(super) fn gun_label(weapons: &HashMap<u32, WeaponDef>, gun: Option<u32>) -> String {
    match gun {
        Some(k) => weapons.get(&k).map(|d| d.label.clone()).filter(|l| !l.is_empty()).unwrap_or_else(|| format!("h_{k:08x}")),
        None => "its own".into(),
    }
}

/// What a click on the open gun list or its button did this frame (`panel`'s requests, taken): a
/// row clicked chooses its gun (Some(None): the type's own) and closes the list, and so does `enter`
/// (Enter pressed this frame) on the pick; Up and Down move the pick; "Back" closes it with no
/// choice. None: nothing chosen.
pub(super) fn choose(seam: &mut ToolLists, panel: Panel, guns: &mut Guns, enter: bool) -> Option<Option<u32>> {
    let (want, press) = seam.of(panel).take();
    if press == Some(0) {
        guns.open = None;
        return None;
    }
    let n = guns.list.keys.len();
    let clicked = match want {
        Some(Ask::Move(i)) if i < n => {
            guns.cursor = i;
            None
        }
        Some(Ask::Click(i)) if i < n => Some(i),
        _ => None,
    };
    let chosen = clicked.or((enter && guns.cursor < n).then_some(guns.cursor))?;
    guns.cursor = chosen;
    guns.open = None;
    Some(guns.list.keys[chosen])
}

/// `panel`'s open gun list as the editor's screen shows it: the list, its pick, and a Back button
/// with `note` (three lines) beneath. The list's keys are the browser's (the selection's own keys
/// move the thing selected, not here).
pub(super) fn show(seam: &mut ToolLists, panel: Panel, guns: &Guns, note: String) {
    let tool = seam.of(panel);
    let n = guns.list.rows.len();
    tool.rows_of("guns", n, || guns.list.rows.clone());
    tool.pick = Some(guns.cursor.min(n.saturating_sub(1))).filter(|_| n > 0);
    tool.own_keys = false;
    tool.show(vec![ToolButton { text: "Back".into(), on: false }], note);
}

/// The gun list's systems and the gun resource, in the selection's schedule (see the module's
/// notes): the list kept to the object tool's guns, the asks given, a list left open by a tool
/// that closed shut.
pub fn plugin(app: &mut App) {
    app.init_resource::<Guns>()
        .add_systems(SelectUpdate, fill_list.before(SelectSet).run_if(in_state(AppState::Playing).and(super::testtools::active)))
        .add_systems(SelectUpdate, (give_guns, tidy).chain().after(SelectSet)
            .run_if(in_state(AppState::Playing).and(super::testtools::active)));
}

/// The gun list made from the object tool's guns once the catalogue has them (it's built when the
/// grenade kits are in) and again if their number changes (a map with other data).
fn fill_list(catalogue: Res<Catalogue>, game: Res<GameData>, mut guns: ResMut<Guns>) {
    let entries = super::testtools::weapon_entries(&catalogue);
    if entries.len() + 1 == guns.list.keys.len() {
        return;
    }
    guns.list = build_list(&entries, &game.0.weapons);
}

/// A gun list whose tool has closed (another tool opened, Esc, F5) is shut: it opens again only by
/// its button. In play (no editor screen) none shows.
fn tidy(tools: Res<Tools>, mut guns: ResMut<Guns>) {
    if guns.open.is_some_and(|p| tools.panel != p || !tools.edit) {
        guns.open = None;
    }
}

/// Whether gun `key` can be held and built: its definition is in `Game::weapons`, is a gun
/// (`not_a_gun`) and its model loads (`WeaponModel::load`, the one thing `build_weapon` fails on). The
/// gun lists hold only guns with a clip whose model loads (play_testmap.rs `hand_weapons`), so only a
/// gun a hook names by a label or a hash can fail here (`weapon_named` has refused the grenades by then;
/// a model that doesn't load is found here). Why not.
pub(super) fn gun_usable(game: &Game, key: u32) -> Result<(), String> {
    let def = game.weapons.get(&key).ok_or_else(|| format!("no weapon h_{key:08x}"))?;
    if let Some(why) = not_a_gun(def) {
        return Err(why);
    }
    WeaponModel::load(game, def.archetype).map(|_| ()).map_err(|why| format!("{}'s model doesn't load ({why})", def.label))
}

/// Whether `u` can be given `gun` (None: its type's own) as it stands now. Asked before anything of the
/// choice is kept (`enemy::State::gun`, the NPC's listing, the selection's history step), so a give that
/// can't go in leaves no trace: a dead character isn't given one (its gun is a pickup it dropped); a gun
/// must be one `gun_usable` takes (its model loading is the one way `put_gun` fails on a body); a body's
/// type's own must be there in its slot (`inventory_of`). Why not.
pub(super) fn can_give(game: &Game, u: &Player, gun: Option<u32>) -> Result<(), String> {
    if u.dead {
        return Err("it's dead".into());
    }
    match gun {
        Some(key) => gun_usable(game, key),
        None if u.loaded.is_some() => match super::inventory_of(u, game, false).get(u.weapon) {
            Some(_) => Ok(()),
            None => Err(format!("it has no gun of its own in slot {}", u.weapon + 1)),
        },
        None => Ok(()),
    }
}

/// Whether `u` is in the middle of a weapon switch or a weapon pickup's clip (`Player::switching`,
/// `Player::gun_use`): a time a gun can't be put in its slot (the module's notes). Not a check of the
/// body: see `busy`.
fn mid_swap(u: &Player) -> bool {
    u.switching.is_some() || u.gun_use.is_some()
}

/// Whether a give to `u` waits: its body is in the world and in the middle of a swap (`mid_swap`). A dead
/// character never waits (`can_give` refuses it at once), nor one with no body, whose choice is only kept
/// for the body made later.
fn busy(u: &Player) -> bool {
    !u.dead && u.loaded.is_some() && mid_swap(u)
}

/// One character given a gun (see `give_guns`): if its body is in the world, the gun changed in place
/// (`put_gun`); and its choice kept (`enemy::State::gun`, for a body made later), but only once the give
/// is known to go in (`can_give`, then `put_gun` returned Ok): a failed give leaves the choice as it was.
/// What it did, for the status bar and the log, or why not.
#[allow(clippy::too_many_arguments)]
fn give_one(commands: &mut Commands, u: &mut Player, game: &mut Game, assets: &mut ModelAssets, gun: Option<u32>,
            held_name: &mut super::ammo::HeldName) -> Result<String, String> {
    can_give(game, u, gun)?;
    let slot = if u.loaded.is_some() { u.weapon } else { 0 };
    if u.loaded.is_none() {
        u.enemy.gun = gun.map(|g| (slot, g));
        return Ok(format!("{} when its body is made", gun_label(&game.weapons, gun)));
    }
    // (its own: what its placement or type puts in that slot)
    let key = match gun.or_else(|| super::inventory_of(u, game, false).get(slot).copied()) {
        Some(k) => k,
        None => return Err(format!("it has no gun of its own in slot {}", slot + 1)),
    };
    let was = u.loaded.as_ref().and_then(|l| l.weapons.get(slot)).map(|w| w.def.label.clone());
    let clip = put_gun(commands, u, game, assets, slot, key)?;
    u.enemy.gun = gun.map(|g| (slot, g));
    if u.controlled {
        held_name.0 = super::ammo::NAME_TIME;
    }
    Ok(format!("{} in slot {} ({}), {clip} rounds", gun_label(&game.weapons, Some(key)), slot + 1, was.map_or("empty".to_string(), |w| format!("was {w}"))))
}

/// A new gun `key` in slot `slot` of the loaded character `p`'s guns (`slot` past the last adds one)
/// and in its hand, as play_weapon_pickups.rs `grab` puts a lying gun there: built under the
/// character's root (`build_weapon`, its stance by the type's pickup mode), the old gun's entity
/// despawned, the switch clips made again for the new classes, the slot's clip made full with
/// nothing taken from the reserve (the demo's choice, the ticket's "ammo full": FUN_0022daf0 loads
/// the clip from the reserve), its recharge, accuracy, tracer count and fire cooldown started afresh
/// (a new weapon object's, FUN_0014ce00: `FireState::new_gun`, `Player::cooldown`), its burst counter
/// cleared (FUN_0022daf0's), a reload of the old gun under way ended, and the gun drawn in the hand
/// (`weapon_dirty`, FUN_0014d020). Kingman's hand reaches follow the gun at once (`Loaded::reach`), as
/// the grab's do. The caller has seen to the two things this doesn't: no switch or pickup under way
/// (`busy`), and the gun's model loading (`can_give`; if it doesn't the character is left as it was).
/// The gun's rounds (the clip), or why not.
fn put_gun(commands: &mut Commands, p: &mut Player, game: &mut Game, assets: &mut ModelAssets, slot: usize, key: u32) -> Result<i64, String> {
    let def = game.weapons.get(&key).cloned().ok_or_else(|| format!("no weapon h_{key:08x}"))?;
    // (the type's pickup mode and slot classes, as `spawn_unit` has them: the gun is held in the stance it would be after the
    // body is made again, `weapon_pickups::stance_slot`, #946)
    let (mode, classes) = game.character_types.get(&p.kind).map_or((0, [[-1; 2]; 2]), |t| (t.pickup_mode, t.slot_classes));
    let mut l = p.loaded.take().ok_or("it has no body yet")?;
    let slot = slot.min(l.weapons.len());
    let stance = super::weapon_pickups::stance_slot(mode, classes, def.weapon_type, slot);
    let Some(held) = super::build_weapon(commands, game, assets, &l.model, l.root, def, stance, mode, l.holsters.as_ref()) else {
        p.loaded = Some(l);
        return Err("the gun's model doesn't load".into());
    };
    let clip = held.def.ammo.max(1);
    if slot < l.weapons.len() {
        let old = std::mem::replace(&mut l.weapons[slot], held);
        commands.entity(old.entity).despawn();
    } else {
        l.weapons.push(held);
    }
    l.switch_clips = super::switch_clips_of(&l.model, game, &l.weapons, l.holsters.is_some(), l.clips.loco.idle);
    while p.ammo.len() <= slot {
        p.ammo.push([0, 0]);
    }
    p.ammo[slot] = [clip, 0];
    while p.regen.len() <= slot {
        p.regen.push(Default::default());
    }
    p.regen[slot] = Default::default();
    if p.reloading.as_ref().is_some_and(|r| r.weapon == slot) {
        p.reloading = None;
    }
    p.fire_state.new_gun(slot);
    p.fire_state.reset_burst(0);
    // (the old gun's fire cooldown, `Player::cooldown`, isn't the new weapon object's)
    p.cooldown = 0.0;
    p.weapon = slot;
    p.holding = true;
    p.weapon_dirty = true;
    if l.reach.is_some() {
        let held = Some(slot);
        if l.weapons[slot].left { p.reach.left.held = held } else { p.reach.right.held = held }
    }
    p.loaded = Some(l);
    Ok(clip)
}

/// Whether `u` is the character of squad slot `c` in the world: the slot's character, in the squad, and
/// not the editor's stand-in for the benched leader.
fn in_slot(u: &Player, c: usize) -> bool {
    u.character == c && u.in_squad() && !u.stand_in
}

/// The guns asked for since last frame given: each one's character found (an NPC by its number, a
/// squad slot's member or members in the world, its `Guns::squad` entry kept even with none) and the gun
/// put (`give_one`), then a message on the status bar and a line in BF_TOOLS_LOG (a give that failed is
/// told on the console whatever BF_TOOLS_LOG says). A character in the middle of a weapon switch or
/// pickup keeps its give for a later frame (`busy`; kept in `Guns::asks`, in order, ahead of the next
/// frame's), with no message until it's made. An NPC's listing is told (`Placements::set_gun`: the undo's
/// and the paste's) once the give went in; a squad slot's gun is kept (`Guns::squad`) once the gun is
/// usable (`gun_usable`), whether or not a member is there to hold it. BF_TEST_NPC_WEAPON's squad names
/// are read here (its NPC picks are play_testtools.rs `npc_tool`'s, which knows the crosshair).
#[allow(clippy::too_many_arguments)]
fn give_guns(mut commands: Commands, mut guns: ResMut<Guns>, script: Res<Script>, mut player: ResMut<Player>, mut squad: ResMut<Squad>,
             mut game: ResMut<GameData>, mut placements: ResMut<Placements>, mut status: ResMut<UsePanel>, mut held_name: ResMut<super::ammo::HeldName>,
             (mut meshes, mut materials, mut images, mut bindposes): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>, ResMut<Assets<Image>>,
                                                                       ResMut<Assets<SkinnedMeshInverseBindposes>>)) {
    let mut asks = std::mem::take(&mut guns.asks);
    for hook in &script.now {
        let Hook::SquadGun { slot, weapon } = hook else { continue };
        let Some(c) = slot_named(slot, player.character) else {
            println!("test tools: BF_TEST_NPC_WEAPON: {slot} isn't an NPC's number, aim, all or a squad name (brutus, flint, hawk, tex, me)");
            continue;
        };
        match weapon_named(&game.0.weapons, weapon) {
            Ok(gun) => asks.push(Give { to: Holder::Slot(c), gun }),
            Err(why) => {
                println!("test tools: BF_TEST_NPC_WEAPON: {why}");
                status.message = Some((why, MESSAGE_TIME));
            }
        }
    }
    if asks.is_empty() {
        return;
    }
    let log = std::env::var("BF_TOOLS_LOG").is_ok();
    let mut assets = ModelAssets { meshes: &mut meshes, materials: &mut materials, images: &mut images, bindposes: &mut bindposes };
    // (the gives kept for a character in the middle of a swap: back in the queue after this frame's)
    let mut waiting: Vec<Give> = vec![];
    for Give { to, gun } in asks {
        let mut said: Vec<(String, Result<String, String>)> = vec![];
        match to {
            Holder::Npc(id) => match squad.0.iter_mut().find(|m| m.npc.is_some_and(|n| n.id == id)) {
                None => said.push((format!("NPC {id}"), Err("it isn't on the map".into()))),
                Some(m) => {
                    if busy(m) {
                        waiting.push(Give { to, gun });
                        continue;
                    }
                    let who = format!("NPC {id} ({})", display_name(m, &game.0));
                    let result = give_one(&mut commands, m, &mut game.0, &mut assets, gun, &mut held_name);
                    // (its listing keeps a gun that went in: the undo's and the paste's)
                    if result.is_ok() {
                        placements.set_gun(id, gun);
                    }
                    said.push((who, result));
                }
            },
            Holder::Slot(c) if c < SQUAD => {
                let place = format!("Slot {} ({}'s place)", c + 1, title(CHARACTERS[c]));
                if let Some(why) = gun.and_then(|g| gun_usable(&game.0, g).err()) {
                    // (a gun that can't be built isn't kept for F5 either)
                    said.push((place, Err(why)));
                } else if std::iter::once(&*player).chain(squad.0.iter()).any(|u| in_slot(u, c) && busy(u)) {
                    waiting.push(Give { to, gun });
                    continue;
                } else {
                    guns.choose(c, gun);
                    // (the type's own: a loadout's record on the slot's members goes too, so its gun
                    // is the type's own again, `inventory_of`)
                    if gun.is_none() {
                        for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()).filter(|u| in_slot(u, c)) {
                            u.enemy.weapons = None;
                        }
                    }
                    for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()).filter(|u| in_slot(u, c)) {
                        let who = display_name(u, &game.0);
                        said.push((who, give_one(&mut commands, u, &mut game.0, &mut assets, gun, &mut held_name)));
                    }
                    if said.is_empty() {
                        said.push((place, Ok(format!("{} when play starts", gun_label(&game.0.weapons, gun)))));
                    }
                }
            }
            Holder::Slot(c) => said.push((format!("Slot {}", c + 1), Err("there is no such slot".into()))),
        }
        for (who, result) in said {
            let failed = result.is_err();
            let line = match result {
                Ok(what) => format!("{who}: {what}"),
                Err(why) => format!("{who} can't be given {}: {why}", gun_label(&game.0.weapons, gun)),
            };
            // (a give that failed is told on the console whether or not BF_TOOLS_LOG is on, as the hooks'
            // other refusals are: "a dead NPC ... reported")
            if log {
                println!("t {:.2}: gun: {line}", player.sim_time);
            } else if failed {
                println!("test tools: gun: {line}");
            }
            status.message = Some((line, MESSAGE_TIME));
        }
    }
    guns.asks.extend(waiting);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A weapon definition of class `weapon_type` with a clip of `ammo`.
    fn def(weapon_type: i64, ammo: i64) -> WeaponDef {
        WeaponDef { label: "gun".into(), weapon_type, ammo, ..Default::default() }
    }

    /// The gun list opens on "the type's own" and has the guns by class (pistols, rifles, cannons), each class by
    /// label, with the clip and the hash to search by.
    #[test]
    fn the_list_is_the_types_own_then_the_guns_by_class() {
        let weapons: HashMap<u32, WeaponDef> = [(1, def(2, 99)), (2, def(0, 16)), (3, def(1, 24)), (4, def(0, 14))].into_iter().collect();
        let entry = |k: u32, l: &str| (k, l.to_string(), Thumb::default());
        let list = build_list(&[entry(1, "Jax-iC"), entry(2, "Jax-iP"), entry(3, "Bower 20"), entry(4, "Foley 356 Tact")], &weapons);
        assert_eq!(list.keys, vec![None, Some(4), Some(2), Some(3), Some(1)]);
        assert_eq!(list.keys.len(), list.rows.len());
        assert_eq!(list.rows[0].label, "The type's own");
        assert_eq!(list.rows[1].category, "pistols");
        assert_eq!(list.rows[1].label, "Foley 356 Tact");
        assert_eq!(list.rows[3].category, "rifles");
        assert_eq!((list.rows[4].category.as_str(), list.rows[4].detail.as_str()), ("cannons", "99 rds"));
        assert!(list.rows[4].keys.contains("h_00000001") && list.rows[4].keys.contains("cannons"));
    }

    /// A hook names a gun as BF_TEST_WEAPON does (a label in any case, a hash with `h_` or `H_` first), or
    /// `own`; a name the data lacks is an error that says so (in the words it was asked in), and so is a
    /// definition with no clip: the Frag grenade and a natural weapon are no guns, as the lists don't
    /// offer them (the tester's "the NPC holds the grenade and never fires").
    #[test]
    fn a_hook_names_a_gun_or_its_own() {
        let gun = |label: &str, ammo: i64| WeaponDef { label: label.into(), ammo, ..Default::default() };
        let weapons: HashMap<u32, WeaponDef> = [(0xFA9E_169D, gun("Bower 20", 24)), (0x1234_5678, gun("Frag", 0)), (0x0000_00AB, gun("Claw", -1))]
            .into_iter().collect();
        assert_eq!(weapon_named(&weapons, "bower 20"), Ok(Some(0xFA9E_169D)));
        assert_eq!(weapon_named(&weapons, "h_fa9e169d"), Ok(Some(0xFA9E_169D)));
        for upper in ["H_fa9e169d", "H_FA9E169D", " h_FA9E169D "] {
            assert_eq!(weapon_named(&weapons, upper), Ok(Some(0xFA9E_169D)), "{upper}");
        }
        for own in ["own", "OWN", "none", "default", " "] {
            assert_eq!(weapon_named(&weapons, own), Ok(None), "{own}");
        }
        assert!(weapon_named(&weapons, "Jax-iC").unwrap_err().contains("no weapon Jax-iC"));
        assert!(weapon_named(&weapons, "H_DEADBEEF").unwrap_err().contains("no weapon H_DEADBEEF"), "asked in its own words");
        for not_a_gun in ["Frag", "frag", "h_12345678", "H_12345678", "Claw"] {
            let why = weapon_named(&weapons, not_a_gun).unwrap_err();
            assert!(why.contains("isn't a hand gun"), "{not_a_gun}: {why}");
        }
        assert_eq!(gun_label(&weapons, Some(0xFA9E_169D)), "Bower 20");
        assert_eq!(gun_label(&weapons, Some(7)), "h_00000007");
        assert_eq!(gun_label(&weapons, None), "its own");
    }

    /// A give waits for a body in the middle of a weapon switch (`Player::switching`) or pickup, and only
    /// for a living one with a body: a character with none keeps its choice at once, a dead one is
    /// refused at once (`can_give`), a body between swaps takes it now. (`Loaded` can't be made in a
    /// test: `mid_swap` is the part that reads the swap.)
    #[test]
    fn a_give_waits_only_for_a_swap_under_way() {
        let mut u = Player::new(1);
        assert!(!mid_swap(&u) && !busy(&u));
        u.switching = Some(Switching { to: 1, time: 0.0, dropped: false, grabbed: false });
        assert!(mid_swap(&u), "a switch under way");
        assert!(!busy(&u), "with no body there's nothing to wait for: the choice is kept for the one made later");
        u.dead = true;
        assert!(!busy(&u), "a dead character is refused, not waited for");
        u.switching = None;
        assert!(!mid_swap(&u));
    }

    /// F5's fresh squad is dressed slot by slot: a member of a slot with a gun is given it in slot 0,
    /// a slot's loadout its guns in place of its type's own, a slot with none and an NPC are left
    /// alone.
    #[test]
    fn the_squad_slots_guns_dress_a_fresh_squad() {
        let mut guns = Guns::default();
        guns.squad = [None, Some(11), None, Some(33)];
        guns.squad_guns[0] = vec![44, 45];
        guns.squad_guns[2] = vec![55];
        let mut tex = Player::new(3);
        let mut npc = Player::new(1);
        npc.npc = Some(super::super::testtools::Npc { id: 1, fight: false, face: 0.0, follow: false });
        let mut squad = Squad(vec![Player::new(1), Player::new(2), npc]);
        guns.dress(&mut tex, &mut squad);
        assert_eq!(tex.enemy.gun, Some((0, 33)));
        assert_eq!(tex.enemy.weapons, None, "Tex's slot has no loadout");
        assert_eq!(squad.0[0].enemy.gun, Some((0, 11)), "flint, slot 1");
        assert_eq!(squad.0[0].enemy.weapons, None);
        assert_eq!(squad.0[1].enemy.gun, None, "hawk, slot 2 has no single gun");
        assert_eq!(squad.0[1].enemy.weapons, Some(vec![55]), "hawk, slot 2's loadout");
        assert_eq!(squad.0[2].enemy.gun, None, "an NPC isn't in a slot");
        assert_eq!(squad.0[2].enemy.weapons, None);
        // (Brutus's slot 0: its loadout, and no gun of the editor's over it)
        let (mut brutus, mut squad) = (Player::new(0), Squad(vec![]));
        guns.dress(&mut brutus, &mut squad);
        assert_eq!((brutus.enemy.weapons, brutus.enemy.gun), (Some(vec![44, 45]), None));
    }

    /// The editor's button shows the slot's gun: the gun given to it, else the first of its
    /// loadout, else its type's own (None).
    #[test]
    fn a_slots_gun_is_its_given_gun_then_its_loadouts_first() {
        let mut guns = Guns::default();
        guns.squad_guns[0] = vec![44, 45];
        guns.squad_guns[1] = vec![55];
        guns.squad[1] = Some(66);
        assert_eq!((guns.slot_gun(0), guns.slot_gun(1), guns.slot_gun(2), guns.slot_gun(3)), (Some(44), Some(66), None, None));
    }

    /// A gun list's choice for a slot: a gun stays over the slot's loadout (slot 0 of it), and "the
    /// type's own" takes the loadout away too, the slot its type's own guns again.
    #[test]
    fn the_types_own_takes_a_slots_loadout_away() {
        let mut guns = Guns::default();
        guns.squad_guns[1] = vec![7, 8];
        guns.choose(1, Some(5));
        assert_eq!((guns.squad[1], &guns.squad_guns[1][..]), (Some(5), &[7u32, 8][..]), "a gun keeps the loadout under it");
        assert_eq!(guns.slot_gun(1), Some(5));
        guns.choose(1, None);
        assert_eq!(guns.squad[1], None);
        assert!(guns.squad_guns[1].is_empty(), "the type's own takes the loadout away");
        assert_eq!(guns.slot_gun(1), None);
        // (a slot past the four, or one with no loadout: nothing happens amiss)
        guns.choose(9, Some(1));
        guns.choose(3, None);
    }

    /// A gun list opens with its pick on the gun now chosen, or on "the type's own".
    #[test]
    fn the_list_opens_on_the_current_gun() {
        let mut guns = Guns::default();
        guns.list.keys = vec![None, Some(5), Some(6)];
        guns.open(Panel::Squad, Some(6));
        assert_eq!((guns.open, guns.cursor), (Some(Panel::Squad), 2));
        guns.open(Panel::Npcs, None);
        assert_eq!((guns.open, guns.cursor), (Some(Panel::Npcs), 0));
        guns.open(Panel::Npcs, Some(99));
        assert_eq!(guns.cursor, 0, "a gun the list lacks opens on the first row");
    }

    /// A row clicked chooses its gun and closes the list; Up and Down only move the pick; Back
    /// closes with no choice; a click past the list is nothing.
    #[test]
    fn the_list_takes_a_click_a_move_and_back() {
        let mut lists = ToolLists::default();
        let mut guns = Guns::default();
        guns.list.keys = vec![None, Some(5), Some(6)];
        guns.open = Some(Panel::Npcs);
        lists.of(Panel::Npcs).ask(Some(Ask::Move(1)), None);
        assert_eq!(choose(&mut lists, Panel::Npcs, &mut guns, false), None);
        assert_eq!((guns.cursor, guns.open), (1, Some(Panel::Npcs)));
        lists.of(Panel::Npcs).ask(Some(Ask::Click(2)), None);
        assert_eq!(choose(&mut lists, Panel::Npcs, &mut guns, false), Some(Some(6)));
        assert_eq!(guns.open, None);
        guns.open = Some(Panel::Npcs);
        lists.of(Panel::Npcs).ask(Some(Ask::Click(0)), None);
        assert_eq!(choose(&mut lists, Panel::Npcs, &mut guns, false), Some(None), "the type's own");
        guns.open = Some(Panel::Npcs);
        lists.of(Panel::Npcs).ask(Some(Ask::Click(9)), None);
        assert_eq!(choose(&mut lists, Panel::Npcs, &mut guns, false), None);
        assert_eq!(guns.open, Some(Panel::Npcs));
        lists.of(Panel::Npcs).ask(None, Some(0));
        assert_eq!(choose(&mut lists, Panel::Npcs, &mut guns, false), None);
        assert_eq!(guns.open, None, "Back closes it");
        // Enter takes the pick, a row just moved to included
        guns.open = Some(Panel::Npcs);
        guns.cursor = 1;
        assert_eq!(choose(&mut lists, Panel::Npcs, &mut guns, true), Some(Some(5)));
        assert_eq!(guns.open, None);
        guns.open = Some(Panel::Npcs);
        lists.of(Panel::Npcs).ask(Some(Ask::Move(2)), None);
        assert_eq!(choose(&mut lists, Panel::Npcs, &mut guns, true), Some(Some(6)), "Enter on the row Down just moved to");
    }
}
