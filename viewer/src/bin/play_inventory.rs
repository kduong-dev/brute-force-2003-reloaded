//! The squad's inventory at a level's start (#281): the ammo, grenades, medkits and other items
//! its members' placements carry, pooled into the squad's one store. Read from default.xbe (each
//! function is cited where it's used, and has a row in viewer/docs/code-map/README.md) and checked
//! against xemu's reads of the store at fresh starts (todo/196-inventory-hud notes, "Starting
//! inventories"); the audit is todo/inventory-audit/answer.md.
//!
//!  - **A member's own inventory.** The character's property handler (0x112eb0, its `inventory`
//!    case) gives the placement's `<inventory>` to FUN_0014dd50: its two `<weapon>`s into the
//!    slots (play_triggers.rs `SquadSpawn::dress`), then each `<h_10dd6db2 name count>` through
//!    FUN_0014ce90, which puts an item of class-type 2 or 3 (every one the squad's placements
//!    carry) into the character's own store by FUN_0014bfe0: the stack of the type's (category,
//!    index) (its group-type and h_e5f51266) takes the type if it had none and the count, held to
//!    the type's stack-limit (type+0x180).
//!  - **The squad's store.** A member joining the squad (FUN_0005b9a0) is given the squad's store
//!    by FUN_0014cb60, its own merged into it first (FUN_0014c060: every typed stack's count added
//!    through FUN_0014bfe0, the same clamp). So there's one store for the squad: every member's
//!    inventory front points to it (xemu's reads on e34, e40 and the tutorial), and every
//!    member's item box shows the same counts. The mode's set-up clears the store and refills it
//!    from the save (FUN_00089ea0): a fresh campaign's holds nothing yet, and a later zone of a
//!    mission restores the store saved at the previous zone's end (FUN_00081d10, #231,
//!    `StartStore::restored`), skipping the placement inventory of a member FUN_00129080 restored.
//!  - **The demo's pieces of it.** The store is built once a level is loaded (`StartStore`, in
//!    the store's (category, index) order) and handed out: the ammo (category 1, IG_AMMO) is the
//!    reserve (play_ammo.rs, by ammo-type: the index); the grenades and explosives (2, 3) are
//!    `Player::grenades`, by the kit of the same label (play_grenade.rs's kits hold one definition
//!    per label; the placements carry the Sentry as h_e5f1f063 on m07_a, m14_a and m14_b, as
//!    h_f73de83d on m14_c and m14_d); the Medkit (5, 0: the 80-point h_192d5337, the black
//!    button's stack, 0x4a8ce4) is `Player::medkits`; the rest (the OrgSen (6, 0), the Hat (6, 3),
//!    "Alien Technology Acquired!" (8, 28) on m14_a / m14_b) are `Player::others`, listed in the
//!    item box as their type's h_1852ab6c says (the OrgSen and the Hat yes, "Alien Technology"
//!    no). Those move with control as the rest of the inventory does (play.rs `squad_control`).
//!  - **Where no placement starts the squad** (the test map's floor, the deathmatch maps) the game's
//!    multiplayer squads (a squad deathmatch's four and a deathmatch's player, of the game's
//!    `sdm_*` and `dm` types: `StartStore::typed`) start with what their types carry, their rounds
//!    (#813) and grenades (#844, `type_stock`): of the 20 squad deathmatch types one carries a
//!    grenade, sdm_shrike's Hunter Lord h_0959b0fc with 3 Sonic, h_ec0bf28f, which
//!    todo/358-sdm-portraits take15 shows as "Sonic 3"; no deathmatch type carries one (#842,
//!    todo/206-phase take01's item boxes read "Medkit" throughout). The controlled character's
//!    type's Medkit is given beside them (#832, `type_medkits`: one on each deathmatch type, the
//!    game's 20 and Reloaded's 14 (#843), none on a squad deathmatch type). A match's next round and
//!    a respawn give the same again, as FUN_00088b70 empties each squad's store before the teams are
//!    made again. Reloaded's own squads and deathmatch characters (`own_squad`, `own_characters`)
//!    start with what their types carry too, by a rule of Reloaded's own (the product owner's
//!    decision of 2027-01-01, #813, `own_stock`): their rounds pooled the same way, no grenade, and
//!    topped up for a gun the pool has nothing for (`top_up_dry_guns`: fifteen guns in seven of the
//!    thirteen squads, none of the deathmatch characters'). The test map keeps Reloaded's stock, a full stack
//!    of every grenade type and of every ammo-type; a campaign squad on a multiplayer map keeps full
//!    stacks of every ammo-type and no grenade (play_ammo.rs). Grenades there come from the map's
//!    pickups (play_item_pickups.rs); a test run that throws on such a map gives itself some
//!    (`BF_TEST_INV=Frag:3`, or `BF_TEST_GRENADE_TYPE=Frag` for a full stack).
//!  - **What the items do.** The grenades and the Medkits as before (play_grenade.rs,
//!    play_pickups.rs: the 60-point (5, 2) one too, an `Other` that heals). The OrgSen's use is
//!    play_vision.rs's (#21: put on with its clip, taken off at the next press); the Hat's is
//!    its own ticket's: G with it selected does nothing yet. A character whose skill refuses a use
//!    type (Brutus: the OrgSen's IOU_ATTACH_TO_FACE, the Hat's IOU_ATTACH_TO_EQUIP_SLOT, his
//!    skill's +0x1c 0x13c160) is told "Cannot use" (h_e784869e; #196 take26) and his box shows it
//!    red. The squad picks up more of an item by walking over it (`put_other`,
//!    play_item_pickups.rs: the OrgSen on sdm_e13, and the mission items, #746: m01_a's Alien
//!    Doo-dad, e01's briefcase, m02_c's Alien Technology, unlisted, kept to the zone's end).
//!  - **The first item shown** (#196): the first listable stack in the store's (category, index)
//!    order (the front's selection starts at none and FUN_0014db60 steps it to the first): e34's
//!    Sonic 4, e40's Frag 5, the tutorial's Frag 3; its NEW flag cleared, every other stack's set
//!    (play_itembox.rs `ItemBox::start`). The rest of the selection (the B button, the list, NEW,
//!    a stack running out) is play_itembox.rs's.
//!
//! Test hooks: BF_INVENTORY_LOG=1 prints the store at the start (each member's items, the pooled
//! stacks and where each goes), each use of an item that isn't a grenade or a Medkit, and the
//! store as the map is left (a zone's end, the end screen's way on: `log_left`, #746);
//! BF_TEST_ITEM=<label> selects the carried item of that name (a grenade type, Medkit, OrgSen...)
//! at the start; BF_TEST_INV=<name>:<n>,... sets the pool's counts at the start (a grenade type's
//! label, Medkit the (5, 0) stack, Medkit60 the (5, 2) one, another listed item's label: OrgSen,
//! Hat; 0 empties the stack; the rest keep the store's); BF_TEST_INV_NEW=<name>,... the stacks
//! still NEW at the start (play_itembox.rs).

use bf_viewer::bf::character_class::{class_ammo, is_deathmatch};
use bf_viewer::bf::character_type::CharacterType;
use bf_viewer::bf::own_types::DM_LIBRARY;

use super::grenade::GrenadeKits;
use super::*;

/// IG_AMMO (the IG_ name table 0x3be590): the ammo's category, never listed in the item box
/// (FUN_0014d680); its stacks are the reserve (play_ammo.rs), the index the ammo-type.
pub const IG_AMMO: i64 = 1;
/// IG_GRENADE and IG_EXPLOSIVE: the thrown grenades (Frag, Gas, Sonic, Energy, Light) and the
/// placed ones (Sentry, Roller), the demo's grenade kits (play_grenade.rs).
const IG_GRENADE: i64 = 2;
const IG_EXPLOSIVE: i64 = 3;
/// IG_HEAL and the index of the Medkit (80) in it: the stack the black button uses ({5, 0} at
/// 0x4a8ce4, todo/196 leads §2.3), `Player::medkits`.
pub(super) const IG_HEAL: i64 = 5;
const MEDKIT_INDEX: i64 = 0;
/// "Cannot use" (h_e784869e in the string table): what Brutus's skill (+0x1c, 0x13c160) posts
/// for an item whose use type it refuses (#196 take26: Brutus with the OrgSen, LT pressed).
const S_CANNOT_USE: u32 = 0xE784_869E;
/// IFSET_GENERIC_HEALING (the IFSET_ table 0x3be3cc): an item type's function-type that heals as
/// a Medkit does (both Medkits, h_192d5337 and h_f5123ace; play_pickups.rs's MEDKIT).
pub(super) const IFSET_GENERIC_HEALING: i64 = 5;
/// The 60-point Medkit's stack (h_f5123ace: group-type 5, h_e5f51266 2), BF_TEST_INV's
/// "Medkit60": the second Medkit of #196 take01's order.
const MEDKIT60: (i64, i64) = (5, 2);

/// The store built as a map starts (`start`); the use of an item that isn't a grenade or a
/// Medkit after the frame's step; the log of the store as the map is left (`log_left`). (`stock`
/// runs with the grenades' systems, play_grenade.rs, once their kits are loaded.)
pub fn plugin(app: &mut App) {
    app.init_resource::<StartStore>()
        .add_systems(OnEnter(AppState::Playing), start.after(setup).after(super::flags::begin_level))
        .add_systems(OnExit(AppState::Playing), log_left)
        .add_systems(Update, use_other.after(update_player).before(play_sounds).run_if(in_state(AppState::Playing)));
}

/// An item type as the store sees it, from its item data (the block at type+0x160, which a
/// stack's vtable +0x1c returns, 0x14ad70): its stack's key (category = group-type at
/// [type+0x194], index = h_e5f51266 at [type+0x198]: FUN_00149d30 reads them; the block's +0x34 /
/// +0x38, the offsets the #196 leads give), its stack-limit ([type+0x180], FUN_0014bfe0's clamp),
/// whether the item box lists it (h_1852ab6c, the block's byte +0x71, type+0x1d1: FUN_0014d680),
/// its use type (h_1ee2f4ed, the IOU_ enum, [type+0x174]) and its name (stringtable-name).
#[derive(Clone, Debug, Default)]
pub struct ItemInfo {
    pub group: i64,
    pub index: i64,
    pub limit: i64,
    pub listed: bool,
    pub use_type: i64,
    pub label: String,
}

/// Item type `kind` (FUN_00160da0 finds a type by name): an `<inventory>` entry (`Game::items`:
/// the ammo, the medkits, the OrgSen, the Hat ...) or an `<inventory-grenade>` one (read with the
/// weapons, `Game::weapons`, group-type 2 or 3: every grenade's h_1852ab6c is true in the data).
/// None for a name no loaded objecttypes defines (FUN_0014dd50 skips it).
pub fn item_info(game: &Game, kind: u32) -> Option<ItemInfo> {
    if let Some(i) = game.items.get(&kind) {
        return Some(ItemInfo { group: i.group, index: i.kind, limit: i.stack_limit, listed: i.selectable, use_type: i.use_type, label: i.label.clone() });
    }
    game.weapons.get(&kind).filter(|d| matches!(d.group_type, IG_GRENADE | IG_EXPLOSIVE)).map(|d| ItemInfo {
        group: d.group_type, index: d.item_index, limit: d.stack_limit, listed: true, use_type: d.use_type, label: d.label.clone(),
    })
}

/// One stack of a store: its key (category, index), the item type it holds (the first one added
/// to it, FUN_0014bfe0) and how many.
#[derive(Clone, Debug, PartialEq)]
pub struct Stack {
    pub group: i64,
    pub index: i64,
    pub kind: u32,
    pub count: i64,
}

/// FUN_0014bfe0: `n` of item type `kind` added to `store`: the stack of its (category, index)
/// (FUN_0014bee0 finds it; a new one here, kept in the store's order) takes the type if it had
/// none, and the count goes up by n, held to the type's stack-limit (`n = limit - count` where
/// `count + n` would pass it: so nothing at a limit of 0). Returns what was added. (FUN_00149d30
/// sends a type whose (category, index) another type holds to a stack of its own in category 0;
/// no two types a zone's squad placements carry share a key, so that isn't modelled.)
fn add(store: &mut Vec<Stack>, info: &ItemInfo, kind: u32, n: i64) -> i64 {
    let at = match store.iter().position(|s| (s.group, s.index) == (info.group, info.index)) {
        Some(at) => at,
        None => {
            let at = store.iter().position(|s| (s.group, s.index) > (info.group, info.index)).unwrap_or(store.len());
            store.insert(at, Stack { group: info.group, index: info.index, kind, count: 0 });
            at
        }
    };
    let s = &mut store[at];
    let n = n.min(info.limit - s.count).max(0);
    s.count += n;
    n
}

/// The squad's store from its members' inventories (each a placement's `<h_10dd6db2 name
/// count>` list): each member's own store first (FUN_0014dd50 -> FUN_0014ce90 -> FUN_0014bfe0, the
/// clamp per stack), merged into the squad's as it joins (FUN_0014c060: each typed stack through
/// FUN_0014bfe0 again), in the store's (category, index) order. `info` finds a type
/// (`item_info`); a name it doesn't know is skipped, and so is a count under 1 (a stack whose
/// count goes to 0 loses its type, FUN_0014aae0).
pub fn pool<'a>(members: impl IntoIterator<Item = &'a [(u32, i64)]>, info: impl Fn(u32) -> Option<ItemInfo>) -> Vec<Stack> {
    let mut squad: Vec<Stack> = vec![];
    for items in members {
        let mut own: Vec<Stack> = vec![];
        for &(kind, n) in items {
            if let (Some(i), true) = (info(kind), n > 0) {
                add(&mut own, &i, kind, n);
            }
        }
        for s in own.iter().filter(|s| s.count > 0) {
            if let Some(i) = info(s.kind) {
                add(&mut squad, &i, s.kind, s.count);
            }
        }
    }
    squad.retain(|s| s.count > 0);
    squad
}

/// The Medkit a character's type brings to a deathmatch start (#832): the Medkit (5, 0) stack its
/// `<inventory>` items make by the store's rule (`pool`: an unknown name skipped, the stack-limit
/// held), as (item type, count); None without one. Each of the game's 20 deathmatch types carries
/// one h_192d5337 beside its ammo and each of Reloaded's own deathmatch types one too; no squad
/// deathmatch type and no member type of Reloaded's squads carries one (own_types.rs `DM_MEDKIT`:
/// the objecttypes-dm.xml lines). The game's deathmatch characters start with it (todo/206-phase
/// take01 at 1.0 s: both players' item boxes on mp1 read "Medkit"), and a deathmatch start gives it
/// to all 34 deathmatch types (#843), the game's twenty included, as their inventories give it (the product
/// owner's decision of 2026-12-19).
pub fn type_medkits(items: &[(u32, i64)], info: impl Fn(u32) -> Option<ItemInfo>) -> Option<(u32, i64)> {
    pool([items], info).into_iter().find(|s| (s.group, s.index) == (IG_HEAL, MEDKIT_INDEX)).map(|s| (s.kind, s.count))
}

/// Whether a squad of these types, on a map without squad placements, starts with what its types
/// carry alone (`StartStore::typed`): every one of them one of the game's own multiplayer types, a
/// squad deathmatch's `sdm_*` or a deathmatch's `dm` of mp_common (`character_class::
/// is_deathmatch`). Reloaded's own types have a rule of their own (`own_squad`, `own_characters`).
fn typed_squad(types: &[Option<&CharacterType>]) -> bool {
    !types.is_empty() && types.iter().all(|t| t.is_some_and(is_deathmatch))
}

/// Whether a squad of these types is one of Reloaded's own squads': every one of them a member type
/// of one of the thirteen (own_types.rs: "reloaded/<library>", #832). Such a squad's store starts
/// with what its types carry, topped up (`own_stock`).
fn own_squad(types: &[Option<&CharacterType>]) -> bool {
    !types.is_empty() && types.iter().all(|t| t.is_some_and(|t| t.is_own() && t.library != DM_LIBRARY))
}

/// Whether these are Reloaded's own deathmatch characters' types ("reloaded/dm", own_types.rs
/// `DEATHMATCH`): they follow the squads' rule, so they match the game's. Each carries ammo for its
/// gun among its items, so none needs a top-up, on any map: where the map's data lacks an item of
/// theirs, the data's record of it stands in (`own_item_info`). That is the lead's choice, told to the
/// product owner, who decided the rule for the squads: so this is a test of its own, and without it in
/// `start` those characters would keep Reloaded's full stacks.
fn own_characters(types: &[Option<&CharacterType>]) -> bool {
    !types.is_empty() && types.iter().all(|t| t.is_some_and(|t| t.is_own() && t.library == DM_LIBRARY))
}

/// An item type as the stock of one of Reloaded's own types reads it: the loaded data's (`item_info`),
/// else the ammo item of that name as the data has it elsewhere (play_ammo.rs `fallback_item`). So
/// their rounds don't go by the map played (#813): mp1's data has no Particle Ammo and mp2's no Sonic,
/// which the Red Hand, and Private Cogburn and the Filthy Mutant carry. The game's own types keep
/// `item_info` alone: the game knows only what its data defines.
fn own_item_info(game: &Game, kind: u32) -> Option<ItemInfo> {
    item_info(game, kind).or_else(|| super::ammo::fallback_item(kind))
}

/// The ammo item one of Reloaded's own squads is topped up with for `ammo_type`: the loaded data's
/// (play_ammo.rs `ammo_item`), else the data's one item of that type (`fallback_ammo`), as
/// `own_item_info` reads it.
fn own_ammo_item(game: &Game, ammo_type: i64) -> Option<u32> {
    super::ammo::ammo_item(game, ammo_type).or_else(|| super::ammo::fallback_ammo(ammo_type))
}

/// The ammo-type a gun reloads from the squad's store: None for a clip that recharges by itself
/// (ammo-regen, h_1d1e0e9c: the LZRs), one that never runs out (a clip size below 0: the natural
/// weapons) or a thing with no clip (size 0).
fn reserve_type(def: &WeaponDef) -> Option<i64> {
    (def.ammo_regen <= 0.0 && def.ammo > 0 && def.ammo_type > 0).then_some(def.ammo_type)
}

/// One gun's top-up (`top_up_dry_guns`): the gun, the ammo item added for it and how many rounds the store
/// took (held to the item's stack-limit, so possibly none).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TopUp {
    pub gun: u32,
    pub item: u32,
    pub rounds: i64,
}

/// Reloaded's own rule, the product owner's decision of 2027-01-01 (#813): a squad of Reloaded's own
/// isn't left with a gun nobody in it has ammo for, as fifteen guns of seven of the thirteen
/// squads would be. For each of `guns` (the weapon's key and the ammo-type it reloads from,
/// `reserve_type`) whose type `stacks` holds no rounds of as the types left it, the rounds the
/// classes carry of that type are added (`class_ammo`: 120 High ROF, 100 Particle and Sonic, 60
/// Bio, 40 Shotgun, 25 11mm), or half the item's stack-limit where no class carries the type (Rail
/// 200, Cutter 60, Rocket 20), once for each such gun, held to the stack-limit (`add`). `item_of`
/// finds the ammo item of a type for those halves, `info` an item's record. Returns what was added
/// for each gun; a gun whose type has no item to add is warned of and left dry.
pub fn top_up_dry_guns(stacks: &mut Vec<Stack>, guns: &[(u32, i64)], item_of: impl Fn(i64) -> Option<u32>,
                       info: impl Fn(u32) -> Option<ItemInfo>) -> Vec<TopUp> {
    // (the types with rounds before any top-up: two dry guns of a type each add theirs)
    let had: Vec<i64> = stacks.iter().filter(|s| s.group == IG_AMMO && s.count > 0).map(|s| s.index).collect();
    let mut added = vec![];
    for &(gun, ammo_type) in guns.iter().filter(|(_, t)| !had.contains(t)) {
        let class = class_ammo(ammo_type, |k| info(k).filter(|i| i.group == IG_AMMO).map(|i| i.index));
        let found = class.or_else(|| {
            let item = item_of(ammo_type)?;
            Some((item, info(item)?.limit / 2))
        }).and_then(|(item, rounds)| Some((item, rounds, info(item)?)));
        let Some((item, rounds, i)) = found else {
            warn!("inventory: no ammo item of type {ammo_type} found: no top-up for the gun h_{gun:08x} (#813)");
            continue;
        };
        added.push(TopUp { gun, item, rounds: add(stacks, &i, item, rounds) });
    }
    added
}

/// The rounds one of Reloaded's own squads starts with on a map without placements, and an own
/// deathmatch character: what its types carry, pooled as the game pools a squad's (`type_stock`),
/// the ammo alone (their grenades stay as Reloaded's rule has them, #832: none at the start), then
/// topped up for the `guns` the pool has nothing for (`top_up_dry_guns`, #813). Their items and the
/// ammo items of the top-up are read with `own_item_info` and `own_ammo_item`, so the rounds are the
/// same whichever map is played. Also the top-ups made.
fn own_stock<'a>(game: &Game, types: impl IntoIterator<Item = &'a CharacterType>, guns: &[(u32, i64)]) -> (Vec<Stack>, Vec<TopUp>) {
    let info = |k| own_item_info(game, k);
    let mut stacks = type_stock(types, info);
    stacks.retain(|s| s.group == IG_AMMO);
    let added = top_up_dry_guns(&mut stacks, guns, |t| own_ammo_item(game, t), info);
    (stacks, added)
}

/// The rounds and grenades a squad of the game's multiplayer types starts with (#813, #844): what
/// its types' `<inventory>` items make by the store's rule (`pool`: each member's own store holds at
/// most a stack of an item, and so does the squad's), its Medkit apart (`type_medkits`). In the game
/// each character of a squad deathmatch or a deathmatch is made from a member record, which carries
/// its type's two weapons and six items (a squad deathmatch's FUN_00088610 -> FUN_000884b0, a
/// deathmatch's 0x89230); it is given them as it is made (FUN_0008af20 -> FUN_0008b300 ->
/// FUN_0008b1f0, FUN_0014ce90 -> FUN_0014bfe0) and brings them to its squad's one store as it joins
/// (FUN_0005b9a0, called at 0x8af43, -> FUN_0014cb60 -> FUN_0014c060), a deathmatch's player a squad
/// of its own. Pooled, the game's five squads carry: Brute Force 11mm 12, High ROF 120, Particle
/// 194 and Shotgun 24; the Feral Hunting Pack High ROF 400, Particle 152 and Cutter 120; the Shrike
/// Raiders High ROF 520 and the Hunter Lord's 3 Sonic (h_0959b0fc, h_ec0bf28f, todo/358-sdm-portraits
/// take15's "Sonic 3"); Ferguson's Rebels High ROF 240 and Particle 120; the Seer Coven none.
pub fn type_stock<'a>(types: impl IntoIterator<Item = &'a CharacterType>, info: impl Fn(u32) -> Option<ItemInfo>) -> Vec<Stack> {
    let mut stacks = pool(types.into_iter().map(|t| &t.items[..]), info);
    stacks.retain(|s| matches!(s.group, IG_AMMO | IG_GRENADE | IG_EXPLOSIVE));
    stacks
}

/// The squad's store at the level's start (`pool` over the level's squad spawns, play_triggers.rs
/// `SquadSpawns`: each spawn-trigger's template, and each member placed in the world), built as the
/// map starts; `stock` and play_ammo.rs hand it out. On a later zone of a mission (`restored`) it
/// starts from the save game's store instead (FUN_00089ea0, #231). A squad of the game's
/// multiplayer types without placements (`typed`) starts with its types' rounds and grenades
/// (`type_stock`, #813, #844).
#[derive(Resource, Default)]
pub struct StartStore {
    /// its stacks, in the store's (category, index) order
    pub stacks: Vec<Stack>,
    /// the level starts its squad from placements, whose inventories are the start (every
    /// campaign zone); false on a map without (the test map's floor, the deathmatch maps), where
    /// Reloaded stocks its own (`stock`: on a deathmatch map with the character's type's Medkit)
    pub placed: bool,
    /// the store came from the save game (`Campaign::carried`): a later zone of a mission, whose
    /// saved stacks replace the restored members' placements (and which uses its carried ammo
    /// alone, play_ammo.rs `stock`)
    pub restored: bool,
    /// the store is what the squad's types carry, on a map without placements outside the test map:
    /// the game's own multiplayer squads' (`typed_squad`, #813), or Reloaded's own squads' and
    /// deathmatch characters', topped up for a gun they have nothing for (`own_squad`,
    /// `own_characters`, `top_up_dry_guns`). The reserve is those rounds alone (play_ammo.rs `stock`)
    pub typed: bool,
}

impl StartStore {
    /// The rounds of each ammo-type the squad starts with: the IG_AMMO stacks, by index.
    pub fn ammo(&self) -> impl Iterator<Item = (i64, i64)> + '_ {
        self.stacks.iter().filter(|s| s.group == IG_AMMO).map(|s| (s.index, s.count))
    }

    /// Whether the reserve starts with the store's rounds alone (play_ammo.rs `stock`): a store restored
    /// from a save, one that is what the squad's types carry (`typed`, #813), or placements that carry
    /// ammo; else Reloaded's full stacks.
    pub fn carried_only(&self) -> bool {
        self.restored || self.typed || (self.placed && self.ammo().next().is_some())
    }

    /// Whether the squad's grenades are the store's on a map other than the test map (`stock`): placements
    /// start it, or nothing was restored (a map without placements: its types' grenades, #844).
    pub fn holds_grenades(&self) -> bool {
        self.placed || !self.restored
    }

    /// How many of grenade kit `kit` the squad starts with: its stacks' (category 2 or 3) whose
    /// type has the kit's label (one in the data per zone), held to the kit's stack-limit. (Each
    /// stack is held to its own type's already; the kit's limit only matters were two types of a
    /// label carried together, which no zone does, and a kit without one isn't held.) Two kits
    /// can share a label (a level's own Sentry beside the squad's, #317): the label's stacks go to
    /// the first of them, `first`, the squad's, and none to the others, so one stack isn't
    /// carried twice.
    fn grenades(&self, game: &Game, kit: &WeaponDef, first: bool) -> i64 {
        if !first {
            return 0;
        }
        let n: i64 = self.stacks.iter().filter(|s| matches!(s.group, IG_GRENADE | IG_EXPLOSIVE))
            .filter(|s| item_info(game, s.kind).is_some_and(|i| i.label.eq_ignore_ascii_case(&kit.label))).map(|s| s.count).sum();
        if kit.stack_limit > 0 { n.min(kit.stack_limit) } else { n }
    }
}

/// An item of the squad's store that isn't ammo, a grenade or the Medkit (5, 0) (`Player::others`,
/// in the store's (category, index) order): the 60-point Medkit (5, 2), the OrgSen, the Hat,
/// "Alien Technology Acquired!". The OrgSen's use is play_vision.rs's (#21); the Hat's isn't in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Carried {
    /// its item type (a `Game::items` key)
    pub kind: u32,
    pub count: i64,
    /// the item box lists it: its type's h_1852ab6c (FUN_0014d680)
    pub listed: bool,
    /// its type's use type (h_1ee2f4ed): whose skill takes it (play_skills.rs `uses_item`)
    pub use_type: i64,
    /// it heals as a Medkit does (its function-type IFSET_GENERIC_HEALING: the 60-point Medkit),
    /// used as one (play_pickups.rs `use_medkit`) and red at full health
    pub heals: bool,
}

impl Carried {
    /// The item of type `kind` (`count` of it), as the store's item data has it.
    pub fn of(game: &Game, kind: u32, count: i64) -> Option<Carried> {
        let i = item_info(game, kind)?;
        let heals = game.items.get(&kind).is_some_and(|t| t.function == IFSET_GENERIC_HEALING);
        Some(Carried { kind, count, listed: i.listed, use_type: i.use_type, heals })
    }
}

/// The map starts: the squad's store from the save game's (a later zone of a mission,
/// FUN_00089ea0) and from its placements (`StartStore`), logged with BF_INVENTORY_LOG. A member
/// FUN_00129080 restores (alive with a current weapon) and a dead member's slot both skip the
/// placement's inventory; a slot with current-weapon 0 keeps it. The saved store's stacks and the
/// fresh placements' are merged by the store's rule (`add`). A squad without placements (a squad
/// deathmatch's, a deathmatch's player) of the game's own multiplayer types starts with what its
/// types carry, the player's and each squad member's (`typed_squad`, `type_stock`: #813, #844); one
/// of Reloaded's own types with their rounds, topped up (`own_squad`, `own_characters`,
/// `own_stock`: #813). The test map's floor keeps Reloaded's stock.
fn start(mut commands: Commands, game: Res<GameData>, spawns: Option<Res<super::triggers::SquadSpawns>>,
         campaign: Option<Res<super::flags::Campaign>>, player: Option<Res<Player>>, squad: Option<Res<Squad>>,
         test: Option<Res<super::testmap::TestMap>>) {
    let none = super::triggers::SquadSpawns::default();
    let spawns = spawns.as_deref().unwrap_or(&none);
    let campaign = campaign.as_deref();
    let restored = campaign.is_some_and(|c| c.carried);
    let saved = if restored { campaign.unwrap().saved_items() } else { vec![] };
    let mut stacks: Vec<Stack> = vec![];
    for &(kind, n) in &saved {
        if let Some(i) = item_info(&game.0, kind) {
            add(&mut stacks, &i, kind, n);
        }
    }
    let placed: Vec<&super::triggers::SquadSpawn> = spawns.0.iter()
        .filter(|s| !restored || campaign.and_then(|c| c.saved_member(super::squad_type(s.slot)))
            .is_none_or(|m| m.alive && !m.restored))
        .collect();
    let placed_stacks = pool(placed.iter().map(|s| &s.items[..]), |k| item_info(&game.0, k));
    for s in &placed_stacks {
        if let Some(i) = item_info(&game.0, s.kind) {
            add(&mut stacks, &i, s.kind, s.count);
        }
    }
    // (a squad without placements: the game's multiplayer types' rounds and grenades, or, of
    // Reloaded's own types, their rounds topped up for a gun the pool has none for, #813)
    let members: Vec<&Player> = player.iter().map(|p| &**p)
        .chain(squad.iter().flat_map(|s| s.0.iter().filter(|m| m.in_squad())))
        .collect();
    let types: Vec<Option<&CharacterType>> = members.iter().map(|m| game.0.character_type(m.kind)).collect();
    let own = own_squad(&types) || own_characters(&types);
    let typed = spawns.0.is_empty() && !restored && test.is_none() && (typed_squad(&types) || own);
    // (the items of Reloaded's own types are read wherever the map's data has them or not,
    // `own_item_info`; the game's types know only what it defines, as the game does)
    let info = |k: u32| if own { own_item_info(&game.0, k) } else { item_info(&game.0, k) };
    let (from_types, topped) = if !typed {
        (vec![], vec![])
    } else if own {
        // (the guns each takes in, its loadout or its type's own, that reload from the store)
        let guns: Vec<(u32, i64)> = members.iter()
            .flat_map(|m| m.enemy.weapons.as_ref().or_else(|| game.0.character_type(m.kind).map(|t| &t.weapons)).into_iter().flatten())
            .filter_map(|&w| Some((w, reserve_type(game.0.weapons.get(&w)?)?)))
            .collect();
        own_stock(&game.0, types.iter().flatten().copied(), &guns)
    } else {
        (type_stock(types.iter().flatten().copied(), info), vec![])
    };
    for s in &from_types {
        if let Some(i) = info(s.kind) {
            add(&mut stacks, &i, s.kind, s.count);
        }
    }
    stacks.retain(|s| s.count > 0);
    if std::env::var("BF_INVENTORY_LOG").is_ok() {
        let name = |k: u32| info(k).map_or(format!("h_{k:08x}"), |i| i.label);
        for s in &spawns.0 {
            println!("inventory: {}'s placement carries {}", CHARACTERS[s.slot],
                     s.items.iter().map(|&(k, n)| format!("{} {n}", name(k))).collect::<Vec<_>>().join(", "));
        }
        let source = if restored { format!("; the save game's store ({} items) and the remaining placements", saved.len()) }
                     else if !spawns.0.is_empty() { String::new() }
                     else if typed && own { "; no squad placement: Reloaded's own types' rounds, topped up".into() }
                     else if typed { "; no squad placement: the multiplayer types' rounds and grenades".into() }
                     else { "; no squad placement: Reloaded's own stock".into() };
        println!("inventory: the squad's store at the start ({} stacks{}): {}", stacks.len(), source,
                 stacks.iter().map(|s| format!("({}, {}) {} {}", s.group, s.index, name(s.kind), s.count)).collect::<Vec<_>>().join(", "));
        for t in &topped {
            let gun = game.0.weapons.get(&t.gun).map_or_else(|| format!("h_{:08x}", t.gun), |d| d.label.clone());
            println!("inventory: no rounds for the {gun} in the squad's types: {} {} added for it (#813)", name(t.item), t.rounds);
        }
    }
    commands.insert_resource(StartStore { stacks, placed: !spawns.0.is_empty(), restored, typed });
}

/// An inventory item as the store's selection pair (category, index; inv+0x1c0 / +0x1c4): the
/// game's none (10, -1), Hawk's Power Blade (10, -2), a grenade kit's group-type and item-index,
/// the Medkit (5, 0) or another item's item_info key (FUN_000816f0 saves the pair, FUN_00129080
/// restores it).
pub fn item_pair(game: &Game, kits: &GrenadeKits, item: Option<Item>) -> (i64, i64) {
    match item {
        Some(Item::Grenade(k)) => kits.0.get(k).map_or((10, -1), |g| (g.def.group_type, g.def.item_index)),
        Some(Item::Medkit) => (IG_HEAL, MEDKIT_INDEX),
        Some(Item::Other(kind)) => item_info(game, kind).map_or((10, -1), |i| (i.group, i.index)),
        Some(Item::Blade) => (10, -2),
        None => (10, -1),
    }
}

/// The item a saved selection pair names, checked against what the squad carries (FUN_00129080
/// restores front+0x1c0 / +0x1c4; the item box's own selection): a grenade kit, the Medkit, a
/// carried other item (the 60-point Medkit included), Hawk's Power Blade, else None (the game's
/// none or an item no longer held; `stock` then takes the first stack).
pub fn item_from_pair(p: &Player, game: &Game, kits: &GrenadeKits, pair: (i64, i64)) -> Option<Item> {
    if pair == (10, -2) {
        return Some(Item::Blade);
    }
    if let Some(k) = kits.0.iter().position(|k| (k.def.group_type, k.def.item_index) == pair) {
        return Some(Item::Grenade(k));
    }
    if pair == (IG_HEAL, MEDKIT_INDEX) {
        return Some(Item::Medkit);
    }
    p.others.iter().find(|c| item_info(game, c.kind).is_some_and(|i| (i.group, i.index) == pair)).map(|c| Item::Other(c.kind))
}

/// The squad store as the save game lists it (FUN_00081d10): (item type, count) for every stack
/// with a count above 0, in the store's (category, index) order: the reserve's ammo stacks (an
/// ammo-type's item type from `game.items`, group IG_AMMO), the grenades by kit (each kit's
/// definition name), the Medkit (its carried type) and the other items.
/// `reserve` is the squad's reserve (play_ammo.rs) and `kits` the loaded grenade kits.
pub fn carried_stacks(p: &Player, game: &Game, reserve: &super::ammo::Reserve, kits: &GrenadeKits) -> Vec<(u32, i64)> {
    let mut out: Vec<(u32, i64)> = vec![];
    for (ammo_type, n) in reserve.carried() {
        if let Some(kind) = game.items.iter().filter(|(_, t)| t.group == IG_AMMO && t.kind == ammo_type).map(|(&k, _)| k).min() {
            out.push((kind, n));
        }
    }
    for (k, &n) in kits.0.iter().zip(&p.grenades) {
        if n > 0 {
            out.push((k.def.name, n));
        }
    }
    if p.medkits > 0 && p.medkit_kind != 0 {
        out.push((p.medkit_kind, p.medkits));
    }
    for c in &p.others {
        if c.count > 0 {
            out.push((c.kind, c.count));
        }
    }
    out.sort_by_key(|&(kind, _)| item_info(game, kind).map_or((i64::MAX, i64::MAX), |i| (i.group, i.index)));
    out
}

/// The squad's items, once the controlled character is loaded: its grenades (again after a
/// respawn, play.rs `spawn_unit`, which empties them: a respawn starts with the start's), and once
/// per squad its Medkits and other items (`Player::stocked`: a respawn keeps the Medkits taken).
/// From the store where placements start the squad (`StartStore`); on the test map a full stack
/// (stack-limit) of every grenade type; on a map without placements the grenades of the squad's
/// squad deathmatch types (#844, `type_stock`) and no other (#842, the game's deathmatch types
/// carry none), and the controlled character's type's Medkit (#832, `type_medkits`: a deathmatch
/// type's one; a match's next round stocks it again, play_match.rs `next_round`). The first time,
/// the item box's
/// selection: the first listable stack in the store's order (the front's starts at none and
/// FUN_0014db60 steps it to the first: #196 AC-04), its NEW flag cleared and every other stack's
/// set (play_itembox.rs `ItemBox::start`, AC-22).
/// Test hooks: BF_TEST_GRENADE_TYPE=<label> (e.g. Sonic) selects that type, giving a stack of it if
/// none is carried; BF_TEST_ITEM=<label> selects the carried item of that name; BF_TEST_INV and
/// BF_TEST_INV_NEW set the pool and its NEW flags (the module notes).
#[allow(clippy::too_many_arguments)]
pub fn stock(mut player: ResMut<Player>, kits: Option<Res<GrenadeKits>>, test: Option<Res<super::testmap::TestMap>>, store: Res<StartStore>,
             game: Res<GameData>, mut boxed: ResMut<super::itembox::ItemBox>) {
    let Some(kits) = kits else { return };
    if player.loaded.is_none() || (player.stocked && player.grenades.len() == kits.0.len()) {
        return;
    }
    let p = &mut *player;
    let first_stock = !p.stocked;
    // the store's grenades go to the squad: the placements' (a mission) or the squad deathmatch
    // types' (#844); a deathmatch map's store has none (#842: its pickups give them)
    let from_store = store.holds_grenades();
    p.grenades = kits.0.iter().enumerate().map(|(i, k)| match (test.is_some(), from_store) {
        (true, _) => k.def.stack_limit.max(1),
        (false, true) => store.grenades(&game.0, &k.def, !kits.0[..i].iter().any(|o| o.def.label.eq_ignore_ascii_case(&k.def.label))),
        (false, false) => 0,
    }).collect();
    let log = std::env::var("BF_INVENTORY_LOG").is_ok();
    if !p.stocked {
        p.stocked = true;
        p.medkits = 0;
        p.others.clear();
        for s in &store.stacks {
            let Some(i) = item_info(&game.0, s.kind) else { continue };
            match (s.group, s.index) {
                (IG_AMMO, _) => {}
                (IG_GRENADE | IG_EXPLOSIVE, _) => {
                    if log && !kits.0.iter().any(|k| k.def.label.eq_ignore_ascii_case(&i.label)) {
                        println!("inventory: {} {}: no grenade type of that name loaded: not carried", i.label, s.count);
                    }
                }
                (IG_HEAL, MEDKIT_INDEX) => {
                    p.medkits = s.count;
                    p.medkit_kind = s.kind;
                }
                _ => {
                    if let Some(c) = Carried::of(&game.0, s.kind, s.count) {
                        p.others.push(c);
                    }
                }
            }
        }
        // (#832) a map without placements outside the test map (the deathmatch maps): the controlled
        // character's type's Medkit, as a deathmatch character starts with its type's (`type_medkits`);
        // a game type's rounds and grenades are in the store already (`type_stock`, #813)
        if test.is_none() && !store.placed && !store.restored {
            if let Some((kind, n)) = game.0.character_type(p.kind).and_then(|t| type_medkits(&t.items, |k| item_info(&game.0, k))) {
                (p.medkits, p.medkit_kind) = (n, kind);
                if log {
                    println!("inventory: {}'s type carries {n} {} (h_{kind:08x}): its store's at a deathmatch start (#832)", unit_name(p),
                             item_info(&game.0, kind).map_or(String::new(), |i| i.label));
                }
            }
        }
        if let Ok(v) = std::env::var("BF_TEST_INV") {
            test_inventory(p, &game.0, &kits, &v, log);
        }
    }
    // the item box's first item, or the saved selection on a carried member (FUN_00129080
    // restores the selection pair; a stack no longer held falls back to the first; a respawn
    // keeps the selection: play_itembox.rs moves it on if it ran out)
    if first_stock {
        let saved = p.carry_item.take().and_then(|pair| item_from_pair(p, &game.0, &kits, pair)).filter(|&i| item_count(p, i) > 0);
        p.item = saved.or_else(|| super::itembox::first(p));
    }
    if let Some(k) = std::env::var("BF_TEST_GRENADE_TYPE").ok().and_then(|l| kits.find(&l)) {
        if p.grenades[k] <= 0 {
            p.grenades[k] = kits.0[k].def.stack_limit.max(1);
        }
        p.item = Some(Item::Grenade(k));
    }
    // BF_TEST_ITEM=<label>: the carried item of that name selected
    if let Ok(want) = std::env::var("BF_TEST_ITEM") {
        if let Some(i) = named(p, &game.0, &kits, want.trim()).filter(|&i| item_count(p, i) > 0) {
            p.item = Some(i);
        }
    }
    if first_stock {
        let all = items(p);
        let by_name = |n: &str| named(p, &game.0, &kits, n);
        boxed.start(&all, p.item, by_name);
    }
    if log {
        println!("inventory: {}: {}; the item box shows {}", unit_name(p), held(p, &game.0, &kits),
                 p.item.map_or("nothing".to_string(), |i| item_label(&game.0, &kits, p, i)));
    }
}

/// What the squad's store holds, for BF_INVENTORY_LOG: the grenades carried, the Medkits (and
/// their type), and the other items with their counts, those the item box doesn't list marked. An
/// item is named by its stringtable-name, else its display name (e01's briefcase h_155f189a, whose
/// stringtable-name h_f5ddc4d3 the string table lacks), else its id.
fn held(p: &Player, game: &Game, kits: &GrenadeKits) -> String {
    let grenades: Vec<String> = kits.0.iter().zip(&p.grenades).filter(|(_, &n)| n > 0).map(|(k, n)| format!("{} {n}", k.def.label)).collect();
    let name = |kind: u32| match item_info(game, kind) {
        Some(i) if !i.label.is_empty() => i.label,
        _ => game.items.get(&kind).filter(|i| i.message != 0).and_then(|i| game.strings.get(&i.message).cloned())
            .unwrap_or_else(|| format!("h_{kind:08x}")),
    };
    format!("grenades [{}], medkits {} ({}), others [{}]", grenades.join(", "), p.medkits,
            item_info(game, p.medkit_kind).map_or("-".to_string(), |i| i.label),
            p.others.iter().map(|c| format!("{} {}{}", name(c.kind), c.count, if c.listed { "" } else { " (not listed)" })).collect::<Vec<_>>().join(", "))
}

/// The map is left (a zone's end, the end screen's way on, the title): with BF_INVENTORY_LOG, what
/// the squad's store holds then (`held`), so a run shows what a pickup put in it was still there at
/// the zone's end (#746: the mission items). The store goes into the save at a zone's end
/// (play_flags.rs `save_squad`, #231) and starts the next zone from there (`start`).
fn log_left(player: Res<Player>, game: Res<GameData>, kits: Option<Res<GrenadeKits>>) {
    if std::env::var("BF_INVENTORY_LOG").is_err() || !player.stocked {
        return;
    }
    let none = GrenadeKits::default();
    println!("inventory: t {:.2}: the map is left: {}'s store: {}", player.sim_time, unit_name(&player),
             held(&player, &game.0, kits.as_deref().unwrap_or(&none)));
}

/// The squad's other items as a pickup fills them (the walk-over's FUN_0014ce90 -> FUN_0014bfe0,
/// play_item_pickups.rs): `n` of item type `kind` into its stack held to the type's stack-limit
/// ([type+0x180]), the stack made in the store's (category, index) order when the squad has none
/// (the OrgSen's (6, 0) after the Medkit (5, 2)); how many went in (0 for a stack at its limit, or
/// an item type the store doesn't know).
pub fn put_other(p: &mut Player, game: &Game, kind: u32, n: i64) -> i64 {
    let Some(info) = item_info(game, kind) else { return 0 };
    let key = |k: u32| item_info(game, k).map_or((i64::MAX, 0), |i| (i.group, i.index));
    match p.others.iter().position(|c| c.kind == kind) {
        Some(at) => {
            let added = n.min(info.limit - p.others[at].count).max(0);
            p.others[at].count += added;
            added
        }
        None => {
            let added = n.min(info.limit).max(0);
            if let (true, Some(c)) = (added > 0, Carried::of(game, kind, added)) {
                let at = p.others.iter().position(|o| key(o.kind) > key(kind)).unwrap_or(p.others.len());
                p.others.insert(at, c);
            }
            added
        }
    }
}

/// The squad's stack a test hook names (BF_TEST_ITEM, BF_TEST_INV_NEW): a grenade type's label,
/// Medkit (the (5, 0) stack), Medkit60 (the (5, 2) one), another listed item's label (OrgSen,
/// Hat), the controlled character's skill holder's item by its label (PwrBld, Hawk's Power Blade,
/// #145), any case.
fn named(p: &Player, game: &Game, kits: &GrenadeKits, name: &str) -> Option<Item> {
    if let Some(k) = kits.find(name) {
        return Some(Item::Grenade(k));
    }
    if name.eq_ignore_ascii_case("medkit") {
        return Some(Item::Medkit);
    }
    if super::power_blade::carried(p) && item_info(game, super::skills::holder_item(p)).is_some_and(|i| i.label.eq_ignore_ascii_case(name)) {
        return Some(Item::Blade);
    }
    let medkit60 = name.eq_ignore_ascii_case("medkit60");
    p.others.iter().map(|c| c.kind).find(|&k| item_info(game, k).is_some_and(|i| if medkit60 { (i.group, i.index) == MEDKIT60 } else { i.label.eq_ignore_ascii_case(name) }))
        .map(Item::Other)
}

/// The item type of the first (by name) listed type of `game` whose item data `want` takes.
fn type_where(game: &Game, want: impl Fn(&ItemInfo) -> bool) -> Option<u32> {
    let mut kinds: Vec<u32> = game.items.keys().copied().filter(|&k| item_info(game, k).is_some_and(|i| i.listed && want(&i))).collect();
    // (a carried type before the pickup that gives it: the OrgSen h_11433446, which the squad
    // carries, before h_05a87396, which lies in the world and names it as its pickup-archetype)
    kinds.sort_by_key(|k| (game.items.get(k).is_some_and(|i| i.gives != 0), *k));
    kinds.first().copied()
}

/// BF_TEST_INV=<name>:<n>,...: the pool's counts at the start (the module notes): a grenade type
/// by its label, Medkit the (5, 0) stack, Medkit60 the (5, 2) one, another listed item type by its
/// label; an item not carried yet is added in the store's (category, index) order. #196's
/// nine-stack snapshot: Frag:5,Gas:5,Sonic:4,Energy:5,Sentry:3,Roller:4,Medkit:2,Medkit60:2,OrgSen:1.
fn test_inventory(p: &mut Player, game: &Game, kits: &GrenadeKits, spec: &str, log: bool) {
    for entry in spec.split(',') {
        let Some((name, n)) = entry.split_once(':') else { continue };
        let (name, Ok(n)) = (name.trim(), n.trim().parse::<i64>()) else { continue };
        let n = n.max(0);
        if let Some(k) = kits.find(name) {
            p.grenades[k] = n;
        } else if name.eq_ignore_ascii_case("medkit") {
            p.medkits = n;
            if p.medkit_kind == 0 {
                p.medkit_kind = type_where(game, |i| (i.group, i.index) == (IG_HEAL, MEDKIT_INDEX)).unwrap_or(0);
            }
        } else {
            let medkit60 = name.eq_ignore_ascii_case("medkit60");
            let Some(kind) = type_where(game, |i| if medkit60 { (i.group, i.index) == MEDKIT60 } else { i.label.eq_ignore_ascii_case(name) }) else {
                println!("inventory: BF_TEST_INV: no listed item type {name}");
                continue;
            };
            match p.others.iter_mut().find(|c| c.kind == kind) {
                Some(c) => c.count = n,
                None => {
                    let Some(c) = Carried::of(game, kind, n) else { continue };
                    let key = |k: u32| item_info(game, k).map_or((i64::MAX, 0), |i| (i.group, i.index));
                    let at = p.others.iter().position(|o| key(o.kind) > key(kind)).unwrap_or(p.others.len());
                    p.others.insert(at, c);
                }
            }
        }
        if log {
            println!("inventory: BF_TEST_INV: {name} {n}");
        }
    }
}

/// An item's name in the item box (its type's stringtable-name): a grenade type's label, the
/// carried Medkit's, another item's, the skill holder's item's (the Power Blade's h_11cb3e08
/// "PwrBld", #145 take06).
pub fn item_label(game: &Game, kits: &GrenadeKits, p: &Player, item: Item) -> String {
    match item {
        Item::Grenade(k) => kits.0.get(k).map_or_else(String::new, |g| g.def.label.clone()),
        Item::Medkit => game.items.get(&p.medkit_kind).map(|t| t.label.clone()).filter(|s| !s.is_empty()).unwrap_or("Medkit".into()),
        Item::Other(kind) => game.items.get(&kind).map_or_else(|| format!("h_{kind:08x}"), |t| t.label.clone()),
        Item::Blade => {
            let kind = super::skills::holder_item(p);
            game.items.get(&kind).map_or_else(|| format!("h_{kind:08x}"), |t| t.label.clone())
        }
    }
}

/// G (the game's LT, the use) with an item selected that isn't a grenade or a Medkit (the
/// OrgSen, the Hat; a Medkit is play_pickups.rs's). A character whose skill refuses its use type
/// (the skill's +0x1c: Brutus's 0x13c160, IOU_ATTACH_TO_FACE and IOU_ATTACH_TO_EQUIP_SLOT) is told
/// "Cannot use" (h_e784869e: his skill only writes it into the HUD entry's message, +0xe4; the
/// controller shows it at the press when "can use now" says no, FUN_000bcfe0(entry, 3.0) at
/// 0x13496a) for the item messages' 3 s from each press (play_itembox.rs MESSAGE_TIME; #196
/// take26: on through presses 3 s apart, its ink gone 2.8 s of the game's clock after the last,
/// as the demo's 2.87 s); for anyone else the use is the item's own: the OrgSen's is
/// play_vision.rs's (#21), the Hat's isn't in yet.
pub fn use_other(player: Res<Player>, mut status: ResMut<UsePanel>, game: Res<GameData>) {
    let Some(Item::Other(kind)) = player.item else { return };
    if !player.item_use || player.dead {
        return;
    }
    let Some(c) = player.others.iter().find(|c| c.kind == kind && c.count > 0 && !c.heals).copied() else { return };
    let log = std::env::var("BF_INVENTORY_LOG").is_ok();
    let label = game.0.items.get(&kind).map_or_else(|| format!("h_{kind:08x}"), |t| t.label.clone());
    if !super::skills::uses_item(&player, c.use_type) {
        let text = game.0.strings.get(&S_CANNOT_USE).cloned().unwrap_or("Cannot use".into());
        if log {
            println!("t={:.2} {}: {label} (use type {}): \"{text}\" (the skill's +0x1c)", player.sim_time, unit_name(&player), c.use_type);
        }
        status.message = Some((text, super::itembox::MESSAGE_TIME));
    } else if log {
        println!("t={:.2} {}: {label} (use type {}): the character can use it ({})", player.sim_time, unit_name(&player), c.use_type,
                 if c.use_type == super::vision::IOU_ATTACH_TO_FACE { "play_vision.rs puts it on or takes it off" } else { "its use isn't in yet: the Hat's" });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The game's records of the types used below (e34's and mp_common's objecttypes): (kind, group,
    /// index, limit).
    fn info(kind: u32) -> Option<ItemInfo> {
        let (group, index, limit) = match kind {
            0xEF0C_4C1E => (1, 3, 200),   // Sonic Ammo
            0x1230_2D03 => (1, 1, 50),    // 11mm Ammo
            0x0273_5AD0 => (1, 2, 600),   // High ROF Ammo
            0xFC0D_262E => (1, 4, 200),   // Particle Ammo
            0xE5D6_B39E => (1, 6, 80),    // Shotgun Ammo
            0xFE01_8D0B => (1, 7, 120),   // Cutter Ammo
            0xE428_6255 => (1, 5, 400),   // Rail Ammo
            0x01C1_965B => (1, 8, 200),   // Bio Ammo
            0xEC0B_F28F => (2, 4, 10),    // Sonic
            0x060F_95F7 => (2, 0, 10),    // Frag
            0x192D_5337 => (5, 0, 25),    // Medkit
            0x1143_3446 => (6, 0, 1),     // OrgSen
            _ => return None,
        };
        Some(ItemInfo { group, index, limit, listed: true, use_type: 0, label: String::new() })
    }

    /// m09_a's Sonic Ammo: Brutus 200 + Flint 120 + Tex 160, one stack held to its 200; e34's
    /// Medkit 6 and OrgSen 1 kept; m05_a's Frags past their 10 held; the store in (category,
    /// index) order; an unknown name and a count of 0 left out.
    #[test]
    fn pools_and_clamps() {
        let brutus = [(0xEF0C_4C1E, 200), (0x060F_95F7, 8)];
        let flint = [(0xEF0C_4C1E, 120), (0x1230_2D03, 40), (0x1234_5678, 3)];
        let tex = [(0xEF0C_4C1E, 160), (0x060F_95F7, 7), (0x192D_5337, 6), (0x1143_3446, 1), (0xEC0B_F28F, 0)];
        let store = pool([&brutus[..], &flint[..], &tex[..]], info);
        let got: Vec<(i64, i64, i64)> = store.iter().map(|s| (s.group, s.index, s.count)).collect();
        assert_eq!(got, vec![(1, 1, 40), (1, 3, 200), (2, 0, 10), (5, 0, 6), (6, 0, 1)]);
    }

    /// #832: what a type brings to a deathmatch start is its Medkit (5, 0) stack: a dm type's one
    /// beside its ammo (mp_tex's 160 and 1, objecttypes-dm.xml lines 43 - 44), nothing from ammo alone
    /// (a squad deathmatch type's) or no items, the stack-limit held.
    #[test]
    fn a_deathmatch_type_brings_its_medkit() {
        assert_eq!(type_medkits(&[(0xEF0C_4C1E, 160), (0x192D_5337, 1)], info), Some((0x192D_5337, 1)));
        assert_eq!(type_medkits(&[(0xEF0C_4C1E, 200), (0x060F_95F7, 3)], info), None);
        assert_eq!(type_medkits(&[], info), None);
        assert_eq!(type_medkits(&[(0x192D_5337, 30)], info), Some((0x192D_5337, 25)));
    }

    /// #813 and #844: the game's four squads that carry anything, their types' items as
    /// mp_common's objecttypes-sdm_*.xml give them, pool into each squad's rounds and grenades (the
    /// Seer Coven's types carry nothing); a deathmatch type's rounds without its Medkit; four Hunter
    /// Lords held to the stacks' limits.
    #[test]
    fn a_squads_types_pool_into_its_store() {
        let (mm11, high_rof, particle, shotgun, cutter, sonic) =
            (0x1230_2D03, 0x0273_5AD0, 0xFC0D_262E, 0xE5D6_B39E, 0xFE01_8D0B, 0xEC0B_F28F);
        let medkit = 0x192D_5337;
        let ty = |items: &[(u32, i64)]| CharacterType { items: items.to_vec(), ..Default::default() };
        let stock = |types: &[CharacterType]| -> Vec<(i64, i64, i64)> {
            type_stock(types, info).iter().map(|s| (s.group, s.index, s.count)).collect()
        };
        // sdm_bf
        let brute = [ty(&[(particle, 76)]), ty(&[(particle, 76), (shotgun, 24)]), ty(&[(high_rof, 120)]), ty(&[(mm11, 12), (particle, 42)])];
        assert_eq!(stock(&brute), vec![(1, 1, 12), (1, 2, 120), (1, 4, 194), (1, 6, 24)]);
        // sdm_feral
        let (a, b) = (ty(&[(particle, 76), (cutter, 30)]), ty(&[(high_rof, 200), (cutter, 30)]));
        assert_eq!(stock(&[a.clone(), b.clone(), a, b]), vec![(1, 2, 400), (1, 4, 152), (1, 7, 120)]);
        // sdm_shrike: the Hunter Lord, the Heavy, the Soldier and the Hound
        let lord = ty(&[(high_rof, 200), (sonic, 3)]);
        let shrike = [lord.clone(), ty(&[(high_rof, 200)]), ty(&[(high_rof, 120)]), ty(&[])];
        assert_eq!(stock(&shrike), vec![(1, 2, 520), (2, 4, 3)]);
        // sdm_ferg
        let (c, d) = (ty(&[(particle, 60)]), ty(&[(high_rof, 120)]));
        assert_eq!(stock(&[c.clone(), d.clone(), c, d]), vec![(1, 2, 240), (1, 4, 120)]);
        // dm: Tex, then Flint
        assert_eq!(stock(&[ty(&[(high_rof, 160), (medkit, 1)])]), vec![(1, 2, 160)]);
        assert_eq!(stock(&[ty(&[(high_rof, 96), (mm11, 48), (medkit, 1)])]), vec![(1, 1, 48), (1, 2, 96)]);
        assert_eq!(stock(&[lord.clone(), lord.clone(), lord.clone(), lord]), vec![(1, 2, 600), (2, 4, 10)]);
    }

    /// #813: which rule stocks a store goes by the squad's types: the game's own multiplayer ones
    /// (sdm and dm types), Reloaded's own squads' member types, Reloaded's own deathmatch
    /// characters'; none of the three for a campaign type, a mix, a member with no type or no member.
    #[test]
    fn the_stocking_rule_goes_by_the_types() {
        let ty = |archive: &str, library: &str| CharacterType { archive: archive.into(), library: library.into(), ..Default::default() };
        let (sdm, dm) = (ty("mp_common", "sdm_shrike"), ty("mp_common", "dm"));
        let (member, own_dm, campaign) = (ty("reloaded", "hunter_lodge"), ty("reloaded", "dm"), ty("e34", "e34"));
        let rules = |t: &[Option<&CharacterType>]| (typed_squad(t), own_squad(t), own_characters(t));
        assert_eq!(rules(&[Some(&sdm); 4]), (true, false, false));
        assert_eq!(rules(&[Some(&dm)]), (true, false, false));
        assert_eq!(rules(&[Some(&member); 4]), (false, true, false));
        assert_eq!(rules(&[Some(&own_dm)]), (false, false, true));
        assert_eq!(rules(&[Some(&campaign); 4]), (false, false, false));
        assert_eq!(rules(&[Some(&sdm), Some(&sdm), Some(&member), Some(&sdm)]), (false, false, false));
        assert_eq!(rules(&[Some(&member), Some(&member), Some(&campaign), Some(&member)]), (false, false, false));
        assert_eq!(rules(&[Some(&member), None]), (false, false, false));
        assert_eq!(rules(&[]), (false, false, false));
    }

    /// #813's top-up (Reloaded's own rule, 2027-01-01): a gun of a type the pool has no rounds of adds
    /// what the classes carry of it (High ROF 120, Bio 60), each dry gun its own even where two are of
    /// one type, held to the stack-limit; a type no class carries adds half its item's stack (Rail
    /// 200); a type the pool holds is left as it is.
    #[test]
    fn dry_guns_are_topped_up() {
        let (high_rof, rail, cutter, bio) = (0x0273_5AD0, 0xE428_6255, 0xFE01_8D0B, 0x01C1_965B);
        let item_of = |t: i64| [high_rof, rail, cutter, bio].into_iter().find(|&k| info(k).is_some_and(|i| i.index == t));
        let counts = |s: &[Stack]| s.iter().map(|s| (s.group, s.index, s.count)).collect::<Vec<_>>();
        let mut store = pool([&[(cutter, 30)][..]], info);
        // two MK-ASLTs' High ROF, a Rail gun, a Cutter gun (the pool has its rounds), a Bio gun
        let guns = [(0xA, 2), (0xB, 2), (0xC, 5), (0xD, 7), (0xE, 8)];
        let added = top_up_dry_guns(&mut store, &guns, item_of, info);
        assert_eq!(counts(&store), vec![(1, 2, 240), (1, 5, 200), (1, 7, 30), (1, 8, 60)]);
        assert_eq!(added, vec![TopUp { gun: 0xA, item: high_rof, rounds: 120 }, TopUp { gun: 0xB, item: high_rof, rounds: 120 },
                               TopUp { gun: 0xC, item: rail, rounds: 200 }, TopUp { gun: 0xE, item: bio, rounds: 60 }]);
        // six dry High ROF guns stop at the item's 600
        let mut store = vec![];
        let six: Vec<(u32, i64)> = (1..=6).map(|g| (g, 2)).collect();
        let added = top_up_dry_guns(&mut store, &six, item_of, info);
        assert_eq!((counts(&store), added.iter().map(|t| t.rounds).collect::<Vec<_>>()), (vec![(1, 2, 600)], vec![120, 120, 120, 120, 120, 0]));
        // (a type with no item at all adds nothing, and is warned of)
        let mut store = vec![];
        assert_eq!((top_up_dry_guns(&mut store, &[(0xF, 9)], item_of, info), counts(&store)), (vec![], vec![]));
    }

    /// The guns the store feeds (`reserve_type`): not a clip that recharges (the LZRs), an endless one
    /// (a natural weapon's size of -1) or a thing without a clip.
    #[test]
    fn only_a_gun_that_reloads_draws_on_the_store() {
        let gun = |ammo: i64, ammo_type: i64, ammo_regen: f32| WeaponDef { ammo, ammo_type, ammo_regen, ..Default::default() };
        assert_eq!(reserve_type(&gun(35, 2, 0.0)), Some(2));
        assert_eq!(reserve_type(&gun(99, 11, 1.0)), None);
        assert_eq!(reserve_type(&gun(-1, 9, 0.0)), None);
        assert_eq!(reserve_type(&gun(0, 2, 0.0)), None);
    }

    /// #813 with Reloaded's own top-up over the thirteen squads on every squad deathmatch map and the
    /// fourteen deathmatch characters on every arena, their types and guns as a match loads them
    /// (play.rs `load_match_squads`, play_bots.rs `team_squad`) and each map's items as a match on it
    /// has them, with the game's data: no gun a member carries that reloads from the store is left
    /// without rounds, and each squad and character starts with the rounds listed, whichever map it
    /// is. Skipped without the data (BF_DATA_DIR, else the developers' places); a BF_DATA_DIR that
    /// holds none fails.
    #[test]
    fn every_own_squad_starts_with_rounds_for_its_guns() {
        let dir = match bf_viewer::game_dir::find() {
            Ok(d) => d,
            Err(m) => {
                assert!(!m.named, "BF_DATA_DIR holds no game data");
                return;
            }
        };
        // (each map's item table as a match on it loads it: the map's, then the default level e01's,
        // play.rs `load_map`; a match's types bring no items, `Game::load_type_assets` reads none)
        let items_of = |map: &str| {
            let mut game = Game::load(&dir).expect("the game's data");
            game.load_level_data(&dir, map).unwrap_or_else(|e| panic!("{map}: {e}"));
            game.load_level_data(&dir, "e01").expect("e01");
            std::mem::take(&mut game.items)
        };
        let sdm = ["sdm_e01", "sdm_e10", "sdm_e13", "sdm_e34", "sdm_e40", "sdm_m03", "sdm_m07"].map(|m| (m, items_of(m)));
        let arenas = ["mp1", "mp2", "mp3", "mp4", "mp6", "mp7", "mp8"].map(|m| (m, items_of(m)));
        // (some lack what our types carry: without the data's record of it they would start short)
        let has = |map: &str, item: u32| arenas.iter().any(|(m, items)| *m == map && items.contains_key(&item));
        assert!(!has("mp1", bf_viewer::bf::character_class::PARTICLE_AMMO) && !has("mp2", bf_viewer::bf::character_class::SONIC_AMMO));
        // (the types and guns, from one match's data: they don't go by the map)
        let mut game = Game::load(&dir).expect("the game's data");
        game.load_level(&dir, "sdm_e34").expect("sdm_e34");
        game.load_level_data(&dir, "e01").expect("e01");
        // (a member's types and guns as a match takes them in: their stock)
        let stock_of = |game: &Game, types: [Option<&CharacterType>; 4], guns: &[u32]| {
            let guns: Vec<(u32, i64)> = guns.iter().filter_map(|&w| Some((w, reserve_type(game.weapons.get(&w)?)?))).collect();
            let (stacks, added) = own_stock(game, types.iter().flatten().copied(), &guns);
            for (gun, t) in &guns {
                assert!(stacks.iter().any(|s| s.index == *t && s.count > 0), "h_{gun:08x} has no rounds of type {t}");
            }
            (stacks.iter().map(|s| (s.index, s.count)).collect::<Vec<_>>(),
             added.iter().map(|a| format!("{} {}:{}", game.weapons[&a.gun].label, own_item_info(game, a.item).unwrap().index, a.rounds)).collect::<Vec<_>>())
        };
        let places = game.option_squads.len();
        for pair in (0..13).collect::<Vec<usize>>().chunks(2) {
            let squads = [Some(places + pair[0]), pair.get(1).map(|&i| places + i)];
            load_match_squads(&mut game, &match_rules::Rules { squads, ..Default::default() }, &[]);
        }
        let mut squads = vec![];
        for i in 0..13 {
            let library = bf_viewer::bf::character_class::RELOADED_SQUADS[i].library();
            let team = play_bots::team_squad(&game, places + i).expect("a Reloaded squad");
            let types = team.types.map(|k| k.and_then(|k| game.character_type(k)));
            assert!(own_squad(&types), "{library}");
            let guns: Vec<u32> = (0..4).flat_map(|j| team.guns[j].clone().unwrap_or_else(|| types[j].unwrap().weapons.clone())).collect();
            squads.push((library, types.map(|t| t.cloned()), guns));
        }
        // (squad, its rounds by ammo-type: 1 11mm, 2 High ROF, 3 Sonic, 4 Particle, 5 Rail, 6 Shotgun, 7 Cutter,
        // 8 Bio, 10 Rocket, and 21, 2 of an item of no ammo box that the mutants' base types carry; then the
        // top-ups: gun, ammo-type and rounds)
        let expected: [(&str, &[(i64, i64)], &[&str]); 13] = [
            ("terrorist_cell", &[(2, 240), (4, 100), (6, 40)], &[]),
            ("kingman_posse", &[(1, 25), (2, 120), (6, 40), (8, 60), (21, 2)], &[]),
            ("mutant_horde", &[(1, 25), (3, 100), (8, 60), (21, 2)], &[]),
            ("v_squad", &[(1, 25), (2, 120), (3, 100), (4, 60)], &[]),
            ("mctavish_clan", &[(2, 240), (3, 100), (5, 200), (6, 80)], &["Rail RVR 5:200", "Jax-iR 3:100"]),
            ("red_hand", &[(2, 240), (4, 200)], &["MK-ASLT 2:120", "MK-ASLT 2:120"]),
            ("ferguson_militias", &[(2, 240), (4, 200)], &["MK-ASLT 2:120", "MK-ASLT 2:120"]),
            ("ghents_crew", &[(2, 480), (8, 60), (10, 20)], &["A10 Bioreactive 8:60", "Sweeper V 10:20"]),
            ("feral_outcast_pack", &[(2, 200), (4, 152), (6, 40), (7, 90), (10, 20)], &["Bower 20 6:40", "Sweeper V 10:20"]),
            ("feral_colonist_pack", &[(4, 200), (6, 24), (7, 90)], &[]),
            ("hunter_lodge", &[(2, 200), (7, 60)], &["PU Cutter 7:60"]),
            ("shrike_assault_team", &[(2, 600), (3, 100), (5, 400), (10, 20)],
             &["Therm Sweeper 10:20", "Rail CLVR 5:200", "Rail RVR 5:200", "Jax-iR 3:100"]),
            ("seer_zealots", &[], &[]),
        ];
        assert_eq!(squads.len(), 13);
        for (map, items) in &sdm {
            game.items = items.clone();
            for ((library, types, guns), (want_library, want_pool, want_added)) in squads.iter().zip(expected) {
                let (pool, added) = stock_of(&game, types.each_ref().map(Option::as_ref), guns);
                println!("{map} {library}: {pool:?} topped up: {}", added.join(", "));
                assert_eq!((*library, pool.as_slice()), (want_library, want_pool), "{map} {library}");
                assert_eq!(added.iter().map(String::as_str).collect::<Vec<_>>(), want_added, "{map} {library}");
            }
        }
        // Reloaded's own deathmatch characters, by the same rule: none carries a dry gun, and each
        // starts with its type's rounds on every arena
        let characters: Vec<CharacterType> = bf_viewer::bf::own_types::DEATHMATCH.iter().map(|d| {
            let key = d.type_key();
            load_match_squads(&mut game, &match_rules::Rules { character_type: Some(key), ..Default::default() }, &[]);
            let t = game.character_type(key).unwrap_or_else(|| panic!("{} not loaded", d.key_name()));
            assert!(own_characters(&[Some(t)]), "{}", d.key_name());
            t.clone()
        }).collect();
        let expected: [(&str, &[(i64, i64)]); 14] = [
            ("mp_edward_kingman", &[(2, 120)]),
            ("mp_subversive_marine", &[(6, 40)]),
            ("mp_red_hand", &[(4, 100)]),
            ("mp_terrorist", &[(2, 120)]),
            ("mp_supermutant", &[(8, 60)]),
            ("mp_mutant_molotov", &[]),
            ("mp_mutant_ugly", &[(1, 25), (21, 2)]),
            ("mp_mutant_filthy", &[(3, 100)]),
            ("mp_sgt_gonzales", &[(1, 25)]),
            ("mp_corporal_stout", &[(2, 120)]),
            ("mp_private_cogburn", &[(3, 100)]),
            ("mp_feral_meancast", &[]),
            ("mp_lesser_priest", &[]),
            ("mp_seer_slave", &[]),
        ];
        for (map, items) in &arenas {
            game.items = items.clone();
            for ((d, t), (want_name, want_pool)) in bf_viewer::bf::own_types::DEATHMATCH.iter().zip(&characters).zip(expected) {
                let (pool, added) = stock_of(&game, [Some(t), None, None, None], &t.weapons);
                println!("{map} {}: {pool:?}", d.key_name());
                assert_eq!((d.key_name(), pool.as_slice()), (want_name, want_pool), "{map} {want_name}");
                assert!(added.is_empty(), "{map} {want_name}: {added:?}");
            }
        }
    }

    /// The store's flags as play_ammo.rs `stock` and `stock` read them: the reserve is the store's rounds
    /// alone for a restored store, a types' stock (#813) and placements with ammo, and the grenades are the
    /// store's where placements start the squad or nothing was restored (#844).
    #[test]
    fn the_stores_rounds_and_grenades_go_by_its_flags() {
        // (placed, restored, typed, with ammo) -> (carried_only, holds_grenades)
        let cases = [
            ((false, false, true, false), (true, true)),
            ((false, false, false, false), (false, true)),
            ((false, true, false, false), (true, false)),
            ((true, false, false, true), (true, true)),
            ((true, false, false, false), (false, true)),
            ((true, true, false, false), (true, true)),
        ];
        for ((placed, restored, typed, ammo), want) in cases {
            let stacks = if ammo { vec![Stack { group: IG_AMMO, index: 1, kind: 0x1230_2D03, count: 5 }] } else { vec![] };
            let store = StartStore { stacks, placed, restored, typed };
            assert_eq!((store.carried_only(), store.holds_grenades()), want, "{placed} {restored} {typed} {ammo}");
        }
    }

    /// `start` takes a squad's types' stock (#813, #844, and Reloaded's own topped up) only where no
    /// placement starts the squad: not on the test map, not restored from a save, not with placements, and
    /// not for a campaign squad. A member's loadout (`enemy.weapons`) counts over its type's guns.
    #[test]
    fn the_start_stocks_from_the_types_where_no_placement_starts_the_squad() {
        use bevy::ecs::system::RunSystemOnce;
        use bf_viewer::bf::bxml::SchemaSet;
        use bf_viewer::bf::character::ItemType;
        let (particle, rail, mm11) = (0xFC0D_262E, 0xE428_6255, 0x1230_2D03);
        // (the type's gun is a Particle one; the second member's loadout a Rail one)
        let (particle_gun, rail_gun) = (0xA1, 0xA2);
        let (own, game_sdm, campaign) = (1, 2, 3);
        let game = || {
            let mut game = Game::empty(SchemaSet::default());
            for (kind, index, limit) in [(particle, 4, 200), (rail, 5, 400), (mm11, 1, 50)] {
                game.items.insert(kind, ItemType { group: IG_AMMO, kind: index, stack_limit: limit, function: 14, ..Default::default() });
            }
            for (key, ammo_type) in [(particle_gun, 4), (rail_gun, 5)] {
                game.weapons.insert(key, WeaponDef { ammo: 30, ammo_type, ..Default::default() });
            }
            for (key, archive, library) in [(own, "reloaded", "hunter_lodge"), (game_sdm, "mp_common", "sdm_ferg"), (campaign, "e34", "e34")] {
                let t = CharacterType { archive: archive.into(), library: library.into(), items: vec![(particle, 60)], weapons: vec![particle_gun], ..Default::default() };
                game.character_types.insert(key, t);
            }
            game
        };
        // (four members of type `kind`, the second with the Rail gun, then `with` the world's other resources)
        let started = |kind: u32, with: fn(&mut World)| {
            let mut world = World::new();
            world.insert_resource(GameData(game()));
            let mut members: Vec<Player> = (0..4).map(|c| {
                let mut m = Player::new(c);
                m.kind = kind;
                m
            }).collect();
            members[1].enemy.weapons = Some(vec![rail_gun]);
            let player = members.remove(0);
            world.insert_resource(player);
            world.insert_resource(Squad(members));
            with(&mut world);
            world.run_system_once(start).expect("start runs");
            let store = world.resource::<StartStore>();
            (store.typed, store.stacks.iter().map(|s| (s.group, s.index, s.count)).collect::<Vec<_>>())
        };
        // (Reloaded's own: 4 x 60 Particle held to 200; half a Rail stack for the dry loadout gun)
        assert_eq!(started(own, |_| {}), (true, vec![(1, 4, 200), (1, 5, 200)]));
        assert_eq!(started(game_sdm, |_| {}), (true, vec![(1, 4, 200)]), "no top-up for the game's squads");
        // (a map whose data defines neither item, as mp1's has no Particle Ammo: Reloaded's own types
        // start the same, and the game's with nothing, as the game knows only what its data defines)
        let without_items: fn(&mut World) = |w| w.resource_mut::<GameData>().0.items.retain(|&k, _| k == 0x1230_2D03);
        assert_eq!(started(own, without_items), (true, vec![(1, 4, 200), (1, 5, 200)]));
        assert_eq!(started(game_sdm, without_items), (true, vec![]));
        assert_eq!(started(campaign, |_| {}), (false, vec![]));
        let on_test_map: fn(&mut World) = |w| w.insert_resource(super::super::testmap::TestMap { instant_kill: false });
        assert_eq!(started(own, on_test_map), (false, vec![]));
        let restored: fn(&mut World) = |w| {
            let mut campaign = super::super::flags::Campaign::default();
            campaign.carried = true;
            w.insert_resource(campaign);
        };
        assert_eq!(started(own, restored), (false, vec![]));
        let placed: fn(&mut World) = |w| w.insert_resource(super::super::triggers::SquadSpawns(vec![super::super::triggers::SquadSpawn {
            slot: 0, template: 0, trigger: 0, copy: 0, feet: Vec3::ZERO, yaw: 0.0, weapons: None, items: vec![(0x1230_2D03, 12)], ai: None,
        }]));
        assert_eq!(started(own, placed), (false, vec![(1, 1, 12)]), "the placements' alone");
    }

    /// A member's own store clamps first (FUN_0014dd50's adds): two entries of one type on one
    /// placement held to the limit before the merge.
    #[test]
    fn clamps_each_member_first() {
        let one = [(0x1143_3446, 1), (0x1143_3446, 1)];
        let two = [(0x1143_3446, 1)];
        let store = pool([&one[..], &two[..]], info);
        assert_eq!(store, vec![Stack { group: 6, index: 0, kind: 0x1143_3446, count: 1 }]);
    }
}
