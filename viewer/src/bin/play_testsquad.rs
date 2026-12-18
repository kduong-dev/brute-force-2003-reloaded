//! The test map's squad (#302): who holds the squad's four slots. Demo tooling, not the game (the
//! game's squad is always Brutus, Flint, Hawk and Tex, each in its own place; the keys, the start
//! and the layout are the product owner's choices).
//!
//!  - **The slots** are the squad's four places (`Player::character`): the HUD's portraits round
//!    the radar (Brutus's bottom, Flint's right, Hawk's left, Tex's top), their health channels,
//!    and the keys 1-4 that take control of them. In a test session each holds any character type
//!    the NPC menu offers (the four, then every loaded type: #128), or no one. A member is a real
//!    squad member, not an NPC (`Player::npc` unset): it has a formation place and the squad AI,
//!    control passes to it (1-4, BF_TEST_SELECT, the hand-over after a death), the HUD shows it
//!    and it takes the squad's pickups. Its data is its type's (play.rs `Player::data_slot`): a
//!    squad type in another's place is still itself (its skill, voice, camera, Brutus not
//!    kneeling); any other type has no skill, says its lines from its type's chatter library
//!    (#357: orders, hand-overs, hurt and kill lines, the death cry; what the library lacks the
//!    gate refuses), reacts, shields and dies as its type does (play_enemies.rs), and shows its
//!    type's portrait (the deathmatch types and some of the militia have one), else a "?"
//!    (play_hud.rs).
//!  - **The start** (`start`, from play.rs `begin_play`): the test map (`--test`, `--edit`, and
//!    the flat floor of a level switch) starts with the player's character (Tex, or
//!    BF_CHARACTER's) alone; the hooks below give it more, and a recipe with one of the squad's own
//!    hooks (SQUAD_HOOKS: BF_TEST_SELECT, BF_TEST_KILL, BF_TEST_TARGET ..., BF_TEST_DIE) the four,
//!    as before.
//!  - **A lone death** (`respawn`): on the test map, dying with nobody to hand over to brings the
//!    player back where it stood RESPAWN_TIME later (the demo's rule). On a campaign mission a test
//!    session loaded (the map editor's, #615) the whole squad dead brings a fresh squad back at the
//!    level's start, as F5 makes one.
//!    Any other map keeps its own squad.
//!  - **The menu** (T: its key is the tool registry's, play_editor.rs `TOOLS`; on any map of a
//!    test session): Left / Right pick a slot, Up / Down (the wheel; Page Up / Down a page of
//!    ROWS) a row of the list: the predefined squads first (below), then the character types. It
//!    opens with the first type picked, as before the squads were added (`Row::default`), and its
//!    window on the top of the list with the squads in view (`window_top`). The panel keeps above
//!    the HUD's item box in every state (the tests count its lines). On a type,
//!    Enter or a click puts a fresh one of that type in the slot (`change`: a member of another
//!    type replaced where it stands, an empty slot's at its formation place round the leader, the
//!    controlled character's changed in place: its position, heading, view and the squad's
//!    inventory kept), Delete empties it (not the controlled character's). In the map editor's
//!    edit mode, with the squad out of the world, it changes the roster the next play makes.
//!  - **The predefined squads** (#339, `Preset`, `presets`): the campaign squad (common's Brutus,
//!    Flint, Hawk and Tex) and the five squads squad deathmatch offers (game-options' `<squad>`
//!    entries, `Game::option_squads`: Brute Force, Feral Hunting Pack, Shrike Raiders, Seer Coven
//!    and Ferguson Platoon, by the game's own names). On a squad, Enter or a click fills all four
//!    slots at once, each by the single-slot path above (`change`, the slots in the keys' order
//!    Brutus, Flint, Hawk, Tex): your own slot becomes its member in place, the others appear at
//!    their formation places round you (a member already there is replaced where it stands). A
//!    squad's members are the four types of its library: each of its game-options characters
//!    (h_fed0689a) names its type there (`GameCharacter::squad_type`, h_fa8c572a), and a match
//!    loads the library (FUN_000d5f60). Each sits in the place its type's h_072ab4af names, the
//!    HUD slot the game puts a character at on the radar (Tex 1 top, Flint 2 right, Brutus 3
//!    bottom, Hawk 4 left: FUN_000c84e0, `seat`). Four more of Reloaded's own follow them (#365,
//!    #394 and the product owner's V-Squad, `character_class::SQUADS`): the Terrorist Cell (Edward Kingman, a Terrorist, a Red Hand
//!    and a Subversive: #365's "Kingman's squad", renamed; the troopers' seats are #400's), the real
//!    Kingman Posse (Kingman, the Supermutant, the haired Ugly Mutant and a Subversive, from the cut group
//!    picture, #667; the trooper is a guess; the name is the data's,
//!    string h_0f3ad7a9), the Mutant Horde (the Supermutant and the Molotov, Ugly and Filthy Mutants:
//!    #365's "Monsters", renamed) and the V-Squad (the campaign V-squad's marines Sgt. Gonzales,
//!    Private Cogburn and Corporal Stout and the Ferguson Platoon's Confed Marine, the request of
//!    2026-12-17). Each member is a deathmatch class (`character_class::Class`: the
//!    campaign type with the sdm types' rule applied, "reloaded/terrorist_cell", "reloaded/kingman_posse",
//!    "reloaded/mutant_horde", "reloaded/v_squad"; the Confed Marine's base is the sdm_ferg deathmatch type),
//!    seated by the squad's seat for it, which gives its type's HUD slot (the
//!    place round the radar, the skull and the footsteps), the boss at the top (the Horde's is at the right, #401). The data has no seats
//!    for the Posse; the Horde's are the rule's bar the Molotov Mutant at the top and the Supermutant at the right (the owner's, #401), the Cell's too bar the two troopers' (the owner's); the V-Squad's three marines keep their campaign slots (2, 3 and 4) and the Confed Marine takes the free top one.
//!    Six more of Reloaded's own follow them (the product owner's request of 2026-12-18, `OWN_SQUADS`):
//!    the McTavish Clan, The Red Hand, Ferguson Militias, Ghent's Crew, the Feral Outcast Pack and
//!    the Feral Colonist Pack. Each is a preset of types the data has (campaign, sdm_ferg, sdm_bf,
//!    sdm_feral and e06's Feral Meancast; the Terrorists, Subversives and Red Hands are the
//!    deathmatch classes) with the guns each member carries (`Preset::guns`): a loadout in place of
//!    its type's own, kept in `Guns::squad_guns` (play_gun_choice.rs) and put on the member's
//!    inventory (`enemy.weapons`, play.rs `inventory_of`).
//!  - **The roster** (`Roster`): each map's slots, as its start made them and the menu changed
//!    them; the map editor's play (F5) makes its fresh squad from it (play_editor.rs `to_play`).
//!  - **The slot's gun** (#629, play_gun_choice.rs): in edit mode the editor's screen's Gun button
//!    opens the gun list for the slot picked (a row gives the slot that gun, "the type's own" takes
//!    it back); the slot keeps it in `Guns::squad`, as the roster keeps its type, and F5 and a
//!    campaign respawn dress the fresh squad with it. In play a slot's change dresses its new member.
//!
//! Test hooks: BF_TEST_SQUAD, BF_TEST_FULL_SQUAD (the test map's start: `start_roster`);
//! BF_TEST_SQUAD_MENU=<s> (T), BF_TEST_SQUAD_SLOT=<s>,<slot>,<type|empty>[;...] (the menu's
//! Enter or Delete on a type), BF_TEST_SQUAD_PRESET=<s>,<squad>[;...] (its Enter on a predefined
//! squad) and BF_TEST_SQUAD_PICK=<s>,<squad|type>[,<slot>] (the row and slot its keys pick),
//! timed as the tools' hooks (play_testtools.rs `read_hooks`). BF_TOOLS_LOG=1 prints the start
//! squad, the squads the menu lists and each change.

use super::*;
use super::gun_choice::{self, Guns, Holder};
use super::testtools::{fill_npc_list, npc_kind, title, Hook, NpcList, Panel, Script, Tools, MESSAGE_TIME};
use bf_viewer::bf::character_class;

/// Each squad slot's type (None: empty), by CHARACTERS index: the map's squad as its start made
/// it and the squad menu has changed it since (a map's: `begin_play` makes it with the squad). The
/// map editor's play makes its fresh squad from it (`apply`).
#[derive(Resource, Clone, Copy, Debug, Default)]
pub(super) struct Roster(pub(super) [Option<u32>; SQUAD]);

impl Roster {
    /// The slots of `player` and its `squad`'s members (not the NPCs).
    pub(super) fn of(player: &Player, squad: &Squad) -> Roster {
        let mut r = [None; SQUAD];
        for u in std::iter::once(player).chain(squad.0.iter().filter(|m| m.in_squad())) {
            if let Some(s) = r.get_mut(u.character) {
                *s = Some(u.kind);
            }
        }
        Roster(r)
    }
}

/// The squad menu's picks: the slot (a CHARACTERS index), the row of its list picked (a predefined
/// squad, `Presets`, or a type of the NPC menu's list, `NpcList`) and the first row of the window
/// the panel shows (`top`, a position in the list: the squads, then the types). A map's: reset as
/// each one starts.
#[derive(Resource, Default)]
struct Menu {
    slot: usize,
    /// the row picked: the first character type to start with, as the menu was before the squads
    /// (#339) were added to it. Enter on a squad puts four slots at once, so it's chosen on purpose
    pick: Row,
    top: usize,
}

/// How many rows of the list the panel shows at once, and how far Page Up / Down jump (the demo's
/// choice: the tools' panel has to end above the HUD's item box in every state, which `PANEL_LINES`
/// in the tests counts; the NPC and object menus show LIST_LINES, 9).
const ROWS: usize = 7;

/// The squad tool's gun button (#629): after the four slots' and "Empty it" (`SQUAD`), the button that opens
/// the gun list (play_gun_choice.rs).
const GUN_BUTTON: usize = SQUAD + 1;

/// A predefined squad (#339): the type each of the four slots holds and, for Reloaded's own six
/// (`OWN_SQUADS`), the guns each member carries. The campaign squad, the five squad deathmatch
/// squads of game-options, the four of deathmatch classes (#365, #394 and the V-Squad,
/// `character_class::SQUADS`) and the six of `OWN_SQUADS`, as `presets` makes them from the loaded data.
#[derive(Clone, Debug)]
pub(super) struct Preset {
    /// its name in the menu: the game's own for a squad deathmatch squad (game-options' `<squad
    /// name>`, a string of the string table: "Shrike Raiders"), the demo's for the campaign's; a
    /// class squad's is the string table's where the data has the name ("Kingman Posse"), else
    /// Reloaded's own ("Terrorist Cell", "Mutant Horde", "V-Squad")
    pub(super) name: String,
    /// where its types are defined (`CharacterType::place`: "common", "mp_common/sdm_shrike",
    /// "reloaded/kingman_posse" for a class squad's members)
    pub(super) place: String,
    /// its library as a hook may name it: the squad's game-options `library-name` ("sdm_shrike"),
    /// "common" for the campaign's, "terrorist_cell", "kingman_posse", "mutant_horde" and "v_squad" for
    /// the class squads
    pub(super) library: String,
    /// other names a hook may call it by, besides its name, its library and a word of its name:
    /// #365's hook words "kingman" and "monsters" and its old names, kept for the existing recipes,
    /// and the squad's own words ("cell", "posse", "v squad", "vsquad"); empty for the others
    pub(super) aliases: Vec<String>,
    /// the type each slot (a CHARACTERS index) holds, None for an empty one (every squad of the
    /// data has four members, one for each place)
    pub(super) slots: [Option<u32>; SQUAD],
    /// the guns the slot's member carries in place of its type's own, by slot (a CHARACTERS
    /// index): Reloaded's own six squads' loadouts (`OWN_SQUADS`); None for a member of its type's
    /// own guns (`Preset::guns_in`)
    pub(super) guns: [Option<&'static [u32]>; SQUAD],
}

/// The place in a predefined squad (`Preset::slots`) its leader takes: Tex's place, the last of
/// `CHARACTERS` (the campaign's leader, the top of the HUD's squad list). The NPC menu spawns a
/// squad at a click with its leader at the click and the other members at their places in the
/// formation round it (`place_in_formation`), in play and in the map editor.
pub(super) const LEADER_PLACE: usize = SQUAD - 1;

impl Preset {
    /// The members a click spawns from the NPC menu, in play and in the map editor (play_testtools.rs
    /// `npc_tool`), and its see-through copies show (play_npc_ghost.rs): each member's type with its
    /// place in the
    /// formation (`place_in_formation`), None for the leader in `LEADER_PLACE` (Tex's place, at the
    /// click), else the member's own slot (0-2): the other three behind it, as `squad_around` puts
    /// the squad's round its leader. Empty slots are left out.
    pub(super) fn members(&self) -> Vec<(u32, Option<usize>)> {
        self.slots.iter().enumerate().filter_map(|(c, k)| k.map(|k| (k, (c != LEADER_PLACE).then_some(c)))).collect()
    }

    /// The guns the member at `place` carries in place of its type's own, as `members` gives its
    /// place (None for the leader in `LEADER_PLACE`): its slot's loadout; None for the member's
    /// type's own guns (`enemy.weapons` left unset).
    pub(super) fn guns_in(&self, place: Option<usize>) -> Option<&'static [u32]> {
        self.guns.get(place.unwrap_or(LEADER_PLACE)).copied().flatten().filter(|g| !g.is_empty())
    }
}

/// The menu's predefined squads (`presets`), made once a map's data is in (`squad_menu`, or the
/// NPC menu's list, `play_testtools.rs` `npc_tool`) and again with each map.
#[derive(Resource, Default)]
pub(super) struct Presets(pub(super) Vec<Preset>);

/// The squad menu's text, shown by play_testtools.rs's panel (`show_panel`).
#[derive(Resource, Default)]
pub(super) struct SquadText(pub(super) String);

/// The squad menu's systems: its state anew with each map, and the menu (after `read_input`,
/// before control passes: `squad_control`).
pub fn plugin(app: &mut App) {
    app.init_resource::<Menu>().init_resource::<SquadText>().init_resource::<Roster>().init_resource::<Presets>()
        .add_systems(OnEnter(AppState::Playing), reset.after(setup).run_if(resource_exists::<super::testmap::TestMap>))
        .add_systems(Update, squad_menu.after(read_input).after(super::editor::open_tools).before(squad_control).run_if(super::testtools::active))
        .add_systems(Update, respawn.after(super::deathcam::death_cam).before(update_hud).run_if(super::testtools::active))
        .add_systems(Update, mirror_roster.run_if(in_state(AppState::Playing)));
}

/// How long (s) a lone death on the test map, or the whole squad's on a campaign mission of a test
/// session, lasts before the respawn (`respawn`): the
/// death camera's time to its hand-over (play_deathcam.rs DEATH_CAM_TIME, 4 s), so a death lasts
/// as long with or without a squad to hand over to. The demo's choice.
const RESPAWN_TIME: f32 = 4.0;

/// Dying alone in a test session respawns the player (#302; the product owner's rule for the test
/// map, not the game's, where a lone death ends the mission): once the controlled character is
/// dead with nobody to hand over to (no living squad member in the world, no hand-over under
/// way: the death camera's next member, play_deathcam.rs), RESPAWN_TIME later it comes back. The
/// dead character's own clock stops (`step_player` counts it), so meanwhile this counts the
/// hooks' clock on (`Player::sim_time`): the respawn and the hooks due during the wait and after it
/// keep time. Not for the map editor's stand-in (counted dead).
///  - On the test map (`testmap::on_test_floor`) it's the player alone, where it stood, a fresh
///    one of its type (`change` on its own slot: its body taken away, its view, the hooks' clock
///    and the squad's inventory kept; the guns, blood and memory chip it left stay).
///  - On a campaign mission a test session has loaded (the map editor on e05, `--test BF_MAP=e05`;
///    #615; the product owner's rule, the demo's own, not the game's: there the squad's death ends
///    the level, SQUAD KILLED, which play_mission.rs `frame` doesn't run in a test session) the
///    whole squad comes back as F5 makes a fresh squad (play_editor.rs `fresh_squad`: from the
///    level's squad spawns, dressed with their loadout and `<ai>`, at the level's start, the
///    roster's slots), not where it died (a squad that died in lava or after a fall would respawn
///    into it again). The dead bodies go, the reserve is stocked again and the death camera
///    starts anew, as F5's; the map editor's placements and NPCs aren't touched, nor are the level
///    characters that joined the squad (#265: the tutorial's marines, dead where they fell; the
///    one who died last doesn't give the new squad its leader: play_editor.rs `leave_world`), and F5 still
///    reaches edit mode (the dead player isn't the stand-in until then). A level a test session
///    has loaded that isn't a mission (a deathmatch map) keeps its own rules.
#[allow(clippy::too_many_arguments)]
fn respawn(mut commands: Commands, time: Res<Time>, mut player: ResMut<Player>, mut squad: ResMut<Squad>, mut hits: ResMut<AiHits>,
           (test, current, mode): (Option<Res<super::testmap::TestMap>>, Res<CurrentMap>, Res<Mode>), mut status: ResMut<UsePanel>,
           campaign: Res<super::flags::Campaign>, (spawns, roster, guns): (Option<Res<super::triggers::SquadSpawns>>, Res<Roster>, Res<Guns>),
           mut wait: Local<f32>) {
    let alone = player.dead && !player.stand_in && player.select.is_none()
        && !squad.0.iter().any(|m| !m.dead && !m.absent && m.in_squad() && m.loaded.is_some());
    let floor = super::testmap::on_test_floor(test.as_deref(), &current);
    let mission = test.is_some() && !floor && campaign.in_mission;
    if !alone || !(floor || mission) {
        *wait = 0.0;
        return;
    }
    let dt = frame_dt(&time);
    player.sim_time += dt;
    *wait += dt;
    if *wait < RESPAWN_TIME {
        return;
    }
    *wait = 0.0;
    let (c, kind, who) = (player.character, player.kind, unit_name(&player));
    if mission {
        // (the bodies of the dead squad and their slide puffs go; the NPCs and the joined members, #265, stay after the new
        // squad, and its leader is one of the squad's own, never the slot of a joined member who died last: `leave_world`)
        let leader = super::editor::leave_world(&mut commands, &mut player, &mut squad);
        let (p, mut members) = super::editor::fresh_squad(leader, None, mode.deathmatch, spawns.as_deref(), (Some(&*roster), Some(&*guns)), &player);
        let stay = std::mem::take(&mut squad.0);
        let (n, kept) = (members.0.len(), stay.len());
        let (gone, replaced) = super::editor::keep_after(&p, &mut members, stay);
        for e in gone {
            commands.entity(e).despawn();
        }
        *squad = members;
        *player = p;
        hits.0.clear();
        commands.insert_resource(super::ammo::Reserve::default());
        commands.insert_resource(super::deathcam::DeathCam::default());
        status.message = Some(("Respawned".into(), MESSAGE_TIME));
        if std::env::var("BF_TOOLS_LOG").is_ok() {
            println!("t {:.2}: {who} died with its squad: respawned after {RESPAWN_TIME} s at the level's start, {:.2}, its heading {:.0} deg (the whole squad: {n} members made fresh from the level's spawns, led by {}; {kept} NPCs and joined members kept, {replaced} of them replaced by the roster's slots)",
                     player.sim_time, player.position + Vec3::Y * GROUND, player.yaw.to_degrees(), unit_name(&player));
        }
        return;
    }
    let Ok(ch) = change(c, Some(kind), &mut player, &mut squad, mode.deathmatch) else { return };
    // (its slot's gun, if the editor gave one: #629)
    guns.dress(&mut player, &mut squad);
    for e in ch.gone {
        commands.entity(e).despawn();
    }
    if ch.moved {
        hits.0.clear();
    }
    status.message = Some(("Respawned".into(), MESSAGE_TIME));
    if std::env::var("BF_TOOLS_LOG").is_ok() {
        println!("t {:.2}: {who} died alone: respawned after {RESPAWN_TIME} s at {:.2}, its heading {:.0} deg", player.sim_time,
                 player.position + Vec3::Y * GROUND, player.yaw.to_degrees());
    }
}

/// Each squad slot's type as the map's roster has it, for the logs that know a squad member by its
/// slot alone (play.rs `who_name`: the combat log's shooter, a blast's or a cloud's thrower): 0
/// until a roster is made. Kept by `mirror_roster`.
static SLOT_KINDS: [std::sync::atomic::AtomicU32; SQUAD] = [const { std::sync::atomic::AtomicU32::new(0) }; SQUAD];

/// The type squad slot `c` holds on this map (`SLOT_KINDS`), if a roster says so.
pub(super) fn slot_kind(c: usize) -> Option<u32> {
    SLOT_KINDS.get(c).map(|k| k.load(std::sync::atomic::Ordering::Relaxed)).filter(|&k| k != 0)
}

/// A level character that joined the squad (play_triggers.rs `join_slot`, #265) takes slot `slot`:
/// the logs name it by its type (`slot_kind`) in place of the slot's own name. `mirror_roster`
/// writes the roster over it when the roster changes.
pub(super) fn note_slot_kind(slot: usize, kind: u32) {
    if let Some(k) = SLOT_KINDS.get(slot) {
        k.store(kind, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Keeps `SLOT_KINDS` to the map's roster as it changes (a map's start, the squad menu).
fn mirror_roster(roster: Res<Roster>) {
    if !roster.is_changed() {
        return;
    }
    for (slot, kind) in SLOT_KINDS.iter().zip(roster.0) {
        slot.store(kind.unwrap_or(0), std::sync::atomic::Ordering::Relaxed);
    }
}

/// A new map: the menu's picks anew (its slots are the map's: `begin_play` made its roster), and
/// the predefined squads to be made again from the data it loads.
fn reset(mut menu: ResMut<Menu>, mut text: ResMut<SquadText>, mut presets: ResMut<Presets>) {
    *menu = Menu::default();
    text.0.clear();
    presets.0.clear();
}

/// Seats a squad's members in the four places (#339): each member is `(its type, its type's
/// h_072ab4af)`, the HUD slot the game puts the character at on the radar (FUN_000c84e0 adds it to
/// the HUD's squad list at its type's +0x150: Tex 1 top, Flint 2 right, Brutus 3 bottom, Hawk 4
/// left; the d-pad and the Squad Command menu go by it too, play_squad_menu.rs `SLOT_ORDER`).
/// Every squad of the data has the four slots once each, so each member lands in the place its
/// type names. A member whose slot is out of 1-4 or already taken (not in the data: a guess) takes
/// the first place still free in the keys' order, after the others are seated.
fn seat(members: &[(u32, i64)]) -> [Option<u32>; SQUAD] {
    let mut places = [None; SQUAD];
    let mut over = vec![];
    for &(kind, slot) in members {
        match slot.checked_sub(1).and_then(|i| usize::try_from(i).ok()).and_then(|i| super::squad_menu::SLOT_ORDER.get(i)).copied() {
            Some(c) if places[c].is_none() => places[c] = Some(kind),
            _ => over.push(kind),
        }
    }
    for kind in over {
        if let Some(c) = (0..SQUAD).find(|&c| places[c].is_none()) {
            places[c] = Some(kind);
        }
    }
    places
}

/// The member of one of Reloaded's own six squads (`OWN_SQUADS`).
struct OwnMember {
    /// the character type as `Game::find_character_type` names it: the data's type where the
    /// request names a character the data has ("mctavish@mp_common/sdm_ferg", "feral
    /// meancast@e06"), a deathmatch class of `character_class::SQUADS` where it names a kind of
    /// soldier ("mp_subversive_marine", "mp_terrorist", "mp_red_hand")
    kind: &'static str,
    /// the guns it carries in place of its type's own, in the inventory's order (the
    /// `character_class` gun keys); None for its type's own guns (the Outcast Shaman's Feral
    /// Cutter and RVG50 Minigun)
    guns: Option<&'static [u32]>,
}

/// One of Reloaded's own six squads (the product owner's request of 2026-12-18).
struct OwnSquad {
    /// its name as the request gives it (Reloaded's own: the data has no such squads)
    name: &'static str,
    /// the name a hook may call it by, in the library's place (`Preset::library`)
    library: &'static str,
    /// other names a hook may call it by (`Preset::aliases`)
    aliases: &'static [&'static str],
    /// its four members in `OWN_PLACES`' order: Tex's place (the leader, the top of the radar,
    /// `LEADER_PLACE`), Flint's (the right), Brutus's (the bottom) and Hawk's (the left). The
    /// request's order was the first seating (a guess: the request lists the members without
    /// places); the McTavish Clan, the Feral Colonist Pack and the Feral Outcast Pack are
    /// reseated as the product owner asked (their bullets).
    members: [OwnMember; SQUAD],
}

/// The places `OwnSquad::members` are listed in: Tex's place (the leader, `LEADER_PLACE`), then
/// Flint's (the right), Brutus's (the bottom) and Hawk's (the left). The request's member order
/// was the first seating; the McTavish Clan, the Feral Colonist Pack and the Feral Outcast Pack
/// are reseated as the product owner asked (their bullets in `OWN_SQUADS`). In `Preset::slots`'
/// order (Brutus's, Flint's, Hawk's, Tex's) a squad is `[members[2], members[1], members[3],
/// members[0]]`.
const OWN_PLACES: [usize; SQUAD] = [LEADER_PLACE, 1, 0, 2];

/// Reloaded's own six squads (the product owner's request of 2026-12-18), by the request's member
/// order (`OwnSquad`): a guess, the request giving no places, its order of members is the HUD's
/// slots' order, its first the leader in Tex's place (the McTavish Clan and the Feral Colonist
/// Pack seated otherwise, and two guns changed, as the product owner asked after the first pass;
/// the Feral Outcast Pack's seating and one Feral Outcast's gun as they asked next: their
/// bullets). Where the request leaves a member's type or gun open, the data's own:
///  - **McTavish Clan**: McTavish (sdm_ferg's, 80 hp) with the Rail RVR; two Subversives, one
///    with the Jax-iR and one with the MK-ASLT; a Terrorist with the Confed LZR-23. The request's
///    Subversives and terrorists are the deathmatch classes `mp_subversive_marine` and
///    `mp_terrorist`; the Rail RVR is the gun m08_b's McTavish carries. Its seats, as the product
///    owner asked ("move the terrorist portrait to the right and move the subversive to the
///    left"): the Terrorist at Flint's place (the right), the Subversive with the Jax-iR at
///    Hawk's place (the left), the Subversive with the MK-ASLT at Brutus's place.
///  - **The Red Hand**: four Red Hands (`mp_red_hand`) with the Confed LZR-23, two MK-ASLTs and
///    the Saryl-45, in the request's order.
///  - **Ferguson Militias**: four Militias (sdm_ferg's, 80 hp) with the Confed LZR-23, two
///    MK-ASLTs and the Saryl-45 (the Bower 20 at first: the product owner asked for the Saryl-45
///    in its place, the Militia at Hawk's place, the left).
///  - **Ghent's Crew**: Gunthar Ghent (sdm_ferg's, 80 hp) with the MK-ASLT and three Terrorists
///    (`mp_terrorist`) with the MK-ASLT, the A10 Bioreactive and the Sweeper V. The request's
///    "(He can only carry cannons)" goes with the Sweeper V: it is a cannon (weapon-type 2,
///    `character_class::SWEEPER_V`), the only cannon in the request; the gun chosen is the one the
///    member holds (`play_gun_choice.rs`: a member's type limits aren't checked).
///  - **Feral Outcast Pack**: the Outcast Shaman (sdm_feral's, 70 hp) at Tex's place (the top, the
///    leader) with its type's own guns (the request gives it no gun: its Feral Cutter and RVG50
///    Minigun); a Feral Outcast (sdm_feral's, 75 hp) with the Bower 20 alone at Flint's place (the
///    right: the product owner's request, one Feral Cutter swapped for a Bower 20) and a Feral
///    Outcast with the Feral Cutter alone (no secondary) at Hawk's place (the left); the Feral
///    Meancast with the Sweeper V alone at Brutus's place (the bottom: e06's h_19d569c9, 37 hp).
///  - **Feral Colonist Pack**: Brutus with the Feral Cutter in his hand and the Bower 20 on his
///    back (the loadout's order: the first gun is the one the member holds, play.rs
///    `inventory_of`; the deathmatch sdm_bf Brutus, 75 hp, as the Feral Hunting Pack's and Brute
///    Force's own; the campaign Brutus is 105 hp); three Feral Colonists (sdm_feral's, 75 hp) with
///    the Feral Cutter alone. Its seats, as the product owner asked: Brutus at Brutus's place
///    (the bottom) and a Feral Colonist at Tex's place (the top, the leader), the other two
///    Colonists at Flint's and Hawk's places (the first pass had Brutus at Tex's place).
const OWN_SQUADS: [OwnSquad; 6] = [
    OwnSquad {
        name: "McTavish Clan", library: "mctavish_clan", aliases: &["mctavish"],
        members: [
            OwnMember { kind: "mctavish@mp_common/sdm_ferg", guns: Some(&[character_class::RAIL_RVR]) },
            OwnMember { kind: "mp_terrorist", guns: Some(&[character_class::CONFED_LZR_23]) },
            OwnMember { kind: "mp_subversive_marine", guns: Some(&[character_class::MK_ASLT]) },
            OwnMember { kind: "mp_subversive_marine", guns: Some(&[character_class::JAX_IR]) },
        ],
    },
    OwnSquad {
        name: "The Red Hand", library: "red_hand", aliases: &["red hand"],
        members: [
            OwnMember { kind: "mp_red_hand", guns: Some(&[character_class::CONFED_LZR_23]) },
            OwnMember { kind: "mp_red_hand", guns: Some(&[character_class::MK_ASLT]) },
            OwnMember { kind: "mp_red_hand", guns: Some(&[character_class::MK_ASLT]) },
            OwnMember { kind: "mp_red_hand", guns: Some(&[character_class::SARYL_45]) },
        ],
    },
    OwnSquad {
        name: "Ferguson Militias", library: "ferguson_militias", aliases: &[],
        members: [
            OwnMember { kind: "militia@mp_common/sdm_ferg", guns: Some(&[character_class::CONFED_LZR_23]) },
            OwnMember { kind: "militia@mp_common/sdm_ferg", guns: Some(&[character_class::MK_ASLT]) },
            OwnMember { kind: "militia@mp_common/sdm_ferg", guns: Some(&[character_class::MK_ASLT]) },
            OwnMember { kind: "militia@mp_common/sdm_ferg", guns: Some(&[character_class::SARYL_45]) },
        ],
    },
    OwnSquad {
        name: "Ghent's Crew", library: "ghents_crew", aliases: &["ghents crew", "ghent's crew"],
        members: [
            OwnMember { kind: "gunthar ghent@mp_common/sdm_ferg", guns: Some(&[character_class::MK_ASLT]) },
            OwnMember { kind: "mp_terrorist", guns: Some(&[character_class::MK_ASLT]) },
            OwnMember { kind: "mp_terrorist", guns: Some(&[character_class::A10_BIOREACTIVE]) },
            OwnMember { kind: "mp_terrorist", guns: Some(&[character_class::SWEEPER_V]) },
        ],
    },
    OwnSquad {
        name: "Feral Outcast Pack", library: "feral_outcast_pack", aliases: &["feral outcasts"],
        members: [
            OwnMember { kind: "outcast shaman@mp_common/sdm_feral", guns: None },
            OwnMember { kind: "feral outcast@mp_common/sdm_feral", guns: Some(&[character_class::BOWER_20]) },
            OwnMember { kind: "feral meancast@e06", guns: Some(&[character_class::SWEEPER_V]) },
            OwnMember { kind: "feral outcast@mp_common/sdm_feral", guns: Some(&[character_class::FERAL_CUTTER]) },
        ],
    },
    OwnSquad {
        name: "Feral Colonist Pack", library: "feral_colonist_pack", aliases: &["feral colonists"],
        members: [
            OwnMember { kind: "feral colonist@mp_common/sdm_feral", guns: Some(&[character_class::FERAL_CUTTER]) },
            OwnMember { kind: "feral colonist@mp_common/sdm_feral", guns: Some(&[character_class::FERAL_CUTTER]) },
            OwnMember { kind: "brutus@mp_common/sdm_bf", guns: Some(&[character_class::FERAL_CUTTER, character_class::BOWER_20]) },
            OwnMember { kind: "feral colonist@mp_common/sdm_feral", guns: Some(&[character_class::FERAL_CUTTER]) },
        ],
    },
];

/// The menu's predefined squads (#339), from the loaded data:
///  - the campaign squad: common's Brutus, Flint, Hawk and Tex, each in its own place (the demo's
///    name for it; the game has none);
///  - then game-options' squad deathmatch squads (`Game::option_squads`, the file's order), by the
///    game's names. Each member is a game-options character (`h_fed0689a`, e.g. `mp_tex`), and the
///    type it stands for is its `squad_type` (h_fa8c572a: the type of that name in the squad's
///    library, e.g. sdm_bf's Tex h_fa6ca831; the library a match loads, FUN_000d5f60, holds
///    exactly the squad's four). It sits in the place its type's h_072ab4af names (`seat`);
///  - then Reloaded's own squads of deathmatch classes (`character_class::SQUADS`, #365, #394: the
///    Terrorist Cell, the Kingman Posse, the Mutant Horde and the V-Squad), each member the type of its seat
///    (`Squad::type_key`: the class's own, or its seat in another squad's library), seated by
///    that type's HUD slot the same way;
///  - then Reloaded's own six (`OWN_SQUADS`, 2026-12-18), each member the type the request names,
///    seated in the request's order and with the guns the request gives it (`Preset::guns`).
///
/// A squad one of whose types isn't loaded with its model (the NPC menu's rule too), or whose
/// guns can't be held, is left out, with a line in the log.
fn presets(game: &Game) -> Vec<Preset> {
    let loaded = |k: u32| game.character_type(k).is_some_and(|t| game.has_model(t));
    let place = |k: u32| game.character_type(k).map_or_else(String::new, |t| t.place());
    let mut out = vec![Preset {
        name: "Campaign squad".into(),
        place: place(squad_type(0)),
        library: "common".into(),
        aliases: vec![],
        slots: std::array::from_fn(|c| Some(squad_type(c))),
        guns: [None; SQUAD],
    }];
    for s in &game.option_squads {
        let name = game.strings.get(&s.name).cloned().unwrap_or_else(|| format!("squad h_{:08x}", s.name));
        let kinds: Vec<Option<u32>> = s.members.iter()
            .map(|a| game.option_characters.iter().find(|c| c.archetype == *a).map(|c| c.squad_type).filter(|&k| loaded(k))).collect();
        if kinds.is_empty() || kinds.iter().any(Option::is_none) {
            println!("test map: squad {name} ({}): a member's type isn't loaded with its model: left out", s.library);
            continue;
        }
        let members: Vec<(u32, i64)> = kinds.into_iter().flatten().map(|k| (k, game.character_type(k).map_or(0, |t| t.footstep_type))).collect();
        out.push(Preset { name, place: place(members[0].0), library: s.library.clone(), aliases: vec![], slots: seat(&members), guns: [None; SQUAD] });
    }
    for s in character_class::SQUADS {
        // (the string table's name where the data has one, else the demo's)
        let name = s.name_id.and_then(|id| game.strings.get(&id).cloned()).unwrap_or_else(|| s.name.to_string());
        let kinds: Vec<Option<u32>> = s.members.iter().map(|m| Some(s.type_key(m)).filter(|&k| loaded(k))).collect();
        if kinds.iter().any(Option::is_none) {
            println!("test map: squad {name} ({}): a member's class isn't loaded with its model: left out", s.library);
            continue;
        }
        // (seated by each type's HUD slot, which is its seat's, as the real squads are)
        let members: Vec<(u32, i64)> = kinds.into_iter().flatten().map(|k| (k, game.character_type(k).map_or(0, |t| t.footstep_type))).collect();
        out.push(Preset {
            name, place: place(members[0].0), library: s.library.into(),
            aliases: s.aliases.iter().map(|a| a.to_string()).collect(), slots: seat(&members), guns: [None; SQUAD],
        });
    }
    for s in &OWN_SQUADS {
        let mut slots: [Option<u32>; SQUAD] = [None; SQUAD];
        let mut guns: [Option<&'static [u32]>; SQUAD] = [None; SQUAD];
        let mut why: Option<String> = None;
        for (m, &p) in s.members.iter().zip(&OWN_PLACES) {
            let Some(k) = game.find_character_type(m.kind).filter(|&k| loaded(k)) else {
                why = Some(format!("{} isn't loaded with its model", m.kind));
                break;
            };
            if let Some(bad) = m.guns.and_then(|list| list.iter().find(|&&g| super::gun_choice::gun_usable(game, g).is_err())) {
                why = Some(format!("its gun h_{bad:08x} can't be held"));
                break;
            }
            slots[p] = Some(k);
            guns[p] = m.guns.filter(|g| !g.is_empty());
        }
        if let Some(why) = why {
            println!("test map: squad {} ({}): {why}: left out", s.name, s.library);
            continue;
        }
        out.push(Preset {
            name: s.name.into(), place: place(slots[LEADER_PLACE].unwrap_or(0)), library: s.library.into(),
            aliases: s.aliases.iter().map(|a| a.to_string()).collect(), slots, guns,
        });
    }
    out
}

/// The guns a predefined squad gives its members, in words ("Rail RVR Jax-iR MK-ASLT Confed
/// LZR-23"), for the logs and the editor's lists' search words: Reloaded's own six's loadouts,
/// empty for a squad of its members' type's own guns.
pub(super) fn gun_words(p: &Preset, weapons: &HashMap<u32, WeaponDef>) -> String {
    p.guns.iter().flatten().flat_map(|g| g.iter()).map(|&g| gun_choice::gun_label(weapons, Some(g))).collect::<Vec<_>>().join(" ")
}

/// The predefined squad a hook names (#339): its number in the menu's list from 0, its name (any
/// case: "shrike raiders"), its library ("sdm_shrike", or "shrike" for short; "common" for the
/// campaign's; "kingman_posse"; "v_squad") or an alias ("kingman", "monsters": #365's words; "cell",
/// "posse", "v squad", "vsquad"; "mctavish", "red hand", "ghents crew", "feral outcasts", "feral
/// colonists": Reloaded's own six), else
/// the first whose name or an alias contains it ("campaign", "raiders", "horde", "monster").
fn preset_named(list: &[Preset], s: &str) -> Option<usize> {
    let s = s.trim().to_ascii_lowercase();
    if s.is_empty() {
        return None;
    }
    if let Ok(i) = s.parse::<usize>() {
        return (i < list.len()).then_some(i);
    }
    let short = |l: &str| l.to_ascii_lowercase().strip_prefix("sdm_").map(str::to_string);
    list.iter().position(|p| p.name.to_ascii_lowercase() == s || p.library.to_ascii_lowercase() == s || short(&p.library).is_some_and(|l| l == s)
                                || p.aliases.iter().any(|a| a.to_ascii_lowercase() == s))
        .or_else(|| list.iter().position(|p| p.name.to_ascii_lowercase().contains(&s) || p.aliases.iter().any(|a| a.to_ascii_lowercase().contains(&s))))
}

/// What a row of the menu's list is: a predefined squad (an index into `Presets`) or a character
/// type (an index into the NPC menu's list). The squads come first.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Row {
    Squad(usize),
    Type(usize),
}

impl Default for Row {
    /// The first character type: the row the menu opened on before the squads were added (#339),
    /// whatever number of squads the data gives.
    fn default() -> Row {
        Row::Type(0)
    }
}

/// The row at position `pick` of the list, with `squads` predefined squads before the types (the
/// NPC menu's list is this one too, in play and in the map editor: play_testtools.rs).
pub(super) fn row(pick: usize, squads: usize) -> Row {
    if pick < squads { Row::Squad(pick) } else { Row::Type(pick - squads) }
}

/// Where a row stands in the list (the inverse of `row`).
pub(super) fn position(r: Row, squads: usize) -> usize {
    match r {
        Row::Squad(i) => i,
        Row::Type(i) => squads + i,
    }
}

/// The row `d` rows on from `pick` in the list of `squads` predefined squads and `types`
/// character types (the squads first: `row`), round at either end; the same pick when the list is
/// empty. The squad menu's keys, and the NPC menu's in play, move their pick so.
pub(super) fn step_row(pick: Row, d: i32, squads: usize, types: usize) -> Row {
    let n = squads + types;
    if n == 0 {
        return pick;
    }
    let at = (position(pick, squads).min(n - 1) as i32 + d).rem_euclid(n as i32) as usize;
    row(at, squads)
}

/// The first row of the window (ROWS rows of a list of `rows`) that holds position `at`, moved as
/// little as it takes from where it was (`top`): the window stays put while the pick moves inside
/// it and scrolls a row at a time past its edges, so the menu opens on its first rows with the
/// squads in view and the first type picked at the bottom.
fn window_top(top: usize, at: usize, rows: usize) -> usize {
    top.max((at + 1).saturating_sub(ROWS)).min(at).min(rows.saturating_sub(ROWS))
}

/// What the menu is asked to do in a frame: put a type in a slot (None: empty it), fill all
/// four slots from a predefined squad (an index into `Presets`), or give a slot its guns (a
/// loaded map's squad loadout: `Hook::SquadGuns`, play_editor_maps.rs).
#[derive(Clone, Debug)]
enum Ask {
    Slot(usize, Option<u32>),
    Squad(usize),
    Guns(usize, Vec<u32>),
}

/// The character type a hook names (as BF_TEST_NPC names one: play_testtools.rs `npc_kind`), if
/// its model is loaded too (one without would have no body: `spawn_unit` can't make it; the NPC
/// menu lists only those).
fn named_type(game: &Game, s: &str) -> Option<u32> {
    npc_kind(game, s).filter(|&k| game.character_type(k).is_some_and(|t| game.has_model(t)))
}

/// The squad slot a hook names: 0-3, or brutus / flint / hawk / tex (its place, as BF_TEST_SELECT
/// and BF_TEST_HOSTILE name a squad member), or `me` (the controlled character's, `me`). Also
/// BF_TEST_ORDER's (play_orders.rs).
pub fn slot_named(s: &str, me: usize) -> Option<usize> {
    match s.trim().to_ascii_lowercase().as_str() {
        "me" => Some(me),
        n => n.parse::<usize>().ok().filter(|&i| i < SQUAD).or_else(|| CHARACTERS[..SQUAD].iter().position(|c| *c == n)),
    }
}

/// The test hooks that act on the squad's members (play.rs, play_skills.rs, play_sentry.rs), and
/// the two deaths whose recipes look at the hand-over after them (BF_TEST_DIE, play.rs; X's
/// BF_TEST_SUICIDE, play_testmap.rs): a recipe with one was written for the squad of four, before
/// #302, so with one set the test map starts with the four (`start_roster`) and the recipe runs
/// as it did, its members at the places they had. (`BF_TEST_SQUAD=none` with them: a lone death,
/// `respawn`.) BF_TEST_SQUAD_HP (play_heal.rs, #329) sets a member's hit points, so it's one too.
const SQUAD_HOOKS: [&str; 11] = ["BF_TEST_SELECT", "BF_TEST_KILL", "BF_TEST_TARGET", "BF_TEST_SQUAD_SKILL", "BF_TEST_HOSTILE", "BF_TEST_MINE_FRIEND",
                                 "BF_TEST_DIE", "BF_TEST_SUICIDE", "BF_TEST_ORDER", "BF_TEST_COMMAND", "BF_TEST_SQUAD_HP"];

/// The first of SQUAD_HOOKS that's set, if one is.
fn squad_hook() -> Option<&'static str> {
    SQUAD_HOOKS.into_iter().find(|k| std::env::var(k).is_ok())
}

/// The test map's start squad (#302): the player's character `leader` (BF_CHARACTER's, Tex by
/// default) in its own slot, and beside it
///  - BF_TEST_FULL_SQUAD=1: the other three, each in its own slot (the squad before #302);
///  - BF_TEST_SQUAD=<entry>[,<entry>...]: those, each a type as BF_TEST_NPC names one (a squad
///    name or 0-3, a display name, `name@archive`, a `<base name>`, `h_xxxxxxxx`): a squad
///    member's type in its own slot if that's free, any other in the first free one (in the keys'
///    order), or `<slot>:<type>` in that slot (as BF_TEST_SQUAD_SLOT names one: the leader's sets
///    its type); `none`: nobody;
///  - else with one of SQUAD_HOOKS set the other three too (`squad_hook`), else no one.
///
/// With why each slot is filled, for the log.
fn start_roster(game: &Game, leader: usize) -> (Roster, Vec<String>) {
    let mut r = [None; SQUAD];
    r[leader] = Some(squad_type(leader));
    let mut why = vec![format!("{} leads", CHARACTERS[leader])];
    let full = std::env::var("BF_TEST_FULL_SQUAD").is_ok_and(|v| v != "0");
    if full || (std::env::var("BF_TEST_SQUAD").is_err() && squad_hook().is_some()) {
        for (c, s) in r.iter_mut().enumerate() {
            *s = Some(squad_type(c));
        }
        why.push(format!("{}: the four", if full { "BF_TEST_FULL_SQUAD" } else { squad_hook().unwrap_or_default() }));
    } else if let Ok(list) = std::env::var("BF_TEST_SQUAD") {
        for entry in list.split(',').map(str::trim).filter(|e| !e.is_empty() && !e.eq_ignore_ascii_case("none")) {
            // (`<slot>:<type>`, when what's before the colon is a slot)
            let (slot, name) = match entry.split_once(':').and_then(|(s, n)| slot_named(s, leader).map(|c| (c, n))) {
                Some((c, n)) => (Some(c), n),
                None => (None, entry),
            };
            let Some(kind) = named_type(game, name) else {
                println!("test map: BF_TEST_SQUAD: no character type {name} with its model in the loaded data: skipped");
                continue;
            };
            let own = Some(squad_of(kind)).filter(|&c| c < SQUAD && r[c].is_none());
            match slot.or(own).or_else(|| (0..SQUAD).find(|&c| r[c].is_none())) {
                Some(c) => {
                    r[c] = Some(kind);
                    why.push(format!("BF_TEST_SQUAD {entry}: slot {c} {}", game.type_label(kind)));
                }
                None => println!("test map: BF_TEST_SQUAD: no free slot for {entry}: skipped"),
            }
        }
    }
    (Roster(r), why)
}

/// The test map's start (play.rs `begin_play`, with `player` and `squad` just made: no bodies
/// yet): its slots as `start_roster` has them, BF_TEST_TARGET's squadmate (the first member) then
/// put in the line of fire again, wherever the slots left it (play.rs `test_target`; with the
/// four, where it was).
pub(super) fn start(game: &Game, player: &mut Player, squad: &mut Squad, deathmatch: bool) {
    let (roster, why) = start_roster(game, player.character);
    apply(&roster, player, squad, deathmatch);
    if let Some(m) = squad.0.first_mut().filter(|m| m.in_squad()) {
        super::test_target(m);
    }
    if std::env::var("BF_TOOLS_LOG").is_ok() {
        let who: Vec<String> = roster.0.iter().enumerate().filter_map(|(c, k)| k.map(|k| format!("{c} {}", kind_name(k, game)))).collect();
        println!("test map: the squad at the start: {} ({})", who.join(", "), why.join("; "));
    }
}

/// Makes the squad `player` leads match `roster` (`change` for each slot that differs; one that
/// already holds its type is left as it was made, so the four give the start of before #302 to
/// the frame): one just made, with no bodies yet (the test map's start; the map editor's play,
/// play_editor.rs `to_play`). A slot a joined member holds (#265) is left alone: the roster is the
/// squad's own, and `change` would take the level character's body away unseen.
pub(super) fn apply(roster: &Roster, player: &mut Player, squad: &mut Squad, deathmatch: bool) {
    for (c, &kind) in roster.0.iter().enumerate() {
        if squad.0.iter().any(|m| m.joined && m.character == c) {
            continue;
        }
        let now = if c == player.character { Some(player.kind) } else { squad.0.iter().find(|m| m.character == c && m.in_squad()).map(|m| m.kind) };
        if now == kind || (c == player.character && kind.is_none()) {
            continue;
        }
        let _ = change(c, kind, player, squad, deathmatch);
    }
}

/// What a slot's change did: the entities to take out of the world (the character's body and its
/// slide puff, as the NPC tool's removal does) and whether members moved in `Squad` (the shots on
/// their way are counted by place in it: `AiHits`, `Player::pending_hits`).
struct Change {
    gone: Vec<Entity>,
    moved: bool,
}

/// A fresh character of type `kind` for squad slot `c` in `old`'s place: on the floor where it
/// stood, facing its way, with its clock (the hooks' when it's the controlled one; `change` puts a
/// member on the leader's), its side, its
/// test hook hold, the name the level's triggers know it by and whether it's in the world yet; the
/// controlled one keeps its view (the aim, and the follow camera's state, so the camera eases to
/// the new one's boom), the help panel, the test hooks' marks and the squad's shared inventory
/// (its grenades refilled to the start's as its body is made, as at a respawn: play_inventory.rs
/// `stock`). The rest starts afresh: full health, its type's guns, no power-ups; `spawn_player`
/// makes its body. One that fell past the edge of a map that ends at its ground comes back on the
/// ground inside it (#674), not in the void where it died, and so does one that fell into a hole in
/// the map editor's ground (#692), over it or deep under the ground round it, where its fall took it
/// under the rim (play_editor_edge.rs `out_of_void`, by where its feet were: its floor looked for
/// from there was the void's, 1000 m down, where it came back and stayed).
pub(super) fn fresh(c: usize, kind: u32, old: &Player, controlled: bool) -> Player {
    let mut p = Player::new(c);
    p.kind = kind;
    let died = old.position + Vec3::Y * (GROUND + old.height.max(0.0));
    let at = super::editor_edge::out_of_void(died, world::Body::Character).unwrap_or_else(|| {
        Vec3::new(old.position.x, floor_y(old.position.x, old.position.z, old.position.y + GROUND + STEP_UP, world::Body::Character), old.position.z)
    });
    let feet = at.y;
    p.position = Vec3::new(at.x, feet - GROUND, at.z);
    p.prev_xz = p.position.xz();
    p.fall_from = feet;
    p.yaw = old.yaw;
    p.cam_yaw = old.cam_yaw;
    p.cam_pitch = old.cam_pitch;
    p.sim_time = old.sim_time;
    p.team = old.team;
    p.test_hold = old.test_hold;
    p.trigger_name = old.trigger_name;
    p.absent = old.absent;
    p.held = old.held;
    p.surface = usize::MAX;
    if controlled {
        p.rig = old.rig.clone();
        p.show_help = old.show_help;
        (p.test_selected, p.test_scope_presses, p.test_medkit_used) = (old.test_selected, old.test_scope_presses, old.test_medkit_used);
        (p.grenades, p.medkits, p.medkit_kind, p.others, p.stocked, p.item) =
            (old.grenades.clone(), old.medkits, old.medkit_kind, old.others.clone(), old.stocked, old.item);
    }
    p
}

/// Squad slot `c` to type `kind` (None: emptied) in the squad `player` leads (see the module's
/// notes): the controlled character's slot changes its type in place (it can't be emptied); a
/// member's is replaced where it stands, or removed; an empty one gets a fresh member at its
/// formation place round the leader, after the squad's members and before the NPCs (`Squad`
/// keeps them first: the squad AI's formation places and the death camera's next member go by
/// that order). None in deathmatch (the map is played alone). What it did, or why not.
fn change(c: usize, kind: Option<u32>, player: &mut Player, squad: &mut Squad, deathmatch: bool) -> Result<Change, String> {
    let mut gone = vec![];
    let mut take = |u: &mut Player| {
        if let Some(l) = u.loaded.take() {
            gone.push(l.root);
        }
        if let Some(e) = u.slide_fx.take() {
            gone.push(e);
        }
    };
    if c == player.character {
        let Some(kind) = kind else { return Err("Your own slot can't be emptied: give it a type".into()) };
        let p = fresh(c, kind, player, true);
        take(player);
        *player = p;
        return Ok(Change { gone, moved: false });
    }
    let at = squad.0.iter().position(|m| m.character == c && m.in_squad());
    match (at, kind) {
        (Some(i), Some(kind)) => {
            let mut m = fresh(c, kind, &squad.0[i], false);
            // (on the leader's clock: a dead member's stopped at its death)
            m.sim_time = player.sim_time;
            take(&mut squad.0[i]);
            squad.0[i] = m;
            Ok(Change { gone, moved: false })
        }
        (Some(i), None) => {
            take(&mut squad.0[i]);
            squad.0.remove(i);
            Ok(Change { gone, moved: true })
        }
        (None, Some(_)) if deathmatch => Err("No squad here: the map is played alone".into()),
        (None, Some(kind)) => {
            let place = squad.0.iter().position(|m| !m.in_squad()).unwrap_or(squad.0.len());
            let mut m = Player::new(c);
            m.kind = kind;
            // (round the leader's feet, facing its way, its floor looked for 1.5 m above them)
            let feet = player.position + Vec3::Y * GROUND;
            super::place_in_formation(&mut m, Some((feet + Vec3::Y * 0.5, player.yaw)), place);
            m.yaw = player.yaw;
            m.cam_yaw = player.yaw;
            m.sim_time = player.sim_time;
            squad.0.insert(place, m);
            Ok(Change { gone, moved: place + 1 < squad.0.len() })
        }
        (None, None) => Ok(Change { gone, moved: false }),
    }
}

/// A type's name in the menu: the NPC menu's label (with where it's defined and its HP), else
/// its name.
fn label(kind: u32, types: &[(String, u32)], game: &Game) -> String {
    types.iter().find(|t| t.1 == kind).map_or_else(|| kind_name(kind, game), |t| t.0.clone())
}

/// A type's short name for a message or a squad's list of members: a squad type's capitalised
/// ("Tex"), any other's display name ("Hunter Lord"), without where it's defined or its HP.
pub(super) fn short_name(kind: u32, game: &Game) -> String {
    match squad_of(kind) {
        OTHER => game.type_label(kind),
        c => title(CHARACTERS[c]),
    }
}

/// Makes the predefined squads once a map's data is in (`presets`); with BF_TOOLS_LOG it lists
/// them, each with who holds which place, and for a squad of deathmatch classes (#394) each
/// class's values and where each came from (`Class::report`: real, rule or guess).
pub(super) fn fill_presets(list: &mut Presets, game: &Game) {
    if !list.0.is_empty() {
        return;
    }
    list.0 = presets(game);
    if std::env::var("BF_TOOLS_LOG").is_ok() {
        println!("squad menu: {} predefined squads", list.0.len());
        for p in &list.0 {
            let who: Vec<String> = p.slots.iter().enumerate().map(|(c, k)| match k {
                Some(k) => {
                    let guns = p.guns[c].filter(|g| !g.is_empty())
                        .map_or_else(String::new, |g| format!(" [{}]", g.iter().map(|&w| gun_choice::gun_label(&game.weapons, Some(w))).collect::<Vec<_>>().join(", ")));
                    format!("{c} {} h_{k:08x}{guns}", kind_name(*k, game))
                }
                None => format!("{c} empty"),
            }).collect();
            println!("  {} ({}): {}", p.name, p.place, who.join(", "));
            for &k in p.slots.iter().flatten() {
                let (Some(t), Some((squad, seat))) = (game.character_type(k).filter(|t| t.is_class()), character_class::member_of(k)) else { continue };
                println!("    class {} h_{k:08x} \"{}\" (from {}):", squad.type_name(seat), game.type_label(k), seat.class.base);
                for line in seat.class.report(t, Some(seat)) {
                    println!("    {line}");
                }
            }
        }
    }
}

/// The squad menu (T) and its hooks (see the module's notes), and its text. In play a change is
/// made at once (the bodies replaced go, the shots on their way are dropped when members move in
/// `Squad`), the roster with it; in edit mode the roster alone. A message says what changed or
/// why not; BF_TOOLS_LOG prints it. A press of V by a character with no skill says so (a type of
/// its own). A predefined squad (a hook, Enter or a click on one of its rows) is its four slots
/// put one after the other through the same steps as a single slot (#339), the message and the
/// log then saying the squad. In edit mode its list, pick and slots are the editor's screen's too
/// (play_editor_screen.rs `ToolLists`): a row clicked there is taken as Enter takes it (the type
/// into the slot, or the squad into all four), a slot's button picks the slot, the last empties
/// it; a click in the world does nothing (the product owner's choice, #520).
#[allow(clippy::too_many_arguments)]
fn squad_menu(mut commands: Commands, keys: Res<ButtonInput<KeyCode>>, scroll: Res<AccumulatedMouseScroll>, mut tools: ResMut<Tools>,
              script: Res<Script>, mut player: ResMut<Player>, mut squad: ResMut<Squad>, mut roster: ResMut<Roster>, mut menu: ResMut<Menu>,
              (mut hits, mut status, mode, mut seam): (ResMut<AiHits>, ResMut<UsePanel>, Res<Mode>, ResMut<super::editor_screen::ToolLists>),
              game: Res<GameData>, mut npcs: ResMut<NpcList>, mut presets: ResMut<Presets>, mut text: ResMut<SquadText>, mut guns: ResMut<Guns>) {
    fill_npc_list(&mut npcs, &game.0);
    fill_presets(&mut presets, &game.0);
    let (types, squads) = (&npcs.0, &presets.0);
    let log = std::env::var("BF_TOOLS_LOG").is_ok();
    let me = player.character;
    let mut asks: Vec<Ask> = vec![];
    for hook in &script.now {
        match hook {
            Hook::SquadMenu => tools.panel = if tools.panel == Panel::Squad { Panel::None } else { Panel::Squad },
            Hook::SquadSlot { slot, kind } => {
                let Some(c) = slot_named(slot, me) else {
                    println!("test tools: no squad slot {slot}");
                    continue;
                };
                match kind.as_deref().map(|k| (k, named_type(&game.0, k))) {
                    None => asks.push(Ask::Slot(c, None)),
                    Some((_, Some(kind))) => asks.push(Ask::Slot(c, Some(kind))),
                    Some((k, None)) => {
                        println!("test tools: no character type {k} with its model in the loaded data");
                        status.message = Some((format!("No character type {k}"), MESSAGE_TIME));
                    }
                }
            }
            Hook::SquadPreset(name) => match preset_named(squads, name) {
                Some(i) => asks.push(Ask::Squad(i)),
                None => {
                    println!("test tools: no predefined squad {name} (they are: {})", squads.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", "));
                    status.message = Some((format!("No predefined squad {name}"), MESSAGE_TIME));
                }
            },
            Hook::SquadGuns { slot, weapons } => {
                let Some(c) = slot_named(slot, me) else {
                    println!("test tools: no squad slot {slot}");
                    continue;
                };
                asks.push(Ask::Guns(c, weapons.clone()));
            }
            Hook::SquadPick { row, slot } => {
                // (a squad first, else a type)
                let at = preset_named(squads, row).map(Row::Squad)
                    .or_else(|| named_type(&game.0, row).and_then(|k| types.iter().position(|t| t.1 == k)).map(Row::Type));
                match at {
                    Some(at) => {
                        tools.panel = Panel::Squad;
                        menu.pick = at;
                    }
                    None => println!("test tools: no squad or character type {row} in the squad menu's list"),
                }
                if let Some(c) = slot.as_deref().and_then(|s| slot_named(s, me)) {
                    menu.slot = c;
                }
            }
            _ => {}
        }
    }
    let open = tools.panel == Panel::Squad;
    let rows = squads.len() + types.len();
    // the editor's screen's requests: a row is the pick, and a click on it takes it as Enter does; a
    // slot's button picks the slot, the next empties it as Delete does, the last opens the gun list
    // (#629); with the list open its rows and its Back are the requests, a row chosen the slot's gun
    let gun_list = guns.open == Some(Panel::Squad);
    let (want, press) = if gun_list {
        if let Some(g) = gun_choice::choose(&mut seam, Panel::Squad, &mut guns, keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter)) {
            guns.give(Holder::Slot(menu.slot), g);
        }
        (None, None)
    } else {
        seam.of(Panel::Squad).take()
    };
    if let Some(ask) = want.filter(|a| a.row() < rows) {
        menu.pick = row(ask.row(), squads.len());
        if matches!(ask, super::editor_screen::Ask::Click(_)) {
            asks.push(match menu.pick {
                Row::Squad(i) => Ask::Squad(i),
                Row::Type(i) => Ask::Slot(menu.slot, Some(types[i].1)),
            });
        }
    }
    match press {
        Some(k) if k < SQUAD => menu.slot = k,
        Some(SQUAD) => asks.push(Ask::Slot(menu.slot, None)),
        Some(GUN_BUTTON) => {
            let now = guns.slot_gun(menu.slot);
            guns.open(Panel::Squad, now);
        }
        _ => {}
    }
    if open && rows > 0 {
        // (with the gun list open Up, Down, Enter, the arrows, the wheel and Delete are the list's or
        // nobody's: they'd act on the squad list behind it)
        let step = |k: KeyCode| (!gun_list && keys.just_pressed(k)) as i32;
        let wheel = if gun_list { 0 } else if scroll.delta.y < 0.0 { 1 } else if scroll.delta.y > 0.0 { -1 } else { 0 };
        let d = step(KeyCode::ArrowDown) - step(KeyCode::ArrowUp) + wheel + ROWS as i32 * (step(KeyCode::PageDown) - step(KeyCode::PageUp));
        menu.pick = step_row(menu.pick, d, squads.len(), types.len());
        menu.slot = (menu.slot as i32 + step(KeyCode::ArrowRight) - step(KeyCode::ArrowLeft)).rem_euclid(SQUAD as i32) as usize;
        // (in edit mode a click in the world takes nothing: the rows are clicked on the editor's screen)
        if (!gun_list && (keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter))) || (tools.click && !tools.edit) {
            asks.push(match menu.pick {
                Row::Squad(i) => Ask::Squad(i),
                Row::Type(i) => Ask::Slot(menu.slot, Some(types[i].1)),
            });
        }
        // (Delete empties the slot picked, whatever row is; not with the gun list open: it would empty the
        // slot the list is choosing a gun for)
        if !gun_list && keys.just_pressed(KeyCode::Delete) {
            asks.push(Ask::Slot(menu.slot, None));
        }
    }
    // (the window follows the pick, whichever of the keys and the hooks moved it)
    if rows > 0 {
        menu.top = window_top(menu.top, position(menu.pick, squads.len()).min(rows - 1), rows);
    }
    // each slot to change: the slot, its type (None: empty), and the predefined squad it's part of;
    // and each slot's loadout to set after its type (a loaded map's squad: `Ask::Guns`)
    let mut puts: Vec<(usize, Option<u32>, Option<usize>)> = vec![];
    let mut loadouts: Vec<(usize, Vec<u32>)> = vec![];
    for ask in asks {
        match ask {
            Ask::Slot(c, kind) => puts.push((c, kind, None)),
            Ask::Squad(i) => puts.extend((0..SQUAD).map(|c| (c, squads[i].slots[c], Some(i)))),
            // (the map's types go in first: a slot's change takes the loadout it had away)
            Ask::Guns(c, weapons) => loadouts.push((c, weapons)),
        }
    }
    // each predefined squad put: its index, how many slots took, why the others didn't (the first
    // reason), and what you are if your slot did
    let mut told: Vec<(usize, usize, Option<String>, Option<String>)> = vec![];
    for (c, kind, via) in puts {
        if let Some(i) = via.filter(|&i| !told.iter().any(|t| t.0 == i)) {
            told.push((i, 0, None, None));
            if log {
                let p = &squads[i];
                println!("t {:.2}: squad {} ({}) in all four slots", player.sim_time, p.name, p.place);
            }
        }
        let place = format!("slot {} ({}'s place)", c + 1, title(CHARACTERS[c]));
        let was = roster.0[c].map_or("empty".to_string(), |k| label(k, types, &game.0));
        let now = kind.map_or("empty".to_string(), |k| label(k, types, &game.0));
        // edit mode: the squad is out of the world, the roster is what the next play makes (with
        // play's refusals: the leader's slot not emptied, no member on a map played alone)
        let done = if tools.edit {
            if c == player.character && kind.is_none() {
                Err("The leader's slot can't be emptied: give it a type".to_string())
            } else if c != player.character && kind.is_some() && mode.deathmatch {
                Err("No squad here: the map is played alone".to_string())
            } else {
                Ok(())
            }
        } else {
            change(c, kind, &mut player, &mut squad, mode.deathmatch).map(|ch| {
                for e in ch.gone {
                    commands.entity(e).despawn();
                }
                if ch.moved {
                    hits.0.clear();
                    player.pending_hits.clear();
                }
            })
        };
        match done {
            Ok(()) => {
                roster.0[c] = kind;
                // (the slot's loadout: a predefined squad's own, with no single gun of the editor's
                // over it; a type put or a slot emptied is its type's own guns again: #629)
                match (via, kind) {
                    (Some(i), Some(_)) => {
                        guns.squad_guns[c] = squads[i].guns[c].map_or_else(Vec::new, |g| g.to_vec());
                        guns.squad[c] = None;
                    }
                    _ => guns.squad_guns[c].clear(),
                }
                // (a new body in play holds its slot's guns, the editor's gun or the squad's loadout: #629)
                if !tools.edit && kind.is_some() {
                    guns.dress(&mut player, &mut squad);
                }
                let you = kind.filter(|_| c == player.character && !tools.edit);
                let what = match kind {
                    Some(_) if you.is_some() => format!("You're {now} now"),
                    Some(_) => format!("Slot {}: {now}", c + 1),
                    None => format!("Slot {} emptied", c + 1),
                };
                match via.and_then(|i| told.iter_mut().find(|t| t.0 == i)) {
                    // (a predefined squad says itself once it's all put, below)
                    Some(t) => {
                        t.1 += 1;
                        if let Some(k) = you {
                            t.3 = Some(short_name(k, &game.0));
                        }
                    }
                    None => status.message = Some((if tools.edit { format!("{what} (when play starts)") } else { what }, MESSAGE_TIME)),
                }
                if log {
                    let kind = kind.map_or(String::new(), |k| format!(" (h_{k:08x})"));
                    // (where its feet are, in play)
                    let at = std::iter::once(&*player).chain(squad.0.iter()).find(|u| u.character == c && u.in_squad() && !tools.edit)
                        .map_or(String::new(), |u| format!(" at {:.2}", u.position + Vec3::Y * GROUND));
                    println!("t {:.2}: squad {place}: {now}{kind}{at}, was {was}{}", player.sim_time, if tools.edit { " (the roster, for play)" } else { "" });
                }
            }
            Err(why) => {
                match via.and_then(|i| told.iter_mut().find(|t| t.0 == i)) {
                    Some(t) => {
                        t.2.get_or_insert(why.clone());
                    }
                    None => status.message = Some((why.clone(), MESSAGE_TIME)),
                }
                if log {
                    println!("t {:.2}: squad {place}: {now} refused: {why}", player.sim_time);
                }
            }
        }
    }
    // a loaded map's squad loadouts (play_editor_maps.rs): set after the slots' types, kept for F5
    // in edit mode and put on a member's body in play as the editor's gun is
    for (c, weapons) in loadouts {
        guns.squad_guns[c] = weapons;
        if !tools.edit {
            guns.dress(&mut player, &mut squad);
        }
    }
    // a predefined squad put: what it did, in one message (the last one asked, if several)
    for (i, took, why, you) in told {
        let name = &squads[i].name;
        let mut what = format!("Squad: {name}");
        // (a map played alone's reason as "played alone": the message is long enough, and the panel says the rest)
        let notes: Vec<String> = [you.map(|y| format!("you're {y} now")),
                                  why.map(|w| format!("{} not put: {}", SQUAD - took, w.strip_prefix("No squad here: the map is ").unwrap_or(&w)))]
            .into_iter().flatten().collect();
        if !notes.is_empty() {
            what += &format!(" ({})", notes.join("; "));
        }
        if tools.edit {
            what += " (when play starts)";
        }
        if log {
            println!("t {:.2}: squad {name}: {took} of {SQUAD} slots put{}", player.sim_time, if tools.edit { " (the roster, for play)" } else { "" });
        }
        status.message = Some((what, MESSAGE_TIME));
    }
    // (V with no skill: a type of its own has none, the menu's doing)
    if keys.just_pressed(KeyCode::KeyV) && player.skill.data.is_none() && !player.dead && !player.stand_in {
        status.message = Some((format!("{} has no special skill", display_name(&player, &game.0)), MESSAGE_TIME));
    }
    // the editor's screen: the squad's types, the predefined squads (their members to search by),
    // the other types under where they're defined; the pick; a button a slot, the slot picked lit
    if tools.edit && open && guns.open == Some(Panel::Squad) {
        let who = roster.0[menu.slot].map_or("(empty)".to_string(), |k| short_name(k, &game.0));
        let now = gun_choice::gun_label(&game.0.weapons, guns.slot_gun(menu.slot));
        gun_choice::show(&mut seam, Panel::Squad, &guns, format!("slot {} ({}'s place): {who}\ngun: {now}\na row gives the slot that gun", menu.slot + 1,
                                                                 title(CHARACTERS[menu.slot])));
    } else if tools.edit && open {
        let tool = seam.of(Panel::Squad);
        tool.rows_of("squad", rows, || squads.iter().map(|p| {
            let members: Vec<String> = p.slots.iter().flatten().map(|&k| short_name(k, &game.0)).collect();
            super::editor_screen::ListRow { label: p.name.clone(), category: "predefined squads".into(), detail: String::new(),
                                            keys: format!("{} {} {} {} {}", p.place, p.library, p.aliases.join(" "), members.join(" "), gun_words(p, &game.0.weapons)),
                                            thumb: super::thumbs::Thumb::Icon(super::thumbs::Icon::Squad) }
        }).chain(super::testtools::type_rows(&game.0, types)).collect());
        tool.pick = (rows > 0).then(|| position(menu.pick, squads.len()).min(rows - 1));
        let button = |text: String, on: bool| super::editor_screen::ToolButton { text, on };
        let gun = guns.slot_gun(menu.slot);
        let gun_now = gun_choice::gun_label(&game.0.weapons, gun);
        let buttons = (0..SQUAD).map(|c| button(format!("{} {}", c + 1, title(CHARACTERS[c])), c == menu.slot))
            .chain([button("Empty it (Delete)".into(), false), button(format!("Gun: {gun_now}"), gun.is_some())]).collect();
        let who = roster.0[menu.slot].map_or("(empty)".to_string(), |k| short_name(k, &game.0));
        let lead = if menu.slot == player.character { ", leads at F5" } else { "" };
        tool.show(buttons, format!("slot {} ({}'s place): {who}{lead}\ngun: {gun_now}\na row: into the slot (a squad: all four)", menu.slot + 1,
                                   title(CHARACTERS[menu.slot])));
    }
    let label_of = |k: u32| label(k, types, &game.0);
    let short_of = |k: u32| short_name(k, &game.0);
    let s = if open {
        panel_text(&menu, types, squads, &roster, &player, &squad, (&label_of, &short_of), tools.edit, mode.deathmatch)
    } else {
        String::new()
    };
    if text.0 != s {
        text.0 = s;
    }
}

/// A predefined squad's row in the menu's list: its name and where its types are defined.
fn squad_label(p: &Preset) -> String {
    format!("{} ({})", p.name, p.place)
}

/// Who a predefined squad puts in each place, two places a line in the order of the slot rows
/// ("Brutus: Brutus   Flint: Flint"): the panel's lines for a squad picked, in the squad menu
/// (`panel_text`) and the NPC menu in play (play_testtools.rs `npc_panel_text`). `short` names a
/// type (`short_name`); `you` is the controlled character's place and the tag after its name
/// ("leads" in the map editor, "you" in play), None for no tag. An empty place reads "(empty)".
pub(super) fn member_lines(p: &Preset, short: &dyn Fn(u32) -> String, you: Option<(usize, &str)>) -> [String; 2] {
    [[0, 1], [2, 3]].map(|pair| pair.iter().map(|&c| {
        let who = p.slots[c].map_or("(empty)".to_string(), short);
        let tag = match you {
            Some((place, tag)) if place == c => format!(" ({tag})"),
            _ => String::new(),
        };
        format!("{}: {who}{tag}", title(CHARACTERS[c]))
    }).collect::<Vec<_>>().join("   "))
}

/// The squad menu's panel: the four slots (the one picked marked), who holds each (dead, or the
/// controlled character's), what a type of its own lacks, a window of ROWS rows of the list (the
/// predefined squads, then the types, a heading each) and, for the row picked, the keys or, for a
/// squad, who it would put in each place. `names` are the type's long label (with where it's
/// defined and its HP: a slot's and the types' rows) and short name (a squad's members).
///
/// It has to end above the HUD's item box (see `PANEL_LINES` in the tests) in every state, the
/// worst being four slots of long names with a squad picked: so the type-of-its-own note is a
/// line, a squad's members take two lines (two places a line), and the list shows ROWS rows.
#[allow(clippy::too_many_arguments)]
fn panel_text(menu: &Menu, types: &[(String, u32)], squads: &[Preset], roster: &Roster, player: &Player, squad: &Squad,
              names: (&dyn Fn(u32) -> String, &dyn Fn(u32) -> String), edit: bool, deathmatch: bool) -> String {
    let (label_of, short_of) = names;
    let mut s = String::from("SQUAD   (T / Esc: close)\nslot (Left / Right):\n");
    let mut own = false;
    for c in 0..SQUAD {
        let mark = if c == menu.slot { ">" } else { " " };
        let who = match roster.0[c] {
            None => "(empty)".to_string(),
            Some(k) => {
                own |= squad_of(k) == OTHER;
                let dead = !edit && std::iter::once(player).chain(squad.0.iter()).any(|u| u.character == c && u.in_squad() && u.dead);
                let you = if c == player.character { if edit { "   (leads at F5)" } else { "   (you)" } } else { "" };
                format!("{}{}{you}", label_of(k), if dead { "   DEAD" } else { "" })
            }
        };
        s += &format!("{mark} {}  {}'s place: {who}\n", c + 1, title(CHARACTERS[c]));
    }
    if own {
        s += "  (a type of its own: its type's skill, if the demo has it, and voice)\n";
    }
    if deathmatch {
        s += "  (played alone here: only your slot changes)\n";
    }
    s += "squad or type (Up / Down, wheel, Page Up / Down):\n";
    let n = squads.len() + types.len();
    let (at, first) = (position(menu.pick, squads.len()), menu.top.min(n.saturating_sub(ROWS)));
    let mut group = "";
    for i in first..(first + ROWS).min(n) {
        let (heading, label) = match row(i, squads.len()) {
            Row::Squad(k) => ("predefined squads", squad_label(&squads[k])),
            Row::Type(k) => ("character types", types[k].0.clone()),
        };
        if heading != group {
            group = heading;
            s += &format!("  [{heading}]\n");
        }
        s += &format!("  {} {label}\n", if i == at { ">" } else { " " });
    }
    let slot = menu.slot + 1;
    match menu.pick {
        Row::Squad(k) => {
            let p = &squads[k];
            s += &format!("click / Enter: {} in all four slots:\n", p.name);
            // who goes in each place, two a line in the order of the slot rows
            for line in member_lines(p, short_of, Some((player.character, if edit { "leads" } else { "you" }))) {
                s += &format!("  {line}\n");
            }
        }
        Row::Type(k) => {
            s += &format!("    ({} of {} character types)\n", k + 1, types.len());
            s += &if menu.slot == player.character {
                format!("click / Enter: {} it (slot {slot})", if edit { "the leader becomes" } else { "you become" })
            } else {
                format!("click / Enter: put it in slot {slot}   Delete: empty slot {slot}")
            };
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A type of none of the squad's four (m09_a's Shrike Soldier's key).
    const SHRIKE: u32 = 0xFCEC_1024;

    /// Tex leading at (0, 8) facing -z, with the squad `members` (slots) at the flat floor's
    /// formation, then an NPC Brutus.
    fn squad(members: &[usize]) -> (Player, Squad) {
        let mut tex = Player::new(3);
        tex.position = Vec3::new(0.0, 0.0, 8.0);
        tex.sim_time = 4.0;
        let mut list: Vec<Player> = members.iter().enumerate().map(|(i, &c)| {
            let mut m = Player::new(c);
            m.position = Vec3::new(i as f32, 0.0, 0.0);
            m
        }).collect();
        let mut npc = Player::new(0);
        npc.npc = Some(super::super::testtools::Npc { id: 1, fight: false, face: 0.0, follow: false });
        list.push(npc);
        (tex, Squad(list))
    }

    #[test]
    fn slots_by_name_number_or_me() {
        assert_eq!(slot_named("0", 3), Some(0));
        assert_eq!(slot_named("Hawk", 3), Some(2));
        assert_eq!(slot_named("me", 1), Some(1));
        assert_eq!(slot_named("4", 3), None);
        assert_eq!(slot_named("shrike", 3), None);
    }

    #[test]
    fn the_roster_is_the_squads_slots_not_its_npcs() {
        let (tex, squad) = squad(&[1]);
        let r = Roster::of(&tex, &squad);
        assert_eq!(r.0, [None, Some(squad_type(1)), None, Some(squad_type(3))]);
    }

    #[test]
    fn the_controlled_slot_changes_type_in_place_and_cant_be_emptied() {
        let (mut tex, mut squad) = squad(&[]);
        tex.grenades = vec![3, 4];
        assert!(change(3, None, &mut tex, &mut squad, false).is_err());
        let ch = change(3, Some(SHRIKE), &mut tex, &mut squad, false).expect("changed");
        assert!(!ch.moved);
        assert_eq!((tex.character, tex.kind), (3, SHRIKE));
        assert!(tex.own_type());
        // (where it stood, on the clock it had, with the squad's grenades)
        assert_eq!((tex.position.x, tex.position.z, tex.sim_time), (0.0, 8.0, 4.0));
        assert_eq!(tex.grenades, vec![3, 4]);
    }

    #[test]
    fn a_member_is_replaced_where_it_stands_or_removed() {
        let (mut tex, mut squad) = squad(&[0, 2]);
        let ch = change(2, Some(SHRIKE), &mut tex, &mut squad, false).expect("replaced");
        assert!(!ch.moved);
        let m = &squad.0[1];
        assert_eq!((m.character, m.kind, m.position.x, m.sim_time), (2, SHRIKE, 1.0, 4.0));
        assert!(m.in_squad());
        let ch = change(0, None, &mut tex, &mut squad, false).expect("emptied");
        assert!(ch.moved);
        assert_eq!(squad.0.len(), 2);
        assert_eq!(squad.0[0].character, 2);
        assert!(squad.0[1].npc.is_some());
    }

    /// A predefined squad of made-up types, for the name tests.
    fn preset(name: &str, library: &str) -> Preset {
        Preset { name: name.into(), place: format!("mp_common/{library}"), library: library.into(), aliases: vec![], slots: [Some(1), Some(2), Some(3), Some(4)], guns: [None; SQUAD] }
    }

    #[test]
    fn a_squads_members_sit_in_the_places_their_hud_slots_name() {
        // sdm_bf in game-options' order (Tex, Brutus, Hawk, Flint: h_072ab4af 1, 3, 4, 2): Brutus's
        // place (bottom, slot 3) is the second member's, Tex's (top, slot 1) the first's
        assert_eq!(seat(&[(10, 1), (11, 3), (12, 4), (13, 2)]), [Some(11), Some(13), Some(12), Some(10)]);
        // sdm_seers (hound 4, priest 2, follower 3, shadoon 1): the order of the list doesn't matter
        assert_eq!(seat(&[(20, 4), (21, 2), (22, 3), (23, 1)]), [Some(22), Some(21), Some(20), Some(23)]);
        // a squad of the data's four has the four slots once each: every place filled
        assert!(seat(&[(1, 1), (2, 2), (3, 3), (4, 4)]).iter().all(Option::is_some));
    }

    #[test]
    fn a_member_with_no_slot_of_its_own_takes_the_first_free_place() {
        // slot 1 twice, 0 (no slot) and 7: the first takes Tex's place, the others the free ones
        // in the keys' order (Brutus's, Flint's, Hawk's)
        assert_eq!(seat(&[(10, 1), (11, 1), (12, 0), (13, 7)]), [Some(11), Some(12), Some(13), Some(10)]);
        // fewer than four leaves the rest empty
        assert_eq!(seat(&[(10, 2)]), [None, Some(10), None, None]);
    }

    #[test]
    fn a_hook_names_a_squad_by_number_name_library_or_a_word() {
        let list = [preset("Campaign squad", "common"), preset("Brute Force", "sdm_bf"), preset("Shrike Raiders", "sdm_shrike")];
        assert_eq!(preset_named(&list, "2"), Some(2));
        assert_eq!(preset_named(&list, "3"), None);
        assert_eq!(preset_named(&list, "shrike raiders"), Some(2));
        assert_eq!(preset_named(&list, " SDM_BF "), Some(1));
        assert_eq!(preset_named(&list, "shrike"), Some(2));
        assert_eq!(preset_named(&list, "common"), Some(0));
        assert_eq!(preset_named(&list, "campaign"), Some(0));
        assert_eq!(preset_named(&list, "raiders"), Some(2));
        assert_eq!(preset_named(&list, "seers"), None);
        // (nothing named is no squad, not the first)
        assert_eq!(preset_named(&list, " "), None);
    }

    /// The class squads as `presets` makes them, with the made-up members of `preset`.
    fn class_presets() -> Vec<Preset> {
        let mut list = vec![preset("Campaign squad", "common")];
        for s in character_class::SQUADS {
            let mut p = preset(s.name, s.library);
            p.aliases = s.aliases.iter().map(|a| a.to_string()).collect();
            list.push(p);
        }
        list
    }

    #[test]
    fn a_hook_names_the_class_squads_by_name_library_alias_or_a_word() {
        // (#394: the Terrorist Cell, the Kingman Posse and the Mutant Horde, rows 1, 2 and 3 here, and the
        // V-Squad row 4; #365's hook words "kingman" and "monsters" and its names "Kingman's squad" and
        // "Monsters" still find the Cell and the Horde, "kingman" the Cell and not the Posse)
        let list = class_presets();
        for (hook, row) in [("Terrorist Cell", 1), ("terrorist_cell", 1), ("terrorist cell", 1), ("cell", 1), ("kingman", 1), ("Kingman's squad", 1), ("KINGMAN'S", 1),
                            ("Kingman Posse", 2), ("kingman posse", 2), ("kingman_posse", 2), ("posse", 2),
                            ("Mutant Horde", 3), ("mutant_horde", 3), ("monsters", 3), ("Monsters", 3), ("monster", 3), ("horde", 3), ("mutant", 3),
                            ("V-Squad", 4), ("v-squad", 4), ("v_squad", 4), ("v squad", 4), ("vsquad", 4), ("VSQUAD", 4),
                            ("1", 1), ("2", 2), ("3", 3), ("4", 4)] {
            assert_eq!(preset_named(&list, hook), Some(row), "{hook}");
        }
        assert_eq!(preset_named(&list, "mutants"), None);
        assert_eq!(preset_named(&list, "5"), None);
    }

    /// Reloaded's own six squads (2026-12-18) follow the class squads, rows 10 to 15 of the menu's
    /// list, and a hook may name each by its name, its library or an alias (any case), or a word of
    /// its name; number 16 is none.
    #[test]
    fn a_hook_names_the_own_six_squads_by_name_library_alias_or_a_word() {
        let mut list = class_presets();
        for s in &OWN_SQUADS {
            let mut p = preset(s.name, s.library);
            p.aliases = s.aliases.iter().map(|a| a.to_string()).collect();
            list.push(p);
        }
        assert_eq!(OWN_SQUADS.map(|s| s.name), ["McTavish Clan", "The Red Hand", "Ferguson Militias", "Ghent's Crew", "Feral Outcast Pack", "Feral Colonist Pack"]);
        assert_eq!(OWN_SQUADS.map(|s| s.library), ["mctavish_clan", "red_hand", "ferguson_militias", "ghents_crew", "feral_outcast_pack", "feral_colonist_pack"]);
        for (hook, row) in [("McTavish Clan", 5), ("mctavish clan", 5), ("mctavish_clan", 5), ("mctavish", 5), ("McTavish", 5),
                            ("The Red Hand", 6), ("red hand", 6), ("red_hand", 6), ("red", 6),
                            ("Ferguson Militias", 7), ("ferguson_militias", 7), ("militias", 7), ("militia", 7),
                            ("Ghent's Crew", 8), ("ghents crew", 8), ("ghent's crew", 8), ("ghents_crew", 8), ("ghent", 8), ("GHENTS", 8),
                            ("Feral Outcast Pack", 9), ("feral_outcast_pack", 9), ("feral outcasts", 9), ("outcast", 9), ("feral", 9),
                            ("Feral Colonist Pack", 10), ("feral_colonist_pack", 10), ("feral colonists", 10), ("colonist", 10), ("colonists", 10),
                            ("6", 6), ("10", 10)] {
            assert_eq!(preset_named(&list, hook), Some(row), "{hook}");
        }
        assert_eq!(preset_named(&list, "11"), None);
    }

    /// The six own squads' members sit at `OWN_PLACES`: Tex's place (the leader, `LEADER_PLACE`),
    /// then Flint's (1), Brutus's (0) and Hawk's (2). The request's order was the first seating;
    /// the McTavish Clan (the Terrorist at Flint's, the Subversive with the Jax-iR at Hawk's), the
    /// Feral Colonist Pack (Brutus at Brutus's, a Feral Colonist at Tex's) and the Feral Outcast
    /// Pack (the Feral Meancast at Brutus's, the Outcast Shaman at Tex's, the Feral Outcasts at
    /// Flint's and Hawk's) are reseated as the product owner asked.
    #[test]
    fn the_own_six_squads_seat_their_members_by_their_places() {
        let placed = |s: &OwnSquad| {
            let mut slots = [None; SQUAD];
            for (m, &p) in s.members.iter().zip(&OWN_PLACES) {
                slots[p] = Some(m.kind);
            }
            slots
        };
        assert_eq!(OWN_PLACES, [LEADER_PLACE, 1, 0, 2]);
        // (by place: Brutus's, Flint's, Hawk's, Tex's)
        assert_eq!(placed(&OWN_SQUADS[0]), [Some("mp_subversive_marine"), Some("mp_terrorist"), Some("mp_subversive_marine"), Some("mctavish@mp_common/sdm_ferg")]);
        assert_eq!(placed(&OWN_SQUADS[1]), [Some("mp_red_hand"); 4]);
        assert_eq!(placed(&OWN_SQUADS[2]), [Some("militia@mp_common/sdm_ferg"); 4]);
        assert_eq!(placed(&OWN_SQUADS[3]), [Some("mp_terrorist"), Some("mp_terrorist"), Some("mp_terrorist"), Some("gunthar ghent@mp_common/sdm_ferg")]);
        assert_eq!(placed(&OWN_SQUADS[4]), [Some("feral meancast@e06"), Some("feral outcast@mp_common/sdm_feral"), Some("feral outcast@mp_common/sdm_feral"), Some("outcast shaman@mp_common/sdm_feral")]);
        assert_eq!(placed(&OWN_SQUADS[5]), [Some("brutus@mp_common/sdm_bf"), Some("feral colonist@mp_common/sdm_feral"), Some("feral colonist@mp_common/sdm_feral"), Some("feral colonist@mp_common/sdm_feral")]);
        // (the guns, by place; the Outcast Shaman and its party's Shaman alone keep their type's own)
        let guns = |s: &OwnSquad| {
            let mut out: [Option<&[u32]>; SQUAD] = [None; SQUAD];
            for (m, &p) in s.members.iter().zip(&OWN_PLACES) {
                out[p] = m.guns;
            }
            out
        };
        use character_class::{A10_BIOREACTIVE, BOWER_20, CONFED_LZR_23, FERAL_CUTTER, JAX_IR, MK_ASLT, RAIL_RVR, SARYL_45, SWEEPER_V};
        assert_eq!(guns(&OWN_SQUADS[0]), [Some(&[MK_ASLT][..]), Some(&[CONFED_LZR_23][..]), Some(&[JAX_IR][..]), Some(&[RAIL_RVR][..])]);
        assert_eq!(guns(&OWN_SQUADS[1]), [Some(&[MK_ASLT][..]), Some(&[MK_ASLT][..]), Some(&[SARYL_45][..]), Some(&[CONFED_LZR_23][..])]);
        assert_eq!(guns(&OWN_SQUADS[2]), [Some(&[MK_ASLT][..]), Some(&[MK_ASLT][..]), Some(&[SARYL_45][..]), Some(&[CONFED_LZR_23][..])]);
        assert_eq!(guns(&OWN_SQUADS[3]), [Some(&[A10_BIOREACTIVE][..]), Some(&[MK_ASLT][..]), Some(&[SWEEPER_V][..]), Some(&[MK_ASLT][..])]);
        assert_eq!(guns(&OWN_SQUADS[4]), [Some(&[SWEEPER_V][..]), Some(&[BOWER_20][..]), Some(&[FERAL_CUTTER][..]), None]);
        assert_eq!(guns(&OWN_SQUADS[5]), [Some(&[FERAL_CUTTER, BOWER_20][..]), Some(&[FERAL_CUTTER][..]), Some(&[FERAL_CUTTER][..]), Some(&[FERAL_CUTTER][..])]);
    }

    /// A squad's guns follow its members' places: `guns_in` gives the guns of the member at a place
    /// `members` names (None for the leader in Tex's place), and none for a member of its type's own.
    #[test]
    fn a_squads_guns_go_with_its_members_places() {
        static LOADOUTS: [Option<&[u32]>; SQUAD] = [Some(&[1, 2]), Some(&[3]), None, Some(&[4])];
        let p = Preset { guns: LOADOUTS, ..preset("Test", "common") };
        assert_eq!(p.members(), [(1, Some(0)), (2, Some(1)), (3, Some(2)), (4, None)]);
        assert_eq!(p.guns_in(None), Some(&[4][..]), "the leader, in Tex's place");
        assert_eq!(p.guns_in(Some(0)), Some(&[1, 2][..]));
        assert_eq!(p.guns_in(Some(1)), Some(&[3][..]));
        assert_eq!(p.guns_in(Some(2)), None, "Hawk's place: its type's own");
        assert_eq!(p.guns_in(Some(3)), Some(&[4][..]));
    }

    #[test]
    fn the_class_squads_are_seated_by_their_seats_the_boss_at_the_top() {
        // a squad member's place is its type's HUD slot (`footstep_type`, the seat's slot): by place, in the
        // keys' order (Brutus's, Flint's, Hawk's, Tex's), whose slots are 3, 2, 4, 1
        let by_place = |s: &character_class::Squad| {
            let members: Vec<(u32, i64)> = s.members.iter().map(|m| (s.type_key(m), m.slot)).collect();
            assert!(seat(&members).iter().all(Option::is_some), "{}", s.name);
            seat(&members).map(|k| {
                let k = k.expect("a member");
                character_class::member_of(k).map(|(squad, m)| squad.type_name(m))
            })
        };
        let named = |names: [&str; 4]| names.map(|n| Some(n.to_string()));
        // the Terrorist Cell and the Mutant Horde: their classes' own types, the Cell's Kingman at Tex's place
        assert_eq!(by_place(&character_class::TERRORIST_CELL), named(["mp_red_hand", "mp_terrorist", "mp_subversive_marine", "mp_edward_kingman"]));
        assert_eq!(by_place(&character_class::MUTANT_HORDE), named(["mp_mutant_ugly", "mp_supermutant", "mp_mutant_filthy", "mp_mutant_molotov"]));
        // the Kingman Posse, the group picture's: Kingman at the top (Tex's place), the Supermutant at the right (Flint's),
        // the haired Ugly Mutant at the bottom (Brutus's, #667), the Subversive at the left (Hawk's), each its type in the Posse's library
        assert_eq!(by_place(&character_class::KINGMAN_POSSE),
                   named(["mp_mutant_ugly@kingman_posse", "mp_supermutant@kingman_posse", "mp_subversive_marine@kingman_posse", "mp_edward_kingman@kingman_posse"]));
        // the V-Squad: the three campaign marines at their own slots (Gonzales 2, Stout 3, Cogburn 4), the
        // Ferguson Platoon's Confed Marine at Tex's place (1)
        assert_eq!(by_place(&character_class::V_SQUAD), named(["mp_corporal_stout", "mp_sgt_gonzales", "mp_private_cogburn", "mp_vsquad_marine"]));
        // the hit points are the owner's (2026-11-07), by seat top, right, bottom, left (#400 moved the troopers):
        // 95 / 50 / 55 / 70, 95 / 95 / 75 / 70 (#667 seated the Ugly Mutant, 70 with the Filthy), (#401 moved the Horde's boss to the right) 55 / 95 / 75 / 70 and the V-Squad's 80 / 90 / 90 / 90
        let hp = |s: &character_class::Squad| s.members.iter().map(|m| m.class.hitpoints).collect::<Vec<_>>();
        assert_eq!(hp(&character_class::TERRORIST_CELL), vec![95.0, 50.0, 55.0, 70.0]);
        assert_eq!(hp(&character_class::KINGMAN_POSSE), vec![95.0, 95.0, 75.0, 70.0]);
        assert_eq!(hp(&character_class::MUTANT_HORDE), vec![55.0, 95.0, 75.0, 70.0]);
        assert_eq!(hp(&character_class::V_SQUAD), vec![80.0, 90.0, 90.0, 90.0]);
        // the squad menu's rows after the real squads, the Posse's name the string table's (h_0f3ad7a9)
        assert_eq!(character_class::SQUADS.map(|s| (s.name, s.name_id)), [("Terrorist Cell", None), ("Kingman Posse", Some(0x0F3A_D7A9)), ("Mutant Horde", None), ("V-Squad", None)]);
    }

    #[test]
    fn the_list_has_the_squads_before_the_types() {
        assert_eq!(row(0, 6), Row::Squad(0));
        assert_eq!(row(5, 6), Row::Squad(5));
        assert_eq!(row(6, 6), Row::Type(0));
        assert_eq!(row(7, 0), Row::Type(7));
    }

    #[test]
    fn a_squads_members_take_their_places_round_the_leader() {
        // the member in Tex's place (3) at the click (None), the other three at their slots' places;
        // an empty slot is left out
        let full = Preset { slots: [Some(10), Some(11), Some(12), Some(13)], ..preset("Campaign squad", "common") };
        assert_eq!(full.members(), [(10, Some(0)), (11, Some(1)), (12, Some(2)), (13, None)]);
        let part = Preset { slots: [None, Some(20), None, Some(21)], ..preset("Part", "common") };
        assert_eq!(part.members(), [(20, Some(1)), (21, None)]);
    }

    #[test]
    fn a_squad_put_slot_by_slot_fills_the_four_places_round_the_leader() {
        // Tex alone (slot 3) takes a squad of four others: the leader changes in place, the other
        // three appear in the keys' order at the formation places, before the NPC
        let (mut tex, mut squad) = squad(&[]);
        let kinds = [0xA000_0001, 0xA000_0002, 0xA000_0003, SHRIKE];
        for (c, kind) in kinds.into_iter().enumerate() {
            change(c, Some(kind), &mut tex, &mut squad, false).expect("put");
        }
        assert_eq!((tex.character, tex.kind, tex.position.x, tex.position.z), (3, SHRIKE, 0.0, 8.0));
        assert_eq!(squad.0.iter().map(|m| (m.character, m.kind, m.npc.is_some())).collect::<Vec<_>>(),
                   vec![(0, 0xA000_0001, false), (1, 0xA000_0002, false), (2, 0xA000_0003, false), (0, squad_type(0), true)]);
        assert_eq!(Roster::of(&tex, &squad).0, kinds.map(Some));
        // (in deathmatch the three are refused and the leader's change stands)
        let (mut tex, mut squad) = squad_alone();
        assert!(change(0, Some(kinds[0]), &mut tex, &mut squad, true).is_err());
        assert!(change(3, Some(kinds[3]), &mut tex, &mut squad, true).is_ok());
        assert_eq!(squad.0.iter().filter(|m| m.in_squad()).count(), 0);
    }

    /// Tex alone, no NPC.
    fn squad_alone() -> (Player, Squad) {
        (Player::new(3), Squad(vec![]))
    }

    #[test]
    fn an_empty_slot_gets_a_member_before_the_npcs() {
        let (mut tex, mut squad) = squad(&[1]);
        let ch = change(0, Some(SHRIKE), &mut tex, &mut squad, false).expect("filled");
        // (the NPC after it moved down a place)
        assert!(ch.moved);
        assert_eq!(squad.0.iter().map(|m| (m.character, m.npc.is_some())).collect::<Vec<_>>(), vec![(1, false), (0, false), (0, true)]);
        let m = &squad.0[1];
        assert_eq!((m.kind, m.sim_time), (SHRIKE, 4.0));
        // (at its formation place round Tex: FORMATION[1] at half spacing, ahead of him)
        assert!((m.position.x - 1.75).abs() < 1e-4 && (m.position.z - 4.0).abs() < 1e-4, "{:?}", m.position);
        // (none in deathmatch, and an empty slot emptied changes nothing)
        assert!(change(2, Some(SHRIKE), &mut tex, &mut squad, true).is_err());
        assert!(!change(2, None, &mut tex, &mut squad, false).expect("nothing").moved);
    }

    #[test]
    fn a_roster_makes_a_fresh_squad_match_it() {
        let (mut tex, mut squad) = squad(&[0, 1, 2]);
        apply(&Roster([None, Some(SHRIKE), Some(squad_type(2)), Some(squad_type(1))]), &mut tex, &mut squad, false);
        assert_eq!(tex.kind, squad_type(1));
        assert_eq!(squad.0.iter().filter(|m| m.in_squad()).map(|m| (m.character, m.kind)).collect::<Vec<_>>(),
                   vec![(1, SHRIKE), (2, squad_type(2))]);
    }

    #[test]
    fn the_menu_opens_on_the_first_type_with_the_squads_in_view() {
        // (the row it opened on before the squads were added, so Enter straight after T changes
        // one slot, not four: whatever number of squads the data gives)
        let m = Menu::default();
        assert_eq!(m.pick, Row::Type(0));
        for squads in [0, 1, 6] {
            assert_eq!(row(position(m.pick, squads), squads), Row::Type(0));
        }
        assert_eq!(position(m.pick, 6), 6);
        // (and its window starts at the top of the list: the six squads and that type at its foot)
        assert_eq!(window_top(m.top, position(m.pick, 6), 6 + 128), 0);
        assert_eq!(position(Row::Squad(3), 6), 3);
    }

    #[test]
    fn the_window_scrolls_a_row_at_a_time_past_its_edges() {
        let rows = 6 + 128;
        // inside it stays where it was, past an edge it moves just far enough
        assert_eq!(window_top(0, ROWS - 1, rows), 0);
        assert_eq!(window_top(0, ROWS, rows), 1);
        assert_eq!(window_top(3, 5, rows), 3);
        assert_eq!(window_top(3, 3 + ROWS - 1, rows), 3);
        assert_eq!(window_top(3, 3 + ROWS, rows), 4);
        assert_eq!(window_top(3, 2, rows), 2);
        // wrapping round either end, and a list shorter than the window
        assert_eq!(window_top(0, rows - 1, rows), rows - ROWS);
        assert_eq!(window_top(rows - ROWS, 0, rows), 0);
        assert_eq!(window_top(5, 2, 4), 0);
    }

    /// How many lines the panel may take once wrapped. It starts 18% down the window (130 px of 720,
    /// play_testtools.rs `spawn_panel`) with 8 px of padding, its 13-point lines are 15.6 px (31
    /// lines made it end at y 630 in the tester's capture), and it has to end above the HUD's item
    /// box, whose top is at y 565 of 720 at 1280 x 720 (about 555 with a margin): 26 lines.
    const PANEL_LINES: usize = 26;

    /// How many characters of a line fit before the panel wraps it: at most 36% of the window's
    /// width (461 px at 1280) less 8 px of padding each side, at the font's advance; the captures'
    /// longest first line before a wrap, "> 1  Brutus's place: Shrike Soldier (mp_common/sdm_shrike,",
    /// holds 58.
    const PANEL_COLUMNS: usize = 58;

    /// The lines `text` takes in the panel: a greedy word wrap at PANEL_COLUMNS (the panel breaks
    /// lines at spaces).
    fn wrapped_lines(text: &str) -> usize {
        text.trim_end().split('\n').map(|line| {
            let (mut rows, mut width) = (1, 0);
            for (i, word) in line.split(' ').enumerate() {
                let (len, gap) = (word.chars().count(), usize::from(i > 0));
                if width > 0 && width + gap + len > PANEL_COLUMNS {
                    rows += 1;
                    width = len;
                } else {
                    width += gap + len;
                }
            }
            rows
        }).sum()
    }

    /// The six predefined squads as the data gives them (testtools/the-squad.md "The predefined
    /// squads"): the name, the library and the four places' members with their hit points, in the
    /// order of the slots (Brutus's, Flint's, Hawk's, Tex's).
    const DATA: [(&str, &str, [(&str, u32); 4]); 6] = [
        ("Campaign squad", "common", [("Brutus", 75), ("Flint", 55), ("Hawk", 50), ("Tex", 70)]),
        ("Brute Force", "sdm_bf", [("Brutus", 75), ("Flint", 55), ("Hawk", 50), ("Tex", 70)]),
        ("Feral Hunting Pack", "sdm_feral", [("Feral Shaman", 70), ("Feral Outcast", 75), ("Outcast Shaman", 70), ("Feral Colonist", 75)]),
        ("Shrike Raiders", "sdm_shrike", [("Shrike Soldier", 50), ("Shrike Heavy", 55), ("Shrike Hound", 45), ("Hunter Lord", 80)]),
        ("Seer Coven", "sdm_seers", [("Seer Follower", 75), ("Seer Priest", 85), ("Fire Hound", 45), ("Shadoon", 95)]),
        ("Ferguson Platoon", "sdm_ferg", [("Confed Marine", 80), ("McTavish", 80), ("Gunthar Ghent", 80), ("Militia", 80)]),
    ];

    /// The type of squad `s`'s member at place `c`, made up (none is one of the campaign four, so the
    /// panel's note about a type of its own shows: the longer case).
    fn kind_of(s: usize, c: usize) -> u32 {
        0xB000_0000 | (s as u32) << 4 | c as u32
    }

    /// A made-up type's NPC menu label ("Shrike Soldier (mp_common/sdm_shrike, 50 hp)") and short name.
    fn long_label(k: u32) -> String {
        let (s, c) = (((k >> 4) & 0xF) as usize, (k & 0xF) as usize);
        format!("{} (mp_common/{}, {} hp)", DATA[s].2[c].0, DATA[s].1, DATA[s].2[c].1)
    }

    fn short_label(k: u32) -> String {
        DATA[((k >> 4) & 0xF) as usize].2[(k & 0xF) as usize].0.to_string()
    }

    #[test]
    fn the_panel_ends_above_the_item_box_in_every_state() {
        let squads: Vec<Preset> = DATA.iter().enumerate().map(|(s, d)| Preset {
            name: d.0.into(), place: format!("mp_common/{}", d.1), library: d.1.into(), aliases: vec![], slots: std::array::from_fn(|c| Some(kind_of(s, c))),
            guns: [None; SQUAD],
        }).collect();
        // the types: the four of the squad, then 124 of the longest labels (the menu lists 128 on the test map)
        let types: Vec<(String, u32)> = (0..128).map(|i| (long_label(kind_of(2 + i % 4, i % 4)) + if i % 3 == 0 { " h_0571d345" } else { "" }, 0xC000_0000 + i as u32)).collect();
        let (mut worst, mut states) = (0, 0);
        for edit in [false, true] {
            for held in 0..squads.len() {
                // every squad's four in the slots, any of the four the player's, any slot picked
                for me in 0..SQUAD {
                    for dead in [false, true] {
                        let mut player = Player::new(me);
                        player.dead = dead;
                        let roster = Roster(squads[held].slots);
                        let others = Squad(vec![]);
                        let picks = (0..squads.len()).map(Row::Squad).chain([Row::Type(0), Row::Type(5), Row::Type(127)]);
                        for pick in picks {
                            for slot in [0, me] {
                                let menu = Menu { slot, pick, top: window_top(0, position(pick, squads.len()), squads.len() + types.len()) };
                                let text = panel_text(&menu, &types, &squads, &roster, &player, &others, (&long_label, &short_label), edit, false);
                                let lines = wrapped_lines(&text);
                                assert!(lines <= PANEL_LINES, "{lines} lines (edit {edit}, {} held, you {me}, {pick:?}):\n{text}", squads[held].name);
                                (worst, states) = (worst.max(lines), states + 1);
                            }
                        }
                    }
                }
            }
        }
        // (a map played alone: the roster is the player's slot alone)
        let alone = Roster([None, None, None, Some(kind_of(2, 3))]);
        for pick in (0..squads.len()).map(Row::Squad) {
            let menu = Menu { slot: 3, pick, top: 0 };
            let text = panel_text(&menu, &types, &squads, &alone, &Player::new(3), &Squad(vec![]), (&long_label, &short_label), false, true);
            assert!(wrapped_lines(&text) <= PANEL_LINES, "{text}");
        }
        // (the fixture reaches long panels: its long names wrap the slot rows)
        println!("the worst of {states} states takes {worst} of {PANEL_LINES} lines");
        assert!(worst >= 20, "the worst of {states} states takes {worst} lines: the fixture isn't the worst case");
    }

    /// The list's step (`step_row`: the squad menu's keys and the NPC menu's in play): from the
    /// first type Up goes to the last squad and Down to the next type, round at either end; the
    /// same pick when the list is empty.
    #[test]
    fn a_step_moves_the_pick_through_the_squads_and_the_types() {
        assert_eq!(step_row(Row::Type(0), -1, 6, 3), Row::Squad(5));
        assert_eq!(step_row(Row::Type(0), 1, 6, 3), Row::Type(1));
        assert_eq!(step_row(Row::Squad(5), 1, 6, 3), Row::Type(0));
        assert_eq!(step_row(Row::Type(2), 1, 6, 3), Row::Squad(0));
        assert_eq!(step_row(Row::Squad(1), 0, 6, 3), Row::Squad(1));
        assert_eq!(step_row(Row::Squad(0), 6, 6, 3), Row::Type(0));
        assert_eq!(step_row(Row::Squad(0), 8, 6, 3), Row::Type(2));
        assert_eq!(step_row(Row::Type(0), 1, 0, 0), Row::Type(0));
    }
}
