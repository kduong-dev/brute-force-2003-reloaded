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
//!    made again. Every other squad there keeps Reloaded's own stock: the test map a full stack of
//!    every grenade type, Reloaded's own squads and deathmatch characters no grenade, and all of
//!    them full stacks of every ammo-type (play_ammo.rs). Grenades there come from the map's pickups
//!    (play_item_pickups.rs); a test run that throws on such a map gives itself some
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

use bf_viewer::bf::character_class::is_deathmatch;
use bf_viewer::bf::character_type::CharacterType;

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
/// carry (`StartStore::typed`): every one of them one of the game's own multiplayer types, a squad
/// deathmatch's `sdm_*` or a deathmatch's `dm` of mp_common (`character_class::is_deathmatch`).
/// Reloaded's own types are in "reloaded/<library>", and a squad of them keeps Reloaded's stock.
fn typed_squad(types: &[Option<&CharacterType>]) -> bool {
    !types.is_empty() && types.iter().all(|t| t.is_some_and(is_deathmatch))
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
    /// the store is what the squad's types carry: the game's own multiplayer squads on a map without
    /// placements, outside the test map (`typed_squad`, #813), whose reserve is those rounds alone
    /// (play_ammo.rs `stock`)
    pub typed: bool,
}

impl StartStore {
    /// The rounds of each ammo-type the squad starts with: the IG_AMMO stacks, by index.
    pub fn ammo(&self) -> impl Iterator<Item = (i64, i64)> + '_ {
        self.stacks.iter().filter(|s| s.group == IG_AMMO).map(|s| (s.index, s.count))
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
/// types carry, the player's and each squad member's (`typed_squad`, `type_stock`: #813, #844); the
/// test map's floor is Reloaded's own.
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
    // (a squad without placements, of the game's multiplayer types: its types' rounds and grenades)
    let types: Vec<Option<&CharacterType>> = player.iter().map(|p| p.kind)
        .chain(squad.iter().flat_map(|s| s.0.iter().filter(|m| m.in_squad()).map(|m| m.kind)))
        .map(|k| game.0.character_type(k))
        .collect();
    let typed = spawns.0.is_empty() && !restored && test.is_none() && typed_squad(&types);
    let from_types = if typed { type_stock(types.iter().flatten().copied(), |k| item_info(&game.0, k)) } else { vec![] };
    for s in &from_types {
        if let Some(i) = item_info(&game.0, s.kind) {
            add(&mut stacks, &i, s.kind, s.count);
        }
    }
    stacks.retain(|s| s.count > 0);
    if std::env::var("BF_INVENTORY_LOG").is_ok() {
        let name = |k: u32| item_info(&game.0, k).map_or(format!("h_{k:08x}"), |i| i.label);
        for s in &spawns.0 {
            println!("inventory: {}'s placement carries {}", CHARACTERS[s.slot],
                     s.items.iter().map(|&(k, n)| format!("{} {n}", name(k))).collect::<Vec<_>>().join(", "));
        }
        let source = if restored { format!("; the save game's store ({} items) and the remaining placements", saved.len()) }
                     else if !spawns.0.is_empty() { String::new() }
                     else if typed { "; no squad placement: the multiplayer types' rounds and grenades".into() }
                     else { "; no squad placement: Reloaded's own stock".into() };
        println!("inventory: the squad's store at the start ({} stacks{}): {}", stacks.len(), source,
                 stacks.iter().map(|s| format!("({}, {}) {} {}", s.group, s.index, name(s.kind), s.count)).collect::<Vec<_>>().join(", "));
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
    let from_store = store.placed || !store.restored;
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

    /// #813: the store is the types' for the game's own multiplayer squads alone: its sdm and dm
    /// types, not Reloaded's own, a campaign type, a squad with one of either among the game's, a
    /// member with no type, or no member at all.
    #[test]
    fn only_the_games_multiplayer_types_stock_a_store() {
        let ty = |archive: &str, library: &str| CharacterType { archive: archive.into(), library: library.into(), ..Default::default() };
        let (sdm, dm) = (ty("mp_common", "sdm_shrike"), ty("mp_common", "dm"));
        let (own, campaign) = (ty("reloaded", "reloaded/hunter_lodge"), ty("e34", "e34"));
        assert!(typed_squad(&[Some(&sdm); 4]));
        assert!(typed_squad(&[Some(&dm)]));
        assert!(!typed_squad(&[Some(&own); 4]));
        assert!(!typed_squad(&[Some(&campaign); 4]));
        assert!(!typed_squad(&[Some(&sdm), Some(&sdm), Some(&own), Some(&sdm)]));
        assert!(!typed_squad(&[Some(&sdm), None]));
        assert!(!typed_squad(&[]));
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
