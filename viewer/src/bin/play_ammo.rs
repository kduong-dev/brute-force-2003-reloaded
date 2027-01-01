//! Ammo (#114): the squad's shared reserve, the automatic reload, dry fire, and the recharging
//! clips of the LZR family.
//!
//!  - **Reserve.** The rounds a gun reloads from are the squad's inventory, one count per
//!    ammo-type, not the gun's: default.xbe's FUN_0022da80 looks the weapon's ammo-type up in the
//!    holder's inventory (FUN_0014cc30(1, type)). So the Foley and the L-Shot share 11mm Ammo
//!    (type 1), the MK-ASLT and the Minigun High ROF Ammo (type 2). The counts start at what the
//!    squad's store holds (its category-1 stacks, play_inventory.rs `StartStore`): what a mission's
//!    placements carry (e34's 11mm 40, Sonic, Particle and Rail 200), or what the types of one of
//!    the game's multiplayer squads carry (#813: a squad deathmatch's, a deathmatch's) or, topped
//!    up for a gun they have nothing for, what the types of one of Reloaded's own squads or
//!    deathmatch characters carry (play_inventory.rs `top_up_dry_guns`, Reloaded's own rule), and none of
//!    any other type. On any other map without squad placements, or whose placements carry no ammo
//!    (the stopgap until #231, see `stock`), they start at the stack limit of the level's ammo item
//!    of each type (objecttypes `<inventory>` entries with function-type 14 = IFSET_AMMO_BOX, whose
//!    h_e5f51266 is the ammo-type; see `stack_limits`).
//!  - **Automatic reload.** When the fire loop (FUN_0022f2a0)
//!    finds the clip empty as the cooldown runs out with the trigger held, FUN_002327f0 calls the
//!    character's FUN_00120d40 (0x232883), which moves the rounds out of the reserve (FUN_0022daf0) and
//!    starts the reload motion. For the controlled character letting go of the trigger on an empty clip
//!    starts it too: the player controller reloads an empty gun in hand on any frame its trigger reads
//!    0.2 or less (0x134a73-0x134a9e; measured: the L-Shot's reserve drops 0.07 s after the release,
//!    todo/61 take01 and take03). **An AI character has that empty cycle alone** (#569, todo/569-ai-burst-gate
//!    spec, answer 3: no AI code sends CT_RELOAD_WEAPON or has a reload goal, and of FUN_00120d40's five
//!    callers only 0x232883 is open to it), so a clip emptied as the burst gate closes its window stays
//!    empty through the pause and reloads at the next window's first fire frame with the cooldown out,
//!    after the raise (take01, take03 and take05 Hawk: the reload under way 0.2-0.3 s into the window).
//!    A script's CT_RELOAD_WEAPON (0x1220c7, play_script.rs) reloads anyone.
//!    play.rs's `step_player` plays the reload clip and fills the clip at its magazine-in event.
//!    R reloads early, as the game's X does when tapped (let go before its hold time, or with
//!    nothing to hold it for: the player controller 0x1332a0 calls FUN_00120d40 at 0x134c9d); R
//!    acts on the press, X on the release.
//!  - **Dry fire.** On an empty clip with nothing to reload, each trigger cycle (once per
//!    1 / rate while held, FUN_002327f0 setting the cooldown) plays the weapon's empty-fire sound
//!    (h_e6acaff7: f740ecdd for ballistic guns, matched in the takes; 16bbf95c for energy guns).
//!  - **Recharging clips.** A gun with an ammo-regen (h_1d1e0e9c: the LZRs) never reloads; its
//!    clip gains a round every ammo-regen seconds while it isn't full and its cooldown is out
//!    (FUN_0022ebc0), stowed or not, by its own cooldown (`Charge`). The HUD shows "N Regen".
//!    A character that isn't of a squad type has it filled to the clip size by its attack check
//!    each frame the burst gate lets a shot through (#569, FUN_00024f80 at 0x25219-0x25243,
//!    `top_up`), so an enemy's LZR never runs dry while it fires.
//!
//! Test hooks: BF_TEST_RESERVE=<n> starts every ammo-type's reserve at n; BF_TEST_AMMO=<ammo-type
//! or ammo item name>:<n>[,...] then sets those (held to the stack limits: #18's takes start the
//! Particle reserve at 100, 195 or 200); BF_TEST_CLIP=<n>[,<n>...]
//! starts the player's clips at n (one value for every weapon, or one per weapon slot in order,
//! the last for the rest); BF_TEST_TRIGGER=<from>-<to>[,<from>-<to>...] holds the
//! trigger over those windows (s, overriding BF_TEST_FIRE); BF_TEST_SWITCH=<s>[,<s>...] presses
//! the weapon switch once at each time (owning the switch for the run, Q included);
//! BF_TEST_RELOAD=<s>[,<s>...] presses the reload key (R) once at each time;
//! BF_TEST_CROUCH_KEY=<s>[,<s>...] presses the
//! crouch key (Z) once at each time (play.rs's crouch; its toggle, where BF_TEST_CROUCH holds
//! it; both are lost while the skill says the character isn't free to act); BF_AMMO_LOG prints
//! the reserve, each reload, dry shot, recharged round, top-up and the switch hint ("up" says the
//! gun is dry; the HUD draws the line only with nothing in reach, #969).
//! (BF_TEST_KNOCK, which threw the player down, is retired with Reloaded's own knock-down: the
//! game never knocks a squad member down, #471; `test_trigger` says so once if it is set.)
//!
//! **A gun in the second hand** (Tex's berserk, play_skills.rs): the character's reload,
//! FUN_00120d40, does nothing while the inventory holds one (it returns at once, before the
//! reserve, when +0x198 isn't empty), so the gun in hand doesn't reload in berserk (#35 take05:
//! 0 / 200 for 8.7 s), an empty one clicks dry under the trigger instead, and a reload asked
//! for waits until berserk is over; each gun's empty cycle clicks with its own empty sound.

use super::*;
use bf_viewer::bf::character_class::{AMMO_11MM, BIO_AMMO, HIGH_ROF_AMMO, PARTICLE_AMMO, SHOTGUN_AMMO, SONIC_AMMO};

/// The ammo items' stack limits by ammo-type, for a level that doesn't define the item: the
/// stack-limit of the `<inventory>` entry with function-type 14 and that h_e5f51266, which is the
/// same in every objecttypes that has it (11mm 50, High ROF 600, Sonic 200, Particle 200, Rail
/// 400, Shotgun 80, Cutter 120, Bio 200, Rocket 40, Energy 200). Types without an item (the
/// LZRs' 11) have no reserve.
const STACK_LIMITS: [(i64, i64); 10] = [(1, 50), (2, 600), (3, 200), (4, 200), (5, 400), (6, 80), (7, 120), (8, 200), (10, 40), (12, 200)];
/// The data's ammo item of each ammo-type that has one: (name, ammo-type, its name on screen). Every
/// objecttypes that defines an ammo item of a type names it alike, with STACK_LIMITS' stack-limit (the
/// decompiled XML of all of them), but a map's data needn't define the items its characters carry:
/// mp1's has no Particle Ammo, mp2's no Sonic, and e01's, loaded beside them, neither. `fallback_item`
/// makes the record of one that is missing.
const AMMO_ITEMS: [(u32, i64, &str); 10] = [
    (AMMO_11MM, 1, "11mm Ammo"), (HIGH_ROF_AMMO, 2, "High ROF Ammo"), (SONIC_AMMO, 3, "Sonic Ammo"), (PARTICLE_AMMO, 4, "Particle Ammo"),
    (0xE428_6255, 5, "Rail Ammo"), (SHOTGUN_AMMO, 6, "Shotgun Ammo"), (0xFE01_8D0B, 7, "Cutter Ammo"), (BIO_AMMO, 8, "Bio Ammo"),
    (0x1111_9186, 10, "Rocket Ammo"), (0x15C8_66A4, 12, "Energy Ammo"),
];
/// IFSET_AMMO_BOX (default.xbe's IFSET_ name table at 0x3be3cc): an ammo item's function-type.
const AMMO_ITEM: i64 = 14;
/// How loud the dry-fire click plays (the demo's mix, as the reload sound's).
const DRY_VOLUME: f32 = 0.8;

/// The squad's reserve: rounds carried per ammo-type, shared by every member and every gun of
/// that type. Filled once per level (`stock`).
#[derive(Resource, Default)]
pub struct Reserve {
    rounds: HashMap<i64, i64>,
    /// each ammo-type's stack limit (`stack_limits`), kept from `stock`
    limits: HashMap<i64, i64>,
    stocked: bool,
}

impl Reserve {
    /// Filled again from the start's store once the controlled character is loaded (`stock`): a
    /// squad deathmatch's next round (#800, play_match.rs), whose new characters start with their
    /// types' kits and the squad's store emptied (FUN_00088b70).
    pub(super) fn restock(&mut self) {
        self.stocked = false;
    }

    /// Rounds of `ammo_type` carried.
    pub fn get(&self, ammo_type: i64) -> i64 {
        self.rounds.get(&ammo_type).copied().unwrap_or(0)
    }

    /// Takes up to `n` rounds of `ammo_type`; how many there were.
    pub fn take(&mut self, ammo_type: i64, n: i64) -> i64 {
        let have = self.rounds.entry(ammo_type).or_insert(0);
        let took = n.min(*have).max(0);
        *have -= took;
        took
    }

    /// Adds up to `n` rounds of `ammo_type`, as far as its stack limit allows (FUN_0014ce90 ->
    /// FUN_0014bfe0's clamp to the ammo item's stack-limit, type+0x180; #17: a dropped gun's clip, a
    /// lying gun walked over); how many went in. A type without a limit (no ammo item for it: the
    /// LZRs' 11) takes none.
    pub fn add(&mut self, ammo_type: i64, n: i64) -> i64 {
        let Some(&limit) = self.limits.get(&ammo_type) else { return 0 };
        let have = self.rounds.entry(ammo_type).or_insert(0);
        let added = n.min(limit - *have).max(0);
        *have += added;
        added
    }

    /// The rounds carried, as (ammo-type, rounds) in type order, for the squad store's save
    /// (play_inventory.rs `carried_stacks` -> FUN_00081d10): only types with rounds above 0.
    pub fn carried(&self) -> Vec<(i64, i64)> {
        let mut out: Vec<(i64, i64)> = self.rounds.iter().filter(|(_, &n)| n > 0).map(|(&t, &n)| (t, n)).collect();
        out.sort();
        out
    }

    /// Sets the rounds of `ammo_type` (BF_TEST_AMMO's), held to its stack limit; a type without
    /// an ammo item has no stack to set.
    fn set(&mut self, ammo_type: i64, n: i64) {
        if let Some(&limit) = self.limits.get(&ammo_type) {
            self.rounds.insert(ammo_type, n.clamp(0, limit));
        }
    }

    /// A reserve holding `stacks` (ammo-type, rounds, stack limit), for the tests.
    #[cfg(test)]
    pub fn with(stacks: &[(i64, i64, i64)]) -> Self {
        Reserve { rounds: stacks.iter().map(|&(t, n, _)| (t, n)).collect(), limits: stacks.iter().map(|&(t, _, l)| (t, l)).collect(), stocked: true }
    }
}

/// How long (s) the HUD shows the held weapon's name over its count after a pickup, and the fade
/// at its end (todo/49 take04: "Bower 20" from 7.0 s, fading 9.55-9.85 s, the icon, faint
/// meanwhile, coming back as it goes).
pub const NAME_TIME: f32 = 2.85;
pub const NAME_FADE: f32 = 0.3;

/// The held weapon's name on the HUD after a pickup: seconds left (set by a weapon pickup's grab,
/// play_weapon_pickups.rs `swap`: a lying gun's, the test map's rack's too).
#[derive(Resource, Default)]
pub struct HeldName(pub f32);

/// The gun in hand is dry, its clip and the ammo-type's reserve empty: the HUD's "[Y] switch to
/// %s." is due (drawn only while nothing is in reach: play_hud.rs, #969). In the game the use
/// prompt's widget asks each frame (FUN_000aad50: the gun in hand's clip, its reserve or
/// ammo-regen, and a gun stowed; no click, release or timer), and nothing posts the line.
/// Reloaded's timing is its own: up from the dry click or the release, where the takes showed it
/// 0.1-0.2 s after the last round (the Bower's tap released, the MK's and Minigun's held trigger
/// at their next cycle); it stayed, went with a switch away and was back on the switch back.
/// A recharging gun has none (todo/50 take03 5.2 s).
#[derive(Resource, Default)]
pub struct SwitchHint(pub bool);

pub fn plugin(app: &mut App) {
    app.init_resource::<Reserve>()
        .init_resource::<HeldName>()
        .init_resource::<SwitchHint>()
        .add_systems(OnEnter(AppState::Playing), |mut commands: Commands| {
            commands.insert_resource(Reserve::default());
            commands.insert_resource(HeldName::default());
            commands.insert_resource(SwitchHint::default());
        })
        .add_systems(Update, (
            // (the hooks after the test tools' input gate: they drive the character under the free
            // camera too, `testtools::gate_input`)
            (stock, test_clip, test_trigger).chain().after(read_input).after(super::testtools::gate_input).before(update_player),
            (reload_and_dry_fire, recharge, tick_name).chain().after(update_player).before(play_sounds),
        ).run_if(in_state(AppState::Playing)));
}

/// The loaded data's ammo item of `ammo_type` (an `<inventory>` entry of function-type 14 =
/// IFSET_AMMO_BOX in category 1 IG_AMMO, whose h_e5f51266 is the type), by the lowest name hash
/// where more are defined: what Reloaded tops a squad up with of a type no class carries
/// (play_inventory.rs `top_up_dry_guns`, #813).
pub(super) fn ammo_item(game: &Game, ammo_type: i64) -> Option<u32> {
    game.items.iter().filter(|(_, i)| i.function == AMMO_ITEM && i.group == super::inventory::IG_AMMO && i.kind == ammo_type).map(|(&k, _)| k).min()
}

/// The store's record (play_inventory.rs `ItemInfo`) of the ammo item named `kind`, as the data's records
/// have it (`AMMO_ITEMS`: category 1, its ammo-type, STACK_LIMITS' stack-limit, listed (h_1852ab6c), use
/// type 4 (h_1ee2f4ed), its name), for a map whose data doesn't define it; None for any other name. For
/// Reloaded's own types alone (play_inventory.rs `own_item_info`): the game's multiplayer types know
/// only what the loaded data defines, as the game does.
pub(super) fn fallback_item(kind: u32) -> Option<super::inventory::ItemInfo> {
    let &(_, ammo_type, label) = AMMO_ITEMS.iter().find(|&&(k, ..)| k == kind)?;
    let &(_, limit) = STACK_LIMITS.iter().find(|&&(t, _)| t == ammo_type)?;
    Some(super::inventory::ItemInfo { group: super::inventory::IG_AMMO, index: ammo_type, limit, listed: true, use_type: 4, label: label.into() })
}

/// The name of the data's ammo item of `ammo_type` (`AMMO_ITEMS`), for a map whose data defines none:
/// what one of Reloaded's own squads is topped up with then (play_inventory.rs `own_ammo_item`).
pub(super) fn fallback_ammo(ammo_type: i64) -> Option<u32> {
    AMMO_ITEMS.iter().find(|&&(_, t, _)| t == ammo_type).map(|&(k, ..)| k)
}

/// The ammo item stack limits of the loaded data, by ammo-type (STACK_LIMITS for the rest).
fn stack_limits(game: &Game) -> HashMap<i64, i64> {
    let mut out: HashMap<i64, i64> = STACK_LIMITS.into_iter().collect();
    for item in game.items.values().filter(|i| i.function == AMMO_ITEM && i.kind > 0 && i.stack_limit > 0) {
        out.insert(item.kind, item.stack_limit);
    }
    out
}

/// Fill the reserve once the level's data is in. Where the level starts the squad from its own
/// placements (play_triggers.rs `SquadSpawn::items`: the copy is the placement, with its
/// inventory), the ammo they carry and nothing else: the squad's store at the start
/// (play_inventory.rs `StartStore`), whose category-1 stacks are the ammo-types: the tutorial's
/// Tex 500 rounds of type 2 (h_02735ad0), take03's 48 / 500; e34's 11mm 40, Sonic, Particle and
/// Rail Ammo 200 (xemu's read of the store at a fresh start, todo/196 notes: types 1, 3, 4 and 5,
/// "others 0"). A type nobody carries has no stack in the game's store, so a gun of that type
/// picked up reads "6 / 0" (#73's notes: the Therm Sweeper on e34 and e40 until a Rocket Ammo).
/// On a map without squad placements one of the game's multiplayer squads (a squad deathmatch's
/// four, a deathmatch's player of a game type: `StartStore::typed`, #813) starts with its types'
/// rounds and none of any other type, as the game's store does. So does one of Reloaded's own
/// squads or deathmatch characters, topped up for a gun they have nothing for (the product owner's
/// decision of 2027-01-01, play_inventory.rs `own_stock`). Every other squad there (the test map's
/// floor, a campaign squad on a multiplayer map) starts with a full stack of every ammo-type:
/// Reloaded's choice. A later zone of a
/// mission (play_inventory.rs `StartStore::restored`, #231) uses the squad store restored from
/// the save game (FUN_00089ea0), even when it has no ammo: its rounds are carried only. So does
/// a zone whose placements carry any ammo; a fresh zone whose placements carry no ammo at all
/// (m03_b, m03_c, m08_b, whose fresh store is empty) keeps Reloaded's full-stack stopgap so its
/// guns can reload.
///
/// The members' counts of a type are pooled as the game pools them (#230, #281): each member's own
/// store holds at most a stack of an item (FUN_0014bfe0's clamp to the type's stack-limit,
/// type+0x180), and joining the squad merges it into the squad's one store with the same clamp
/// (FUN_0005b9a0 -> FUN_0014cb60 -> FUN_0014c060). So m09_a's Brutus 200 + Flint 120 + Tex 160 of
/// Sonic Ammo (h_ef0c4c1e, ammo-type 3, stack-limit 200) is 200, not 480.
fn stock(mut reserve: ResMut<Reserve>, game: Res<GameData>, player: Res<Player>, store: Res<super::inventory::StartStore>) {
    if reserve.stocked || player.loaded.is_none() {
        return;
    }
    let test = std::env::var("BF_TEST_RESERVE").ok().and_then(|v| v.parse::<i64>().ok());
    let limits = stack_limits(&game.0);
    // (the carried ammo alone on a restored store, for a multiplayer squad's types, the game's or
    // Reloaded's own, and where the placements carry some; else the stopgap's full stacks)
    let carried_only = store.carried_only();
    reserve.rounds = limits.iter().map(|(&t, &n)| (t, test.unwrap_or(if carried_only { 0 } else { n }))).collect();
    if test.is_none() {
        reserve.rounds.extend(store.ammo());
    }
    reserve.limits = limits;
    reserve.stocked = true;
    // BF_TEST_AMMO=<ammo-type or ammo item's name>:<n>[,...]: those reserves set (held to their
    // stack limits), after the start's: take02's Particle at 195 is `4:195`, take03's Rail empty
    // `rail:0` (the item's name from its start, any case: "particle", "11mm", "Rail Ammo")
    if let Ok(v) = std::env::var("BF_TEST_AMMO") {
        for entry in v.split(',') {
            let Some((which, n)) = entry.split_once(':') else { continue };
            let (which, Ok(n)) = (which.trim(), n.trim().parse::<i64>()) else { continue };
            let by_name = |label: &str| label.to_lowercase().starts_with(&which.to_lowercase());
            let ammo_type = which.parse::<i64>().ok()
                .or_else(|| game.0.items.values().find(|i| i.function == AMMO_ITEM && by_name(&i.label)).map(|i| i.kind));
            match ammo_type {
                Some(t) => reserve.set(t, n),
                None => warn!("BF_TEST_AMMO: no ammo type {which:?}"),
            }
        }
    }
    if std::env::var("BF_AMMO_LOG").is_ok() {
        let mut list: Vec<_> = reserve.rounds.iter().collect();
        list.sort();
        println!("reserve: {}", list.iter().map(|(t, n)| format!("type {t} {n}")).collect::<Vec<_>>().join(", "));
    }
}

/// BF_TEST_CLIP=<n>[,<n>...]: the player's clips start at n (once, when the first character is
/// in): one value for every weapon, or one per weapon slot in order (the last for the rest; e.g.
/// Tex's `99,4`: the LZR-50 full, the Jax-iC at 4, as #35 take05's poke).
fn test_clip(mut player: ResMut<Player>, mut done: Local<bool>) {
    let Ok(v) = std::env::var("BF_TEST_CLIP") else { return };
    let values: Vec<i64> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    if values.is_empty() || *done || player.loaded.is_none() {
        return;
    }
    *done = true;
    for (k, a) in player.ammo.iter_mut().enumerate() {
        a[0] = values[k.min(values.len() - 1)].min(a[0]).max(0);
    }
}

/// BF_TEST_TRIGGER=<from>-<to>,...: the trigger held over those windows; BF_TEST_SWITCH=<s>,...:
/// the weapon switch pressed at those times; BF_TEST_RELOAD=<s>,...: the reload key (R) pressed
/// at those times; BF_TEST_CROUCH_KEY=<s>,...: the crouch key (Z) pressed at those times.
/// BF_TEST_KNOCK, which knocked the player down, is retired (#471): the game has no such reaction
/// for the squad, and the hook only says so, once, if it is set.
pub fn test_trigger(mut player: ResMut<Player>, mut last_switch: Local<f32>, mut last_reload: Local<f32>, mut told: Local<bool>,
                    mut last_crouch: Local<f32>) {
    let t = player.sim_time;
    if !*told && std::env::var("BF_TEST_KNOCK").is_ok() {
        *told = true;
        println!("BF_TEST_KNOCK is retired: the game never knocks a squad member down (#471); nothing happens");
    }
    if let Ok(v) = std::env::var("BF_TEST_TRIGGER") {
        player.fire = v.split(',').filter_map(|w| w.split_once('-'))
            .filter_map(|(a, b)| Some((a.trim().parse::<f32>().ok()?, b.trim().parse::<f32>().ok()?)))
            .any(|(a, b)| (a..b).contains(&t));
    }
    // (once per time given: the time it last pressed is kept, so it's one press whatever the
    // frame rate; the hook owns the switch for the run, Q included)
    if let Ok(v) = std::env::var("BF_TEST_SWITCH") {
        let due = v.split(',').filter_map(|x| x.trim().parse::<f32>().ok()).filter(|&s| t >= s && *last_switch < s).fold(None, |a: Option<f32>, s| Some(a.map_or(s, |a| a.max(s))));
        player.switch_pressed = due.is_some();
        if let Some(s) = due {
            *last_switch = s;
        }
    }
    // (as BF_TEST_SWITCH: once per time given, owning R for the run; the autopilot leaves the key
    // as it was)
    if let Ok(v) = std::env::var("BF_TEST_RELOAD") {
        let due = v.split(',').filter_map(|x| x.trim().parse::<f32>().ok()).filter(|&s| t >= s && *last_reload < s).fold(None, |a: Option<f32>, s| Some(a.map_or(s, |a| a.max(s))));
        player.reload_pressed = due.is_some();
        if let Some(s) = due {
            *last_reload = s;
        }
    }
    // (once per time given, as the others: Z's toggle of the crouch, play.rs `read_input`; for
    // a press that isn't held, as BF_TEST_CROUCH's is. As Z's, a press made while the character
    // isn't free to act (`skills::lets_act`: the Wrath on, Flint's targeting) is lost, not kept:
    // the controller doesn't send the command, 0x134df6, #208)
    if let Ok(v) = std::env::var("BF_TEST_CROUCH_KEY") {
        let due = v.split(',').filter_map(|x| x.trim().parse::<f32>().ok()).filter(|&s| t >= s && *last_crouch < s).fold(None, |a: Option<f32>, s| Some(a.map_or(s, |a| a.max(s))));
        if let Some(s) = due {
            *last_crouch = s;
            if super::skills::lets_act(&player) {
                player.crouch_wanted = !player.crouch_wanted;
            }
        }
    }
}

/// Whether `u` is up to a trigger pull: holding its gun, not mid-action (the fire block's own
/// conditions in `step_player`, less the ammo).
fn ready(u: &Player) -> bool {
    u.holding && u.switching.is_none() && u.reloading.is_none() && u.throwing.is_none() && u.using.is_none() && u.gun_use.is_none()
        && !matches!(u.action, Action::Dodge { .. }) && !u.on_all_fours
}

/// Each character's held gun: start a reload (empty clip, as the game does; or R, the demo's),
/// or click on an empty one with nothing to load.
fn reload_and_dry_fire(mut player: ResMut<Player>, mut squad: ResMut<Squad>, mut reserve: ResMut<Reserve>, mut hint: ResMut<SwitchHint>) {
    let log = std::env::var("BF_AMMO_LOG").is_ok();
    for (k, u) in std::iter::once(&mut *player).chain(squad.0.iter_mut()).enumerate() {
        let Some(l) = u.loaded.take() else { continue };
        let clicked = reload_or_click(u, &l, &mut reserve, log);
        // the player's switch hint: up at the dry click or the release, while the gun stays dry
        // (not with a gun in the second hand: both guns are in the hands then and none is stowed to
        // switch to; an inference from FUN_000aad50, which asks for a gun in slot 1 or 2)
        if k == 0 {
            let dry = l.weapons.get(u.weapon).is_some_and(|w| w.def.ammo_regen <= 0.0 && reserve.get(w.def.ammo_type) == 0)
                && u.ammo.get(u.weapon).is_some_and(|a| a[0] == 0 && a[1] == 0)
                && u.reloading.is_none() && u.switching.is_none() && u.gun_use.is_none() && !u.dead && u.second.is_none();
            let up = dry && (hint.0 || clicked || !u.fire);
            if log && up != hint.0 {
                println!("t={:.2} switch hint {} (weapon {}, clip {:?}, fire {}, switching {}, reloading {})", u.sim_time, if up { "up" } else { "down" },
                         u.weapon, u.ammo.get(u.weapon), u.fire, u.switching.is_some(), u.reloading.is_some());
            }
            hint.0 = up;
        }
        u.loaded = Some(l);
    }
}

/// `reload_and_dry_fire` for one character (`l`: its loaded model, taken out of it). Whether it
/// clicked dry.
fn reload_or_click(u: &mut Player, l: &Loaded, reserve: &mut Reserve, log: bool) -> bool {
    u.reload_wanted |= u.reload_pressed;
    let w = u.weapon;
    let (Some(held), Some(&[clip, _])) = (l.weapons.get(w), u.ammo.get(w)) else { return false };
    if u.dead {
        u.reload_wanted = false;
        return false;
    }
    let mut clicked = false;
    let def = &held.def;
    let size = def.ammo.max(1);
    // FUN_00120d40 returns at once while a gun is in the second hand (Tex's berserk): no reload,
    // and a reload asked for waits (#35 take26: the R-key's reload follows berserk's end)
    let second = u.second.is_some();
    // (nor during a skill's toggle overlay, play_skills.rs: one overlay at a time is the demo's
    // choice; the game queues a toggle overlay only into a free overlay slot, char+0x218 or +0x244,
    // 0x12253a-0x122587, and whether a reload waits for one isn't traced)
    // (nor while the skill says the character isn't free, FUN_00117210 at 0x120e16 through its
    // +0x14: Flint's targeting on; her clip at 0 and the reload key end it first, and the reload
    // asked for follows)
    // (nor during a weapon pickup, #17: its clip is the overlay that plays; a reload asked for
    // follows it)
    // (nor through a Power Blade swing, #145 play_power_blade.rs: its OMT_MELEE_ATTACK_A overlay is
    // the one that plays; one overlay at a time, the demo's choice as above)
    // (nor through a special use, #145 play_special_use.rs: its clips hold the whole body and the player
    // controller's use branch takes X alone, 0x134236, so R during it is dropped with the rest of the
    // input, `take_input`; a reload asked for before it began waits for its end, the demo's, as for the
    // overlays above: whether the game's does isn't traced)
    let busy = u.reloading.is_some() || u.switching.is_some() || u.throwing.is_some() || u.using.is_some()
        || u.skill.toggling.is_some() || u.gun_use.is_some() || u.blade.is_some() || u.special.is_some() || second
        || !super::skills::lets_act(u);
    let npc = u.npc.is_some();
    let carried = carried(u, def, reserve);
    // FUN_002327f0 runs when the cooldown is out with the trigger held (FUN_00120d40 at 0x232883);
    // for the controlled character the release too, the player controller's reload of an empty gun
    // on a trigger at 0.2 or less (0x134a73-0x134a9e: the measured reload starts). An AI has the
    // empty cycle alone (#569, the module's notes), so its reload waits for its next window's fire
    // (the empty cycle itself runs in the fire loop's game frames, play_shots.rs)
    let empty = u.fire_state.take_empty(0);
    let empty_cycle = clip == 0 && (empty || (u.controlled && !u.fire));
    // (#931) with nothing to load FUN_00120d40 posts CBT_OUT_OF_AMMO or CBT_OUT_OF_CHARGE, which has the character's brain ask
    // for a switch to its other gun (play_gun_poll.rs `ran_dry`); a hand with no gun posts nothing
    if !busy && carried == 0 && empty_cycle && !held.empty {
        super::gun_poll::ran_dry(u);
    }
    if !busy && carried > 0 && clip < size && (empty_cycle || u.reload_wanted) {
        // FUN_0022daf0: the rounds leave the reserve now (the HUD's reserve drops at the start);
        // the clip shows 0 until the magazine-in event
        let took = if npc { size - clip } else { reserve.take(def.ammo_type, size - clip) };
        u.ammo[w] = [0, took];
        u.fire_state.reset_burst(0);                        // FUN_0022daf0
        u.reloading = Some(Reload { weapon: w, time: 0.0, fill: clip + took, filled: false });
        u.aim_hold = u.aim_hold.min(0.3);
        // FUN_00120d40 calls FUN_001249b0 (out of the scope, with its sound and its button's
        // lockout) first when the holder's +0x7a8 is set: read as the scope (medium confidence,
        // weapons spec section 0)
        u.leave_scope();
        if log {
            println!("t={:.2} {} reloads {}: {took} rounds, reserve type {} now {}", u.sim_time, unit_name(u),
                     def.label, def.ammo_type, reserve.get(def.ammo_type));
        }
    } else if u.fire && clip == 0 && empty && (carried == 0 || second) && ready(u) {
        // dry fire: the empty-fire sound, the cooldown set as for a shot (FUN_002327f0)
        if def.empty_sound != 0 {
            u.sound_queue.push((def.empty_sound, DRY_VOLUME));
        }
        // (the cooldown is already set, 1 / rate or the scoped rate, and the burst cleared:
        // the fire loop's empty cycle, play_shots.rs)
        if let Some(c) = u.regen.get_mut(w) {
            c.cooldown = u.cooldown;
        }
        // the message FUN_00120d40 posts on the empty cycle: 0x52 out of ammo, 0x53 out of
        // charge, and the speaker's line for it (#36; a gun in the second hand is a dry click with
        // no message, FUN_00120d40's return before the reserve check)
        if let Some(tag) = dry_line(def.ammo_regen, second) {
            chatter::say(u, tag);
        }
        clicked = true;
        if log {
            println!("t={:.2} {} dry fire {} (sound h_{:08x})", u.sim_time, unit_name(u), def.label, def.empty_sound);
        }
    }
    if !busy {
        u.reload_wanted = false;
    }
    // the second hand's gun on an empty clip under the trigger (FUN_002327f0 on it): the reload
    // it asks for is refused (a gun is in the second hand), so it clicks
    let empty = u.fire_state.take_empty(1);
    if let (Some(s), true) = (u.second, empty && u.fire && ready(u)) {
        let (Some(held), Some(&[0, _])) = (l.weapons.get(s.weapon), u.ammo.get(s.weapon)) else { return clicked };
        if held.def.empty_sound != 0 {
            u.sound_queue.push((held.def.empty_sound, DRY_VOLUME));
        }
        if let Some(c) = u.regen.get_mut(s.weapon) {
            c.cooldown = s.cooldown;
        }
        if log {
            println!("t={:.2} {} dry fire {} in the second hand (sound h_{:08x})", u.sim_time, unit_name(u), held.def.label, held.def.empty_sound);
        }
    }
    clicked
}

/// The rounds `u` has to load gun `def` from: none for a recharging gun, which never reloads
/// (FUN_00120d40's ammo-regen branch, message 0x53); a clip's worth, always, for the test map's NPCs
/// (play_testtools.rs) and the deathmatch's bots, who aren't the squad and reload from a bottomless
/// reserve of their own (Reloaded's choice; #866 is to give the bots a finite one); else the squad's
/// `reserve`. The squad's weapon poll asks it of both guns (play_gun_poll.rs, #931).
pub fn carried(u: &Player, def: &WeaponDef, reserve: &Reserve) -> i64 {
    if def.ammo_regen > 0.0 { 0 } else if u.npc.is_some() { def.ammo.max(1) } else { reserve.get(def.ammo_type) }
}

/// The line a dry reload says (#36): CBT_OUT_OF_CHARGE (0x53) for a gun that recharges, else
/// CBT_OUT_OF_AMMO (0x52); none with a gun in the second hand, where FUN_00120d40 returns before
/// the message.
fn dry_line(regen: f32, second: bool) -> Option<u32> {
    (!second).then(|| if regen > 0.0 { chatter::OUT_OF_CHARGE } else { chatter::OUT_OF_AMMO })
}

/// A weapon's own recharge state (the game's weapon object): the timer toward the next round
/// (+0x220), its own fire cooldown (+0x218: the demo's `Player::cooldown` is the character's,
/// and also holds the raise before a first shot, the character's ready timer's in the game
/// (play.rs `raise`, #140), and 0.1 s after a switch, which the game's weapon doesn't have), and the clip last seen (a drop is a shot) and whether a switch was under way.
#[derive(Clone, Copy, Default)]
pub struct Charge {
    timer: f32,
    cooldown: f32,
    clip_seen: i64,
    switching: bool,
}

/// The LZRs' clips (FUN_0022ebc0, every weapon object every frame): while a clip isn't full and
/// its gun's cooldown is out, a timer runs, and at the weapon's ammo-regen seconds the clip
/// gains a round; full, or cooling down, the timer starts again. So the first round comes back
/// cooldown + ammo-regen after the last shot (the takes: LZR-23 1.6-1.7 s), and a stowed gun
/// recharges too. The cooldown is set to 1 / rate by a shot (FUN_0022f0e0), a dry click
/// (FUN_002327f0) and the start of a weapon switch, on the gun put away: FUN_0011e130 starts the
/// slot change (the switch step of the type's pickup mode: FUN_00122da0 for mode 1, 00122940 for
/// 2, 00122b20 for 3; #888) and then calls FUN_0022dc00 on the held weapon. That's the takes' gap
/// on the switch away and none on the way back (LZR-50 20.996 -> 23.202 s with Y at 21.83:
/// 21.83 + 0.27 + 1.0 = 23.10; LZR-23 21.512 -> 23.419 with Y at 21.7: 21.7 + 0.4 + 1.25 = 23.35).
fn recharge(time: Res<Time>, mut player: ResMut<Player>, mut squad: ResMut<Squad>) {
    let dt = frame_dt(&time);
    let log = std::env::var("BF_AMMO_LOG").is_ok();
    for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
        let Some(l) = u.loaded.as_ref() else { continue };
        let n = l.weapons.len();
        let scoped = u.scope > 0.5;
        let guns: Vec<(f32, i64, f32)> = l.weapons.iter().map(|w| (w.def.ammo_regen, w.def.ammo.max(1), shots::period(&w.def, scoped))).collect();
        u.regen.resize(n, Charge::default());
        let switching = u.switching.is_some();
        for (k, (every, size, period)) in guns.into_iter().enumerate() {
            if every <= 0.0 || k >= u.ammo.len() {
                continue;
            }
            let clip = u.ammo[k][0];
            let c = &mut u.regen[k];
            // a shot (the clip dropped), or a switch starting with this gun in hand
            if clip < c.clip_seen || (switching && !c.switching && k == u.weapon) {
                c.cooldown = period;
            }
            c.switching = switching;
            c.cooldown = (c.cooldown - dt).max(0.0);
            if clip < size && c.cooldown <= 0.0 {
                c.timer += dt;
                if c.timer >= every {
                    c.timer = 0.0;
                    u.ammo[k][0] += 1;
                    if log {
                        println!("t={:.2} {} weapon {k} recharged to {}", u.sim_time, unit_name(u), u.ammo[k][0]);
                    }
                }
            } else {
                c.timer = 0.0;
            }
            u.regen[k].clip_seen = u.ammo[k][0];
        }
    }
}

/// The attack check's top-up of a recharging gun (#569, #871; FUN_00024f80 at 0x25219-0x25243): on each check that gets
/// past the burst gate, the gun in hand and the line (its reasons 6, 7 and 9), a brain that isn't a squad brain
/// (brain+0x3c4 bit 8 clear: FUN_00016ff0 sets it for a type with h_e78efbb2, `CharacterType::player_type`, whichever
/// side it is on) has the clip of the gun its shot uses (weapon+0x1f8) set to the gun's clip size (data+0xe4) when the
/// gun has an ammo-regen (data+0x14c, h_1d1e0e9c, not 0.0). So an enemy's LZR never runs dry while it fires: its clip
/// is full before each shot and one round down after it (todo/385-vary-stand take01 / take02: the ledge Ugly's clip 30
/// -> 29 -> 30), and only `recharge` fills it in a pause. A squad type's guns recharge by `recharge` alone. Called by
/// play_vary.rs `answer` when the gate lets the shot through, so at the gate's pass, before reasons 7 and 9 where the
/// game has it: the brains' and the NPCs' asks come with a target the character sees (reason 9's bits, play_brain.rs
/// `fire_gate`), but EVT_TURRET's goal asks before its line test (play_turret_contacts.rs `past_gate`), so a character
/// of another type there is topped up on a frame its line to the turret is blocked too (no squad type is topped up; the
/// clip shows nowhere, and the next shot finds it full either way). A character without its model or a gun in hand is
/// left as it is (reason 7). `squad`: the brain's bit 8. The gun is the one in hand (no AI holds a gun in the second
/// hand, Tex's berserk, which the game's flag picks at 0x251d2-0x25213), and an infinite gun (a clip size below 0, the
/// natural weapons) keeps its clip. BF_AMMO_LOG prints each top-up.
pub fn top_up(u: &mut Player, squad: bool) {
    let w = u.weapon;
    let Some(def) = u.loaded.as_ref().and_then(|l| l.weapons.get(w)).map(|g| &g.def) else { return };
    let (regen, size) = (def.ammo_regen, def.ammo);
    if !u.holding {
        return;
    }
    let Some(a) = u.ammo.get_mut(w) else { return };
    if let Some(full) = topped_up(a[0], size, regen, squad) {
        a[0] = full;
        if std::env::var("BF_AMMO_LOG").is_ok() {
            let label = u.loaded.as_ref().and_then(|l| l.weapons.get(w)).map_or("", |g| g.def.label.as_str());
            println!("t={:.2} {} weapon {w} topped up to {size} by the attack check ({label}, FUN_00024f80)", u.sim_time, unit_name(u));
        }
    }
}

/// `top_up`'s rule (FUN_00024f80 at 0x25219-0x25243): the clip a gun holding `clip` rounds, of clip size `size` (data+0xe4)
/// and ammo-regen `regen` (data+0x14c), has after an attack check that got past the gate, in a squad brain (`squad`,
/// brain+0x3c4 bit 8) or not: the clip size for a recharging gun of a brain without the bit; None where the clip stays as
/// it is (a squad brain's, a gun with no ammo-regen, an infinite gun's clip size below 0, or a clip already full).
fn topped_up(clip: i64, size: i64, regen: f32, squad: bool) -> Option<i64> {
    (!squad && regen != 0.0 && size >= 0 && clip != size).then_some(size)
}

/// The pickup name's time runs out.
fn tick_name(time: Res<Time>, mut name: ResMut<HeldName>) {
    name.0 = (name.0 - frame_dt(&time)).max(0.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The attack check's top-up (`topped_up`, FUN_00024f80 at 0x25219-0x25243) on e34's Shrike Soldier's Confed LZR-23
    /// (objecttypes-e34.xml: ammo-count 50, h_1d1e0e9c 1.25 s a round): an enemy's charge is full again at each check the
    /// gate lets through, a squad brain's isn't, and a gun that reloads or never empties is left alone.
    #[test]
    fn the_attack_check_tops_an_enemys_charge_up() {
        assert_eq!(topped_up(0, 50, 1.25, false), Some(50));
        assert_eq!(topped_up(49, 50, 1.25, false), Some(50), "one shot down, full again at the next check");
        assert_eq!(topped_up(50, 50, 1.25, false), None, "full already");
        assert_eq!(topped_up(0, 50, 1.25, true), None, "a squad brain's recharges by the timer alone");
        assert_eq!(topped_up(0, 30, 0.0, false), None, "a gun with no ammo-regen reloads");
        assert_eq!(topped_up(-1, -1, 1.25, false), None, "an infinite gun keeps its clip");
    }
}
