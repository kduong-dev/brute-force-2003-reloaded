//! The walk-over's item path for the pickups that put something in the squad's store: the ammo
//! boxes (#18), the grenade packs (#19), the OrgSen (#21) and the mission items (#746). Read
//! from default.xbe (the addresses are in the comments and in viewer/docs/code-map/README.md; the
//! reading is todo/18-ammo-pickups/leads.md's) and checked against that folder's takes 01-10
//! (sdm_e34 and sdm_e13, xemu): the amounts, the lines, the full stack, the AI squadmate and the
//! respawns.
//!
//! A pickup lying in the world (an `inventory-object`, a level's or a spawn-trigger's copy) is
//! taken by walking over it, the same FUN_0011c540 -> FUN_0011c170 that takes the medkits, the
//! fruit, the DNA canisters, the power-ups and the guns' rounds (play_pickups.rs,
//! play_powerups.rs, play_weapon_pickups.rs): every living member of a player's squad is tried
//! each frame, the AI's too, by its place against the pickup's: at most 1.8 m below and 1.0 m
//! above the character's position and under 1.34 m across (`powerups::in_reach`). Then:
//!
//!  - the pickup's set says whether it can be taken (+0x38): for the ammo boxes, the packs and
//!    the OrgSen it always says yes (0x280040, `mov al, 1`), so nothing refuses a box because no
//!    squad gun uses the ammo (take03: a Rail box taken by a squad with no Rail gun and no Rail
//!    stack: "20x Rail Ammo", the stack took its type) or because the stack is full;
//!  - `pickup-amount` of the type it gives (its pickup-archetype, else itself: FUN_00146340) go
//!    into the squad's store (FUN_0014ce90 with its multiplier flag set, FUN_0014bfe0): the stack
//!    of that type's key, held to its type's stack-limit; what doesn't fit is lost (take02: a
//!    stack at 195 of 200 and a box of 25 give "5x Particle Ammo", and the box is gone; take06:
//!    8 Gas grenades and a pack of 3 give "2x Gas Grenades");
//!  - **nothing fits** (the stack full): the line "<name> (full)" in red, and the pickup stays
//!    where it is, taken again every frame the character stands in reach (take02, take05, take09:
//!    the line stays up for as long as he stands there). It goes to the HUD of the player who
//!    controls the character alone (FUN_0011c6a0 with AL clear): an AI squadmate standing on a
//!    full box shows nothing (take08, 14-22 s);
//!  - **something fitted**: its pickup sound at the character (FUN_0014a490 -> FUN_00146190:
//!    h_e4097f62 for the ammo, the packs and the OrgSen), PICKUP_OBJECT from the pickup (the
//!    spawn-triggers' relays time the next copy on it, #278), the line "<n>x <name>" (n alone is
//!    the name) on the HUD, and the pickup is taken out of the world for good (FUN_000db3e0), off
//!    the radar with it (FUN_001586a0 -> FUN_000e0860: its record's radar-contact 0, #746). A
//!    level's own pickup never comes back (nothing re-adds it); a spawn-trigger's copy does when
//!    its trigger's timer says (take01: the Particle box 10 s after, take03: the Rail boxes
//!    20 s, each with the green rings of the spawn flash).
//!
//! **The grenade packs** (#19): four inventory types the data names "Bio Ammo" (a copy-paste of the
//! ammo box's string, h_fca63a02) whose function-type is 0, not 14: Frag h_fd437c4d, Gas
//! h_11291ea2, Sonic h_eb44e4f4 and Energy h_1913256a (and the Light's h_fa558016 on m09_b), each
//! with a pickup-archetype that is a grenade (h_060f95f7, h_e8c67904, h_ec0bf28f, h_0cc3c2c8,
//! h_fd1a966d) and a pickup-amount of 3. Their own stack-limit 999 and key (1, 20-24) are never
//! used: the archetype's are, so 3 grenades go into the squad's (2, index) stack of that kind
//! (`Player::grenades`, the demo's grenade kit), held to the grenade's stack-limit, 10, and the
//! line is the grenade's display name, "3x Gas Grenades" (h_1dd3a49d of the type FUN_00146340
//! gives, not the pack's "Bio Ammo").
//!
//! **The OrgSen** (#21): the one pickup type that names an item of the squad's other stacks: h_05a87396
//! (function-type 0, group-type 6, pickup-amount 1, stack-limit 1) on sdm_e13's two spawn-triggers,
//! whose pickup-archetype h_11433446 is the OrgSen the squad carries (function-type 12
//! IFSET_VISION_ASSIST, the (6, 0) stack, stack-limit 1, `Player::others`): "OrgSen", and "OrgSen
//! (full)" in red with the pickup staying when the squad has one (take09). What it does once carried
//! is play_vision.rs's.
//!
//! **The mission items** (#746): the objective items a level places for the walk-over, which name
//! no pickup-archetype and so give themselves (FUN_00146340 hands back the pickup's own type when
//! its +0x184 is the null id): function-type 0, so the base set (0x146410, vtable 0x39bec0) whose
//! "can take" is 0x280040 (always) and whose "added" hook (+0x28, 0x2c26d0: `ret 8`, called by
//! FUN_0014ce90 after the add) does nothing; class-type 2, so FUN_0014ce90 (which tests the class
//! for 2 or 3 at 0x14cee6-0x14cef4) puts pickup-amount 1 into the store's (group-type,
//! h_e5f51266) stack, held to its stack-limit 2000. Every one of them is h_1852ab6c false, so the
//! item box and its list never show the stack (FUN_0014d680 lists only a type whose item data's
//! +0x71 is set), and its sound is h_e3558526 (pickup-sound). They are, by the data (objecttypes-<zone>.xml, the levels'
//! `reticule-action="2"` placements): m01_a's "Alien Doo-dad acquired!" (h_0d1ef188, (8, 12)), e01's
//! "Briefcase with Confed documents" (h_155f189a, (7, 55)), m02_c's "Alien Technology Acquired!"
//! (h_07c15589, (8, 1)), and m08_a's and m08_b's "Kingman's briefcase recovered!" (h_1dcd723f,
//! (7, 11)). Their PICKUP_OBJECT is what the level waits for: m01_a's router h_1282e19e makes the
//! Brutus plate end the zone into m01_b rather than the mission; e01's script-trigger h_034bb9be
//! plays e01_success_script, the start of its ending; m02_c's timer h_f7bf5305 brings its
//! level-over 8 s on. The DNA canisters have the same shape (function-type 0, no archetype) but
//! group-type 9: they're play_pickups.rs's. So have the guns' magazine props, 21 types of
//! class-type 0 (`ItemType::class`; 55 placed with `reticule-action="2"`: one on m01_a, one on
//! m01_b, 10 on m03_a, 26 on m03_b, 17 on m04_a), and the walk-over never takes them: FUN_0014ce90
//! hands a type whose class isn't 2 or 3 to the weapon slot holders (FUN_0014d290), which take
//! only their own class 1 (0x14baa0), so nothing is added and the prop stays. The game then shows
//! the refusal's red "(full)" line (FUN_0011c170's 0x11c40c: FUN_0011c6a0 with AL clear), which
//! Reloaded doesn't draw for them. None of this is filmed (todo/295-mission-flow audit.md, "Gap 1").
//!
//! The line is the HUD's pickup feed (play_pickups.rs `PickupFeed`: two pickups of one kind
//! within its 4 s are one line with the sum: take03's two Rail boxes "20x Rail Ammo", take04's
//! three Gas packs "3x", "6x", "9x").
//!
//! The item box's NEW label needs nothing here: every stack is made NEW with the store and keeps
//! it until a slot first shows the stack with something in it (FUN_0014ac90 sets the flag, only
//! the constructors do), so a Gas stack of 0 that a pack fills shows "NEW 3" at its first
//! frame (take04), and one that ran out and is filled again doesn't (play_itembox.rs).
//!
//! Test hooks: BF_PICKUP_LOG=1 prints each pickup taken or refused (who, what, how many went in,
//! the stack); BF_TEST_AMMO (play_ammo.rs) sets the reserves, BF_TEST_INV (play_inventory.rs) the
//! grenade counts; the test map's object menu (O) and its row of pickups carry every type.

use super::*;
use super::flags::Campaign;
use super::grenade::GrenadeKits;
use bf_viewer::bf::character::{ItemType, IG_DNA_CANNISTER};
use bf_viewer::bf::hash::h;
use bf_viewer::level_scene::{LevelObject, Placed, SpawnTemplate};

/// IFSET_AMMO_BOX (default.xbe's IFSET_ name table at 0x3be3cc, counted from IFSET_NONE 0): an ammo
/// item's function-type, whose h_e5f51266 is the ammo-type it feeds (play_ammo.rs `STACK_LIMITS`).
const IFSET_AMMO_BOX: i64 = 14;
/// IFSET_NONE, the base set (the table's 0-4 and 9 all take the base's 0x146410): the function-type
/// of the grenade packs, the placed OrgSen and the mission items, whose "can take" is 0x280040
/// (always).
const IFSET_BASE: i64 = 0;
/// The class-types the walk-over's add puts in the store (FUN_0014ce90, 0x14cee6-0x14cef4: the
/// given type's +0x160 compared with 2 and 3; any other goes to the weapon slot holders,
/// FUN_0014d290, which take only class 1). The objecttypes' items are class 2; the guns' magazine
/// props are class 0, never taken (`ItemType::class`).
const STORE_CLASSES: [i64; 2] = [2, 3];

/// The squad's stack a pickup fills (its key: the given type's group-type and h_e5f51266,
/// FUN_00149d30).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stack {
    /// rounds of an ammo-type: the reserve (play_ammo.rs `Reserve`), category 1 IG_AMMO
    Rounds(i64),
    /// grenades of a type (its name: `WeaponDef::name`): the demo's grenade kit of it, categories 2
    /// IG_GRENADE and 3 IG_EXPLOSIVE (`Player::grenades`, in the kits' order)
    Grenades(u32),
    /// an item of the squad's other stacks (`Player::others`, play_inventory.rs `put_other`): the
    /// OrgSen's type h_11433446, (6, 0), and a mission item's own type (m01_a's Alien Doo-dad
    /// h_0d1ef188, (8, 12); e01's briefcase h_155f189a, (7, 55); m02_c's Alien Technology
    /// h_07c15589, (8, 1))
    Carried(u32),
}

/// What walking over a pickup of item type `kind` gives (`gift`): the stack, how many of it
/// (FUN_0014ce90's multiplier: the pickup type's +0x190, its pickup-amount), the line's name and
/// the sound.
#[derive(Clone, Debug, PartialEq)]
struct Gift {
    stack: Stack,
    amount: i64,
    name: String,
    sound: u32,
}

/// The item type's display name for the pickup line (h_1dd3a49d, FUN_00146340's type), else its
/// stringtable-name: "Particle Ammo".
fn line_name(game: &Game, item: &ItemType) -> String {
    game.strings.get(&item.message).cloned().filter(|_| item.message != 0).unwrap_or_else(|| item.label.clone())
}

/// The gift of a pickup of item type `kind` (FUN_0011c170's item path, 0x11c2bd-0x11c51c), None
/// for a type this path doesn't take (the medkits, fruit and DNA are play_pickups.rs's, the
/// power-ups play_powerups.rs's).
fn gift(game: &Game, kind: u32) -> Option<Gift> {
    let item = game.items.get(&kind)?;
    // an ammo box: its h_e5f51266 is the ammo-type, the reserve's key
    if item.function == IFSET_AMMO_BOX && item.group == super::inventory::IG_AMMO && item.kind > 0 {
        return Some(Gift { stack: Stack::Rounds(item.kind), amount: item.amount.max(1), name: line_name(game, item), sound: item.sound });
    }
    // a pack: its pickup-archetype is a grenade (an `<inventory-grenade>` type, read with the
    // weapons: group-type 2 IG_GRENADE or 3 IG_EXPLOSIVE); the line names the grenade, its
    // display name "Gas Grenades" (h_1dd3a49d), else its label
    // (only the base set's: the Medkit's, function-type 5, has its own "can take", play_pickups.rs's)
    if item.gives != 0 && item.function == IFSET_BASE {
        if let Some(def) = game.weapons.get(&item.gives).filter(|d| matches!(d.group_type, 2 | 3)) {
            let name = if def.display.is_empty() { def.label.clone() } else { def.display.clone() };
            return Some(Gift { stack: Stack::Grenades(item.gives), amount: item.amount.max(1), name, sound: item.sound });
        }
        // the OrgSen: the pickup's archetype is an `<inventory>` item of its own, the one carried
        let carried = game.items.get(&item.gives)?;
        return Some(Gift { stack: Stack::Carried(item.gives), amount: item.amount.max(1), name: line_name(game, carried), sound: item.sound });
    }
    // a mission item (#746): the base set's with no pickup-archetype gives itself (FUN_00146340
    // returns the pickup's own type when its +0x184 is the null id): its own (group-type,
    // h_e5f51266) stack, its own display name on the line, its own pickup-sound. (A DNA canister is
    // the same shape, group-type 9: play_pickups.rs takes it, with its unlock. A gun's magazine prop
    // is too, but class-type 0: FUN_0014ce90 adds none of it, and it stays.)
    if item.gives == 0 && item.function == IFSET_BASE && item.group != IG_DNA_CANNISTER && STORE_CLASSES.contains(&item.class) {
        return Some(Gift { stack: Stack::Carried(kind), amount: item.amount.max(1), name: line_name(game, item), sound: item.sound });
    }
    None
}

/// FUN_0014bfe0's clamp: how many of `n` go into a stack holding `have` of at most `limit` (its
/// type's stack-limit): all of them, or what's left of the room (`limit - have`), never below 0.
fn fit(have: i64, limit: i64, n: i64) -> i64 {
    n.min(limit - have).max(0)
}

/// FUN_0014a490's campaign-database flag write when a squad's character takes a pickup of item
/// type `item` (kind `kind`): its h_0bd1ac53 (`flag_amount`, read as a float) added to its
/// campaign-gameflag path in `campaign`'s flags, when its gameflag-database is not 1 (GLOBAL;
/// the GFLAGDB_ names are CAMPAIGN 0, GLOBAL 1, and the game's other values are the campaign's).
/// m03_c's Kingman's Briefcase h_f81fabb7 adds 1 to missions/m03/.../h_0d4a7b37/state, the
/// secondary objective's flag (and its score trigger's +2000, `campaign.write` logs it with
/// BF_FLAG_LOG). The global database 1 types are play_unlocks.rs `picked`'s; a type with no
/// amount or path writes nothing. `taker` and `t` are for the log; `campaign.write` returns None
/// when the flag tree lacks the path.
fn add_pickup_flag(campaign: &mut Campaign, item: &ItemType, kind: u32, taker: &str, t: f32) {
    if item.flag_database == super::unlocks::GFLAGDB_GLOBAL || item.flag_amount == 0.0 || item.gameflag.is_empty() {
        return;
    }
    let old = campaign.flags.value(&item.gameflag).map_or(0.0, |v| v.as_f32());
    let why = format!("FUN_0014a490: {taker} took h_{kind:08x}, adding {}", item.flag_amount);
    campaign.write(&item.gameflag, old + item.flag_amount, &why, t);
}

/// The squad's store as the walk-over reaches it: the reserve (category 1), the controlled
/// character's grenade counts (categories 2 and 3: the squad's one pool lives on the player,
/// whoever of the squad walks over the pickup, as the Medkits do), and the kits that name them.
struct Store<'a> {
    game: &'a Game,
    reserve: &'a mut ammo::Reserve,
    player: &'a mut Player,
    kits: Option<&'a GrenadeKits>,
}

impl Store<'_> {
    /// FUN_0014ce90 for `amount` of `stack`: how many went in, None for a stack the demo doesn't
    /// have (a grenade type without a kit, or before the pool is stocked).
    fn add(&mut self, stack: Stack, amount: i64) -> Option<i64> {
        match stack {
            Stack::Rounds(ammo_type) => Some(self.reserve.add(ammo_type, amount)),
            Stack::Grenades(kind) => {
                let kits = self.kits?;
                let k = kits.0.iter().position(|k| k.def.name == kind)?;
                // (the pool is stocked once its counts are one a kit: play_inventory.rs `stock`)
                if self.player.grenades.len() != kits.0.len() {
                    return None;
                }
                let have = &mut self.player.grenades[k];
                let added = fit(*have, kits.0[k].def.stack_limit, amount);
                *have += added;
                Some(added)
            }
            Stack::Carried(kind) => Some(super::inventory::put_other(self.player, self.game, kind, amount)),
        }
    }

    /// What `stack` holds now, for the log.
    fn describe(&self, stack: Stack) -> String {
        match stack {
            Stack::Rounds(t) => format!("reserve type {t} now {}", self.reserve.get(t)),
            Stack::Grenades(kind) => {
                let at = self.kits.and_then(|k| k.0.iter().position(|k| k.def.name == kind));
                format!("{} grenades now {}", at.and_then(|k| self.kits.map(|g| g.0[k].def.label.clone())).unwrap_or_default(),
                        at.and_then(|k| self.player.grenades.get(k)).copied().unwrap_or(0))
            }
            // (its label, else its line's name: e01's briefcase has a stringtable-name, h_f5ddc4d3,
            // that the string table doesn't hold)
            Stack::Carried(kind) => format!("{} now {}{}",
                                            self.game.items.get(&kind).map_or("item".to_string(), |i| if i.label.is_empty() { line_name(self.game, i) } else { i.label.clone() }),
                                            self.player.others.iter().find(|c| c.kind == kind).map_or(0, |c| c.count),
                                            if self.player.others.iter().any(|c| c.kind == kind && !c.listed) { " (not listed: the item box doesn't show it)" } else { "" }),
        }
    }
}

/// The walk-over's system, after the other pickups' frame (the item box's frame follows it).
pub fn plugin(app: &mut App) {
    app.add_systems(Update, take_items.after(pickups::PickupSystems).before(play_sounds).run_if(in_state(AppState::Playing)));
}

/// The walk-over of the pickups above, each frame (see the module notes): every pickup in the
/// world that isn't a spawn-trigger's template, against the player's character and then each
/// squad member (the test map's NPCs take nothing): the first in reach that the stack takes some
/// from takes it; one in reach with nothing fitting shows "(full)" if it's the player's own. A
/// level object taken leaves the radar too: its record's radar-contact goes to 0 (the world's
/// removal FUN_000db3e0 runs the object's +0xa0, FUN_001586a0, which unlinks it from the world's
/// contact list at world+0xe8 with FUN_000e0860, 0x158705; the radar, FUN_000ae580, walks that
/// list), so e01's briefcase, radar-contact 3 from radar-trigger h_eda1178e, is off the radar once
/// taken (play_radar.rs builds the contacts from the records).
#[allow(clippy::too_many_arguments)]
pub fn take_items(mut commands: Commands, game: Res<GameData>, mut player: ResMut<Player>, mut squad: ResMut<Squad>,
                  mut reserve: ResMut<ammo::Reserve>, kits: Option<Res<GrenadeKits>>, mut feed: ResMut<pickups::PickupFeed>,
                  mut events: ResMut<triggers::TriggerEvents>, mut map: ResMut<MapLevel>, mut campaign: ResMut<Campaign>,
                  lying: Query<(Entity, &Placed, &Transform, Option<&LevelObject>), Without<SpawnTemplate>>,
                  mut refused: Local<std::collections::HashSet<Entity>>) {
    let log = std::env::var("BF_PICKUP_LOG").is_ok();
    for (e, p, t, record) in &lying {
        if p.tag != h("inventory-object") {
            continue;
        }
        let Some(gift) = gift(&game.0, p.kind) else { continue };
        let at = t.translation;
        // (the log says a refusal once while someone stands in reach)
        let mut reached = false;
        for k in 0..=squad.0.len() {
            let u = if k == 0 { &*player } else { &squad.0[k - 1] };
            if u.dead || u.absent || !u.in_squad() || u.loaded.is_none() || !powerups::in_reach(u.position, at) {
                continue;
            }
            reached = true;
            let mut store = Store { game: &game.0, reserve: &mut reserve, player: &mut player, kits: kits.as_deref() };
            let Some(added) = store.add(gift.stack, gift.amount) else { break };
            let now = if log { store.describe(gift.stack) } else { String::new() };
            let u = if k == 0 { &mut *player } else { &mut squad.0[k - 1] };
            if added == 0 {
                // nothing fits: it stays, and the player's own character is told, red, each frame
                // (FUN_0011c6a0 with AL clear; the log says it once)
                if k == 0 {
                    feed.add(gift.name.clone(), 0);
                    if log && refused.insert(e) {
                        println!("t {:.2}: {} on {} h_{:08x} at {at:.2}: the stack is full, it stays ({now})", u.sim_time, unit_name(u), gift.name, p.name);
                    }
                }
                continue;
            }
            // FUN_0014a490: the pickup adds its h_0bd1ac53 to its campaign-gameflag when the taker
            // is in a squad (m03_c's Kingman's Briefcase sets the briefcase objective's flag)
            if let Some(item) = game.0.items.get(&p.kind) {
                let taker = unit_name(u);
                add_pickup_flag(&mut campaign, item, p.kind, &taker, u.sim_time);
            }
            if gift.sound != 0 {
                u.sound_queue.push((gift.sound, 1.0));
            }
            if p.name != 0 {
                events.0.push(triggers::ObjectEvent { from: p.name, signal: bf_viewer::bf::triggers::sig::PICKUP_OBJECT, subject: u.trigger_name, data: -1 });
            }
            feed.add(gift.name.clone(), added);
            commands.entity(e).despawn();
            // (off the world's contact list with it: FUN_001586a0 -> FUN_000e0860)
            if let Some(o) = record.and_then(|r| map.0.as_mut()?.objects.get_mut(r.0 as usize)) {
                if log && o.radar_contact != 0 {
                    println!("t {:.2}: h_{:08x} taken: its radar-contact {} is off the radar", u.sim_time, p.name, o.radar_contact);
                }
                o.radar_contact = 0;
            }
            refused.remove(&e);
            if log {
                println!("t {:.2}: {} took {added}x {} of {} from h_{:08x} at {at:.2} ({now})", u.sim_time, unit_name(u), gift.name, gift.amount, p.name);
            }
            break;
        }
        if !reached {
            refused.remove(&e);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The squad's reserve with one Particle stack (ammo-type 4: limit 200).
    fn reserve(have: i64) -> ammo::Reserve {
        ammo::Reserve::with(&[(4, have, 200), (5, 0, 400)])
    }

    /// take01 / take02 / take03: a box adds its `pickup-amount` as far as the stack's limit takes
    /// it (FUN_0014bfe0's clamp), the rest lost; a full stack takes none (the box stays: nothing
    /// added); an unassigned stack (a Rail stack of 0) takes the box whole.
    #[test]
    fn a_box_fills_up_to_the_limit() {
        let mut r = reserve(100);
        assert_eq!(r.add(4, 25), 25);
        assert_eq!(r.get(4), 125);
        let mut r = reserve(195);
        assert_eq!(r.add(4, 25), 5);
        assert_eq!(r.get(4), 200);
        assert_eq!(r.add(4, 25), 0);
        assert_eq!(r.get(4), 200);
        let mut r = reserve(0);
        assert_eq!(r.add(5, 10) + r.add(5, 10), 20);
    }

    /// take04-06: a pack of 3 on a grenade stack held to 10: three packs make the stack 3, 6, 9
    /// (a fourth would add 1); at 10 nothing goes (the red "(full)", the packs stay); at 8 the
    /// first pack gives 2 ("2x Gas Grenades") and the other two find the stack full.
    #[test]
    fn a_pack_fills_a_grenade_stack_to_ten() {
        let mut have = 0;
        let mut counts = vec![];
        for _ in 0..3 {
            let n = fit(have, 10, 3);
            have += n;
            counts.push(have);
        }
        assert_eq!(counts, vec![3, 6, 9]);
        assert_eq!(fit(9, 10, 3), 1);
        assert_eq!(fit(10, 10, 3), 0);
        assert_eq!(fit(8, 10, 3), 2);
        assert_eq!(fit(10, 10, 3), 0);
        // a limit of 0 (a type with none) takes nothing, never a negative count
        assert_eq!(fit(0, 0, 3), 0);
        assert_eq!(fit(12, 10, 3), 0);
    }

    /// An inventory type of class-type 2 as the levels' records have it: function-type, group-type,
    /// h_e5f51266, pickup-archetype, the stringtable-name's text, the display name's id.
    fn item(function: i64, group: i64, index: i64, gives: u32, label: &str, message: u32) -> ItemType {
        ItemType { class: 2, function, group, kind: index, gives, amount: 1, stack_limit: 2000, sound: 0xE355_8526, label: label.into(), message,
                   selectable: false, ..Default::default() }
    }

    /// #746: the mission items give themselves (FUN_00146340 with no pickup-archetype), one into
    /// their own stack, the line their display name: m01_a's Doo-dad (objecttypes-m01_a.xml line
    /// 4889), e01's briefcase (objecttypes-e01.xml 4055, whose stringtable-name the string table
    /// lacks) and m02_c's Alien Technology (objecttypes-m02_c.xml 5188); e01's DNA canister
    /// h_13bbaa53 (group-type 9, the same shape otherwise) is left to play_pickups.rs; the OrgSen
    /// pickup still gives its archetype; a gun's magazine prop h_036ca696 (objecttypes-m03_a.xml
    /// line 4095: class-type 0, otherwise a mission item's shape; m03_a places ten) gives nothing,
    /// as FUN_0014ce90 adds none of a class that isn't 2 or 3.
    #[test]
    fn a_mission_item_gives_itself() {
        let mut game = Game::empty(bf_viewer::bf::bxml::SchemaSet::default());
        game.strings.insert(0xFC88_B76B, "Alien Doo-dad acquired!".into());
        game.strings.insert(0xE98B_A0E3, "Briefcase with Confed documents".into());
        game.strings.insert(0xE4A0_6169, "Alien Technology Acquired!".into());
        game.items.insert(0x0D1E_F188, item(0, 8, 12, 0, "Alien Technology Acquired!", 0xFC88_B76B));
        game.items.insert(0x155F_189A, item(0, 7, 55, 0, "", 0xE98B_A0E3));
        game.items.insert(0x07C1_5589, item(0, 8, 1, 0, "Alien Technology Acquired!", 0xE4A0_6169));
        game.items.insert(0x13BB_AA53, item(0, 9, 9, 0, "Alien Technology Acquired!", 0x1AFE_D7C9));
        game.items.insert(0x05A8_7396, item(0, 6, 0, 0x1143_3446, "OrgSen", 0));
        game.items.insert(0x1143_3446, item(12, 6, 0, 0, "OrgSen", 0));
        game.items.insert(0x036C_A696, ItemType { class: 0, selectable: true, use_type: 4, sound: 0xE409_7F62, ..item(0, 0, 0, 0, "", 0xF29A_A5E9) });
        let got = |kind: u32| gift(&game, kind).map(|g| (g.stack, g.amount, g.name, g.sound));
        assert_eq!(got(0x0D1E_F188), Some((Stack::Carried(0x0D1E_F188), 1, "Alien Doo-dad acquired!".to_string(), 0xE355_8526)));
        assert_eq!(got(0x155F_189A), Some((Stack::Carried(0x155F_189A), 1, "Briefcase with Confed documents".to_string(), 0xE355_8526)));
        assert_eq!(got(0x07C1_5589), Some((Stack::Carried(0x07C1_5589), 1, "Alien Technology Acquired!".to_string(), 0xE355_8526)));
        assert_eq!(got(0x13BB_AA53), None);
        assert_eq!(got(0x05A8_7396).map(|g| g.0), Some(Stack::Carried(0x1143_3446)));
        // (the carried OrgSen itself, function-type 12, isn't this path's)
        assert_eq!(got(0x1143_3446), None);
        // the magazine prop, class-type 0: never taken
        assert_eq!(got(0x036C_A696), None);
    }

    /// FUN_0014a490's campaign flag write: m03_c's briefcase h_f81fabb7 adds its h_0bd1ac53 (1) to
    /// its campaign-gameflag path (the briefcase objective's state); a type of the install's
    /// database (1) or with no amount writes nothing here.
    #[test]
    fn a_mission_items_campaign_flag_is_added_when_taken() {
        use bf_viewer::bf::gameflags::FlagValue;
        let path = vec![h("missions"), h("m03"), h("briefcase"), h("state")];
        let mut c = Campaign::default();
        c.flags.ensure(&path, FlagValue::Int(0));
        let briefcase = ItemType { flag_database: 0, flag_amount: 1.0, gameflag: path.clone(), ..item(0, 7, 43, 0, "", 0x0633_8259) };
        add_pickup_flag(&mut c, &briefcase, 0xF81F_ABB7, "tex", 1.0);
        assert_eq!(c.flags.value(&path).map(|v| v.as_f32()), Some(1.0));
        // a second take adds again (as FUN_0014a490 adds each time)
        add_pickup_flag(&mut c, &briefcase, 0xF81F_ABB7, "tex", 2.0);
        assert_eq!(c.flags.value(&path).map(|v| v.as_f32()), Some(2.0));
        // the global database (1), an amount 0 and an empty path write nothing; another database
        // is the campaign's, as 0 is
        let other = vec![h("unlocks"), h("state")];
        c.flags.ensure(&other, FlagValue::Int(0));
        for item in [ItemType { flag_database: 1, ..briefcase.clone() },
                     ItemType { flag_amount: 0.0, ..briefcase.clone() },
                     ItemType { gameflag: vec![], ..briefcase.clone() }] {
            add_pickup_flag(&mut c, &item, 0x1111_2222, "tex", 3.0);
        }
        assert_eq!(c.flags.value(&path).map(|v| v.as_f32()), Some(2.0));
        assert_eq!(c.flags.value(&other).map(|v| v.as_f32()), Some(0.0));
        add_pickup_flag(&mut c, &ItemType { flag_database: 2, ..briefcase.clone() }, 0xF81F_ABB7, "tex", 4.0);
        assert_eq!(c.flags.value(&path).map(|v| v.as_f32()), Some(3.0));
    }
}
