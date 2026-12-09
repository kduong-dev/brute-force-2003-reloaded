//! Giving a character any gun (#629): the map editor's weapon option for a selected NPC, the NPC
//! tool's gun, the squad tool's gun for each slot, and BF_TEST_NPC_WEAPON. Demo tooling, not the
//! game (which has no editor): the lists, the buttons and the hooks are the demo's, but the gun a
//! character ends up with is a real one (`Game::weapons`), built, held, fired and aimed with as the
//! game's own are (`build_weapon`, play_shots.rs `FireState`, play_ammo.rs, the AI's `ai_fire`), so
//! its shots, sound, muzzle effect, rate, range and clip are that gun's data.
//!
//!  - **The gun** is a `Game::weapons` key: the guns the object tool lists (its "weapons" group,
//!    play_testmap.rs `hand_weapons`: every definition with a clip whose model loads, one a model),
//!    or, for a hook, any definition `test_weapon_key` finds (BF_TEST_WEAPON's names: a label in any
//!    case or a hash). It replaces the gun in the character's hand (`Player::weapon`'s slot), or fills
//!    slot 0 of a character that has none; the clip is full (`ammo`, as `spawn_unit` stocks one), the
//!    other slot is left as it is. "The type's own" (the first row of every gun list) takes the choice
//!    back: the slot's gun is what its placement or its type gave it (`inventory_of`).
//!  - **A character already in the world** (`put_gun`) is changed in place, as a weapon pickup's grab
//!    changes a slot (play_weapon_pickups.rs `grab`: FUN_0014ce00 makes the gun in the slot, FUN_0014d020
//!    puts it in the hand): the new gun's model is built under its root (`build_weapon`: its muzzle
//!    flash and light, its hand and stow places, its stance by the type's pickup mode), the old one
//!    despawned, the switch clips redone, the slot's clip full and its recharge, accuracy, tracer count
//!    and burst counter reset, and the gun placed in the hand next frame (`weapon_dirty`). Everything
//!    after that reads the gun's own data: the fire loop's rate, bursts and spread (play_shots.rs),
//!    the muzzle effect and casings, the reload's clip and time (play_ammo.rs; an NPC reloads from an
//!    endless reserve as it always has, the squad from the squad's), and the AI's reach and aim
//!    (`ai_fire`, `Skill`'s weapon range). **One not made yet** (an NPC just spawned, a squad member
//!    benched or yet to be made by F5) is given the choice as `enemy::State::gun`, which `spawn_unit`
//!    puts in its inventory when it builds the body (`inventory_of`).
//!  - **Where it's kept**: an NPC's in its listing (`Thing::Npc::weapon`, play_editor.rs), so one the
//!    selection's undo or redo makes again, or a paste copies, holds it; a squad slot's in `Guns::squad`
//!    (a map's, like the squad roster: play_testsquad.rs `Roster`), which F5 and a respawn on a
//!    campaign map dress the fresh squad with (`Guns::dress`: the editor's play keeps it like every other
//!    edit), and the squad menu's slot change dresses a new member with in play.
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
//!    up: where the model has no hand mount the gun stays at the root. No take shows it, since the
//!    game's AI never gives such a character that gun.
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
    /// the gun the NPC tool's next NPCs spawn with (None: their own)
    pub(super) npc: Option<u32>,
    /// the panel whose gun list is showing, if one is (`open`; `tidy` closes it with its tool)
    pub(super) open: Option<Panel>,
    /// the list's pick in the browser: Up and Down move it, a click chooses
    cursor: usize,
    list: GunList,
    /// the guns to give this frame (`give_guns`)
    asks: Vec<Give>,
}

impl Guns {
    /// Gives `to` that gun (None: its own) in the frame's `give_guns`.
    pub(super) fn give(&mut self, to: Holder, gun: Option<u32>) {
        self.asks.push(Give { to, gun });
    }

    /// The squad slots' guns put on a fresh squad (`leader` and its `members`), each in slot 0 of
    /// the inventory it starts with (`inventory_of`): F5's (play_editor.rs `fresh_squad`) and a
    /// campaign map's respawn. A member already made keeps its own (`enemy::State::gun` is read when
    /// the body is built).
    pub(super) fn dress(&self, leader: &mut Player, members: &mut Squad) {
        for u in std::iter::once(leader).chain(members.0.iter_mut()) {
            if let (true, true, Some(g)) = (u.in_squad(), u.loaded.is_none(), self.squad.get(u.character).copied().flatten()) {
                u.enemy.gun = Some((0, g));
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

/// The gun a hook's name stands for: Ok(None) for `own` (also `none`, `default`, empty: the type's
/// own), Ok(Some(key)) for a weapon BF_TEST_WEAPON would take by that name (`test_weapon_key`), else
/// why not.
pub(super) fn weapon_named(weapons: &HashMap<u32, WeaponDef>, name: &str) -> Result<Option<u32>, String> {
    let n = name.trim();
    if n.is_empty() || ["own", "none", "default"].iter().any(|w| n.eq_ignore_ascii_case(w)) {
        return Ok(None);
    }
    test_weapon_key(weapons, n).map(Some).ok_or_else(|| format!("no weapon {n} in the loaded data"))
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

/// One character given a gun (see `give_guns`): its choice kept (`enemy::State::gun`, for a body
/// made later), and, if its body is in the world, the gun changed in place (`put_gun`). What it did,
/// for the status bar and the log, or why not.
#[allow(clippy::too_many_arguments)]
fn give_one(commands: &mut Commands, u: &mut Player, game: &mut Game, assets: &mut ModelAssets, gun: Option<u32>,
            held_name: &mut super::ammo::HeldName) -> Result<String, String> {
    if u.dead {
        return Err("it's dead".into());
    }
    let slot = if u.loaded.is_some() { u.weapon } else { 0 };
    u.enemy.gun = gun.map(|g| (slot, g));
    if u.loaded.is_none() {
        return Ok(format!("{} when its body is made", gun_label(&game.weapons, gun)));
    }
    // (its own: what its placement or type puts in that slot)
    let key = match gun.or_else(|| super::inventory_of(u, game, false).get(slot).copied()) {
        Some(k) => k,
        None => return Err(format!("it has no gun of its own in slot {}", slot + 1)),
    };
    let was = u.loaded.as_ref().and_then(|l| l.weapons.get(slot)).map(|w| w.def.label.clone());
    let clip = put_gun(commands, u, game, assets, slot, key)?;
    if u.controlled {
        held_name.0 = super::ammo::NAME_TIME;
    }
    Ok(format!("{} in slot {} ({}), {clip} rounds", gun_label(&game.weapons, Some(key)), slot + 1, was.map_or("empty".to_string(), |w| format!("was {w}"))))
}

/// A new gun `key` in slot `slot` of the loaded character `p`'s guns (`slot` past the last adds one)
/// and in its hand, as play_weapon_pickups.rs `grab` puts a lying gun there: built under the
/// character's root (`build_weapon`, its stance by the type's pickup mode), the old gun's entity
/// despawned, the switch clips made again for the new classes, the slot's clip full and its
/// recharge, accuracy, tracer count and burst reset (a new weapon object's, FUN_0014ce00), a reload
/// of the old gun under way ended, and the gun drawn in the hand (`weapon_dirty`, FUN_0014d020).
/// Kingman's hand reaches follow the gun at once (`Loaded::reach`), as the grab's do. The gun's
/// rounds (the clip), or why not.
fn put_gun(commands: &mut Commands, p: &mut Player, game: &mut Game, assets: &mut ModelAssets, slot: usize, key: u32) -> Result<i64, String> {
    let def = game.weapons.get(&key).cloned().ok_or_else(|| format!("no weapon h_{key:08x}"))?;
    // (the type's pickup mode, as `spawn_unit` has it)
    let mode = game.character_types.get(&p.kind).map_or(0, |t| t.pickup_mode);
    let mut l = p.loaded.take().ok_or("it has no body yet")?;
    let slot = slot.min(l.weapons.len());
    let Some(held) = super::build_weapon(commands, game, assets, &l.model, l.root, def, slot, mode, l.holsters.as_ref()) else {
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

/// The guns asked for since last frame given: each one's character found (an NPC by its number, a
/// squad slot's member or members in the world, its `Guns::squad` entry kept even with none), its
/// listing told (`Placements::set_gun`: the undo's and the paste's), and the gun put (`give_one`),
/// then a message on the status bar and a line in BF_TOOLS_LOG. BF_TEST_NPC_WEAPON's squad names are
/// read here (its NPC picks are play_testtools.rs `npc_tool`'s, which knows the crosshair).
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
    for Give { to, gun } in asks {
        let mut said: Vec<(String, Result<String, String>)> = vec![];
        match to {
            Holder::Npc(id) => {
                // (its listing keeps it whether or not its body's there to take it)
                placements.set_gun(id, gun);
                match squad.0.iter_mut().find(|m| m.npc.is_some_and(|n| n.id == id)) {
                    Some(m) => {
                        let who = format!("NPC {id} ({})", display_name(m, &game.0));
                        said.push((who, give_one(&mut commands, m, &mut game.0, &mut assets, gun, &mut held_name)));
                    }
                    None => said.push((format!("NPC {id}"), Err("it isn't on the map".into()))),
                }
            }
            Holder::Slot(c) if c < SQUAD => {
                guns.squad[c] = gun;
                let members = std::iter::once(&mut *player).chain(squad.0.iter_mut()).filter(|u| u.character == c && u.in_squad() && !u.stand_in);
                for u in members {
                    let who = display_name(u, &game.0);
                    said.push((who, give_one(&mut commands, u, &mut game.0, &mut assets, gun, &mut held_name)));
                }
                if said.is_empty() {
                    let who = format!("Slot {} ({}'s place)", c + 1, title(CHARACTERS[c]));
                    said.push((who, Ok(format!("{} when play starts", gun_label(&game.0.weapons, gun)))));
                }
            }
            Holder::Slot(c) => said.push((format!("Slot {}", c + 1), Err("there is no such slot".into()))),
        }
        for (who, result) in said {
            let line = match result {
                Ok(what) => format!("{who}: {what}"),
                Err(why) => format!("{who} can't be given {}: {why}", gun_label(&game.0.weapons, gun)),
            };
            if log {
                println!("t {:.2}: gun: {line}", player.sim_time);
            }
            status.message = Some((line, MESSAGE_TIME));
        }
    }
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

    /// A hook names a gun as BF_TEST_WEAPON does (a label in any case, a hash), or `own`; a name the
    /// data lacks is an error that says so.
    #[test]
    fn a_hook_names_a_gun_or_its_own() {
        let weapons: HashMap<u32, WeaponDef> = [(0xFA9E_169D, WeaponDef { label: "Bower 20".into(), ..Default::default() })].into_iter().collect();
        assert_eq!(weapon_named(&weapons, "bower 20"), Ok(Some(0xFA9E_169D)));
        assert_eq!(weapon_named(&weapons, "h_fa9e169d"), Ok(Some(0xFA9E_169D)));
        for own in ["own", "OWN", "none", "default", " "] {
            assert_eq!(weapon_named(&weapons, own), Ok(None), "{own}");
        }
        assert!(weapon_named(&weapons, "Jax-iC").unwrap_err().contains("no weapon Jax-iC"));
        assert_eq!(gun_label(&weapons, Some(0xFA9E_169D)), "Bower 20");
        assert_eq!(gun_label(&weapons, Some(7)), "h_00000007");
        assert_eq!(gun_label(&weapons, None), "its own");
    }

    /// F5's fresh squad is dressed slot by slot: a member of a slot with a gun is given it in slot 0,
    /// a slot with none and an NPC are left alone.
    #[test]
    fn the_squad_slots_guns_dress_a_fresh_squad() {
        let mut guns = Guns::default();
        guns.squad = [None, Some(11), None, Some(33)];
        let mut tex = Player::new(3);
        let mut npc = Player::new(1);
        npc.npc = Some(super::super::testtools::Npc { id: 1, fight: false, face: 0.0, follow: false });
        let mut squad = Squad(vec![Player::new(1), Player::new(2), npc]);
        guns.dress(&mut tex, &mut squad);
        assert_eq!(tex.enemy.gun, Some((0, 33)));
        assert_eq!(squad.0[0].enemy.gun, Some((0, 11)), "flint, slot 1");
        assert_eq!(squad.0[1].enemy.gun, None, "hawk, slot 2 has none");
        assert_eq!(squad.0[2].enemy.gun, None, "an NPC isn't in a slot");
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
