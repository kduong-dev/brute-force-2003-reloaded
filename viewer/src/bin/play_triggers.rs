//! The level's triggers, run (#220, the tutorial's step 1 of #28; viewer/docs/triggers/README.md).
//! Every trigger the level file places (bf/triggers.rs: 500 in the tutorial) lives here as the
//! game keeps it in its object, and acts as default.xbe's trigger code does. Written from the
//! code (the addresses are in the comments and in viewer/docs/code-map/README.md); nothing is
//! fitted.
//!
//! Events. An event is {signal, the sender's iD, a subject object, data} (the game's 0x14-byte
//! event, vtable 0x3a3fb4). A trigger sends one to its targets (h_e91cf6a8) only while it's
//! enabled and alive (FUN_001ff0a0); an object sends one to the triggers listening to it (those
//! that list it in h_0b6b92ba: FUN_001fe3d0). A trigger answers with its entries (FUN_001feb60):
//! those whose signal and match-id are the event's and whose use count is under their limit,
//! in order. An entry that acts counts a use (FUN_001feac0); a trigger whose entry is spent
//! with h_170a9b80, or any of whose entries acts with h_137926ff, sends DISABLED and disables
//! itself. Enabling a trigger zeroes its entries' counts (0x1fefc0). After any event but
//! FIRST_UPDATE, h_f657f799 kills a trigger and h_1eec0e75 disables it, once (FUN_001ff000).
//!
//! The base's actions (every class, FUN_001ff0f0): ENABLE / DISABLE / TOGGLE_ENABLE (ENABLED to
//! the targets: the DISABLED a DISABLE sends is lost, as the trigger is off by then) and
//! USER_SIG1-8 (USER_SIGNAL1-8 to the targets). FIRST_UPDATE: each enabled trigger's first
//! update sends it to the trigger itself, once (FUN_001fe610 / FUN_001fe660); the level's start
//! sends it to every script-trigger first (FUN_001fe260). A disabled trigger runs only its base
//! actions.
//!
//! The classes run here (their handlers, vtable +0x60, and updates, +0x1c):
//!  * router (0x208fc0): passes every event but FIRST_UPDATE to its targets, or, with
//!    h_f0d6857f, those its OPERATE entries accept, as `out-signal` when that isn't -1.
//!  * timer (0x200190, 0x2002f0): OPERATE starts it, TIMER_FULL_RESET stops and reloads it,
//!    RESET_COUNTDOWN_TIME reloads it; running and enabled it counts down and at 0 sends
//!    TIMER_PULSE, then stops and reloads (h_f92b0b15) or reloads (enable-looping).
//!  * calculator (0x1ff5f0): INC / DEC / MODIFY (by the entry's value) / SET_FROM_SIG_DATA,
//!    then its test against the target: CALCULATOR and TRUE, or FALSE, with the counter.
//!  * spawn-trigger (0x209ac0, 0x209bd0, FUN_002099e0): OPERATE spawns its template at its own
//!    transform (after h_eab6952f s if set) while armed; it's armed once, SPAWN_RESET re-arms a
//!    re-armable one (h_0f95f576). A character copy stands on the ground under the transform
//!    (the position setter's ray, `on_ground`). A squad-type character's copy in a mission joins
//!    the player's squad (FUN_00209900 -> the player manager's 0x8d430, `join_slot`: the
//!    tutorial's V-squad marines, #265); one the session doesn't count in the squad is taken
//!    away at once (`Triggers::member_kept`, reading the save-game slots of play_flags.rs). A
//!    pickup's copy is made by
//!    play_pickup_spawns.rs (#278). The copy sends SPAWNED to its listeners, the trigger OPERATED
//!    to its targets; the triggers that list the spawn-trigger listen to its copies.
//!  * subject relay h_0cb602d0 (0x201310, #278): its entries unread, an event with a subject
//!    binds the subject to its targets (FUN_001fe6c0: they listen to it) and goes on to them,
//!    the binding undone after unless h_f49c30af (FUN_001fea10). The multiplayer maps' pickup
//!    spawn-triggers so bind their copies to the timers that respawn them.
//!  * gamevar-trigger (0x1ffc40, #221): OPERATE works out its operation (h_015914ab: ==, <, <=,
//!    >, >=, A, the out flag's default, +, -, x, /) of its operands (a game flag, a constant,
//!    random, the event's data) and writes it to its out operand (a game flag: play_flags.rs's
//!    `Campaign`), sending VALUE_CHANGED when that changed it, then TRUE (the result not 0) or
//!    FALSE. The tutorial's set the objectives' `state` and test the squad's member flags.
//!  * score-trigger (0x20ba00, #221): OPERATE adds its amount to the campaign squad's cash, x
//!    1 + 0.1 x the difficulty (h_11819686).
//!  * plate- and proximity-detector (FUN_001f9680, FUN_001f8db0): the characters its filter
//!    admits (FUN_001fb980) in its volume; one inside 0.1 s sends ENTER_DETECTOR (and
//!    ENTER_DETECTOR_FIRST if none was), one out of it 0.2 s EXIT_DETECTOR, the last gone
//!    EMPTIED_DETECTOR. The plate's volume is its box (`size` its half-extents: the phantom
//!    surface h_051ac63e is that box), the proximity detector's a sphere of `radius`; the
//!    character is the demo's cylinder (BODY_RADIUS, BODY_HEIGHT), not its Ipion body.
//!  * anim-trigger (0x204d00, FUN_00204bb0): OPERATE plays its entry's clip on its first object,
//!    forward or backward (wwit-debugging) at its time-scale, ANIM_START / ANIM_BACK_START to its
//!    targets when the way it plays changes. The doors (play.rs `doors`) are what it moves, each
//!    clip on a clock of its own (#262). An entry whose mode loops the clip (AM_FORWARD_LOOP,
//!    AM_BACKWARD_LOOP: the blade doors of m09, the fans and other props, #486) turns its object
//!    on without end, and plays on from where it is when it is played again; the object is never
//!    a door that opens. The oscillating modes (2, 5; no level uses them) are still read as a
//!    plain forward or backward play, and a command but AC_PLAY and AC_RESUME isn't run.
//!  * sound-trigger and dialog-trigger (#223, play_sound_triggers.rs; 0x206450 / 0x206690,
//!    0x206d20 / 0x206ee0): PLAY_SOUND plays a sound library entry (alike everywhere, or at its
//!    place with its distances; only near a player with h_15bc1769), PLAY_DIALOG queues it on
//!    the world's dialog queue (one line at a time), STOP / PAUSE / RESUME; when the sound's
//!    length has run (the bank's size over its rate) it sends FINISHED to its targets. A
//!    dialog-trigger's character says its line, FINISHED at its end.
//!  * message, input, menu and event triggers (#224, play_hints.rs and play_panels.rs; 0x2078e0,
//!    0x2008a0, 0x2082d0 / 0x208430, 0x202dd0): OPERATE shows or clears the HUD's two hint lines
//!    ("Press [BACK] to check mission objectives.") and sends OPERATED; TRUE every frame a virtual
//!    button is held; OPERATE opens a game-options panel over the game (the clock stopped),
//!    OPERATED, then MENU_ACCEPT / MENU_Y_BUTTON from its buttons and FINISHED once it's closed;
//!    an AI event about a listened object (EVT_HEALTH_PCT_25 ...) passed on as EVENT_MATCH.
//!  * destroyer (0x200d70, 0x200e40): OPERATE marks it, and its update removes its objects (a
//!    spawn-trigger's copy for a spawn-trigger), then it disables itself. The update runs the
//!    base update first, so an OPERATE on its own FIRST_UPDATE removes them in that same update.
//!  * script-, letterbox- and warp-trigger (#222, with play_script.rs; 0x205000, 0x207480,
//!    0x200650): OPERATE asks for its script to play (by its entry's `<script command>`: play,
//!    pause, resume, stop), brings the letterbox in (its STOP takes it out), warps its objects to
//!    its world point. A script's 103 sends its signal straight to a trigger's handler.
//!  * level-over and zone triggers (#226, play_level_over.rs; 0x207fe0, 0x207de0): OPERATE ends
//!    the mission (h_18f66101) or the zone, and names the zone to go to; the mission flow
//!    (play_mission.rs) does the rest.
//!  * radar-trigger, damage plate and damage sphere (#228, #488, play_radar.rs and
//!    play_damage_plate.rs; 0x207230, 0x1fa990, 0x1fa7e0): OPERATE gives its objects a
//!    radar-contact and a blink time (the route's waypoint blips); a plate detector (the plate)
//!    or a proximity detector (the sphere) that hurts its occupants while it's enabled.
//!  * waypoint-trigger (#334, 0x202c50 -> FUN_00202ba0): OPERATE sets its `world-point`'s valid
//!    bit to its `set-valid` (and +0x28 bit 0 to its h_06d92de9), -1 leaving it; play_nav.rs
//!    applies it to the route graph (`take_waypoints`).
//!  * property trigger h_14cccfaa (#262, 0x20b730): OPERATE sets its first object's reticule-action
//!    (h_e92285dc, 0 on every one in the data: the object stops being usable, which is why a
//!    console or a panel is used once); play_usables.rs applies it (`take_reticules`).
//!  * expression-trigger (#326, 0x207030, vtable 0x396038; only e06 has any, Brutus's ANGRY and the
//!    first Hawk's HAPPY): OPERATE (action 1) puts its `expression` on the face of the character its
//!    first object's spawn-trigger made (play_faces.rs `expression`, the setter 0x207115), for good:
//!    nothing sets it back. STOP (action 4) only counts the use. An object not spawned yet gets
//!    nothing, and the entry is counted all the same.
//!  * mover-trigger (#747, play_mover_triggers.rs; FUN_002058c0, FUN_00205b20): a MOVE_ action
//!    (MOVE_FORWARD ... MOVE_BACKWARD_OSCILLATE) starts it and STOP stops it; running and enabled, it
//!    moves its first object from its start-transform toward its end over its `move-speed` (the time,
//!    in seconds), or turns it, with its collision, and at the end stops, starts again or turns round.
//!    OPERATE is the base's: m07_b's spinner, which has only that, never turns. m02_a's and m02_c's
//!    bridges rise on it.
//!  * every other class (the AI commands ...): its base actions; its own actions are counted as
//!    used. Evaluate triggers: base only.
//!
//! Object events from the world: a character's death (DESTROYED, from its trigger name: a spawn
//! copy's), a named breakable object broken (DESTROYED), a wall panel or a console used
//! (USE_OBJECT, play_usables.rs), a pickup taken (PICKUP_OBJECT, play_pickups.rs and
//! play_weapon_pickups.rs: a placed one's or a spawn-trigger's copy's).
//!
//! Test hooks:
//!  * BF_TRIGGER_LOG=1: every event a trigger or an object sends (who, the signal, its subject
//!    and data, to whom), what each class does with it, and at the start the level's counts,
//!    the squad's spawns and the detectors. Names are the level's cutscene scripts' where they
//!    name them (Game::script_names), else the editor's `trigger_spawn<n>`-style ones that hash
//!    to them, else h_xxxxxxxx.
//!    Every line's `t` is the simulation's clock, kept running through the controlled character's
//!    death (#503): `player.sim_time` stops with him, so it stood at his death's time for every
//!    later event; `Triggers::log_clock` counts on from that time by the simulation's steps (and is
//!    `player.sim_time` while he lives, so the old logs read the same). The triggers' own timing
//!    (`clock`) is unchanged: only what is printed.
//!  * BF_TRIGGER_FIRE=<trigger>,<signal>[,<s>][;...]: sends the signal (a number or a TRIG_SIG_
//!    name: USER_SIGNAL1, USER1, ENTER_DETECTOR ...) to that trigger at that time (default 0),
//!    as if a sender with iD 0 had; `@<object>,<signal>` sends it from an object to its
//!    listeners (a copy's DESTROYED). A trigger is named by its name (hashed) or h_xxxxxxxx.
//!  * BF_TRIGGER_BODY=type | <radius>,<height> (#488's review): the body the detectors test a
//!    character by, in place of the demo's one cylinder (BODY_RADIUS x BODY_HEIGHT, 0.4 x 1.9):
//!    `type` each character's own `<cylinder-extents>` (`CharacterType::capsule`, the Confed
//!    Marine's 0.5 x 2.0), or one radius and height for all. Unset: the demo's.

use std::collections::{HashMap, HashSet};

use bf_viewer::bf::character::{Game, OBJECT_EFFECT};
use bf_viewer::bf::hash::h;
use bf_viewer::bf::level::Level;
use bf_viewer::bf::nav::WaypointTrigger;
use bf_viewer::bf::triggers::{self as data, act, op, operand, sig, Class, Filter, Operand, Trigger, Volume};
use bf_viewer::level_scene::{LevelObject, Placed};

use super::flags::Campaign;
use super::*;

/// The triggers' state and the world's events for them, set up when a map starts (after
/// play.rs `setup` has placed the level, and the campaign's state its squad: play_flags.rs);
/// their frame after the squad has moved (the detectors see where it is now) and before the
/// doors move (an anim-trigger's clip starts in its frame).
pub fn plugin(app: &mut App) {
    app.init_resource::<TriggerEvents>()
        .init_resource::<Triggers>()
        .add_systems(OnEnter(AppState::Playing), start.after(setup).after(flags::begin_level))
        // (held while the map editor's edit mode is up, #230: their timers keep where they were,
        // no detector, spawn or script runs, and the world's events wait; they go on from there
        // back in play)
        .add_systems(Update, run.after(squad_control).before(doors)
            .run_if(in_state(AppState::Playing).and(not(in_state(super::editor::EditorMode::Edit)))))
        // (the hint lines, button gates, AI events and panels: #224; the radar's contacts and the
        // damage plates' and spheres' hits: #228, #488)
        .add_plugins((hints::plugin, panels::plugin, radar::plugin, damage_plate::plugin));
}

/// An object's event from the world (the game's FUN_001fe3d0: to the triggers listening to the
/// object): a wall panel or a console used (USE_OBJECT, play_usables.rs), a pickup taken
/// (PICKUP_OBJECT, play_pickups.rs). `from` and `subject` are names (the user, 0 none); `data` the
/// event's +0x10 (a panel's h_f1660a0d; -1 on a console's).
pub struct ObjectEvent {
    pub from: u32,
    pub signal: i64,
    pub subject: u32,
    pub data: i64,
}

/// The world's object events waiting for the runtime (`run` delivers them).
#[derive(Resource, Default)]
pub struct TriggerEvents(pub Vec<ObjectEvent>);

/// A squad member's start from its spawn-trigger (#102: the squad is spawned by spawn-triggers
/// at its start points; the tutorial's Tex by trigger_spawn8 at (65.5, 28.5, 74.0)): its squad
/// slot, its template placement (h_1299668b), the trigger, its copy's name (h_14f15a34: "tex_1",
/// what the level's triggers and scripts call it), where its feet go (on the ground under the
/// trigger's position: `on_ground`, the tutorial's Tex at y 25.25 as in take03), the way it
/// faces (the trigger's -z: `yaw_of`) and the template's inventory: the copy is the placement,
/// which carries it (the character's property handler 0x112eb0 reads it, FUN_001130e0). Its
/// `<weapon>`s: the tutorial's Tex two MK-ASLTs (h_0c3db625, 48 a clip: take03's 48 / 500 and its
/// icon); its `<h_10dd6db2 name count>` items, pooled with the other members' into the squad's
/// store (play_inventory.rs `StartStore`): his 500 rounds of ammo-type 2 (h_02735ad0), the squad's
/// reserve (play_ammo.rs `stock`), his Frag 3 and Gas 2. A member placed in the world instead
/// (m09_a's) has its placement for all of these, `trigger` 0.
#[derive(Clone, Debug)]
pub struct SquadSpawn {
    pub slot: usize,
    pub template: u32,
    pub trigger: u32,
    pub copy: u32,
    pub feet: Vec3,
    pub yaw: f32,
    pub weapons: Option<Vec<u32>>,
    pub items: Vec<(u32, i64)>,
    /// the template's `<ai>`: its AI's sight distance and field of view (#197, play_brain.rs
    /// `Sensor`; 90 degrees on the squad's placements)
    pub ai: Option<bf_viewer::bf::character_type::PlacementAi>,
}

impl SquadSpawn {
    /// What a member started from this spawn carries: the name the level's triggers know it by,
    /// its template's weapons (play.rs `spawn_player` arms a character with `enemy.weapons` when
    /// it's set) and its `<ai>` (`spawn_unit` sets the sensor from it).
    pub fn dress(&self, p: &mut Player) {
        p.trigger_name = self.copy;
        p.enemy.weapons = self.weapons.clone();
        p.enemy.ai = self.ai.clone();
    }
}

/// The level's squad spawns (`squad_spawns`), one per squad member it spawns or places; empty
/// on a map without (the deathmatch maps' start points, the flat test floor).
#[derive(Resource, Default, Clone)]
pub struct SquadSpawns(pub Vec<SquadSpawn>);

impl SquadSpawns {
    /// Squad slot `slot`'s spawn, if the level has one.
    pub fn of(&self, slot: usize) -> Option<&SquadSpawn> {
        self.0.iter().find(|s| s.slot == slot)
    }

    /// Who leads: `wanted` (BF_CHARACTER's) if the level spawns it or spawns no squad, else the
    /// first it spawns (the tutorial: Tex).
    pub fn leader(&self, wanted: usize) -> usize {
        if self.0.is_empty() || self.of(wanted).is_some() { wanted } else { self.0[0].slot }
    }
}

/// The yaw a spawn-trigger's copy faces at the trigger's transform `m`: down its -z, as the
/// level's cameras look. Checked on the tutorial's Tex (trigger_spawn8, whose +z points east):
/// the game's follow camera after the opening (take03 at 32 s) looks west past him, at the dark
/// peak and the palms, which the demo shows facing -z; along +z he faced the rock face east of
/// the start. The start points face down their -z too since #852 (arena.rs `Arena::starts`,
/// which took +z before).
fn yaw_of(m: &Mat4) -> f32 {
    let f = -m.z_axis.truncate();
    (-f.x).atan2(-f.z)
}

/// How far below the point it's given the game looks for the ground to stand a character on:
/// the position setter (character vtable +0x38, 0x1154b0) asks FUN_0012dc00 with 50.0 (pushed
/// at 0x115567), which casts FUN_000dddd0's ray straight down from the point that far.
const GROUND_PROBE: f32 = 50.0;

/// Where a character put at `at` stands: on the highest floor below the point within
/// GROUND_PROBE m, else at the point. Every character the game places goes through this: the
/// place call (vtable +0x50, 0x1159c0) runs the position setter 0x1154b0 first, which puts the
/// feet at the ray's hit (plus the type's height-offset, type+0x2ac: 0 on every character here)
/// unless the world's +0xc50 bit 2 is set (not traced; not the case in the takes). So the
/// tutorial's Tex, spawned at y 28.53, stands at 25.25 (take03: no fall, 69 ms from the spawn),
/// and e40's Brutus 10.9 m below his trigger (xemu.md's live read). The demo's floor (the
/// arena's floors no steeper than 65 degrees, as its movement stands on) stands for the ray's
/// hit. `who` is the character placed (`Mover::of(controlled)`: a hinter's top isn't a floor to a
/// character a player controls, #341); the squad's spawn table, made at the load before it's
/// known who is controlled, asks as the AI.
pub fn on_ground(at: Vec3, who: world::Mover) -> Vec3 {
    let y = world::arena().and_then(|a| a.floor_below(at.x, at.z, at.y, who.body())).map(|f| f.0).filter(|&y| at.y - y <= GROUND_PROBE);
    Vec3::new(at.x, y.unwrap_or(at.y), at.z)
}

/// A level object's character placement (`Game::placements`, with its inventory and AI): the
/// one of that name at that place.
fn placement_of<'a>(game: &'a Game, o: &bf_viewer::bf::level::Placement) -> Option<&'a bf_viewer::bf::character_type::Placement> {
    game.placements.iter().find(|p| p.name == o.name && p.transform.w_axis.distance(o.transform.w_axis) < 0.01)
}

/// The level's squad spawns: each spawn-trigger whose template is a character placement of a
/// squad slot's type (brutus, flint, hawk, tex), the first per slot in the file's order (e40,
/// the tutorial); then a squad placement no spawn-trigger takes as its template is in the world
/// from the start, where it's placed (m09_a's four: its warp-triggers move them, step 3), named
/// by its own name, `trigger` 0. A template stays out of the world until spawned (FUN_000dfe90
/// takes it out as its spawn-trigger links). Either way the feet go on the ground below
/// (`on_ground`: a placed character goes through the same place call, FUN_0008b300).
pub fn squad_spawns(game: &Game, level: &Level) -> SquadSpawns {
    let mut out: Vec<SquadSpawn> = vec![];
    let slot_of = |kind: u32| (0..SQUAD).find(|&c| squad_type(c) == kind);
    let weapons = |o: &bf_viewer::bf::level::Placement| placement_of(game, o).map(|p| p.weapons.iter().map(|w| w.0).collect::<Vec<_>>())
        .filter(|w| !w.is_empty());
    let items = |o: &bf_viewer::bf::level::Placement| placement_of(game, o).map_or(vec![], |p| p.items.clone());
    let ai = |o: &bf_viewer::bf::level::Placement| placement_of(game, o).map(|p| p.ai.clone());
    let mut templates = HashSet::new();
    for t in &level.triggers {
        let (Class::Spawn { template, copy_name, .. }, Some(m)) = (&t.class, t.transform) else { continue };
        templates.insert(*template);
        let Some(o) = level.objects.iter().find(|o| o.name == *template && o.tag == h("character-object")) else { continue };
        let Some(slot) = slot_of(o.kind) else { continue };
        if out.iter().any(|s| s.slot == slot) {
            continue;
        }
        out.push(SquadSpawn { slot, template: *template, trigger: t.name, copy: *copy_name, feet: on_ground(m.w_axis.truncate(), world::Mover::Ai), yaw: yaw_of(&m),
                              weapons: weapons(o), items: items(o), ai: ai(o) });
    }
    for o in level.objects.iter().filter(|o| o.tag == h("character-object") && o.name != 0 && !templates.contains(&o.name)) {
        let Some(slot) = slot_of(o.kind) else { continue };
        if out.iter().any(|s| s.slot == slot) {
            continue;
        }
        out.push(SquadSpawn { slot, template: o.name, trigger: 0, copy: o.name, feet: on_ground(o.transform.w_axis.truncate(), world::Mover::Ai),
                              yaw: yaw_of(&o.transform), weapons: weapons(o), items: items(o), ai: ai(o) });
    }
    SquadSpawns(out)
}

/// The sound- and dialog-triggers, the world's dialog queue and the voices they play (#223): a
/// child of this module, so that its classes reach the runtime's own state and sends.
#[path = "play_sound_triggers.rs"]
pub(crate) mod sounds;

/// The message, input and event triggers, the AI events they hear, the virtual buttons and the
/// HUD's two hint lines (#224): a child of this module, as the sound side is.
#[path = "play_hints.rs"]
pub(crate) mod hints;

/// The menu-triggers and the game-options panels they open over the game (#224).
#[path = "play_panels.rs"]
pub(crate) mod panels;

/// The level-over and zone triggers, what they ask of the mission flow (#226).
#[path = "play_level_over.rs"]
pub(crate) mod level_over;

/// The radar-triggers and the radar-contacts they set on the level's objects (#228).
#[path = "play_radar.rs"]
pub(crate) mod radar;

/// The damage plate and the damage sphere and the hits they deal (#228, #488).
#[path = "play_damage_plate.rs"]
pub(crate) mod damage_plate;

/// The mover-triggers, which move or turn their first object (#747: m02's bridges).
#[path = "play_mover_triggers.rs"]
pub(crate) mod movers;

/// An event as the game's triggers pass it (FUN_001fe660 builds one, vtable 0x3a3fb4): its
/// signal (+4), its sender's iD (+8, what an entry's match-id answers), its subject (+0xc: who
/// entered a detector, a spawn's copy ...; by name here, 0 none) and its data (+0x10: a
/// calculator's counter, a panel's h_f1660a0d; -1 none).
#[derive(Clone, Copy, Debug)]
struct Ev {
    signal: i64,
    id: i64,
    subject: u32,
    data: i64,
}

impl Ev {
    /// A new event from a sender with iD `id`, about nothing (FUN_001fe660's: subject 0, data -1).
    fn new(signal: i64, id: i64) -> Ev {
        Ev { signal, id, subject: 0, data: -1 }
    }

    /// This event passed on as another signal from another sender (FUN_001fdf20: its subject and
    /// data kept).
    fn with(self, signal: i64, id: i64) -> Ev {
        Ev { signal, id, ..self }
    }
}

/// A character the detectors see this frame (`actors`): its name (its trigger name, else a
/// stand-in, see `actors`), type, whether its type is a squad type (h_e78efbb2) and it has a
/// human player, its team (the game's alignment numbers), feet, height and radius, and whether
/// its brain is a bot's.
struct Actor {
    name: u32,
    kind: u32,
    squad_type: bool,
    human: bool,
    team: i64,
    feet: Vec3,
    height: f32,
    radius: f32,
    /// its brain a bot's (`Brain::is_bot`), which a squad deathmatch's pads don't count (`Triggers::pads`, #936)
    bot: bool,
}

/// A detector's occupant (the list at +0xdc / +0xe0, FUN_001f8db0): how long it's been one (s;
/// -1 once its ENTER_DETECTOR is sent) and how long it's been out of the volume (never reset:
/// the game sums it, FUN_001f8db0).
struct Occupant {
    name: u32,
    inside: f32,
    absent: f32,
}

/// What a class keeps besides the base (its object's own fields, see `data::Class`).
enum ClassState {
    Other,
    /// a sound-trigger's fields from +0x40 (play_sound_triggers.rs)
    Sound(Box<sounds::Sound>),
    /// a dialog-trigger's +0x40-+0x48 (play_sound_triggers.rs)
    Dialog(sounds::Dialog),
    /// a message trigger's two hint lines, +0x40-+0x5c (play_hints.rs)
    Message([data::HintLine; 2]),
    /// an input trigger's virtual button, +0x48 (play_hints.rs)
    Input { vb: i64 },
    /// a menu-trigger's menu and whether it's open, +0x40-+0x4c (play_panels.rs)
    Menu(panels::MenuTrigger),
    /// an event-trigger's EVT_ number and filter, +0x40 / +0x44 (play_hints.rs)
    Event { event: i64, filter: u32 },
    Router { filters: bool, out_signal: i64 },
    /// +0x48 running, +0x49 looping, +0x4a stops, +0x40 initial, +0x44 current, +0x50 the subject
    /// its OPERATE came with (its pulse's)
    Timer { running: bool, looping: bool, stops: bool, initial: f32, current: f32, subject: u32 },
    Calc { counter: i64, target: i64, test: i64 },
    /// armed (+0xe4 bit 3, set by its constructor, 0x1fd680-0x1fd6e7), the delay running (+0xec), its current
    /// copy (+0xc4, by name); `member`: its template's character type when that's a squad type
    /// (h_e78efbb2, type+0x1a8 bit 0) other than the demo's squad members' (whose spawns move the
    /// member, `spawn_copy`), what FUN_00209900 checks; `check` its h_0fa4f510 (+0xe4 bit 5)
    Spawn { armed: bool, rearm: bool, pending: f32, delay: f32, template: u32, copy_name: u32, fade: f32, copy: u32, member: Option<u32>, check: bool },
    /// `damage`: a damage plate's or sphere's amount, falloff and damage-type (the plate's
    /// +0x128-+0x130, the sphere's +0x120-+0x128; play_damage_plate.rs)
    Detector { volume: Volume, filter: Filter, keep: bool, occupants: Vec<Occupant>, damage: Option<data::PlateDamage> },
    /// radar-trigger (#228): +0x40 the contact, +0x44 its time, +0x48 the cue (play_radar.rs)
    Radar { contact: u8, time: f32, cue: bool },
    /// +0x5c bit 0: its clip last played backward (set by its constructor 0x204db0: the first
    /// forward play sends ANIM_START)
    Anim { backward: bool },
    /// +0x4c: OPERATE asked, done by its update (0x200e40)
    Destroyer { pending: bool },
    /// +0x50 the operation, the operands out, A, B (+0x40 + 4i, +0x4c + i): `out`'s constant is
    /// live (a CONSTANT out keeps the last result)
    Gamevar { op: i64, operands: [Operand; 3] },
    /// +0x40 the amount, +0x44 the key, +0x48 bit 2 keyed, bit 1 scaled
    Score { amount: f32, key: u32, keyed: bool, scaled: bool },
    /// script-trigger (#222): +0x40 its `script-name` (the script's name hash, FUN_00204e40)
    Script { script: u32 },
    /// letterbox-trigger (#222): +0x40 `show-duration`, +0x44 `hide-duration` (FUN_00207410)
    Letterbox { show: f32, hide: f32 },
    /// warp-trigger (#222): its `world-point` (+0x40, the point linked at +0x44) and h_0ede4719
    /// (+0x48: the fade-in a warped character gets, 0x200400)
    Warp { point: u32, fade: f32 },
    /// level-over-trigger (#226): h_18f66101 (+0x40)
    LevelOver { ends_mission: bool },
    /// zone-trigger (#226): h_14b0089f (+0x44), the next zone's file name
    Zone { next: String },
    /// subject relay h_0cb602d0 (#278): h_f49c30af (+0x40), the binding kept (`Triggers::relay`)
    Relay { keep: bool },
    /// waypoint-trigger (#334, its parser 0x202af0): `world-point` (h_0fe604ae, the point by name:
    /// +0x40, resolved at +0x44), `set-valid` (h_e77cb64e, +0x48) and h_06d92de9 (+0x4c), -1 each
    /// for "leave it" (every h_06d92de9 in the data is -1)
    Waypoint { point: u32, valid: i64, claim: i64 },
    /// property trigger (#262, its parser FUN_0020b680): the reticule-action it sets (+0x40). Its
    /// other three (the object's +0x71 bit 6 from +0x44, the special action and its time, +0x48 and
    /// +0x4c, for a special use: `Class::Property`) aren't applied: all 52 in the data set the
    /// reticule-action 0, so none makes an object a special use (#145 reads a placement's own,
    /// `level::SpecialAction`)
    Property { reticule: i64 },
    /// ai-trigger (#428, its parser FUN_00203550): its settings and goal list (`data::AiTrigger`), which its
    /// OPERATE hands to its objects' brains (play_ai_triggers.rs `push`)
    Ai(Box<data::AiTrigger>),
    /// expression-trigger (#326, its parser FUN_00206fe0): the expression it puts on its object's face
    /// (+0x40, an EFE_ number: `faces::EFE_NAMES`)
    Expression { expression: usize },
    /// mover-trigger (#747, its parser FUN_002051a0): its attributes as they run, its mode (+0xa0) and
    /// its first object (play_mover_triggers.rs)
    Mover(Box<movers::Mover>),
    /// population trigger h_f7db632b (its parser FUN_0020b350): `threshold` (+0x40, the count at
    /// or under which OPERATE sends TRUE) and `skip_squad` (+0x44, leave the player-controlled
    /// squad's characters out of the count)
    Population { threshold: i64, skip_squad: bool },
}

/// Which class a trigger runs as (for `update` and `deliver`).
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Other,
    Sound,
    Dialog,
    Message,
    Input,
    Menu,
    Event,
    Router,
    Timer,
    Calc,
    Spawn,
    Detector,
    Anim,
    Destroyer,
    Gamevar,
    Score,
    Script,
    Letterbox,
    Warp,
    LevelOver,
    Zone,
    Radar,
    Relay,
    Waypoint,
    Property,
    Ai,
    Expression,
    Mover,
    Population,
}

/// A trigger as the game keeps it: its data (the entries' use counts are live) and +0x3d's bits:
/// bit 0 enabled, bit 4 dead, bit 1 dies after its first event, bit 2 disables after it, bit 5
/// its FIRST_UPDATE sent.
struct Live {
    t: Trigger,
    enabled: bool,
    dead: bool,
    die_once: bool,
    disable_once: bool,
    first_done: bool,
    state: ClassState,
}

/// What the triggers ask of the world this frame (`run` does it after their updates).
enum Act {
    /// an anim-trigger's clip on its object (FUN_00204bb0's request to world+0x1f4): which way,
    /// how fast, its AC_ command, and whether its mode loops it (AM_FORWARD_LOOP, AM_BACKWARD_LOOP:
    /// the mode table FUN_000cdc40 gives them the wrap 0xef2532de, #486)
    Anim { trigger: usize, object: u32, clip: u32, backward: bool, rate: f32, command: i64, looped: bool },
    /// a spawn-trigger's copy of its template at its transform, named `copy`; characters fade
    /// in over `fade` s (char+0x73c = h_eeae96e7, FUN_00209620 -> FUN_0011bd00). `clone`: the copy
    /// is a clone of the template (FUN_000da730), not the template itself (FUN_000dfd90 at count
    /// 0, `Triggers::takes_clone`): an effect copy's user parameter is told by it (`copy_user`)
    Spawn { trigger: usize, template: u32, copy: u32, at: Mat4, fade: f32, clone: bool },
    /// a destroyer's object (FUN_00200d00 -> FUN_00200b70)
    Destroy { trigger: usize, object: u32 },
    /// a warp-trigger's OPERATE (FUN_00200480): its objects to its world point (`warp`), as they
    /// were at the OPERATE (the game warps them in its handler: a relay that unbinds its
    /// occupant after the event has passed, `Triggers::relay`, mustn't empty the list first)
    Warp { trigger: usize, objects: Vec<u32> },
    /// an ai-trigger's OPERATE (FUN_00203830, #428): its goal list to its objects' brains, the objects as
    /// they were at the OPERATE (as the warp's)
    AiGoals { trigger: usize, objects: Vec<u32> },
    /// an expression-trigger's OPERATE (0x207030, #326): its `expression` on the face of its first
    /// object's character (`expression_set`)
    Expression { trigger: usize, object: u32, expression: usize },
}

/// A BF_TRIGGER_FIRE entry: when (sim time), an object's event (`@`) or a trigger's, whose, the
/// signal.
struct Fire {
    at: f32,
    object: bool,
    name: u32,
    signal: i64,
    done: bool,
}

/// How deep events may nest (a send whose handler sends ...): the level data has no loop, so
/// this only guards against one.
const MAX_DEPTH: u32 = 64;
/// A spawn-trigger's delay counts only from this (0x209b5e compares h_eab6952f with
/// 4.76837e-07 at 0x3a54f4: under it the copy is made at once).
const MIN_DELAY: f32 = 4.768_37e-7;
/// A detector's entry time (s): an occupant counts as in after 0.1 s in its volume
/// (FUN_001f8db0 reads it at 0x3a4ff0).
const ENTER_TIME: f32 = 0.1;
/// A detector's exit time (s): an occupant leaves after 0.2 s out of its volume, summed
/// (FUN_001f8db0 reads it at 0x3a4f90).
const EXIT_TIME: f32 = 0.2;
/// The first of the names the runtime makes up for a re-armable spawn-trigger's copies (the
/// game names them none: FUN_00209620 passes no name then), counted up from here.
const MADE_UP_COPY: u32 = 0x7E00_0000;
/// The first of the names the runtime makes up for characters no trigger named, so the
/// detectors can tell them apart (see `actors`): + the squad slot, or + 100 + the NPC number.
const MADE_UP_UNIT: u32 = 0x7F00_0000;
/// A gamevar-trigger's == : |A - B| under this (0x3a4fd8, compared at 0x1ffd44).
const GAMEVAR_EQUAL: f32 = 1e-5;
/// A gamevar-trigger's result under this (absolute) sends FALSE, else TRUE (0x3a4fb8, 0x1fff8f).
const GAMEVAR_ZERO: f32 = 1e-6;
/// The random numbers' generator (FUN_00233b90): seed x 0x19660d + 0x3c6ef35f, its top 23 bits a
/// mantissa in [1, 2), less 1. Its seed (DAT_0046cfd8) as the demo starts it: a guess (the
/// game's isn't traced).
const RANDOM_MUL: u32 = 0x0019_660D;
const RANDOM_ADD: u32 = 0x3C6E_F35F;
const RANDOM_SEED: u32 = 0x2210_0221;
/// The numbers of the NPCs the triggers spawn (`testtools::Npc::id`), clear of the test tools'
/// own (counted from 1), and small enough for the shots' seed (play.rs `step_player`: id x
/// 104729 in a u32, under 41000).
const NPC_IDS: u32 = 20_000;
/// The editor's names for level objects (the families the analyst's dump hashed: leads §0),
/// for the log: trigger_spawn8, wpoint194 ... `trigger_damage` (the damage spheres: trigger_damage622,
/// h_09c72dc7), `detector_plate` and `detector_prox` (m09_b's door switches detector_plate840,
/// h_1aec04b1, and detector_prox814, h_0127f68e) were found by hashing for #488; `trigger_mover` (m02_a's
/// trigger_mover516, h_12c9d741; m02_c's trigger_mover1086, h_10ba02d3, is past the 999 hashed) for #747.
const NAME_FAMILIES: [&str; 35] = ["trigger_spawn", "trigger_router", "trigger_timer", "trigger_letterbox", "trigger_level_over", "trigger_mover",
    "trigger_damage_plate", "trigger_damage", "detector_plate", "detector_prox", "trigger_menu", "trigger_warp", "trigger_sound", "trigger_gamevar", "trigger_calculator", "trigger_radar",
    "trigger_plate", "trigger_proximity", "trigger_anim", "trigger_script", "trigger_dialog", "trigger_event", "trigger_evaluate",
    "trigger_score", "trigger_destroyer", "wpoint", "cover_point", "patrol_point", "door_point", "save_point", "direction_point",
    "progress_point", "path", "camera", "TUTORIAL_terrorist_"];

/// The level's triggers as they run (see the module notes).
#[derive(Resource, Default)]
pub struct Triggers {
    /// every trigger of the level, in the file's order (the order they update in)
    live: Vec<Live>,
    /// trigger name -> its place in `live` (the first, if two share a name)
    by_name: HashMap<u32, usize>,
    /// object name -> the triggers listening to it (their h_0b6b92ba lists it: FUN_001febb0)
    listeners: HashMap<u32, Vec<usize>>,
    /// spawn-trigger -> the triggers listing it, which listen to its copies (FUN_001fe8a0 keeps
    /// them at its +0xf0; FUN_002096e0 adds them to each copy)
    copy_listeners: HashMap<usize, Vec<usize>>,
    /// a copy's name -> its spawn-trigger
    copy_of: HashMap<u32, usize>,
    /// every object name of the level (a template that isn't one makes no copy: FUN_00209620)
    known: HashSet<u32>,
    /// on a squad deathmatch map, its teleporter pads' plates (play_nav.rs `pad_plate_names`), which don't count a
    /// bot (`detector_update`); none on any other map. Reloaded's own, and **temporary** with the other team's hunt
    /// (#936, until #856 makes that team a squad): sdm_e34's walk graph has no way back from the platform its pad
    /// leads to (the deathmatch arenas' graphs have their pads, #858), so a hunting bot warped there stayed on it
    /// for the rest of the round. Not counted, a bot sets nothing off. Held back at the warp alone it had still
    /// turned the pair's other plate off (each plate's router or own targets do, and that one comes on again only
    /// as its occupant leaves, h_e25d95e3), and the far pad stayed dead. A player and a squad member are counted
    /// and warped as ever.
    pads: HashSet<u32>,
    /// what this frame's triggers asked of the world (`run` does it after their updates)
    acts: Vec<Act>,
    /// the sound side (play_sound_triggers.rs): the world's dialog queue, the voices asked for,
    /// where the listener and the characters were
    sound: sounds::SoundWorld,
    /// the message, input, menu and event triggers' side (play_hints.rs, play_panels.rs): the
    /// HUD's hint lines, the virtual buttons held this frame, this frame's AI events, the panels
    hints: hints::HintWorld,
    /// the radar-triggers' side (play_radar.rs): the contacts they set, waiting for the world
    radar: radar::RadarWorld,
    /// the damage plates' and spheres' side (play_damage_plate.rs): this frame's hits, waiting for
    /// the world
    plate_hits: Vec<damage_plate::PlateHit>,
    /// the damage plates and spheres enabled at their last update (one enabled again starts its
    /// victims' list again: play_damage_plate.rs)
    plates_on: HashSet<usize>,
    /// the damage plates and spheres enabled this frame, by their label: `deal` starts their victims'
    /// lists again before it deals the frame's hits, whether anyone is in them yet or not
    plate_restarts: Vec<String>,
    /// the sim time (s), for the log and BF_TRIGGER_FIRE
    clock: f32,
    /// the clock the trigger logs print (#503): `clock` while the controlled character lives, and from
    /// his death on (`log_dead`) that time plus the simulation's steps since, since `clock` is
    /// `player.sim_time`, which stops with him (a dead character's `step_player` is skipped) and
    /// printed every later event at the death's time. Only printed: the triggers' own timing
    /// (`clock`) is unchanged.
    log_clock: f32,
    /// the controlled character was dead at the last `run` (`log_clock` is counting on its own)
    log_dead: bool,
    /// `run` has taken the first frame of the modal pause that holds the game's clock and stands
    /// from the next one on (`stands`); false in a frame no modal menu holds it. A hand-over between
    /// two modal pauses shows no such frame (the pause menu lets go and the objectives menu takes
    /// its pause in the same PreUpdate, on a BACK pressed in the frame after the close), so the new
    /// pause has no first frame of its own: the frame that brings its press runs because it is
    /// `pending` (`HintWorld::pending`)
    stood: bool,
    /// how deep the events in flight are nested (MAX_DEPTH)
    depth: u32,
    /// BF_TRIGGER_LOG is set
    log: bool,
    /// names for the log (`names`; filled only with BF_TRIGGER_LOG)
    names: HashMap<u32, String>,
    /// the level's start has been sent to its script-triggers
    started: bool,
    /// BF_TRIGGER_FIRE's events
    fires: Vec<Fire>,
    /// characters whose death has been sent, by name
    dead_seen: HashSet<u32>,
    /// the named breakable level objects someone listens to: (object index, name)
    watched: Vec<(usize, u32)>,
    /// the watched objects whose DESTROYED has been sent, by object index
    broken_seen: HashSet<usize>,
    /// copies named so far (MADE_UP_COPY + n)
    copies_made: u32,
    /// NPCs spawned so far (NPC_IDS + n)
    npcs_made: u32,
    /// the effect copies spawned, by copy name, and the level's placed effect objects by their
    /// own (play_placed_fx.rs): a destroyer removes them
    effects: HashMap<u32, Vec<Entity>>,
    /// the MAX_DEPTH warning has been printed
    deep_told: bool,
    /// a mission, not a multiplayer map: the session's level kind 0x17506391, which
    /// FUN_00209900's member check needs
    mission: bool,
    /// the controlled character's type (the player slots' check in 0x83ee0: a member a player
    /// controls is kept whatever its slot says)
    player_kind: u32,
    /// the trigger name of the character the player controls (`Player::trigger_name`), which a
    /// turret-trigger's OPERATE asks its subject to be (0x200f50: the subject's player slot,
    /// 0x8cf60); 0 while the player runs a turret (the slot's +0x10 is 0 then:
    /// play_turret_control.rs) and for a character no trigger spawned
    player_name: u32,
    /// the turret-triggers' take-overs since last taken (`take_turrets`: play_turret_control.rs
    /// runs them, FUN_0008a560)
    turret_takes: Vec<TurretTake>,
    /// the campaign's state (play_flags.rs: the game flags, the squad slots, the cash), held here
    /// while `run` runs a mission's triggers (the gamevar and score triggers and the member check
    /// use it) and handed back after; an empty one between frames, and all along on a
    /// multiplayer map (no flags, no cash: see `run`)
    campaign: Campaign,
    /// each spawn template's count (the placement's +0x24 short, FUN_000dfe90): one per
    /// spawn-trigger that names it, -1 once a re-armable one does; a spawn (FUN_000dfd90) clones
    /// the template while the count, less one, isn't 0 (or it's -1), else takes the template
    /// itself. Only the member flags tell the two apart here (a clone's set-up sets its flag)
    template_uses: HashMap<u32, i32>,
    /// the random numbers' seed (FUN_00233b90's DAT_0046cfd8): the gamevar's random operands
    seed: u32,
    /// what the script and letterbox triggers ask of the cutscenes this frame (play_script.rs
    /// `step` takes them)
    cutscene: Vec<script::Request>,
    /// what the level-over and zone triggers ask of the mission flow (play_level_over.rs,
    /// play_mission.rs takes it)
    flow: level_over::Flow,
    /// the waypoint triggers' OPERATEs since last taken (play_nav.rs `waypoints` applies them to
    /// the route graph)
    waypoints: Vec<super::nav::WaypointSet>,
    /// the property triggers' OPERATEs since last taken (play_usables.rs applies them to the
    /// level's usable objects)
    reticules: Vec<ReticuleSet>,
    /// the level objects a script has moved (a START_PATH_ANIMATION or an ATTACH_ENTITY,
    /// play_script.rs, #392), or a mover-trigger (#747), by name: where each is now. A sound-trigger
    /// whose first object is one plays at it and its voice follows it (FUN_00205fb0: e40's dropship
    /// engines on `shrikedrop`, m07_c's sounds on the h_01635c74 that sinks)
    moved: HashMap<u32, Vec3>,
    /// the mover-triggers' places in `live` (play_mover_triggers.rs: `put_movers` puts their poses)
    movers: Vec<usize>,
    /// the living characters in the world this frame (`run`, before the updates): the player
    /// and the squad, the level's spawned characters among them; the population trigger's count
    living: usize,
    /// the living characters outside the player-controlled squad this frame (`!in_squad`): the
    /// population trigger's count when h_e053c159 is set
    living_other: usize,
}

/// A turret-trigger's OPERATE for the character the player controls (0x200f50, #476): the player
/// takes its first object, a turret, over (FUN_0008a560 at 0x20108b). play_turret_control.rs takes
/// them from `Triggers::take_turrets`.
pub struct TurretTake {
    /// the trigger
    pub trigger: u32,
    /// the first object of its list (h_0b6b92ba, resolved by FUN_001fb020), by name: the turret
    pub turret: u32,
    /// the event's subject, the character the player controls
    pub subject: u32,
}

/// A property trigger's OPERATE (0x20b730): the reticule-action it gave its first object. The
/// level's usable objects take it from `Triggers::take_reticules` (play_usables.rs).
pub struct ReticuleSet {
    /// the trigger
    pub trigger: u32,
    /// its first object, by name
    pub object: u32,
    /// the reticule-action it set (RACT_: 0 none, 1 use, 2 pickup, 6 special use)
    pub action: i64,
}

/// A map starts: its triggers as the level file has them, the listeners linked (FUN_001febb0),
/// the squad member flags set up, the test hooks read, the level's placed effect objects
/// (play_placed_fx.rs) taken in with the copies a destroyer removes (`effects`).
fn start(mut commands: Commands, map: Res<MapLevel>, game: Res<GameData>, spawns: Option<Res<SquadSpawns>>, current: Res<CurrentMap>,
         placed: Option<Res<placed_fx::PlacedEffects>>) {
    commands.insert_resource(TriggerEvents::default());
    let Some(level) = map.0.as_ref() else {
        commands.insert_resource(Triggers::default());
        return;
    };
    let log = std::env::var("BF_TRIGGER_LOG").is_ok();
    let squad_spawns = spawns.as_deref().map_or(&[][..], |s| &s.0[..]);
    let mut tr = Triggers { log, mission: !damage::multiplayer_map(&game.0, &current.0), seed: RANDOM_SEED, radar: radar::RadarWorld::new(&game.0),
                            ..Default::default() };
    // (#936: a squad deathmatch's bots, whose walk graph has no pads, aren't counted on their plates)
    if throw::squad_deathmatch_map(&game.0, &current.0) {
        tr.pads = super::nav::pad_plate_names(&level.triggers);
    }
    // a template that's a squad-type character the demo doesn't have in its squad: the member
    // FUN_00209900 checks
    let member_of = |template: u32| {
        let o = level.objects.iter().find(|o| o.name == template && o.tag == h("character-object"))?;
        let squad = game.0.character_type(o.kind).is_some_and(|t| t.player_type);
        (squad && !squad_spawns.iter().any(|s| s.template == template)).then_some(o.kind)
    };
    for t in &level.triggers {
        let state = match &t.class {
            Class::Router { filters, out_signal } => ClassState::Router { filters: *filters, out_signal: *out_signal },
            Class::Sound(s) => ClassState::Sound(Box::new(sounds::Sound::new(t, s, level, &game.0))),
            Class::Dialog { dialog, hush } => ClassState::Dialog(sounds::Dialog::new(*dialog, *hush, &game.0)),
            Class::Message { lines } => ClassState::Message(*lines),
            Class::Input { vb, .. } => ClassState::Input { vb: *vb },
            Class::Menu { menu, title, message } => ClassState::Menu(panels::MenuTrigger::new(*menu, *title, *message, &game.0)),
            Class::Event { event, filter } => ClassState::Event { event: *event, filter: *filter },
            Class::Timer { running, looping, stops, initial, current } => ClassState::Timer { running: *running, looping: *looping, stops: *stops,
                                                                                             initial: *initial, current: *current, subject: 0 },
            Class::Calculator { counter, target, test } => ClassState::Calc { counter: *counter, target: *target, test: *test },
            Class::Spawn { template, copy_name, fade, delay, rearm, member_check, .. } => ClassState::Spawn {
                armed: true, rearm: *rearm, pending: 0.0, delay: *delay, template: *template, copy_name: *copy_name, fade: *fade, copy: 0,
                member: member_of(*template), check: *member_check },
            Class::Detector { volume, filter, keep_when_disabled, damage, .. } => ClassState::Detector { volume: *volume, filter: filter.clone(),
                                                                                                        keep: *keep_when_disabled, occupants: vec![], damage: *damage },
            Class::Radar { contact, time, cue } => ClassState::Radar { contact: *contact, time: *time, cue: *cue },
            Class::Anim => ClassState::Anim { backward: true },
            Class::Destroyer => ClassState::Destroyer { pending: false },
            Class::Gamevar { op, operands } => ClassState::Gamevar { op: *op, operands: operands.clone() },
            Class::Score { amount, key, keyed, scaled, .. } => ClassState::Score { amount: *amount, key: *key, keyed: *keyed, scaled: *scaled },
            Class::LevelOver { ends_mission } => ClassState::LevelOver { ends_mission: *ends_mission },
            Class::Zone { next } => ClassState::Zone { next: next.clone() },
            Class::Relay { keep } => ClassState::Relay { keep: *keep },
            Class::Property { reticule, .. } => ClassState::Property { reticule: *reticule },
            Class::Ai(ai) => ClassState::Ai(Box::new(ai.clone())),
            Class::Expression { expression } => ClassState::Expression { expression: *expression },
            Class::Population { threshold, skip_squad } => ClassState::Population { threshold: *threshold, skip_squad: *skip_squad },
            // (its first object, FUN_001fb020: the placed object of that name, the first if two share it)
            Class::Mover(m) => {
                let object = t.objects.first().and_then(|&n| level.objects.iter().position(|o| o.name == n)).map(|k| (k as u32, level.objects[k].transform));
                ClassState::Mover(Box::new(movers::Mover::new(m, object)))
            }
            Class::Other if t.tag == H_WAYPOINT => waypoint_class(t),
            Class::Other => cutscene_class(t),
        };
        // FUN_000dfe90 as the spawn-trigger links: its template counted once more, or -1 for
        // good from a re-armable one
        if let Class::Spawn { template, rearm, .. } = &t.class {
            let uses = tr.template_uses.entry(*template).or_insert(0);
            if *uses != -1 {
                *uses = if *rearm { -1 } else { *uses + 1 };
            }
        }
        if t.name != 0 {
            tr.by_name.entry(t.name).or_insert(tr.live.len());
        }
        if matches!(state, ClassState::Mover(_)) {
            tr.movers.push(tr.live.len());
        }
        tr.live.push(Live { t: t.clone(), enabled: t.enabled && !t.dead, dead: t.dead, die_once: t.die_after_event, disable_once: t.disable_after_event,
                            first_done: false, state });
    }
    // the listeners: a trigger listed is linked directly (a spawn-trigger: its copies), any
    // other object takes the lister as its listener
    for (i, l) in tr.live.iter().enumerate() {
        for &o in &l.t.objects {
            match tr.by_name.get(&o) {
                Some(&k) if matches!(tr.live[k].state, ClassState::Spawn { .. }) => tr.copy_listeners.entry(k).or_default().push(i),
                Some(_) => {}
                None => tr.listeners.entry(o).or_default().push(i),
            }
        }
    }
    tr.known = level.objects.iter().map(|o| o.name).filter(|&n| n != 0).collect();
    // the placed effect objects, by name: a destroyer that names one removes it as it does a
    // copy (e34's six, e40's one; the game's destroyer takes any listed object out, 0x200e40)
    for p in placed.as_deref().map_or(&[][..], |p| &p.0[..]).iter().filter(|p| p.name != 0) {
        tr.effects.entry(p.name).or_default().extend(p.entities.iter().copied());
    }
    // the squad started at its spawns (play.rs `player_at_start`): their copies are those
    // spawn-triggers', so their deaths reach the triggers listening to them
    for s in spawns.as_deref().map_or(&[][..], |s| &s.0[..]) {
        if let Some(&k) = tr.by_name.get(&s.trigger) {
            tr.copy_of.insert(s.copy, k);
        }
    }
    if let Some(a) = bf_viewer::arena::arena() {
        tr.watched = level.objects.iter().enumerate()
            .filter(|(i, o)| o.name != 0 && tr.listeners.contains_key(&o.name) && a.breakable(*i).is_some()).map(|(i, o)| (i, o.name)).collect();
    }
    tr.fires = read_fires();
    // (the brains' log names the copies too, play_brain.rs; so does the combat log the damage triggers
    // that hurt, play_damage_plate.rs)
    if log || std::env::var("BF_BRAIN_LOG").is_ok() || std::env::var("BF_COMBAT_LOG").is_ok() {
        tr.names = names(&game.0);
    }
    if log {
        let mut counts: HashMap<String, usize> = HashMap::new();
        for l in &tr.live {
            *counts.entry(data::class_name(l.t.tag)).or_default() += 1;
        }
        let mut counts: Vec<_> = counts.into_iter().collect();
        counts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        println!("triggers: {} ({})", tr.live.len(), counts.iter().map(|(k, n)| format!("{n} {k}")).collect::<Vec<_>>().join(", "));
        for s in squad_spawns {
            let from = if s.trigger == 0 { "placed in the world".to_string() } else { format!("from {}", tr.label(s.trigger)) };
            let weapons = s.weapons.as_ref().map_or("its type's".to_string(), |w| w.iter().map(|&k| game.0.weapons.get(&k).map_or(format!("h_{k:08x}"), |d| d.label.clone()))
                .collect::<Vec<_>>().join(", "));
            println!("squad spawn: {} as {} {from} at {:.2} (on the ground) facing {:.0} deg, weapons {weapons}", CHARACTERS[s.slot], tr.label(s.copy), s.feet,
                     s.yaw.to_degrees());
        }
        if !tr.mission {
            println!("squad member check: none (a multiplayer map)");
        }
        // (#936: on a squad deathmatch map, the pads' plates found, in the level's order)
        if throw::squad_deathmatch_map(&game.0, &current.0) {
            let plates: Vec<String> = tr.live.iter().filter(|l| tr.pads.contains(&l.t.name)).map(|l| tr.label(l.t.name)).collect();
            let plates = if plates.is_empty() { "none".to_string() } else { plates.join(", ") };
            println!("teleporter pads' plates, which don't count a bot (a squad deathmatch, #936): {plates}");
        }
        for l in &tr.live {
            if let (ClassState::Detector { volume, filter, damage, .. }, Some(m)) = (&l.state, l.t.transform) {
                let what = match volume { Volume::Plate(s) => format!("plate +-{:.1} x {:.1} x {:.1}", s.x, s.y, s.z), Volume::Sphere(r) => format!("sphere r {r}") };
                // (a damage plate's or sphere's block: what it deals a second, its falloff and its type)
                let deals = damage.map_or(String::new(), |d| format!(", deals {} a second of damage type {} (falloff {})", d.amount, d.damage_type, d.falloff));
                println!("detector {} ({}) at {:.1} x axis {:.2}: {what}{deals}, filter {}{}", tr.label(l.t.name), data::class_name(l.t.tag), m.w_axis.truncate(),
                         m.x_axis.truncate(), filter_text(filter, &tr), if l.enabled { "" } else { " (disabled)" });
            }
            // (each mover-trigger, its object and the way it moves it: play_mover_triggers.rs)
            if let ClassState::Mover(m) = &l.state {
                let object = match (l.t.objects.first(), m.object) {
                    (None, _) => "no object".to_string(),
                    (Some(&n), Some((o, at))) => format!("{} (object {o} at {:.2})", tr.label(n), at.w_axis.truncate()),
                    (Some(&n), None) => format!("{}, not a placed object", tr.label(n)),
                };
                println!("mover {}: {object}, {}{}", tr.label(l.t.name), m.describe(), if m.pending { "; its link moves it" } else { "" });
            }
        }
        for f in &tr.fires {
            println!("BF_TRIGGER_FIRE: {} to {}{} at {:.2} s", sig::name(f.signal), if f.object { "object " } else { "" }, tr.label(f.name), f.at);
        }
    }
    commands.insert_resource(tr);
}

/// A gamevar-trigger's operation, for the log (`bf::triggers::op`).
fn op_name(op: i64) -> &'static str {
    match op {
        op::EQUAL => "A == B",
        op::LESS => "A < B",
        op::LESS_EQUAL => "A <= B",
        op::GREATER => "A > B",
        op::GREATER_EQUAL => "A >= B",
        op::ASSIGN => "A",
        op::DEFAULT => "the default",
        op::ADD => "A + B",
        op::SUBTRACT => "A - B",
        op::MULTIPLY => "A x B",
        op::DIVIDE => "A / B",
        _ => "an unknown operation",
    }
}

/// A filter, for the log.
fn filter_text(f: &Filter, tr: &Triggers) -> String {
    let mut parts = vec![];
    if f.squad_types { parts.push("squad types".to_string()); }
    if f.other_types { parts.push("other types".to_string()); }
    if f.characters { parts.push("any character".to_string()); }
    if f.human { parts.push("a human player's".to_string()); }
    if f.alignment != -1 { parts.push(format!("team {}", f.alignment)); }
    if !f.objects.is_empty() { parts.push(format!("objects {}", f.objects.iter().map(|&o| tr.label(o)).collect::<Vec<_>>().join(" "))); }
    if !f.object_types.is_empty() { parts.push(format!("types {}", f.object_types.iter().map(|&o| tr.label(o)).collect::<Vec<_>>().join(" "))); }
    if parts.is_empty() { parts.push("anything".into()); }
    format!("{}{}", if f.invert { "not " } else { "" }, parts.join(", "))
}

/// The names the log uses: the scripts' (`Game::script_names`), then the editor's families
/// hashed (NAME_FAMILIES 0-999), the squad's own.
fn names(game: &Game) -> HashMap<u32, String> {
    let mut n = game.script_names.clone();
    for fam in NAME_FAMILIES {
        for k in 0..1000 {
            let s = format!("{fam}{k}");
            n.entry(h(&s)).or_insert(s);
        }
    }
    for s in ["tex", "brutus", "hawk", "flint", "tex_0", "tex_1", "brutus_0", "brutus_1", "hawk_0", "hawk_1", "flint_0", "flint_1",
              "inventory-object", "weapon-object", "game-object", "character-object", "effect-object", "world-point"] {
        n.entry(h(s)).or_insert(s.to_string());
    }
    n
}

/// BF_TRIGGER_FIRE's entries (see the module notes).
fn read_fires() -> Vec<Fire> {
    let Ok(v) = std::env::var("BF_TRIGGER_FIRE") else { return vec![] };
    v.split(';').filter_map(|e| {
        let parts: Vec<&str> = e.split(',').map(str::trim).collect();
        let first = *parts.first()?;
        let (name, object) = match first.strip_prefix('@') { Some(n) => (n, true), None => (first, false) };
        let name = match name.strip_prefix("h_") { Some(x) => u32::from_str_radix(x, 16).ok()?, None if !name.is_empty() => h(name), None => return None };
        let signal = sig::parse(parts.get(1)?)?;
        let at = parts.get(2).and_then(|s| s.parse().ok()).unwrap_or(0.0);
        Some(Fire { at, object, name, signal, done: false })
    }).collect()
}

/// The body the detectors test a character by (`BF_TRIGGER_BODY`, see the module notes).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Body {
    /// the demo's one cylinder for everyone (BODY_RADIUS, BODY_HEIGHT)
    Demo,
    /// each character's own type's `<cylinder-extents>` (`CharacterType::capsule`: type+0x1d4 radius, +0x1d8
    /// height), the demo's cylinder where the type has none
    Type,
    /// one radius and height for everyone
    Fixed(f32, f32),
}

/// `BF_TRIGGER_BODY`'s value: "type", or "<radius>,<height>" (both over 0); anything else, or unset, the demo's.
fn parse_body(v: Option<&str>) -> Body {
    let Some(v) = v.map(str::trim) else { return Body::Demo };
    if v.eq_ignore_ascii_case("type") {
        return Body::Type;
    }
    match v.split_once(',').map(|(r, t)| (r.trim().parse::<f32>(), t.trim().parse::<f32>())) {
        Some((Ok(radius), Ok(height))) if radius > 0.0 && height > 0.0 => Body::Fixed(radius, height),
        _ => Body::Demo,
    }
}

/// A character's body for the detectors, (radius, height): `BF_TRIGGER_BODY`'s, read once.
fn body_of(u: &Player, game: &Game) -> (f32, f32) {
    static BODY: std::sync::OnceLock<Body> = std::sync::OnceLock::new();
    match *BODY.get_or_init(|| parse_body(std::env::var("BF_TRIGGER_BODY").ok().as_deref())) {
        Body::Demo => (BODY_RADIUS, BODY_HEIGHT),
        Body::Fixed(r, h) => (r, h),
        Body::Type => game.character_type(u.kind).map(|t| t.capsule).filter(|c| c.radius > 0.0 && c.height > 0.0)
            .map_or((BODY_RADIUS, BODY_HEIGHT), |c| (c.radius, c.height)),
    }
}

/// The characters the detectors can see: the living player and squad (the test map's NPCs and
/// the ones the triggers spawned among them) in the world (a squad member waiting for its
/// spawn-trigger isn't yet: `Player::absent`, #222). One no trigger named gets a name of its own
/// for the detectors' occupant lists (MADE_UP_UNIT + its squad slot, or + 100 + its NPC number).
///
/// That the dead are left out is the demo's rule, **a guess**: a character that dies in a detector
/// leaves its occupants' list 0.2 s later, and the last one gone sends EMPTIED_DETECTOR (so m09_b's B0
/// and B1 damage spheres, which that detector switches, go off). The game's filter (FUN_001fb980), its
/// phantom's listener (0x1f9b60) and its occupancy (FUN_001f8db0) have no test for a dead character,
/// and the damage update FUN_001f8510 tests the dead itself, which suggests the game's list may keep a
/// body that died in the volume (#488).
fn actors(player: &Player, squad: &Squad, game: &Game) -> Vec<Actor> {
    std::iter::once((player, true)).chain(squad.0.iter().map(|m| (m, false))).filter(|(u, _)| !u.dead && !u.stand_in && !u.absent).map(|(u, human)| {
        let (radius, height) = body_of(u, game);
        Actor { name: actor_name(u), kind: u.kind, squad_type: game.character_type(u.kind).is_some_and(|t| t.player_type), human, team: i64::from(u.team),
                feet: u.position + Vec3::Y * GROUND, height, radius, bot: u.brain.as_ref().is_some_and(|b| b.is_bot()) }
    }).collect()
}

/// The name a character goes by in the detectors' occupant lists (see `actors`): its trigger
/// name, else MADE_UP_UNIT + its squad slot, or + 100 + its NPC number.
fn actor_name(u: &Player) -> u32 {
    if u.trigger_name != 0 {
        return u.trigger_name;
    }
    match u.who() {
        Who::Squad(c) => MADE_UP_UNIT + c as u32,
        Who::Npc(n, _) => MADE_UP_UNIT + 100 + n,
    }
}

/// FUN_001fb980: every part of a detector's filter passes (each as its function has it, all
/// actors being characters with a brain): the team (FUN_001fb770), the other types
/// (FUN_001fb810), the squad types (FUN_001fb850), a human player's (FUN_001fb7d0), any character
/// (FUN_001fb890), the named objects (FUN_001fb8b0) and the object types (FUN_001fb910); each
/// turned over by h_ebfd2b20.
fn passes(f: &Filter, a: &Actor) -> bool {
    let test = |on: bool, yes: bool| !on || (yes != f.invert);
    (f.alignment == -1 || ((a.team == f.alignment) != f.invert))
        && test(f.other_types, !a.squad_type)
        && test(f.squad_types, a.squad_type)
        && test(f.human, a.human)
        && test(f.characters, true)
        && test(!f.objects.is_empty(), f.objects.contains(&a.name))
        && test(!f.object_types.is_empty(), f.object_types.contains(&a.kind))
}

/// Whether a character's body (an upright cylinder of `radius` from its feet to `height`, the
/// demo's: the game tests its Ipion body against the detector's phantom) meets a detector's
/// volume at `at`: a plate's box of half-extents `size` in its frame (sampled along the body,
/// each point within the box grown by the radius), a proximity detector's sphere (the body's
/// axis within the radius plus the body's).
fn inside(volume: Volume, at: &Mat4, inv: &Mat4, a: &Actor) -> bool {
    let (lo, hi) = (a.feet + Vec3::Y * a.radius.min(a.height * 0.5), a.feet + Vec3::Y * (a.height - a.radius).max(a.height * 0.5));
    match volume {
        Volume::Plate(size) => (0..=4).any(|k| {
            let p = inv.transform_point3(lo.lerp(hi, k as f32 / 4.0));
            p.x.abs() <= size.x + a.radius && p.y.abs() <= size.y + a.radius && p.z.abs() <= size.z + a.radius
        }),
        Volume::Sphere(r) => {
            let c = at.w_axis.truncate();
            let y = c.y.clamp(lo.y, hi.y);
            Vec3::new(a.feet.x, y, a.feet.z).distance(c) <= r + a.radius
        }
    }
}

/// How far (m) a damage plate's box may be from a character's body and still count it: the
/// contact margin of Ipion's pair test (FUN_002c0fc0, which calls the phantom's listener 0x1f9b60
/// when the bodies' distance is <= 0) that the demo's cylinder lacks. A GUESS, not measured: the
/// demo stands feet 1 cm above a box's top face on sdm_m07's lava strip (feet 50.182, top
/// 50.1715), and the game's bodies are assumed to rest in contact there (no footage shows it);
/// 5 cm covers the demo's gap and is far under any box's thickness. Applied on the box's vertical
/// axis only.
const PLATE_TOUCH: f32 = 0.05;

/// Whether a character's body meets a damage plate's box (the plate detector's phantom, whose
/// listener 0x1f9b60 counts a character when one of its object or bone bodies is paired with it
/// by Ipion's FUN_002c0fc0, PID_OBJECT / PID_BONE, mindist <= 0: so a body resting on the box's
/// top face is in it). The
/// demo has no bone bodies: its stand-in is the character's cylinder, the axis from its feet to
/// `height` against the box (half-extents `size`, in its frame by `inv`) grown by the body's
/// radius sideways, as `inside` has it, and by `PLATE_TOUCH` up and down, the edges inclusive.
/// A guess standing in for the bone bodies (#487 review, B1). Returns false for a sphere: the damage
/// sphere (#488) is a proximity detector underneath and keeps `inside`'s ball test (`detector_update`).
fn touches(volume: Volume, inv: &Mat4, a: &Actor) -> bool {
    let Volume::Plate(size) = volume else { return false };
    let half = Vec3::new(size.x + a.radius, size.y + PLATE_TOUCH, size.z + a.radius);
    let (p, q) = (inv.transform_point3(a.feet), inv.transform_point3(a.feet + Vec3::Y * a.height));
    // (the slab test of the segment p-q against the grown box)
    let (mut t0, mut t1) = (0.0_f32, 1.0_f32);
    for k in 0..3 {
        let (d, lo, hi) = (q[k] - p[k], -half[k], half[k]);
        if d.abs() < 1e-9 {
            if p[k] < lo || p[k] > hi {
                return false;
            }
        } else {
            let (a0, a1) = ((lo - p[k]) / d, (hi - p[k]) / d);
            t0 = t0.max(a0.min(a1));
            t1 = t1.min(a0.max(a1));
            if t0 > t1 {
                return false;
            }
        }
    }
    true
}

/// Whether `run` stands this frame. `modal`: a modal menu holds the game's clock (`modal_pause`), or the
/// map editor's freeze does (play_editor_freeze.rs, #192);
/// `pending`: the frame brought input only `run` reads (`HintWorld::pending`). The first frame of a
/// modal pause runs and sets `stood`, the frames after it stand unless they are `pending`, and a
/// frame with no modal pause runs and clears it. (The game's own condition is any pause: see `run`.)
fn stands(modal: bool, stood: &mut bool, pending: bool) -> bool {
    if modal {
        std::mem::replace(stood, true) && !pending
    } else {
        *stood = false;
        false
    }
}

/// The triggers' frame (see the module notes): the world's events (deaths, broken objects,
/// panels, pickups, the test hook's), each trigger's update in the level file's order, then what
/// they asked of the world, the mover-triggers' poses last (`movers`: the level objects' roots, their
/// Transforms and the scenery's records they move).
#[allow(clippy::too_many_arguments)]
pub(super) fn run(mut commands: Commands, time: Res<Time>, mut tr: ResMut<Triggers>, mut events: ResMut<TriggerEvents>, mut player: ResMut<Player>,
       mut squad: ResMut<Squad>, mut game: ResMut<GameData>, map: Res<MapLevel>, mut doors: Option<ResMut<Doors>>, spawns: Option<Res<SquadSpawns>>,
       mut fx: (Option<ResMut<bf_viewer::ale_fx::AleAssets>>, ResMut<Assets<Image>>, ResMut<Assets<StandardMaterial>>),
       mut placed: Query<(&Placed, &mut Visibility)>,
       (mut hits, mut copies, mut lamps, mut blasts): (ResMut<AiHits>, ResMut<pickup_spawns::PickupCopies>, ResMut<lamps::LampsOut>, ResMut<super::effects::EffectSpawns>),
       mut campaign: ResMut<Campaign>, mut cutscenes: ResMut<script::Cutscenes>,
       (roots, mut transforms, mut scenery): (Query<(Entity, &LevelObject)>, Query<&mut Transform>, ResMut<super::scenery::Scenery>)) {
    let Some(level) = map.0.as_ref() else { return };
    if tr.live.is_empty() {
        events.0.clear();
        return;
    }
    // The game's world update (FUN_000d9a20: it delivers the triggers' events, runs their updates and
    // the scripts) doesn't run while the app is paused, whichever menu paused it: the session's step
    // is skipped (todo/40 leads 1.4), the item list's and the Squad Command menu's pauses included.
    // The demo stands this frame under the three menus #40 needs, the objectives menu, a tutorial
    // panel and the pause menu (`modal_pause`; the other two pauses still run it at dt 0, as they
    // did), so what an event started waits for the clock: the events queued stay queued, and a chain
    // in flight (a console's use, a sound it starts, a spawn) doesn't go on under the pause. The
    // LOADING cover's hold is not one: the level's start runs behind it.
    //
    // The first frame of the pause still runs, at dt 0 (`stands`; #40's re-review), and so does any
    // later frame that brings input this frame reads (`HintWorld::pending`): it reads inputs that are
    // replaced every frame and read nowhere else, the virtual buttons the frame's presses were read
    // into (`HintWorld::held`) and the AI events the frame before queued (`ai_events`), and a closed
    // panel's press, so a frame that stands loses them for good. The objectives menu takes its pause
    // in the press's own frame and the press must still reach the BACK gate (take04), also when the
    // pause menu's close hands its pause over to it in the same frame; a hit landed just before START
    // or BACK, or an AI's first sight a frame late, must still raise its hint. A voice such a frame
    // starts under the pause menu is held by `quiet` (play_pause_menu.rs).
    //
    // (The game's clock they read is kept as it stands: the panels' and the hint log's times and the
    // other readers of `tr.clock` see what they saw before the pause held `run`)
    tr.clock = player.sim_time;
    tr.player_kind = player.kind;
    tr.player_name = if super::turret_control::connected() { 0 } else { player.trigger_name };
    let pending = tr.hints.pending();
    // (the map editor's freeze stands them as a modal menu does, #192: in play, where the triggers run;
    // in edit mode they don't run at all, #230)
    if stands(modal_pause() || super::editor_freeze::on(), &mut tr.stood, pending) {
        return;
    }
    let dt = frame_dt(&time);
    // the log's clock (#503): the sim time, kept running through the controlled character's death
    tr.log_clock = match (player.dead, tr.log_dead) {
        (true, true) => tr.log_clock + dt,
        _ => tr.clock,
    };
    tr.log_dead = player.dead;
    // the population triggers' count (0x20b3c0: the world's living characters, the player and the
    // squad, the level's spawned characters among them; and without the player-controlled
    // squad's for h_e053c159): before this frame's FIRST_UPDATE, deaths, queued events and
    // BF_TRIGGER_FIRE, so a population trigger answering any of them sees this frame's counts
    tr.living = std::iter::once(&*player).chain(squad.0.iter()).filter(|u| !u.dead && !u.absent && !u.stand_in).count();
    tr.living_other = std::iter::once(&*player).chain(squad.0.iter())
        .filter(|u| !u.dead && !u.absent && !u.stand_in && !u.in_squad()).count();
    // the campaign's state, held while the triggers run (handed back at the end of `run`: no
    // return in between). Only in a mission: a multiplayer map's triggers keep their own empty
    // one, no flags (their gamevars read 0 and write nothing, as on a flag the tree lacks) and no
    // cash. That a match has none of the campaign's flags is inferred: the session's difficulty
    // getter reads 0 in a split-screen match (live, #129), which it does only without a tree or
    // without the flag (0x7c720), where the campaign's default flags would give -4. (No
    // multiplayer map's gamevar names a flag in the data: this only keeps a match off the
    // campaign's state.)
    let mission = tr.mission;
    if mission {
        std::mem::swap(&mut tr.campaign, &mut *campaign);
        tr.campaign.player_kind = player.kind;
    }
    // the level's start: FIRST_UPDATE to every script-trigger, then its update (FUN_001fe260)
    if !tr.started {
        tr.started = true;
        // (a squad made at the map's start from now on is in the world at once, play_script.rs
        // `spawns_wait`: the map editor's Shift+F5)
        script::level_started();
        for i in 0..tr.live.len() {
            if tr.live[i].t.tag == h("script-trigger") {
                tr.deliver(i, Ev::new(sig::FIRST_UPDATE, 0));
                tr.update(i, 0.0, &[]);
            }
        }
    }
    // deaths: a character's DESTROYED to its listeners (its spawn-trigger's)
    for u in std::iter::once(&*player).chain(squad.0.iter()) {
        if u.dead && u.trigger_name != 0 && tr.dead_seen.insert(u.trigger_name) {
            let n = u.trigger_name;
            tr.object_event(n, Ev { signal: sig::DESTROYED, id: 0, subject: n, data: -1 });
        }
    }
    // named breakable objects broken or dead (play_scenery.rs breaks them; one without a debris
    // list dies and stays, #263: e23's door, which opens on its own DESTROYED)
    if let Some(a) = bf_viewer::arena::arena() {
        let broke: Vec<(usize, u32)> = tr.watched.iter().copied().filter(|(i, _)| a.breakable(*i).is_some_and(|b| a.is_broken(b) || a.is_dead(b))).collect();
        for (i, n) in broke {
            if tr.broken_seen.insert(i) {
                tr.object_event(n, Ev { signal: sig::DESTROYED, id: 0, subject: n, data: -1 });
            }
        }
    }
    for e in std::mem::take(&mut events.0) {
        tr.object_event(e.from, Ev { signal: e.signal, id: 0, subject: e.subject, data: e.data });
    }
    // test hook: BF_TRIGGER_FIRE
    let now = tr.clock;
    let shown = tr.log_clock;
    let due: Vec<(bool, u32, i64)> = tr.fires.iter_mut().filter(|f| !f.done && now >= f.at).map(|f| { f.done = true; (f.object, f.name, f.signal) }).collect();
    for (object, name, signal) in due {
        if object {
            tr.object_event(name, Ev::new(signal, 0));
        } else if let Some(&i) = tr.by_name.get(&name) {
            if tr.log {
                println!("t {shown:.2}: BF_TRIGGER_FIRE {} to {} ({})", sig::name(signal), tr.label(name), data::class_name(tr.live[i].t.tag));
            }
            tr.deliver(i, Ev::new(signal, 0));
        } else {
            println!("BF_TRIGGER_FIRE: no trigger {} on this level", tr.label(name));
        }
    }
    let actors = actors(&player, &squad, &game.0);
    for i in 0..tr.live.len() {
        tr.update(i, dt, &actors);
    }
    // what they asked of the world, then the cutscenes' frame (#222, play_script.rs: the scripts
    // the triggers started, their events due now), which stops after an event whose signal asked
    // something of the world (a 103 to a spawn- or warp-trigger) for that to be done before its
    // next event: the game's signals act at once (a spawn's copy is in the world, and bound to
    // the scripts, FUN_002096e0, as its 103 returns: the opening's 119 on tex_1 at 17.106 s holds
    // the Tex its 103 at 17.091 s spawned, in the same frame)
    let none = SquadSpawns::default();
    let spawns = spawns.as_deref().unwrap_or(&none);
    let mut pass = script::Pass::First;
    loop {
        let acts = std::mem::take(&mut tr.acts);
        for a in acts {
            match a {
                Act::Anim { trigger, object, clip, backward, rate, command, looped } => {
                    let Some(d) = doors.as_deref_mut().and_then(|d| d.list.iter_mut().find(|d| d.door.name == object)) else {
                        if tr.log {
                            println!("t {shown:.2}: {}: clip h_{clip:08x} on {}: not an object the demo animates", tr.label(tr.live[trigger].t.name), tr.label(object));
                        }
                        continue;
                    };
                    if command != data::AC_PLAY && command != data::AC_RESUME {
                        if tr.log {
                            println!("t {shown:.2}: {}: anim command {command} on {}: not run (AC_PLAY and AC_RESUME only)", tr.label(tr.live[trigger].t.name), tr.label(object));
                        }
                        continue;
                    }
                    // (its sound is its sound-trigger's, which the anim-trigger's ANIM_START /
                    // ANIM_BACK_START reaches: play_sound_triggers.rs)
                    // (the clip's own clock, `DoorState::play`)
                    let opening = !backward;
                    let Played { carried, restarted } = d.play(clip, opening, rate, looped);
                    if tr.log || std::env::var("BF_DOOR_LOG").is_ok() {
                        let by = tr.label(tr.live[trigger].t.name);
                        if looped {
                            // (a loop: its clip's length over the time-scale is one lap of the clock;
                            // one that was running isn't started over, `DoorState::play`)
                            let period = d.period(clip, rate).map_or(String::new(), |p| format!(": one loop every {p:.4} s"));
                            println!("t {shown:.2}: door {} {} {} (clip h_{clip:08x} x{rate}{period}) by {by}", tr.label(object),
                                     if carried { "goes on looping" } else { "starts looping" }, if opening { "forward" } else { "backward" });
                        } else {
                            // (a clip that had ended and starts over, #545: forward from its first frame, backward
                            // from its last)
                            let again = match (restarted, opening) {
                                (false, _) => "",
                                (true, true) => " again, from its first frame",
                                (true, false) => " again, from its last frame",
                            };
                            println!("t {shown:.2}: door {} {}{again} (clip h_{clip:08x} x{rate}) by {by}", tr.label(object), if opening { "opens" } else { "closes" });
                        }
                    }
                }
                Act::Spawn { trigger, template, copy, at, fade, clone } => {
                    spawn_copy(&mut commands, &mut tr, &mut player, &mut squad, &mut game.0, level, spawns, &mut fx, &mut copies, &mut blasts, trigger, template,
                               copy, at, fade, clone);
                }
                Act::Destroy { trigger, object } => {
                    let by = tr.label(tr.live[trigger].t.name);
                    // (a character the triggers spawned; never a squad member the player can
                    // switch to: no level's destroyer lists one, and the demo's squad isn't the
                    // triggers' to take away)
                    if let Some(k) = squad.0.iter().position(|m| m.trigger_name == object && m.npc.is_some()) {
                        let mut m = squad.0.remove(k);
                        if let Some(l) = m.loaded.take() {
                            commands.entity(l.root).despawn();
                        }
                        if let Some(e) = m.slide_fx.take() {
                            commands.entity(e).despawn();
                        }
                        // (the shots on their way are counted by place in the squad)
                        hits.0.clear();
                        player.pending_hits.clear();
                        if tr.log {
                            println!("t {shown:.2}: {by} removes {}", tr.label(object));
                        }
                    } else if let Some(list) = tr.effects.remove(&object) {
                        // (an effect object taken out of the world is destroyed, its particles
                        // and lights with it: ale_fx `TakenAway`, #308)
                        for e in list {
                            commands.entity(e).try_insert(bf_viewer::ale_fx::TakenAway);
                        }
                        if tr.log {
                            println!("t {shown:.2}: {by} removes the effect {}", tr.label(object));
                        }
                    } else if std::iter::once(&*player).chain(squad.0.iter()).any(|m| m.trigger_name == object) {
                        if tr.log {
                            println!("t {shown:.2}: {by}: {} is a squad member: not removed", tr.label(object));
                        }
                    } else if let Some(i) = level.lamps.iter().position(|l| l.name == object) {
                        // a lamp (a point light-object: 1019 over 25 levels are named by a
                        // destroyer, their fixtures' DESTROYED behind a router): taken out of the
                        // world at once, FUN_00200b70 -> FUN_000db3e0 (play_lamps.rs, #308)
                        lamps.put_out(i);
                        if tr.log {
                            println!("t {shown:.2}: {by} removes the lamp {}", tr.label(object));
                        }
                    } else if let Some(i) = level.objects.iter().position(|o| o.name == object) {
                        // a placed object: no longer drawn; a breakable's collision goes with it
                        // (one with a debris list, as before #263 numbered every object with hit
                        // points)
                        for (p, mut v) in &mut placed {
                            if p.name == object {
                                *v = Visibility::Hidden;
                            }
                        }
                        let breaks = game.0.breakable(level.objects[i].kind).is_some();
                        if let Some(b) = bf_viewer::arena::arena().and_then(|a| a.breakable(i).map(|b| (a, b))) {
                            if breaks {
                                b.0.set_broken(b.1, true);
                            }
                            // (taken out of the world, FUN_000db3e0: the effects and lamps hung on
                            // it go with it, #308)
                            b.0.set_gone(b.1);
                        }
                        if tr.log {
                            println!("t {shown:.2}: {by} removes the placed {} (h_{:08x})", tr.label(object), level.objects[i].kind);
                        }
                    } else if tr.log {
                        println!("t {shown:.2}: {by}: nothing called {} to remove", tr.label(object));
                    }
                }
                Act::Warp { trigger, objects } => warp(&mut tr, trigger, &objects, level, spawns, &mut player, &mut squad),
                Act::AiGoals { trigger, objects } => ai_goals(&tr, trigger, &objects, level, spawns, &mut player, &mut squad, &game.0),
                Act::Expression { trigger, object, expression } => expression_set(&tr, trigger, object, expression, spawns, &mut player, &mut squad),
            }
        }
        if pass == script::Pass::Done {
            break;
        }
        pass = script::step(&mut cutscenes, &mut tr, &mut player, &mut squad, dt, pass);
    }
    // the mover-triggers' objects where their updates put them this frame (play_mover_triggers.rs)
    tr.put_movers(&roots, &mut transforms, &mut scenery);
    if mission {
        std::mem::swap(&mut tr.campaign, &mut *campaign);
    }
}

/// The ALE effects of a trigger's effect copy that vary with the user parameter and are run at the
/// copy's own, the game's (FUN_0008f5d0 hands it to each ALE effect an object makes, 0x2abaa0).
/// The pad's `teleport_base` (#631): its two emitters' rates are 0 at user parameter 0 (the demo
/// ran every copy there, so the pad made nothing) and 89.1 and 9.4 a second at 1; it's checked
/// against the half second take12 of #28 shows it (t 347.2-347.7 s, a blue-white dome at the lower
/// left). The three other effects trigger copies have with variants by it (scan of every level's
/// spawn-trigger templates, #631) stay at the 0.0 and the finite run they were given before:
/// e13's `s-lavalight` and `s-lavapool` (h_0d28b28c), m07_a's `shieldgen_27m` (h_10d848d5) and
/// `slava-cavern-splash` (h_1afe2d36: m02_a, m02_c, m04_a, m07_c). The game runs them at its 1
/// too; the demo draws such variants far too strongly where it has them placed (ale_fx
/// `PLACED_VARIANTS`), and none of these has been checked against footage. The same test hook,
/// BF_PLACED_FX_VARIANTS=1, runs them at the game's here too.
const RUN_AT_USER: [&str; 1] = ["teleport_base"];

/// Whether an effect object's ALE effect `e` is held to user parameter 0 and to the finite run it was
/// checked with, not run at its object's (`RUN_AT_USER`'s notes): it varies with the user parameter, it
/// isn't one of RUN_AT_USER, and BF_PLACED_FX_VARIANTS isn't set. The triggers' copies' rule
/// (`spawn_copy`), and the map editor's staying effects' (play_editor_effects.rs, #691).
pub(super) fn held_out(e: &bf_viewer::ale_fx::Compiled) -> bool {
    e.varies_with_user() && std::env::var(bf_viewer::ale_fx::PLACED_VARIANTS).is_err() && !RUN_AT_USER.contains(&e.name.as_str())
}

/// A life (s) at or past this is none, for the trigger log's sake (the copy's `AleExpire` takes
/// the life as it is). The demo's own cut: the levels write an effect object's `lifetime` as
/// 3.402823e+38, a hair under FLT_MAX as an f32 (e13's and sdm_e13's), and a few effect types'
/// max-life is 1e+22 to 1e+32 (e40's surf, shrike_merc_drip, shrike_steamvent), which the log
/// would otherwise print as a life.
const NO_LIFE: f32 = 1e20;

/// The user parameter an effect copy runs at (the object's +0xbc, which every curve of its ALE
/// effects is read at: FUN_0008f5d0, FUN_0021c330), told by which copy it is (FUN_000dfd90):
///  * a clone (FUN_000da730, a template that several spawn-triggers name, or a re-armable one):
///    the template placement's h_eec9dd8d, which the effect object's copy-from (0x21a5d0) writes
///    into +0xb8 and +0xbc, unclamped;
///  * the template itself (a spawn-trigger's last copy, at count 0): its type's h_0c88c46c, which
///    the set-up from the type gave it (0x21a1fc: FUN_0021c380, clamped to 0..1), the
///    placement's h_eec9dd8d only landing in +0xb8 (0x21c000), where a restart reads it.
/// A placement without h_eec9dd8d (none of the 2467 lacks it) gives its type's. Every farcast
/// pad runs at 1 either way (#631).
fn copy_user(type_user: f32, placement: Option<f32>, clone: bool) -> f32 {
    if clone { placement.unwrap_or(type_user) } else { type_user.clamp(0.0, 1.0) }
}

/// The squad slot the game's join gives a character a spawn-trigger just made, one of a squad type
/// (h_e78efbb2) in a mission, or why it stays outside the squad (#265): FUN_00209900 asks the player
/// manager (the world's +0xbec, vtable +0x74 = 0x8d430), which puts the copy in the first player's
/// squad (FUN_0008b400) unless a *living* member of the same type is already in it (0x8d430 reads
/// each member's type name; a dead one it takes out and replaces, which no data needs: the V-squad's
/// two come once). The controlled character counts as a member. The slot is the one the HUD's squad
/// list shows the type at, `place` (the type's h_072ab4af, 1-4: FUN_000c84e0; `SLOT_ORDER`): Cogburn
/// 4 (left), Stout 3 (bottom), Gonzales 2 (right). The demo's own refusals, which the game has no
/// need of: a type with no place (`place` outside 1-4), and a slot a member holds already, absent
/// ones included (two members can't share a `Player::character`).
fn join_slot(place: i64, kind: u32, player: &Player, squad: &Squad) -> Result<usize, String> {
    let slot = usize::try_from(place - 1).ok().and_then(|i| squad_menu::SLOT_ORDER.get(i)).copied()
        .ok_or_else(|| format!("its type has no HUD place (h_072ab4af {place})"))?;
    let members = || std::iter::once(player).chain(squad.0.iter()).filter(|u| u.in_squad());
    if members().any(|u| u.kind == kind && !u.dead) {
        return Err("a living member of its type is in the squad (0x8d430's refusal)".to_string());
    }
    if let Some(u) = members().find(|u| u.character == slot) {
        return Err(format!("{} holds slot {slot}, its type's place {place}", unit_name(u)));
    }
    Ok(slot)
}

/// A spawn-trigger's copy in the world (FUN_00209620): its template's kind decides what it is.
///  * a squad member's template (`SquadSpawns`): that member, moved to the spawn (the demo has
///    the squad in the world from the start: #102's start, see play.rs `player_at_start`); its
///    weapons are already its template's (`SquadSpawn::dress`). When the member isn't there to
///    move (the map editor's stand-in leads, or it was taken away) nothing is made: the squad
///    isn't doubled with an NPC of its own;
///  * any other character placement: a character of its type with the placement's weapons,
///    personality and team (as BF_TEST_NPC spawns a placement, #129), set to fight, facing the
///    trigger's way. One of a squad type (h_e78efbb2) in a mission joins the player's squad
///    (`join_slot`, #265: the tutorial's V-squad marines) and keeps its brain, which follows;
///  * an effect object: its effect type's ALE effects at the transform, once each, at the user
///    parameter the game gives the copy (`copy_user`: the type's, or the template placement's for a
///    clone). One whose emitters finish (the lava bursts, the farcast flashes, e40's beams) plays
///    them out and goes. One with an emitter that never does (`Compiled::endless`: the farcast-out
///    pad, `teleport_base`; a fire, a campfire, a cloud) stays, as the game's object does until its
///    life ends or a destroyer takes it away (0x21b7a0, FUN_00200b70), with the type's light effect
///    (the pad's blue lamp), its distance LOD and the placed effects' particle rules
///    (`load_placed`), #631. An effect whose curves vary with the user parameter keeps the old
///    user parameter 0 and finite run unless it's in `RUN_AT_USER`. A type with damage areas or
///    shakes has them, and its sounds, started by play_effects.rs (`EffectSpawn::of_trigger`, #782:
///    m01_a's blast that breaks the wooden door);
///  * a pickup (an inventory-object or a weapon-object, #278): a copy of it named `copy`, made
///    from its hidden model by play_pickup_spawns.rs this frame (`copies`): a power-up where the
///    transform puts it, an item on the ground under it, a weapon lying on its side there;
///  * anything else: not made (logged).
/// A character stands on the ground under the transform (`on_ground`: the place call's position
/// setter, 0x1154b0); an effect stays at the transform (a game object's place, 0x159b70, has no
/// such ray). The character's fade-in over `fade` s (char+0x734..0x73c, FUN_0011bd00) isn't
/// drawn: it appears at once.
#[allow(clippy::too_many_arguments)]
fn spawn_copy(commands: &mut Commands, tr: &mut Triggers, player: &mut Player, squad: &mut Squad, game: &mut Game, level: &Level, spawns: &SquadSpawns,
              fx: &mut (Option<ResMut<bf_viewer::ale_fx::AleAssets>>, ResMut<Assets<Image>>, ResMut<Assets<StandardMaterial>>),
              copies: &mut pickup_spawns::PickupCopies, blasts: &mut super::effects::EffectSpawns, trigger: usize, template: u32, copy: u32, at: Mat4,
              fade: f32, clone: bool) {
    let now = tr.clock;
    let shown = tr.log_clock;
    let by = tr.label(tr.live[trigger].t.name);
    let point = at.w_axis.truncate();
    let yaw = yaw_of(&at);
    // a squad member: moved there
    if let Some(s) = spawns.0.iter().find(|s| s.template == template) {
        let controlled = player.character == s.slot && player.in_squad() && !player.stand_in;
        let unit = if controlled { Some(&mut *player) } else {
            squad.0.iter_mut().find(|m| m.character == s.slot && m.in_squad())
        };
        let Some(u) = unit else {
            if tr.log {
                println!("t {shown:.2}: {by} spawns {} ({}): that squad member isn't in the world to move: nothing made", tr.label(copy), CHARACTERS[s.slot]);
            }
            return;
        };
        // (BF_TEST_GOTO's start is the controlled character's, #292: the spawn names it and brings
        // it into the world, and leaves it where the hook put it; it moved it before, so the hook's
        // start was lost on the 25 levels whose spawn-triggers place the squad at the level's
        // start: m01_b, m02_a-c, m03_a-c, m04_c, m05_a-d, m05_x, m05_y, m07_b, m07_c, m08_a, m08_b,
        // m09_b, m09_c, m09_x and m14_a-d)
        if controlled && super::test_goto().is_some() {
            u.trigger_name = copy;
            let came = std::mem::take(&mut u.absent);
            if tr.log {
                println!("t {shown:.2}: {by} spawns {} ({}) where BF_TEST_GOTO started it ({})", tr.label(copy), CHARACTERS[s.slot],
                         if came { "comes into the world" } else { "left there" });
            }
            return;
        }
        let feet = on_ground(point, world::Mover::of(controlled));
        u.position = feet - Vec3::Y * GROUND;
        u.prev_xz = feet.xz();
        u.fall_from = feet.y;
        u.yaw = yaw;
        u.cam_yaw = yaw;
        u.vy = 0.0;
        u.height = 0.0;
        u.trigger_name = copy;
        // (its follow camera cut to it: play_camera.rs `Rig::cut`)
        u.rig.cut = true;
        // (in the world now, if it was waiting for this: play.rs `player_at_start`, #222)
        let came = std::mem::take(&mut u.absent);
        if tr.log {
            println!("t {shown:.2}: {by} spawns {} ({}) at {feet:.2} (the trigger's {:.2} up) facing {:.0} deg (the squad member {}; its {fade} s \
                      fade-in not drawn)", tr.label(copy), CHARACTERS[s.slot], point.y - feet.y, yaw.to_degrees(),
                     if came { "comes into the world there" } else { "moved there" });
        }
        return;
    }
    let Some(o) = level.objects.iter().find(|o| o.name == template) else {
        if tr.log {
            println!("t {shown:.2}: {by}: its template {} isn't on this level", tr.label(template));
        }
        return;
    };
    if o.tag == h("character-object") {
        let kind = o.kind;
        let Some(t) = game.character_type(kind).cloned() else {
            if tr.log {
                println!("t {shown:.2}: {by}: no character type h_{kind:08x} loaded for {}", tr.label(template));
            }
            return;
        };
        let placement = placement_of(game, o).cloned();
        let feet = on_ground(point, world::Mover::Ai);
        let mut m = Player::new(squad_of(kind));
        m.kind = kind;
        m.position = feet - Vec3::Y * GROUND;
        m.prev_xz = feet.xz();
        m.fall_from = feet.y;
        m.yaw = yaw;
        m.cam_yaw = yaw;
        m.face_yaw = Some(yaw);
        m.team = placement.as_ref().map_or(t.ai.alignment, |p| p.team(Some(&t))).clamp(0, 9) as u8;
        // test hook (#318): BF_TEST_NO_HOSTILES=1 makes no character of another side than the
        // player's, as the #33 takes' snapshots had them (todo/33-squad-commands notes.md: every
        // spawn-trigger disarmed, every enemy killed), to stage the squad alone on a campaign level
        if std::env::var("BF_TEST_NO_HOSTILES").is_ok() && m.team != player.team {
            if tr.log {
                println!("t {shown:.2}: {by} would spawn {} ({}, team {}): BF_TEST_NO_HOSTILES, none made", tr.label(copy), game.type_label(kind), m.team);
            }
            return;
        }
        tr.npcs_made += 1;
        let id = NPC_IDS + tr.npcs_made;
        m.npc = Some(testtools::Npc { id, fight: true, face: yaw, follow: false });
        m.rng ^= id.wrapping_mul(0x9E37_79B9) | 1;
        if let Some(pl) = &placement {
            m.enemy.weapons = Some(pl.weapons.iter().map(|w| w.0).collect());
            m.enemy.personality = pl.ai.personalities[0];
        }
        m.surface = usize::MAX;
        m.trigger_name = copy;
        if tr.log {
            println!("t {shown:.2}: {by} spawns {} ({}, team {}) at {feet:.2} (the trigger's {:.2} up) facing {:.0} deg{}", tr.label(copy), game.type_label(kind),
                     m.team, point.y - feet.y, yaw.to_degrees(), if fade > 0.0 { format!(" (its {fade} s fade-in not drawn)") } else { String::new() });
        }
        // its brain: home, base goal, sight, aim (#227, play_brain.rs; FUN_002096e0)
        m.sim_time = now;
        brain::spawned(&mut m, &tr.live[trigger].t, level, &t, placement.as_ref(), feet, player.team, tr.label(copy));
        // the join (#265): a squad type's copy in a mission joins the player's squad, in the slot of
        // its type's HUD place, and keeps its brain (FUN_00209900 -> the player manager's 0x8d430
        // -> FUN_0008b400; the check h_0fa4f510 asks comes after, `Triggers::member_kept`)
        if t.player_type && tr.mission {
            match join_slot(t.footstep_type, kind, player, squad) {
                Ok(slot) => {
                    // (set before its first load: `spawn_player` loads a unit by its slot and type)
                    m.character = slot;
                    m.npc = None;
                    m.joined = true;
                    m.enemy.drops = placement.as_ref().map(|p| p.drops.clone());
                    // (its type's hit points now: `spawn_unit` sets them at the load a frame on, and the HUD's health
                    // flash would read the fall from `Player::new`'s 100 as a hit, a red face for a second)
                    m.max_health = t.hitpoints;
                    m.health = t.hitpoints;
                    testsquad::note_slot_kind(slot, kind);
                    if tr.log {
                        println!("t {shown:.2}: {by}: {} joins the squad: its place {} is the squad slot {slot} ({}'s own), its brain kept", tr.label(copy),
                                 t.footstep_type, CHARACTERS[slot]);
                    }
                    // (Reloaded's own: a saved last played marine takes control when it joins)
                    if tr.campaign.awaits_character(kind) && player.kind != kind && player.select.is_none() {
                        player.select = Some((slot, SELECT_TIME));
                        if tr.log {
                            println!("t {shown:.2}: {by}: {} is the last played character: taking control (Reloaded's own)", game.type_label(kind));
                        }
                    }
                }
                Err(why) => {
                    if tr.log {
                        println!("t {shown:.2}: {by}: {} stays outside the squad: {why}", tr.label(copy));
                    }
                }
            }
        }
        squad.0.push(m);
        return;
    }
    // a pickup: its copy at the transform (#278, play_pickup_spawns.rs)
    if o.tag == h("inventory-object") || o.tag == h("weapon-object") {
        if tr.log {
            println!("t {shown:.2}: {by} spawns {} (a copy of {}, {} h_{:08x}) at {point:.2}", tr.label(copy), tr.label(template), tr.label(o.tag), o.kind);
        }
        copies.0.push(pickup_spawns::PickupCopy { template, copy, tag: o.tag, kind: o.kind, at, by });
        return;
    }
    let effects = game.object_types.get(&o.kind).filter(|k| k.object_type == OBJECT_EFFECT).and_then(|_| game.effect_types.get(&o.kind)).cloned();
    // (each alchemy entry's creation-time and the type's max-life, FUN_00219fc0: an entry whose
    // creation-time is 0 is made at once, the others as the object's age reaches theirs, one at or
    // past the object's life never; e40's dropship beams `shrike_teleport_beam` at 0 s and
    // `shrike_teleport_grnd` at 0.5 s, type h_016e04ab, #392)
    let def = game.effect_type_defs.get(&o.kind).cloned();
    let (starts, max_life) = def.as_ref().map_or((vec![], f32::MAX), |d| (d.starts.clone(), d.max_life));
    match (effects, fx.0.as_deref_mut()) {
        (Some(list), Some(ale)) => {
            let def = def.unwrap_or_default();
            // its placement among the level's effect objects (a template is one): its life, its
            // distance in front of the camera, and the user parameter a clone of it runs at
            let placement = level.effect_objects.iter().find(|p| p.name == template);
            let user = copy_user(def.user, placement.and_then(|p| p.user), clone);
            // the object's life (+0xa4: the placement's `lifetime`, else the type's max-life,
            // 0x21a1ca / 0x21c000): its tick ends it past that (0x21b7a0)
            let life = placement.and_then(|p| p.lifetime).unwrap_or(max_life);
            let distance = placement.and_then(|p| p.distance).unwrap_or(def.distance);
            // what each ALE effect runs as: (its name hash, its creation-time, compiled, the user
            // parameter, whether it never ends)
            let mut plan = vec![];
            for (k, effect) in list.into_iter().enumerate() {
                let start = starts.get(k).copied().unwrap_or(0.0);
                if start >= max_life {
                    continue;
                }
                // with the game's particle rules (its shapes, its count once a game frame and its
                // facing: `Compiled::shapes`, `counted`, `facing`), as checked against take08's
                // lava bursts (#228: the tutorial's only effects made by triggers), which the
                // demo's half-size quads drew as a string of small blobs
                let Some(e) = ale.load_recorded_facing(game, &mut fx.1, &mut fx.2, effect) else { continue };
                // (an effect with variants by the user parameter keeps the 0.0 these copies were always
                // run at, and the rules and life they were checked with, unless it's in `RUN_AT_USER`)
                let held = held_out(&e);
                // one that never ends (the farcast pad, a fire, a campfire, a cloud) is a placed
                // effect object's kind, and runs as the placed ones do (`load_placed`: the game's
                // spawn for its emitters' shapes, none of its particles riding on it)
                let endless = e.endless() && !held;
                let e = if endless { ale.load_placed(game, &mut fx.1, &mut fx.2, effect).unwrap_or(e) } else { e };
                plan.push((effect, start, e, if held { 0.0 } else { user }, endless));
            }
            // an object that stays has its light effect run with it (the lamp over the pad: ale_fx
            // `EffectLamps`), as `spawn_placed_effects` runs the placed ones'. The game's object
            // makes the light-objects its type lists when it's made from its type (0x21a180's tail,
            // FUN_00219d00 with 0); whether the template taken as a spawn's copy does is open
            // (code-map/effects-ale.md "Open (#631)"). A finite copy keeps running without one, as
            // it was checked
            if def.light != 0 && plan.iter().any(|p| p.4) {
                if let Some(e) = ale.load_placed(game, &mut fx.1, &mut fx.2, def.light) {
                    plan.push((def.light, 0.0, e.clone(), user, e.endless()));
                }
            }
            let kept = plan.iter().filter(|p| p.4).count();
            let mut made = vec![];
            for (effect, start, e, sp, endless) in plan {
                // (one that never ends goes when its object's life ends, or the destroyer takes the
                // copy away; any other when its emitters and particles have run)
                let expire = if endless { life } else { e.duration() + start.max(0.0) };
                let seed = (point.x * 977.0 + point.z * 131.0) as u32 ^ copy ^ if effect == def.light { 0x9E37_79B9 } else { 0 };
                let mut run = bf_viewer::ale_fx::AleEffect::once(e, sp, seed);
                if endless {
                    // (the distance LOD of the type's bounding sphere, as the placed effects have it)
                    run = run.with_lod_sphere(def.bounds);
                }
                run.active = start <= 0.0;
                let mut spawned = commands.spawn((Transform::from_matrix(at), Visibility::default(), run, AleExpire(expire),
                                                  Name::new(format!("trigger effect h_{effect:08x}"))));
                if start > 0.0 {
                    spawned.insert(bf_viewer::ale_fx::StartAfter(start));
                }
                // (a camera-attached type's object is kept in front of the camera, as the placed ones)
                if endless && def.camera {
                    spawned.insert(bf_viewer::ale_fx::FollowCamera(distance));
                }
                made.push(spawned.id());
            }
            // the rest of what the copy's tick runs each frame one of its ALE slots is filled (0x21b7a0:
            // its sounds FUN_0021abe0, its damage areas FUN_0021ade0, its shakes FUN_0021b220), started
            // by play_effects.rs for a type with damage areas or shakes (#782): m01_a's blast h_1ce6167d
            // (130 EXPLOSION within 4 m, falloff 2) breaks the wooden door h_f57ff5f9 1.6 m from it, and
            // hurts whoever stands within its 4 m. 75 copies on 15 levels have such a type (a survey of
            // the levels' spawn-triggers: the scripted blasts, m09_b's blood sprays of #504; no destroyer
            // names one, and every such record ends within 3 s, so each runs its length), and their
            // sounds come with them, in 3D at the copy's place by their library entries' distances, as
            // FUN_0021abe0 asks FUN_00179250 for them. The other copies' sounds (1163 on 38 levels:
            // lava, fires, the farcast flashes) aren't played, as before: that would change those
            // levels' sound unchecked against any take, and 51 of them loop, which FUN_0021abe0 holds
            // as a managed voice for its play-length and a one-shot here doesn't. Its spawn's own frame:
            // `run` comes before `update_player`, and play_effects.rs `start_effects` after it
            let hands_on = !def.damage.is_empty() || !def.shakes.is_empty();
            if hands_on {
                blasts.0.push(super::effects::EffectSpawn::of_trigger(o.kind, point, Transform::from_matrix(at).rotation));
            }
            if tr.log {
                let stays = if kept == 0 { String::new() } else {
                    format!(", {kept} of them with no end (user parameter {user}): kept until a destroyer takes the copy away{}{}",
                            if life < NO_LIFE { format!(" or its life of {life} s ends") } else { String::new() },
                            if def.camera { format!(", kept {distance} m in front of the camera") } else { String::new() })
                };
                let work = if hands_on { format!(", its {} damage areas, {} shakes and {} sounds started", def.damage.len(), def.shakes.len(), def.sounds.len()) }
                           else { String::new() };
                println!("t {shown:.2}: {by} spawns {} (effect h_{:08x}: {} ALE effects{stays}{work}) at {point:.2}", tr.label(copy), o.kind, made.len());
            }
            tr.effects.entry(copy).or_default().extend(made);
        }
        _ => if tr.log {
            println!("t {shown:.2}: {by}: its template {} ({}, h_{:08x}) isn't a character or an effect: not made", tr.label(template), tr.label(o.tag), o.kind);
        },
    }
}

impl Triggers {
    /// Trigger `name`'s transform as it is now: where its copies spawn (FUN_00209620), where its
    /// volume is. None for a trigger the level doesn't have, or one without a transform (a
    /// router's).
    pub fn transform(&self, name: u32) -> Option<Mat4> {
        self.by_name.get(&name).and_then(|&i| self.live[i].t.transform)
    }

    /// Trigger `name` moved by a script (#392): an ATTACH_ENTITY or a START_PATH_ANIMATION moves a
    /// `trig` MARKER through its controller's setters 0x1770a0 (position) and 0x1770e0
    /// (orientation), which FUN_000d42b0 hands to the trigger's own transform, so its next copy is
    /// made there (FUN_00209620: e40's spawn-triggers under the dropship) and its volume is there
    /// (a detector's, `in_volume`). Nothing for a trigger without a transform.
    pub fn set_transform(&mut self, name: u32, m: Mat4) {
        if let Some(&i) = self.by_name.get(&name) {
            if self.live[i].t.transform.is_some() {
                self.live[i].t.transform = Some(m);
            }
        }
    }

    /// A level object moved by a script (#392, see `moved`), by the map editor's selection (#624,
    /// play_editor_follow.rs) or by a mover-trigger (#747, play_mover_triggers.rs `put_movers`):
    /// where it is now.
    pub fn object_moved(&mut self, name: u32, at: Vec3) {
        self.moved.insert(name, at);
    }

    /// Trigger `name` put at `m` with the door it goes with (#624: the map editor's selection moved,
    /// turned or deleted the door, play_editor_follow.rs): its transform, where a detector's volume is
    /// (`detector_update`), and a sound-trigger's place, where it plays without an object
    /// (`Sound::moved_to`: it keeps its transform's position from the level's start). Nothing for a
    /// trigger the level doesn't have or one without a transform.
    pub(super) fn moved_with(&mut self, name: u32, m: Mat4) {
        let Some(&i) = self.by_name.get(&name) else { return };
        if self.live[i].t.transform.is_none() {
            return;
        }
        self.live[i].t.transform = Some(m);
        if let ClassState::Sound(s) = &mut self.live[i].state {
            s.moved_to(m.w_axis.truncate());
        }
    }

    /// A name for the log (see `names`).
    fn label(&self, n: u32) -> String {
        match self.names.get(&n) {
            Some(s) => s.clone(),
            None if n == 0 => "-".into(),
            None => format!("h_{n:08x}"),
        }
    }

    /// A trigger's name and class, for the log.
    fn who(&self, i: usize) -> String {
        format!("{} ({})", self.label(self.live[i].t.name), data::class_name(self.live[i].t.tag))
    }

    /// An event's subject and data, for the log.
    fn about(&self, ev: &Ev) -> String {
        let mut s = String::new();
        if ev.subject != 0 {
            s += &format!(" [{}]", self.label(ev.subject));
        }
        if ev.data != -1 {
            s += &format!(" [data {}]", ev.data);
        }
        s
    }

    /// Which class trigger `i` runs as (its state's).
    fn kind(&self, i: usize) -> Kind {
        match self.live[i].state {
            ClassState::Other => Kind::Other,
            ClassState::Sound(_) => Kind::Sound,
            ClassState::Dialog(_) => Kind::Dialog,
            ClassState::Message(_) => Kind::Message,
            ClassState::Input { .. } => Kind::Input,
            ClassState::Menu(_) => Kind::Menu,
            ClassState::Event { .. } => Kind::Event,
            ClassState::Router { .. } => Kind::Router,
            ClassState::Timer { .. } => Kind::Timer,
            ClassState::Calc { .. } => Kind::Calc,
            ClassState::Spawn { .. } => Kind::Spawn,
            ClassState::Detector { .. } => Kind::Detector,
            ClassState::Anim { .. } => Kind::Anim,
            ClassState::Destroyer { .. } => Kind::Destroyer,
            ClassState::Gamevar { .. } => Kind::Gamevar,
            ClassState::Score { .. } => Kind::Score,
            ClassState::Script { .. } => Kind::Script,
            ClassState::Letterbox { .. } => Kind::Letterbox,
            ClassState::Warp { .. } => Kind::Warp,
            ClassState::LevelOver { .. } => Kind::LevelOver,
            ClassState::Zone { .. } => Kind::Zone,
            ClassState::Radar { .. } => Kind::Radar,
            ClassState::Relay { .. } => Kind::Relay,
            ClassState::Waypoint { .. } => Kind::Waypoint,
            ClassState::Property { .. } => Kind::Property,
            ClassState::Ai(_) => Kind::Ai,
            ClassState::Expression { .. } => Kind::Expression,
            ClassState::Mover(_) => Kind::Mover,
            ClassState::Population { .. } => Kind::Population,
        }
    }

    /// FUN_001feb60: the next of trigger `i`'s entries from `from` that answers `ev`: the same
    /// signal and match-id, used fewer times than its limit.
    fn next_entry(&self, i: usize, ev: &Ev, from: usize) -> Option<usize> {
        self.live[i].t.entries.iter().enumerate().skip(from)
            .find(|(_, e)| e.signal == ev.signal && e.match_id == ev.id && e.used < e.limit).map(|(j, _)| j)
    }

    /// 0x1fefc0: on (unless dead), every entry's use count back to 0; +0x3d bit 6 too, which
    /// puts a sound-trigger's update back in the world's loop (`sounds::Sound::listed`).
    fn enable(&mut self, i: usize) {
        let l = &mut self.live[i];
        if l.dead {
            return;
        }
        l.enabled = true;
        for e in &mut l.t.entries {
            e.used = 0;
        }
        if let ClassState::Sound(s) = &mut l.state {
            s.listed = true;
        }
    }

    /// 0x1feff0: off. A sound-trigger's own (its vtable +0x48, FUN_00206610) lets its voice play
    /// out and drops what it was waiting for (`sound_disabled`).
    fn disable(&mut self, i: usize) {
        self.live[i].enabled = false;
        if matches!(self.live[i].state, ClassState::Sound(_)) {
            self.sound_disabled(i);
        }
    }

    /// FUN_001ff0a0: `ev` to trigger `i`'s targets, while it's enabled and alive; then
    /// FUN_001ff000 for it.
    fn send(&mut self, i: usize, ev: Ev) {
        if self.live[i].dead || !self.live[i].enabled {
            return;
        }
        let targets = self.live[i].t.targets.clone();
        if self.log {
            let to: Vec<String> = targets.iter().map(|&t| self.label(t)).collect();
            println!("t {:.2}: {} sends {}{} to {}", self.log_clock, self.who(i), sig::name(ev.signal), self.about(&ev),
                     if to.is_empty() { "no one".to_string() } else { to.join(", ") });
        }
        for t in targets {
            if let Some(&k) = self.by_name.get(&t) {
                self.deliver(k, ev);
            }
        }
        self.after_event(i, &ev);
    }

    /// FUN_001ff000: after an event (not FIRST_UPDATE), h_f657f799 kills the trigger and
    /// h_1eec0e75 disables it, once each (the DESTROYED / DISABLED they send is lost: the
    /// trigger is off by then).
    fn after_event(&mut self, i: usize, ev: &Ev) {
        if ev.signal == sig::FIRST_UPDATE {
            return;
        }
        if self.live[i].die_once {
            self.live[i].die_once = false;
            self.live[i].dead = true;
            self.disable(i);
            if self.log {
                println!("t {:.2}: {} is spent (h_f657f799)", self.log_clock, self.who(i));
            }
        }
        if self.live[i].disable_once {
            self.live[i].disable_once = false;
            self.disable(i);
            if self.log {
                println!("t {:.2}: {} disables itself (h_1eec0e75)", self.log_clock, self.who(i));
            }
        }
    }

    /// FUN_001feac0: entry `j` of trigger `i` has acted on `ev`: one more use; spent with
    /// h_170a9b80, or any entry acting with h_137926ff: DISABLED to the targets, and off.
    fn entry_used(&mut self, i: usize, j: usize, ev: &Ev) {
        let e = &mut self.live[i].t.entries[j];
        e.used += 1;
        let spent = e.disable_when_spent && e.used >= e.limit;
        if spent || self.live[i].t.disable_after_entry {
            let id = self.live[i].t.id;
            self.send(i, ev.with(sig::DISABLED, id));
            self.disable(i);
            if self.log {
                println!("t {:.2}: {} disables itself ({})", self.log_clock, self.who(i), if spent { "its entry spent" } else { "h_137926ff" });
            }
        }
    }

    /// FUN_001ff0f0: trigger `i`'s base actions on `ev` (nothing while dead).
    fn base_actions(&mut self, i: usize, ev: &Ev) {
        if self.live[i].dead {
            return;
        }
        let id = self.live[i].t.id;
        let mut k = 0;
        while let Some(j) = self.next_entry(i, ev, k) {
            k = j + 1;
            let action = self.live[i].t.entries[j].action;
            let what = match action {
                act::ENABLE => {
                    self.enable(i);
                    self.send(i, ev.with(sig::ENABLED, id));
                    "enabled"
                }
                act::DISABLE => {
                    self.disable(i);
                    self.send(i, ev.with(sig::DISABLED, id));
                    "disabled"
                }
                act::TOGGLE_ENABLE => {
                    if self.live[i].enabled {
                        self.disable(i);
                        self.send(i, ev.with(sig::DISABLED, id));
                        "disabled (toggled)"
                    } else {
                        self.enable(i);
                        self.send(i, ev.with(sig::ENABLED, id));
                        "enabled (toggled)"
                    }
                }
                a if (act::USER_SIG1..=act::USER_SIG8).contains(&a) => {
                    if !self.live[i].enabled {
                        continue;
                    }
                    let n = a - act::USER_SIG1;
                    let signal = if n < 2 { sig::USER_SIGNAL1 + n } else { sig::USER_SIGNAL3 + n - 2 };
                    self.send(i, ev.with(signal, id));
                    ""
                }
                _ => continue,
            };
            if self.log && !what.is_empty() {
                println!("t {:.2}: {} {what} on {}", self.log_clock, self.who(i), sig::name(ev.signal));
            }
            self.entry_used(i, j, ev);
        }
    }

    /// A disabled trigger's answer to an event, as every class's handler has it: its base
    /// actions, then FUN_001ff000.
    fn base_and_after(&mut self, i: usize, ev: &Ev) {
        self.base_actions(i, ev);
        self.after_event(i, ev);
    }

    /// An event to trigger `i`: its class's handler (vtable +0x60).
    fn deliver(&mut self, i: usize, ev: Ev) {
        if self.depth >= MAX_DEPTH {
            if !self.deep_told {
                self.deep_told = true;
                println!("triggers: events nested {MAX_DEPTH} deep at {}: dropped", self.who(i));
            }
            return;
        }
        self.depth += 1;
        match self.kind(i) {
            Kind::Sound => self.sound(i, ev),
            Kind::Dialog => self.dialog(i, ev),
            Kind::Message => self.message(i, ev),
            Kind::Input | Kind::Event => self.counts_operate(i, ev),
            Kind::Menu => self.menu(i, ev),
            Kind::Router => self.router(i, ev),
            Kind::Timer => self.timer(i, ev),
            Kind::Calc => self.calculator(i, ev),
            Kind::Spawn => self.spawner(i, ev),
            // (a detector's handler is the base's itself: FUN_001ff0f0, vtable 0x3965a8 +0x60)
            Kind::Detector => self.base_actions(i, &ev),
            Kind::Anim => self.anim(i, ev),
            Kind::Destroyer => self.destroyer(i, ev),
            Kind::Gamevar => self.gamevar(i, ev),
            Kind::Score => self.score(i, ev),
            Kind::Script | Kind::Letterbox | Kind::Warp => self.cutscene_trigger(i, ev),
            Kind::LevelOver => self.level_over(i, ev),
            Kind::Zone => self.zone(i, ev),
            Kind::Radar => self.radar_trigger(i, ev),
            Kind::Relay => self.relay(i, ev),
            Kind::Waypoint => self.waypoint(i, ev),
            Kind::Property => self.property(i, ev),
            Kind::Ai => self.ai(i, ev),
            Kind::Expression => self.expression_trigger(i, ev),
            Kind::Mover => self.mover(i, ev),
            Kind::Population => self.population(i, ev),
            Kind::Other => self.other(i, ev),
        }
        self.depth -= 1;
    }

    /// An object's event to the triggers listening to it (FUN_001fe3d0): those that list it,
    /// and for a spawn copy those that list its spawn-trigger.
    fn object_event(&mut self, from: u32, ev: Ev) {
        let mut to: Vec<usize> = self.listeners.get(&from).cloned().unwrap_or_default();
        if let Some(t) = self.copy_of.get(&from) {
            to.extend(self.copy_listeners.get(t).cloned().unwrap_or_default());
        }
        if self.log {
            let list: Vec<String> = to.iter().map(|&k| self.label(self.live[k].t.name)).collect();
            println!("t {:.2}: object {} sends {}{} to {}", self.log_clock, self.label(from), sig::name(ev.signal), self.about(&ev),
                     if list.is_empty() { "no one".to_string() } else { list.join(", ") });
        }
        for k in to {
            self.deliver(k, ev);
        }
    }

    /// 0x208fc0: a router.
    fn router(&mut self, i: usize, ev: Ev) {
        if ev.signal == sig::FIRST_UPDATE {
            return;
        }
        if !self.live[i].enabled {
            return self.base_and_after(i, &ev);
        }
        let ClassState::Router { filters, out_signal } = self.live[i].state else { return };
        if !filters {
            return self.send(i, ev);
        }
        let mut k = 0;
        while let Some(j) = self.next_entry(i, &ev, k) {
            k = j + 1;
            if self.live[i].t.entries[j].action != act::OPERATE {
                self.base_and_after(i, &ev);
                continue;
            }
            self.send(i, if out_signal == -1 { ev } else { Ev { signal: out_signal, ..ev } });
            self.entry_used(i, j, &ev);
        }
    }

    /// 0x200190: a timer.
    fn timer(&mut self, i: usize, ev: Ev) {
        if !self.live[i].enabled {
            return self.base_and_after(i, &ev);
        }
        let mut k = 0;
        while let Some(j) = self.next_entry(i, &ev, k) {
            k = j + 1;
            let action = self.live[i].t.entries[j].action;
            let ClassState::Timer { running, current, initial, subject, .. } = &mut self.live[i].state else { return };
            let what = match action {
                act::OPERATE => {
                    if ev.subject != 0 { *subject = ev.subject; }
                    *running = true;
                    format!("starts ({current:.2} s left)")
                }
                act::TIMER_FULL_RESET => {
                    if ev.subject != 0 { *subject = ev.subject; }
                    *current = *initial;
                    *running = false;
                    "stops and reloads".into()
                }
                act::RESET_COUNTDOWN_TIME => {
                    if ev.subject != 0 { *subject = ev.subject; }
                    *current = *initial;
                    "reloads".into()
                }
                act::DISPLAY_TIMER | act::UNDISPLAY_TIMER => String::new(),
                _ => {
                    self.base_and_after(i, &ev);
                    continue;
                }
            };
            if self.log && !what.is_empty() {
                println!("t {:.2}: {} {what} on {}", self.log_clock, self.who(i), sig::name(ev.signal));
            }
            self.entry_used(i, j, &ev);
        }
    }

    /// 0x1ff5f0: a calculator.
    fn calculator(&mut self, i: usize, ev: Ev) {
        if !self.live[i].enabled {
            return self.base_and_after(i, &ev);
        }
        if self.live[i].dead {
            return;
        }
        let id = self.live[i].t.id;
        let mut k = 0;
        while let Some(j) = self.next_entry(i, &ev, k) {
            k = j + 1;
            let (action, step) = (self.live[i].t.entries[j].action, self.live[i].t.entries[j].value());
            let ClassState::Calc { counter, .. } = &mut self.live[i].state else { return };
            match action {
                act::INC_COUNTER => *counter += 1,
                act::DEC_COUNTER => *counter -= 1,
                act::MODIFY_COUNTER => *counter += step,
                act::SET_COUNTER_FROM_SIG_DATA => *counter = ev.data,
                _ => {
                    self.base_and_after(i, &ev);
                    continue;
                }
            }
            self.entry_used(i, j, &ev);
            let ClassState::Calc { counter, target, test } = self.live[i].state else { return };
            // (compared as unsigned: jae / jbe / ja / jb at 0x1ff6da-0x1ff702)
            let (c, t) = (counter as u32, target as u32);
            let pass = match test { 0 => c == t, 1 => c < t, 2 => c > t, 3 => c <= t, 4 => c >= t, _ => false };
            if self.log {
                println!("t {:.2}: {} {} on {}: {counter} (target {target}, test {test}): {}", self.log_clock, self.who(i), act::name(action),
                         sig::name(ev.signal), if pass { "true" } else { "false" });
            }
            let out = Ev { signal: sig::CALCULATOR, id, subject: ev.subject, data: counter };
            if pass {
                self.send(i, out);
                self.send(i, Ev { signal: sig::TRUE, ..out });
            } else {
                self.send(i, Ev { signal: sig::FALSE, ..out });
            }
        }
    }

    /// 0x209ac0: a spawn-trigger.
    fn spawner(&mut self, i: usize, ev: Ev) {
        if !self.live[i].enabled {
            return self.base_and_after(i, &ev);
        }
        let mut k = 0;
        while let Some(j) = self.next_entry(i, &ev, k) {
            k = j + 1;
            let action = self.live[i].t.entries[j].action;
            let ClassState::Spawn { armed, rearm, delay, .. } = self.live[i].state else { return };
            match action {
                act::OPERATE => {
                    if delay >= MIN_DELAY {
                        if let ClassState::Spawn { pending, .. } = &mut self.live[i].state {
                            *pending = delay;
                        }
                        if self.log {
                            println!("t {:.2}: {} spawns in {delay:.2} s", self.log_clock, self.who(i));
                        }
                    } else if armed {
                        self.spawn(i);
                    } else if self.log {
                        println!("t {:.2}: {} on {}: not armed (spawned already)", self.log_clock, self.who(i), sig::name(ev.signal));
                    }
                }
                act::SPAWN_RESET => {
                    if let (true, ClassState::Spawn { armed, .. }) = (rearm, &mut self.live[i].state) {
                        *armed = true;
                    }
                }
                _ => {
                    self.base_and_after(i, &ev);
                    continue;
                }
            }
            self.entry_used(i, j, &ev);
        }
    }

    /// FUN_000dfd90's choice for a spawn of `template`: a clone (a new character, set up by
    /// FUN_0012f440) while its count less one isn't 0, or always for a count of -1 (a re-armable
    /// trigger's), else the template itself (`template_uses`).
    fn takes_clone(&mut self, template: u32) -> bool {
        match self.template_uses.get_mut(&template) {
            Some(n) if *n == -1 => true,
            Some(n) => {
                *n -= 1;
                *n != 0
            }
            None => true,
        }
    }

    /// FUN_00209900, on spawn-trigger `i`'s copy of a squad-type character (`member`) in a
    /// mission (and with the session's +0xcc byte 0, as it is in play). The game first joins the
    /// copy to the player's squad (the player manager's 0x8d430, FUN_0008b400; refused only when
    /// a living member of its type is in the squad: `spawn_copy`'s `join_slot` does that, #265),
    /// and then checks: the demo checks here, before the copy is made, which gives the same
    /// result wherever the data has a squad-type spawn (a refused join leaves the copy in the
    /// world outside the squad with no check at all: an extra marine at a farcast after the
    /// V-squad joined, code-read, not filmed). A clone has set its type's member flag on its
    /// set-up first (FUN_0012f440, the session's +0xbc). With h_0fa4f510 (`check`) the copy is
    /// kept if the session counts it in the squad (+0xb8, 0x83ee0: `Campaign::in_squad`, the
    /// save-game slots), else taken away at once: its +0x144(1), a death (FUN_00112830 clears its
    /// type's flag), its hit points to 0 (FUN_0010f830), out of the world (its vtable +0xa0), and
    /// no SPAWNED goes out. Without h_0fa4f510 its type's flag is set (+0xbc) and it's kept. So
    /// the tutorial's three start marines (re-armable spawns: clones), whose save-game slots
    /// aren't alive, don't come with Tex's farcast (take03-09: never seen) and leave their flags
    /// 0; the V-squad's (h_0fa4f510 false, take11) come, join and set theirs (take11's
    /// `1|0|1|1`).
    fn member_kept(&mut self, i: usize, member: Option<u32>, check: bool, clone: bool) -> bool {
        let Some(kind) = member.filter(|_| self.mission) else { return true };
        let (t, who) = (self.clock, self.label(self.live[i].t.name));
        if clone {
            self.campaign.set_member(kind, true, &format!("FUN_0012f440: {who}'s copy set up"), t);
        }
        if !check {
            self.campaign.set_member(kind, true, &format!("FUN_00209900: {who} has no h_0fa4f510"), t);
            return true;
        }
        let kept = self.campaign.in_squad(kind);
        if !kept {
            self.campaign.set_member(kind, false, &format!("FUN_00112830: {who}'s copy taken away"), t);
        }
        kept
    }

    /// FUN_002099e0: spawn-trigger `i` makes its copy: no longer armed; a template the level
    /// has gives a copy (a clone or the template itself, `takes_clone`), which sends SPAWNED to
    /// its listeners (FUN_002096e0) unless FUN_00209900 took it away (`member_kept`), and the
    /// trigger sends OPERATED with it to its targets.
    fn spawn(&mut self, i: usize) {
        let (template, fade, rearm, copy_name, member, check) = match &mut self.live[i].state {
            ClassState::Spawn { armed, rearm, template, copy_name, fade, member, check, .. } => {
                *armed = false;
                (*template, *fade, *rearm, *copy_name, *member, *check)
            }
            _ => return,
        };
        if template == 0 || !self.known.contains(&template) {
            if self.log {
                println!("t {:.2}: {}: its template {} isn't on this level: no copy", self.log_clock, self.who(i), self.label(template));
            }
            return;
        }
        let clone = self.takes_clone(template);
        // (a re-armable trigger names its copies nothing, FUN_00209620; they get one here)
        let copy = if !rearm && copy_name != 0 { copy_name } else {
            self.copies_made += 1;
            MADE_UP_COPY + self.copies_made
        };
        if let ClassState::Spawn { copy: current, .. } = &mut self.live[i].state {
            *current = copy;
        }
        self.copy_of.insert(copy, i);
        let Some(at) = self.live[i].t.transform else { return };
        if self.member_kept(i, member, check, clone) {
            self.acts.push(Act::Spawn { trigger: i, template, copy, at, fade, clone });
            self.object_event(copy, Ev::new(sig::SPAWNED, 0));
        } else if self.log {
            println!("t {:.2}: {}: its copy {} ({}) is taken away at once: the session doesn't count it in the squad (FUN_00209900, 0x83ee0)",
                     self.log_clock, self.who(i), self.label(copy), self.campaign.path_name(&[member.unwrap_or(0)]));
        }
        self.send(i, Ev { signal: sig::OPERATED, id: 0, subject: copy, data: -1 });
    }

    /// 0x204d00: an anim-trigger.
    fn anim(&mut self, i: usize, ev: Ev) {
        if !self.live[i].enabled {
            return self.base_and_after(i, &ev);
        }
        let mut k = 0;
        while let Some(j) = self.next_entry(i, &ev, k) {
            k = j + 1;
            if self.live[i].t.entries[j].action != act::OPERATE {
                self.base_and_after(i, &ev);
                continue;
            }
            self.play(i, j);
            self.entry_used(i, j, &ev);
        }
    }

    /// FUN_00204bb0: anim entry `j` of trigger `i` plays on its first object: ANIM_START when it
    /// starts forward after playing backward (or plays another mode), ANIM_BACK_START when it
    /// starts backward after playing forward, for AC_PLAY / AC_RESUME; the clip goes to the world.
    fn play(&mut self, i: usize, j: usize) {
        if !self.live[i].enabled {
            return;
        }
        let Some(&object) = self.live[i].t.objects.first() else { return };
        let e = &self.live[i].t.entries[j];
        let (command, mode, clip, rate, looped) = (e.anim_command(), e.anim_mode(), e.anim_clip(), e.time_scale(), e.anim_loops());
        let backward = mode >= data::AM_BACKWARD;
        if command == data::AC_PLAY || command == data::AC_RESUME {
            let ClassState::Anim { backward: last } = &mut self.live[i].state else { return };
            let signal = match mode {
                0 if *last => { *last = false; Some(sig::ANIM_START) }
                0 => None,
                data::AM_BACKWARD if !*last => { *last = true; Some(sig::ANIM_BACK_START) }
                data::AM_BACKWARD => None,
                _ => Some(sig::ANIM_START),
            };
            if let Some(s) = signal {
                self.send(i, Ev::new(s, 0));
            }
        }
        self.acts.push(Act::Anim { trigger: i, object, clip, backward, rate, command, looped });
    }

    /// 0x200d70: a destroyer (its handler goes on to its entries once its base actions have
    /// enabled it).
    fn destroyer(&mut self, i: usize, ev: Ev) {
        if !self.live[i].enabled {
            self.base_and_after(i, &ev);
            if !self.live[i].enabled {
                return;
            }
        }
        let mut k = 0;
        while let Some(j) = self.next_entry(i, &ev, k) {
            k = j + 1;
            if self.live[i].t.entries[j].action != act::OPERATE {
                self.base_and_after(i, &ev);
                continue;
            }
            if let ClassState::Destroyer { pending } = &mut self.live[i].state {
                *pending = true;
            }
            self.entry_used(i, j, &ev);
        }
    }

    /// 0x201310: a subject relay (h_0cb602d0, #278). Disabled, its base actions (FUN_001ff0f0,
    /// FUN_001ff000). Enabled, its entries aren't read: an event with a subject binds the subject
    /// to each of its targets (FUN_001fe6c0, `bind`: they listen to it from now on), goes on to
    /// them (FUN_001ff0a0), and without h_f49c30af the binding is undone (FUN_001fea10, `unbind`);
    /// an event without a subject goes nowhere. On the multiplayer maps a pickup spawn-trigger
    /// sends its OPERATED (the copy as the subject) through one to the timer that respawns it (644
    /// of their 716 relays; triggers/subject-relays.md "Subject relays" counts the rest): sdm_e34's
    /// STAMINA POWER, h_f069b2c2 -> h_f106c777 -> timer h_0021e47f (30 s), which so hears the
    /// copy's PICKUP_OBJECT. The teleporter pads' plates go through one to a warp-trigger (the
    /// occupant becomes what it warps; #236's).
    fn relay(&mut self, i: usize, ev: Ev) {
        if !self.live[i].enabled {
            return self.base_and_after(i, &ev);
        }
        if ev.subject == 0 {
            return;
        }
        let ClassState::Relay { keep } = self.live[i].state else { return };
        let targets: Vec<usize> = self.live[i].t.targets.iter().filter_map(|t| self.by_name.get(t).copied()).collect();
        for &k in &targets {
            self.bind(k, ev.subject);
        }
        if self.log {
            println!("t {:.2}: {} binds {} to {}{}", self.log_clock, self.who(i), self.label(ev.subject),
                     targets.iter().map(|&k| self.label(self.live[k].t.name)).collect::<Vec<_>>().join(", "), if keep { "" } else { " (for this event)" });
        }
        self.send(i, ev);
        if !keep {
            for &k in &targets {
                self.unbind(k, ev.subject);
            }
        }
    }

    /// FUN_001fe6c0: trigger `k` takes `object` as its first object and listens to it (the
    /// object's vtable +0x100 adds it to its listeners), its old first object no longer heard
    /// (FUN_001fb020's object loses it: FUN_000e0950).
    fn bind(&mut self, k: usize, object: u32) {
        let objects = &mut self.live[k].t.objects;
        let old = objects.first().copied();
        match objects.first_mut() {
            Some(first) => *first = object,
            None => objects.push(object),
        }
        if let Some(o) = old.filter(|&o| o != object) {
            if let Some(list) = self.listeners.get_mut(&o) {
                list.retain(|&x| x != k);
            }
        }
        let list = self.listeners.entry(object).or_default();
        if !list.contains(&k) {
            list.push(k);
        }
    }

    /// FUN_001fea10 (EAX the trigger): trigger `k` no longer has `object`: with fewer than two
    /// objects its first is cleared (FUN_001fe6c0 with none), else that one is taken out of its
    /// list (FUN_001facd0); either way the object stops being heard.
    fn unbind(&mut self, k: usize, object: u32) {
        let objects = &mut self.live[k].t.objects;
        if objects.len() < 2 {
            objects.clear();
        } else {
            objects.retain(|&o| o != object);
        }
        if let Some(list) = self.listeners.get_mut(&object) {
            list.retain(|&x| x != k);
        }
    }

    /// FUN_00233b90: the next random float in [0, 1).
    fn random(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(RANDOM_MUL).wrapping_add(RANDOM_ADD);
        f32::from_bits((self.seed >> 9) | 0x3F80_0000) - 1.0
    }

    /// FUN_001ffb80: a gamevar operand's value, `data` the event's (its +0x10 read as a float):
    /// a game flag's value as a float (0 without it), the constant, random x the constant, the
    /// data, or floor(random x the constant); then 1 - it if inverted.
    fn operand(&mut self, o: &Operand, data: f32) -> f32 {
        let v = match o.kind {
            operand::GAMEFLAG => self.campaign.flags.value(&o.path).map_or(0.0, |v| v.as_f32()),
            operand::CONSTANT => o.constant,
            operand::RANDOM => self.random() * o.constant,
            operand::SIGNAL_DATA => data,
            operand::RANDOM_INT => (self.random() * o.constant).floor(),
            _ => 0.0,
        };
        if o.invert { 1.0 - v } else { v }
    }

    /// 0x1ffc40: a gamevar-trigger. OPERATE: its operation on A and B (evaluated in the handler's
    /// order, which only random operands notice), the entry counted (FUN_001feac0: an entry that
    /// disables the trigger silences the sends after it), the result turned over if `out` is
    /// inverted, then written: to `out`'s flag (FUN_00077eb0; a path the flags lack writes
    /// nothing), kept as `out`'s constant, or neither (the other kinds). VALUE_CHANGED goes to
    /// the targets when the result isn't the value it replaced (always for those that keep
    /// nothing), then TRUE when the result isn't 0 (|r| >= 1e-6), else FALSE; both with the
    /// result as their data and the event's subject.
    fn gamevar(&mut self, i: usize, ev: Ev) {
        if !self.live[i].enabled {
            return self.base_and_after(i, &ev);
        }
        if self.live[i].dead {
            return;
        }
        let id = self.live[i].t.id;
        let mut k = 0;
        while let Some(j) = self.next_entry(i, &ev, k) {
            k = j + 1;
            if self.live[i].t.entries[j].action != act::OPERATE {
                self.base_and_after(i, &ev);
                continue;
            }
            let ClassState::Gamevar { op, operands } = &self.live[i].state else { return };
            let (op, operands) = (*op, operands.clone());
            let data = f32::from_bits(ev.data as u32);
            let a = |tr: &mut Self| tr.operand(&operands[1], data);
            let b = |tr: &mut Self| tr.operand(&operands[2], data);
            let truth = |x: bool| if x { 1.0 } else { 0.0 };
            let result = match op {
                op::EQUAL => { let vb = b(self); let va = a(self); truth((va - vb).abs() < GAMEVAR_EQUAL) }
                op::LESS => { let va = a(self); truth(va < b(self)) }
                op::LESS_EQUAL => { let va = a(self); truth(va <= b(self)) }
                op::GREATER => { let va = a(self); truth(va > b(self)) }
                op::GREATER_EQUAL => { let va = a(self); truth(va >= b(self)) }
                op::ASSIGN => a(self),
                op::DEFAULT => match operands[0].kind {
                    operand::GAMEFLAG => self.campaign.flags.get(&operands[0].path).map_or(0.0, |(_, d)| d.as_f32()),
                    _ => 0.0,
                },
                op::ADD => { let vb = b(self); vb + a(self) }
                op::SUBTRACT => { let va = a(self); va - b(self) }
                op::MULTIPLY => { let vb = b(self); a(self) * vb }
                op::DIVIDE => { let vb = b(self); if vb == 0.0 { f32::MAX } else { a(self) / vb } }
                _ => 0.0,
            };
            self.entry_used(i, j, &ev);
            let out = &operands[0];
            let result = if out.invert { 1.0 - result } else { result };
            let why = format!("{} {} on {}", self.who(i), op_name(op), sig::name(ev.signal));
            let changed = match out.kind {
                operand::GAMEFLAG => match self.campaign.write(&out.path, result, &why, self.clock) {
                    Some((old, _)) => result != old.as_f32(),
                    None => true,
                },
                operand::CONSTANT => match &mut self.live[i].state {
                    ClassState::Gamevar { operands, .. } => {
                        let old = std::mem::replace(&mut operands[0].constant, result);
                        result != old
                    }
                    _ => true,
                },
                _ => true,
            };
            if self.log {
                println!("t {:.2}: {why}: {result}{}", self.log_clock, if changed { " (changed)" } else { "" });
            }
            let ev_out = Ev { signal: sig::VALUE_CHANGED, id, subject: ev.subject, data: i64::from(result.to_bits() as i32) };
            if changed {
                self.send(i, ev_out);
            }
            self.send(i, Ev { signal: if result.abs() < GAMEVAR_ZERO { sig::FALSE } else { sig::TRUE }, ..ev_out });
        }
    }

    /// 0x20ba00: a score-trigger. OPERATE, in a campaign (the campaign mode, world+0xc4c, with its
    /// squad): its amount, x 1 + 0.1 x the difficulty with h_11819686 (0x20baaa-0x20bad5), to the
    /// squad's cash under its key with h_08f457d8, else the null name (FUN_0005c5e0); then the
    /// entry counted.
    fn score(&mut self, i: usize, ev: Ev) {
        if !self.live[i].enabled {
            return self.base_and_after(i, &ev);
        }
        let mut k = 0;
        while let Some(j) = self.next_entry(i, &ev, k) {
            k = j + 1;
            if self.live[i].t.entries[j].action != act::OPERATE {
                self.base_and_after(i, &ev);
                continue;
            }
            let ClassState::Score { amount, key, keyed, scaled } = self.live[i].state else { return };
            if self.campaign.in_mission {
                let scale = if scaled { self.campaign.cash_scale() } else { 1.0 };
                let why = format!("{} on {}: {amount} x {scale:.2}", self.who(i), sig::name(ev.signal));
                if self.log {
                    println!("t {:.2}: {why}: {:+.0} to the squad's cash", self.log_clock, amount * scale);
                }
                self.campaign.add_cash(if keyed { key } else { 0 }, amount * scale, &why, self.clock);
                // (FUN_0005c5e0 then takes a popup on each player's cash display, always the
                // player's own: green "+ 3000", whoever the objective was done by)
                self.campaign.show(amount * scale, true, self.clock);
            } else if self.log {
                println!("t {:.2}: {} on {}: no campaign, no cash", self.log_clock, self.who(i), sig::name(ev.signal));
            }
            self.entry_used(i, j, &ev);
        }
    }

    /// 0x20b3c0: a population trigger (h_f7db632b). Disabled, its base actions. Enabled, each
    /// entry that answers: OPERATE counts the world's living characters (the ones in a
    /// player-controlled squad left out when h_e053c159 is set: `living_other` else `living`)
    /// and sends TRUE when that count is at most `threshold` (h_f8246c0e) else FALSE, with its own
    /// id and the event's subject and data (`ev.with`), then counts the use; any other action is
    /// the base's (FUN_001ff0f0, then FUN_001ff000). m03_c's chain after Kingman's death asks a
    /// threshold-0 one whether any other living character is left (the "associates" part).
    fn population(&mut self, i: usize, ev: Ev) {
        if !self.live[i].enabled {
            return self.base_and_after(i, &ev);
        }
        let mut k = 0;
        while let Some(j) = self.next_entry(i, &ev, k) {
            k = j + 1;
            if self.live[i].t.entries[j].action != act::OPERATE {
                self.base_and_after(i, &ev);
                continue;
            }
            let ClassState::Population { threshold, skip_squad } = self.live[i].state else { return };
            let count = if skip_squad { self.living_other } else { self.living };
            let pass = count as i64 <= threshold;
            if self.log {
                println!("t {:.2}: {} OPERATE on {}: {count} living characters{} (threshold {threshold}): {}", self.log_clock, self.who(i),
                         sig::name(ev.signal), if skip_squad { " outside the player's squad" } else { "" }, if pass { "true" } else { "false" });
            }
            let id = self.live[i].t.id;
            self.send(i, ev.with(if pass { sig::TRUE } else { sig::FALSE }, id));
            self.entry_used(i, j, &ev);
        }
    }

    /// A class not run: its base actions as every handler has them; its own actions counted as
    /// used, as its handler counts them. A turret-trigger's OPERATE is its own (`operate_turret`,
    /// 0x200f50), its other actions the base's: e05's h_fceb51ee and h_1a873115, on a special
    /// use's USE_OBJECT through their routers (#145; their entries answer 14 only, so the use's
    /// start, BEFORE_USE_OBJECT, reaches none).
    fn other(&mut self, i: usize, ev: Ev) {
        if !self.live[i].enabled {
            return self.base_and_after(i, &ev);
        }
        let mut k = 0;
        while let Some(j) = self.next_entry(i, &ev, k) {
            k = j + 1;
            let action = self.live[i].t.entries[j].action;
            if matches!(action, act::ENABLE | act::DISABLE | act::TOGGLE_ENABLE) || (act::USER_SIG1..=act::USER_SIG8).contains(&action) {
                self.base_and_after(i, &ev);
                continue;
            }
            if action == act::OPERATE && self.live[i].t.tag == h("turret-trigger") {
                self.operate_turret(i, &ev);
            }
            self.entry_used(i, j, &ev);
        }
    }

    /// A turret-trigger's OPERATE (0x200f50, #476; leads2 section 1.1): its subject must be a
    /// character a player controls (a class 3 subject with a player slot, 0x8cf60: the demo's one
    /// player, `player_name`); an AI's use gives nobody anything (#145 take13: an ordered Hawk's
    /// bypass runs this and FUN_0008a560 never does). Then its first object (h_0b6b92ba,
    /// FUN_001fb020) is taken over (`TurretTake`, FUN_0008a560 at 0x20108b), unless another player
    /// already runs it (its controller's +0x1c: play_turret_control.rs refuses one it runs).
    /// Nothing here asks whether the object is a turret; every turret-trigger in the data names
    /// one. The entry is counted either way (`other`, FUN_001feac0).
    fn operate_turret(&mut self, i: usize, ev: &Ev) {
        let object = self.live[i].t.objects.first().copied();
        let player = ev.subject != 0 && ev.subject == self.player_name;
        match object.filter(|_| player) {
            Some(turret) => {
                self.turret_takes.push(TurretTake { trigger: self.live[i].t.name, turret, subject: ev.subject });
                if self.log {
                    println!("t {:.2}: {} OPERATE on {} from {}: the player takes {} over", self.log_clock, self.who(i), sig::name(ev.signal),
                             self.label(ev.subject), self.label(turret));
                }
            }
            None if self.log => {
                let why = if player { "it names no object" } else { "no player controls its subject" };
                println!("t {:.2}: {} OPERATE on {} from {}: {why}, nothing", self.log_clock, self.who(i), sig::name(ev.signal), self.label(ev.subject));
            }
            None => {}
        }
    }

    /// The turret-triggers' take-overs since last taken (play_turret_control.rs runs them).
    pub(super) fn take_turrets(&mut self) -> Vec<TurretTake> {
        std::mem::take(&mut self.turret_takes)
    }

    /// Whether virtual button `vb` is on this frame on the pad (play_hints.rs `HintWorld::on`: a
    /// press button the frame it goes down): the turret controller's Y (play_turret_control.rs; its A
    /// too until #826, `pad_press` since) and the hummer's righting's Y (play_vehicles.rs).
    pub(super) fn button(&self, vb: i64) -> bool {
        self.hints.on(vb)
    }

    /// Whether a pad's button for virtual button `vb` went down this frame, the keyboard's keys for it left out (play_hints.rs
    /// `HintWorld::pad_press`): the get-out's pad button (#826: a turret's A, a vehicle's X; E is the keyboard's).
    pub(super) fn pad_press(&self, vb: i64) -> bool {
        self.hints.pad_press(vb)
    }

    /// 0x204a30: an ai-trigger (#428). Disabled, its base actions; enabled, each entry that answers: OPERATE
    /// fires it (FUN_00203830 at 0x204aa8: its goal list to its objects' brains, `Act::AiGoals`, which `run`
    /// carries out after the updates, the objects as they are now) and counts the use (FUN_001feac0); any
    /// other action is the base's (FUN_001ff0f0, then FUN_001ff000).
    fn ai(&mut self, i: usize, ev: Ev) {
        if !self.live[i].enabled {
            return self.base_and_after(i, &ev);
        }
        let mut k = 0;
        while let Some(j) = self.next_entry(i, &ev, k) {
            k = j + 1;
            if self.live[i].t.entries[j].action != act::OPERATE {
                self.base_and_after(i, &ev);
                continue;
            }
            let objects = self.live[i].t.objects.clone();
            if self.log {
                let to: Vec<String> = objects.iter().map(|&o| self.label(o)).collect();
                println!("t {:.2}: {} OPERATE on {}: its goal list to {}", self.log_clock, self.who(i), sig::name(ev.signal),
                         if to.is_empty() { "no object".to_string() } else { to.join(", ") });
            }
            self.acts.push(Act::AiGoals { trigger: i, objects });
            self.entry_used(i, j, &ev);
        }
    }

    /// 0x204ae0: an ai-trigger's update. Until its FIRST_UPDATE has gone (+0x3d bit 5), one with h_074c8d0d
    /// empties its objects list (0x204aec-0x204b21: FUN_000e1ac0, then one empty handle, FUN_0020c180), so it
    /// acts only on a subject a relay binds to it (FUN_001fe6c0, `bind`), the objects it lists no longer
    /// heard; then the base update (FUN_001fe610).
    fn ai_update(&mut self, i: usize) {
        let empties = matches!(&self.live[i].state, ClassState::Ai(ai) if ai.no_objects);
        if empties && !self.live[i].first_done && !self.live[i].t.objects.is_empty() {
            for o in std::mem::take(&mut self.live[i].t.objects) {
                if let Some(list) = self.listeners.get_mut(&o) {
                    list.retain(|&x| x != i);
                }
                if let Some(list) = self.by_name.get(&o).copied().and_then(|k| self.copy_listeners.get_mut(&k)) {
                    list.retain(|&x| x != i);
                }
            }
            if self.log {
                println!("t {:.2}: {} empties its objects list (h_074c8d0d)", self.log_clock, self.who(i));
            }
        }
        self.base_update(i);
    }

    /// FUN_001fe660: FIRST_UPDATE to the trigger itself, once.
    fn first_update(&mut self, i: usize) {
        if self.live[i].first_done {
            return;
        }
        self.live[i].first_done = true;
        let id = self.live[i].t.id;
        self.deliver(i, Ev::new(sig::FIRST_UPDATE, id));
    }

    /// FUN_001fe610: the base update: FIRST_UPDATE while enabled.
    fn base_update(&mut self, i: usize) {
        if self.live[i].enabled {
            self.first_update(i);
        }
    }

    /// Trigger `i`'s update (vtable +0x1c) over `dt` s.
    fn update(&mut self, i: usize, dt: f32, actors: &[Actor]) {
        match self.kind(i) {
            Kind::Sound => self.sound_update(i, dt),
            Kind::Dialog => self.dialog_update(i),
            Kind::Input => self.input_update(i),
            Kind::Menu => self.menu_update(i),
            Kind::Event => self.event_update(i),
            Kind::Detector => self.detector_update(i, dt, actors),
            Kind::Timer => self.timer_update(i, dt),
            Kind::Spawn => self.spawn_update(i, dt),
            Kind::Destroyer => self.destroyer_update(i),
            Kind::Ai => self.ai_update(i),
            Kind::Mover => self.mover_update(i, dt),
            _ => self.base_update(i),
        }
    }

    /// 0x2002f0: a running timer counts down while enabled; at 0 TIMER_PULSE to its targets
    /// (with the subject its OPERATE came with), then it stops and reloads (h_f92b0b15) or
    /// reloads (enable-looping), else stays at 0 until reset.
    fn timer_update(&mut self, i: usize, dt: f32) {
        self.base_update(i);
        if !self.live[i].enabled {
            return;
        }
        let ClassState::Timer { running, looping, stops, initial, current, subject } = &mut self.live[i].state else { return };
        if !*running || *current <= 0.0 {
            return;
        }
        *current -= dt;
        if *current > 0.0 {
            return;
        }
        *current = 0.0;
        let (looping, stops, initial, subject) = (*looping, *stops, *initial, *subject);
        self.send(i, Ev { signal: sig::TIMER_PULSE, id: 0, subject, data: -1 });
        let ClassState::Timer { running, current, .. } = &mut self.live[i].state else { return };
        if stops {
            *running = false;
            *current = initial;
        }
        if looping {
            *current = initial;
        }
    }

    /// 0x209bd0: a spawn-trigger's delay runs while it's enabled; at 0 it spawns if armed.
    fn spawn_update(&mut self, i: usize, dt: f32) {
        self.base_update(i);
        if !self.live[i].enabled {
            return;
        }
        let ClassState::Spawn { pending, armed, .. } = &mut self.live[i].state else { return };
        if *pending <= 0.0 {
            return;
        }
        *pending -= dt;
        if *pending <= 0.0 && *armed {
            self.spawn(i);
        }
    }

    /// 0x200e40: a destroyer's OPERATE done: its objects removed (a listed spawn-trigger's
    /// copy: FUN_00200d00), then it's off (its DISABLED lost).
    fn destroyer_update(&mut self, i: usize) {
        self.base_update(i);
        let ClassState::Destroyer { pending } = &mut self.live[i].state else { return };
        if !*pending {
            return;
        }
        *pending = false;
        for o in self.live[i].t.objects.clone() {
            let object = match self.by_name.get(&o).map(|&k| &self.live[k].state) {
                Some(ClassState::Spawn { copy, .. }) => *copy,
                Some(_) => continue,
                None => o,
            };
            if object != 0 {
                self.acts.push(Act::Destroy { trigger: i, object });
            }
        }
        self.disable(i);
    }

    /// FUN_001f9680: a detector's update. Enabled: its FIRST_UPDATE, then who's in it now
    /// (FUN_001f94e0: the actors its filter admits in its volume) and its occupancy
    /// (FUN_001f8db0). Disabled with h_e25d95e3: the occupancy alone, silent. Else nothing.
    fn detector_update(&mut self, i: usize, dt: f32, actors: &[Actor]) {
        // (a damage plate or sphere off: enabled again, its victims start again, play_damage_plate.rs)
        if !self.live[i].enabled {
            self.plates_on.remove(&i);
        }
        let silent = if self.live[i].enabled {
            self.first_update(i);
            false
        } else {
            match &self.live[i].state {
                ClassState::Detector { keep: true, .. } => true,
                _ => return,
            }
        };
        let Some(at) = self.live[i].t.transform else { return };
        let ClassState::Detector { volume, filter, damage, .. } = &self.live[i].state else { return };
        let inv = at.inverse();
        // (a damage plate's occupants are the bodies that touch its box, `touches`; every other
        // detector's, a plain plate detector's box and a proximity detector's or a damage sphere's
        // ball, keep `inside`: the body's axis against the volume. `touches` is for the damage
        // plates' boxes alone)
        let touching = damage.is_some() && matches!(volume, Volume::Plate(_));
        let hit = |a: &Actor| if touching { touches(*volume, &inv, a) } else { inside(*volume, &at, &inv, a) };
        // (#936: a squad deathmatch's teleporter pads don't count a bot, `Triggers::pads`)
        let pad = self.pads.contains(&self.live[i].t.name);
        let now: Vec<u32> = actors.iter().filter(|a| !(pad && a.bot) && passes(filter, a) && hit(a)).map(|a| a.name).collect();
        self.occupancy(i, dt, &now, silent);
        // a damage plate or sphere, enabled: its occupants hurt (the plate's update 0x1fa990, the
        // sphere's 0x1fa7e0: both run FUN_001f8510 after the detector's)
        if self.live[i].enabled {
            self.plate_damage(i, dt, actors);
        }
    }

    /// FUN_001f8db0: a detector's occupants against who's in it `now`: one in for 0.1 s sends
    /// ENTER_DETECTOR (with ENTER_DETECTOR_FIRST when nobody was counted in before) and its own
    /// ENTER_DETECTOR_TO_SELF; one out for 0.2 s (in sum) leaves, sending EXIT_DETECTOR and
    /// EXIT_DETECTOR_TO_SELF, or, silent, enabling the detector; the last one gone sends
    /// EMPTIED_DETECTOR.
    fn occupancy(&mut self, i: usize, dt: f32, now: &[u32], silent: bool) {
        let id = self.live[i].t.id;
        let ClassState::Detector { occupants, .. } = &mut self.live[i].state else { return };
        if occupants.is_empty() && now.is_empty() {
            return;
        }
        let first = !occupants.iter().any(|o| o.inside >= ENTER_TIME || o.inside == -1.0);
        let mut left = vec![];
        for o in occupants.iter_mut() {
            if o.inside >= 0.0 {
                o.inside += dt;
            }
            if now.contains(&o.name) {
                continue;
            }
            o.absent += dt;
            if o.absent >= EXIT_TIME {
                left.push(o.name);
            }
        }
        let mut entered = vec![];
        for &n in now {
            match occupants.iter_mut().find(|o| o.name == n) {
                Some(o) => {
                    if o.inside >= ENTER_TIME {
                        o.inside = -1.0;
                        if !silent {
                            entered.push(n);
                        }
                    }
                }
                None => occupants.push(Occupant { name: n, inside: 0.0, absent: 0.0 }),
            }
        }
        let had = !occupants.is_empty();
        occupants.retain(|o| !left.contains(&o.name));
        let empty = occupants.is_empty();
        let mut exits = vec![];
        for n in left {
            if silent {
                self.enable(i);
                if self.log {
                    println!("t {:.2}: {} enables itself: {} left it (h_e25d95e3)", self.log_clock, self.who(i), self.label(n));
                }
            } else {
                exits.push(n);
            }
        }
        for n in entered {
            let ev = Ev { signal: sig::ENTER_DETECTOR, id, subject: n, data: -1 };
            self.send(i, ev);
            if first {
                self.send(i, Ev { signal: sig::ENTER_FIRST, ..ev });
            }
            self.deliver(i, Ev { signal: sig::ENTER_TO_SELF, ..ev });
        }
        for n in exits {
            let ev = Ev { signal: sig::EXIT_DETECTOR, id, subject: n, data: -1 };
            self.send(i, ev);
            self.deliver(i, Ev { signal: sig::EXIT_TO_SELF, ..ev });
        }
        if had && empty {
            self.send(i, Ev { signal: sig::EMPTIED_DETECTOR, id, subject: 0, data: -1 });
        }
    }

    // ---- the cutscenes' triggers (#222): script, letterbox and warp; the scripts' signals ----

    /// A script-trigger (0x205000), a letterbox-trigger (0x207480) or a warp-trigger (0x200650):
    /// disabled, its base actions; enabled, each entry that answers: OPERATE (and a letterbox's
    /// STOP) its own, the rest the base's; the entry counted after (FUN_001feac0).
    ///  * script: its script asked to play, by the entry's `<script command>` (FUN_00204ec0, for
    ///    play_script.rs);
    ///  * letterbox: OPERATE the bars in over its show-duration (FUN_00073460), STOP out over its
    ///    hide-duration (FUN_000734b0);
    ///  * warp: its objects to its world point (FUN_00200480, `warp` in `run`).
    fn cutscene_trigger(&mut self, i: usize, ev: Ev) {
        if !self.live[i].enabled {
            return self.base_and_after(i, &ev);
        }
        let name = self.live[i].t.name;
        let mut k = 0;
        while let Some(j) = self.next_entry(i, &ev, k) {
            k = j + 1;
            let (action, command) = (self.live[i].t.entries[j].action, self.live[i].t.entries[j].script_command());
            match (&self.live[i].state, action) {
                (ClassState::Script { script }, act::OPERATE) => {
                    self.cutscene.push(script::Request::Script { trigger: name, script: *script, command, signal: ev.signal });
                }
                (ClassState::Letterbox { show, .. }, act::OPERATE) => {
                    self.cutscene.push(script::Request::Letterbox { trigger: name, show: true, secs: *show, signal: ev.signal });
                }
                (ClassState::Letterbox { hide, .. }, act::STOP) => {
                    self.cutscene.push(script::Request::Letterbox { trigger: name, show: false, secs: *hide, signal: ev.signal });
                }
                (ClassState::Warp { .. }, act::OPERATE) => {
                    let objects = self.live[i].t.objects.clone();
                    self.acts.push(Act::Warp { trigger: i, objects });
                }
                _ => {
                    self.base_and_after(i, &ev);
                    continue;
                }
            }
            if self.log {
                println!("t {:.2}: {} {} on {}", self.log_clock, self.who(i), act::name(action), sig::name(ev.signal));
            }
            self.entry_used(i, j, &ev);
        }
    }

    /// A script's 103 (0x1772b0): the signal straight to the named trigger's handler, from iD 0,
    /// with no subject and data -1. Whether the level has that trigger.
    pub(super) fn script_signal(&mut self, name: u32, signal: i64) -> bool {
        let Some(&i) = self.by_name.get(&name) else { return false };
        if self.log {
            println!("t {:.2}: a script sends {} to {}", self.log_clock, sig::name(signal), self.who(i));
        }
        self.deliver(i, Ev::new(signal, 0));
        true
    }

    /// What the script and letterbox triggers asked of the cutscenes since last taken.
    pub(super) fn take_cutscene(&mut self) -> Vec<script::Request> {
        std::mem::take(&mut self.cutscene)
    }

    /// The waypoint-trigger's handler (0x202c50): disabled, its base actions (FUN_001ff0f0, then
    /// FUN_001ff000); enabled, each entry that answers: OPERATE its own (FUN_00202ba0 on its
    /// point, play_nav.rs `waypoints`) and counted (FUN_001feac0), the rest the base's.
    fn waypoint(&mut self, i: usize, ev: Ev) {
        if !self.live[i].enabled {
            return self.base_and_after(i, &ev);
        }
        let name = self.live[i].t.name;
        let mut k = 0;
        while let Some(j) = self.next_entry(i, &ev, k) {
            k = j + 1;
            let action = self.live[i].t.entries[j].action;
            let ClassState::Waypoint { point, valid, claim } = self.live[i].state else { return };
            if action != act::OPERATE {
                self.base_and_after(i, &ev);
                continue;
            }
            self.waypoints.push(super::nav::WaypointSet { trigger: name, point, valid, claim, at: self.clock });
            if self.log {
                println!("t {:.2}: {} OPERATE on {}: its point {} set-valid {valid} h_06d92de9 {claim}", self.log_clock, self.who(i), sig::name(ev.signal),
                         self.label(point));
            }
            self.entry_used(i, j, &ev);
        }
    }

    /// The waypoint triggers' OPERATEs since last taken (play_nav.rs applies them to the graph).
    pub(super) fn take_waypoints(&mut self) -> Vec<super::nav::WaypointSet> {
        std::mem::take(&mut self.waypoints)
    }

    /// The property trigger's handler (0x20b730, #262): disabled, its base actions (FUN_001ff0f0,
    /// then FUN_001ff000); enabled, each entry that answers: OPERATE gives its first object (the
    /// head of its list, 0x20b75b-0x20b7bf) its reticule-action (`ReticuleSet`: the byte at the
    /// object's +0x79, 0x20b826) and the entry is counted (FUN_001feac0) whether the object was
    /// found or not (0x20b880); the rest the base's. A console or a panel the trigger names is no
    /// longer a use target once it's 0 (play_usables.rs).
    fn property(&mut self, i: usize, ev: Ev) {
        if !self.live[i].enabled {
            return self.base_and_after(i, &ev);
        }
        let name = self.live[i].t.name;
        let mut k = 0;
        while let Some(j) = self.next_entry(i, &ev, k) {
            k = j + 1;
            let action = self.live[i].t.entries[j].action;
            let ClassState::Property { reticule, .. } = self.live[i].state else { return };
            if action != act::OPERATE {
                self.base_and_after(i, &ev);
                continue;
            }
            if let Some(&object) = self.live[i].t.objects.first() {
                self.reticules.push(ReticuleSet { trigger: name, object, action: reticule });
                if self.log {
                    println!("t {:.2}: {} OPERATE on {}: the reticule-action of {} to {reticule}", self.log_clock, self.who(i), sig::name(ev.signal),
                             self.label(object));
                }
            }
            self.entry_used(i, j, &ev);
        }
    }

    /// The property triggers' OPERATEs since last taken (play_usables.rs applies them to the
    /// level's usable objects).
    pub(super) fn take_reticules(&mut self) -> Vec<ReticuleSet> {
        std::mem::take(&mut self.reticules)
    }

    /// 0x207030: an expression-trigger (#326). Disabled, its base actions (FUN_001ff0f0, then
    /// FUN_001ff000); enabled, each entry that answers: action 1 (OPERATE) puts the trigger's
    /// expression on the face of its first object's character (the head of the list at +0x24,
    /// 0x20708f-0x2070dd; `Act::Expression`, which `run` carries out), action 4 (STOP) does nothing
    /// but is counted, any other action is the base's (FUN_001ff0f0, then FUN_001ff000). Every entry
    /// that answers is counted (FUN_001feac0, 0x20711b) whether a character was found or not.
    /// Nothing ever sets the face back: the trigger has no timer and no second state.
    fn expression_trigger(&mut self, i: usize, ev: Ev) {
        if !self.live[i].enabled {
            return self.base_and_after(i, &ev);
        }
        let mut k = 0;
        while let Some(j) = self.next_entry(i, &ev, k) {
            k = j + 1;
            let ClassState::Expression { expression } = self.live[i].state else { return };
            match self.live[i].t.entries[j].action {
                act::OPERATE => {
                    let object = self.live[i].t.objects.first().copied();
                    if self.log {
                        println!("t {:.2}: {} OPERATE on {}: {} on {}", self.log_clock, self.who(i), sig::name(ev.signal),
                                 faces::EFE_NAMES.get(expression).copied().unwrap_or("?"), object.map_or("no object".to_string(), |o| self.label(o)));
                    }
                    if let Some(object) = object {
                        self.acts.push(Act::Expression { trigger: i, object, expression });
                    }
                    self.entry_used(i, j, &ev);
                }
                act::STOP => self.entry_used(i, j, &ev),
                _ => self.base_and_after(i, &ev),
            }
        }
    }

    /// Whether something has been asked of the world (a spawn, a warp, a door, a removal) that
    /// `run` hasn't done yet: a script's event that asked it waits for it (play_script.rs `update`).
    pub(super) fn has_acts(&self) -> bool {
        !self.acts.is_empty()
    }

    /// The name a warp-trigger's object is known by in the world: a spawn-trigger's copy (FUN_00200480
    /// warps the copy; the squad's start stands for its spawn's copy, `SquadSpawns`), else the object.
    fn warp_object(&self, o: u32, spawns: &SquadSpawns) -> u32 {
        match self.by_name.get(&o).map(|&k| &self.live[k].state) {
            Some(ClassState::Spawn { copy, .. }) if *copy != 0 => *copy,
            Some(ClassState::Spawn { .. }) => spawns.0.iter().find(|s| s.trigger == o).map_or(0, |s| s.copy),
            Some(_) => 0,
            None => o,
        }
    }
}

/// The class state of a trigger the data reader leaves to its step (`Class::Other`): the
/// cutscenes' three (#222) from their elements' own attributes (the parsers FUN_00204e40,
/// FUN_00207410, 0x200400), their constructors' values where one has none; anything else runs its
/// base actions alone.
fn cutscene_class(t: &Trigger) -> ClassState {
    let e = &t.element;
    let name = |k: u32| e.attr(k).and_then(|v| v.as_hash()).filter(|&n| n != h("")).unwrap_or(0);
    let num = |k: u32, or: f32| e.attr(k).and_then(|v| v.as_f32().or(v.as_i64().map(|i| i as f32))).unwrap_or(or);
    if t.tag == h("script-trigger") {
        ClassState::Script { script: name(h("script-name")) }
    } else if t.tag == h("letterbox-trigger") {
        ClassState::Letterbox { show: num(h("show-duration"), LETTERBOX_TIME), hide: num(h("hide-duration"), LETTERBOX_TIME) }
    } else if t.tag == h("warp-trigger") {
        ClassState::Warp { point: name(h("world-point")), fade: num(H_WARP_FADE, WARP_FADE) }
    } else {
        ClassState::Other
    }
}

/// The waypoint-trigger's element (h_10ecb459, vtable 0x395e20).
const H_WAYPOINT: u32 = WaypointTrigger::TAG;

/// A waypoint-trigger's class state from its element (the parser 0x202af0, `WaypointTrigger`).
fn waypoint_class(t: &Trigger) -> ClassState {
    let w = WaypointTrigger::of(t).unwrap_or(WaypointTrigger { point: 0, valid: -1, claim: -1 });
    ClassState::Waypoint { point: w.point, valid: w.valid, claim: w.claim }
}

/// A warp-trigger's h_0ede4719 (+0x48, its parser 0x200400): the fade-in (s) a living character
/// it warps gets (FUN_00200480: char+0x73c, the fade state +0x734 = 0): 2 on the tutorial's
/// squad warps, 0 on the rest. Not drawn (as a spawn's fade isn't).
const H_WARP_FADE: u32 = 0x0EDE_4719;
/// A warp-trigger's fade-in without an h_0ede4719 (s): its constructor's +0x48, 2.0 (0x200734).
const WARP_FADE: f32 = 2.0;
/// A letterbox-trigger's show- and hide-duration without one (s): its constructor's +0x40 and
/// +0x44, 0.5 (0x207599).
const LETTERBOX_TIME: f32 = 0.5;

/// A warp-trigger's OPERATE in the world (FUN_00200480): each of its objects (a spawn-trigger's
/// copy, `Triggers::warp_object`) to its world point. A character, if alive, stands on the ground
/// under the point (the place call's ray, `on_ground`), facing down the point's -z when it has an
/// orientation (a direction-point; the place call +0x50 with its whole transform, as a spawn's
/// copy faces its trigger's -z) and as before when not (a world-point; the position setter +0x48);
/// the controlled one's camera is cut there, kept off a wall (`camera::cut_walled`, Reloaded's own:
/// the game's eases in from the whole boom). A dead character isn't moved. The warp's fade-in
/// (h_0ede4719), +0x264 = 5.0 and FUN_0004c5e0 (an AI reset) aren't done. `objects` are the
/// trigger's as its OPERATE found them (`Act::Warp`).
///
/// The game warps the object itself, whatever it is called (FUN_00200480 takes the object the
/// relay bound, 0x201310), so an object is found by the name the detectors gave it (`actor_name`):
/// a named character by its trigger name, as before, and one no trigger names (every character of
/// a deathmatch or squad deathmatch, whose pads' relays bind the plate's occupant) by its made-up
/// name (#858; before it, a deathmatch pad warped nobody).
#[allow(clippy::too_many_arguments)]
fn warp(tr: &mut Triggers, i: usize, objects: &[u32], level: &Level, spawns: &SquadSpawns, player: &mut Player, squad: &mut Squad) {
    let shown = tr.log_clock;
    let by = tr.label(tr.live[i].t.name);
    let ClassState::Warp { point, fade } = tr.live[i].state else { return };
    let Some(p) = level.objects.iter().find(|o| o.name == point && point != 0) else {
        if tr.log {
            println!("t {shown:.2}: {by}: no world point {} on the level", tr.label(point));
        }
        return;
    };
    let at = p.transform.w_axis.truncate();
    let yaw = p.oriented.then(|| yaw_of(&p.transform));
    for &o in objects {
        let name = tr.warp_object(o, spawns);
        let Some((u, controlled)) = warp_unit(player, squad, name) else {
            if tr.log {
                println!("t {shown:.2}: {by}: {} isn't in the world to warp", tr.label(if name != 0 { name } else { o }));
            }
            continue;
        };
        if u.dead {
            continue;
        }
        let feet = on_ground(at, world::Mover::of(controlled));
        u.position = feet - Vec3::Y * GROUND;
        u.prev_xz = feet.xz();
        u.fall_from = feet.y;
        u.vy = 0.0;
        u.height = 0.0;
        if let Some(y) = yaw {
            u.yaw = y;
            u.face_yaw = Some(y);
            if controlled || u.npc.is_some() {
                u.cam_yaw = y;
            }
        }
        // (#1057: a deathmatch bot walks on the way it faces there, play_routes.rs `warped`)
        routes::warped(u, yaw);
        if controlled {
            // (the follow camera cut to the new place with its wall test, Reloaded's own, #858's review: the game's
            // warp sets no cut flag (FUN_00200480, nor the place calls FUN_001158f0 / FUN_001159c0); its camera snaps
            // at a jump of over 10 m (every arena pad's is, 13.3 m at the least) to the boom's whole length (0x70668)
            // and eases it in from there to what the wall test leaves (FUN_00070090, 0.14 s), not filmed. A plain
            // cut skips the wall test that frame (0x70339-0x70345), which showed the rock behind 5 of the arenas' 30
            // pad destinations for a frame; `cut_walled` puts the camera at the room at once, as for the first-person
            // view's suspension)
            camera::cut_walled(u);
        }
        if tr.log {
            println!("t {shown:.2}: {by} warps {} to {} at {feet:.2}{}{}", tr.label(name), tr.label(point),
                     yaw.map_or(" (keeping its facing)".to_string(), |y| format!(" facing {:.0} deg", y.to_degrees())),
                     if fade > 0.0 { format!(" (its {fade} s fade-in not drawn)") } else { String::new() });
        }
    }
}

/// The character a warp-trigger's object `name` is in the world (`warp`), and whether it's the
/// controlled one: the one the detectors know by that name (`actor_name`: its trigger name, else
/// the made-up name a character no trigger names goes by, #858), in the world (not waiting for
/// its spawn-trigger, `Player::absent`; a squad member not spawned yet has no copy to warp), the
/// controlled character unless it stands in for another (`Player::stand_in`). None for the name 0
/// (a spawn-trigger that has made no copy).
fn warp_unit<'a>(player: &'a mut Player, squad: &'a mut Squad, name: u32) -> Option<(&'a mut Player, bool)> {
    if name == 0 {
        return None;
    }
    if actor_name(player) == name && !player.stand_in {
        return (!player.absent).then_some((player, true));
    }
    squad.0.iter_mut().find(|m| actor_name(m) == name && !m.absent).map(|m| (m, false))
}

/// An ai-trigger's OPERATE in the world (FUN_00203830, #428): each of its objects as they were at the
/// OPERATE (a spawn-trigger's copy for a spawn-trigger, 0x203897-0x2038a8, as the warp's `warp_object`) that is
/// in the world with a brain gets the trigger's goal list (play_ai_triggers.rs `push`). One that isn't there,
/// or has no brain (the controlled character, the squad's AI, a placed character the demo doesn't make: e23's
/// second Supermutant h_f33d1fdf, which no spawn-trigger names), is skipped as the game skips an object whose
/// brain (vtable +0xf4) is none (0x203928).
#[allow(clippy::too_many_arguments)]
fn ai_goals(tr: &Triggers, i: usize, objects: &[u32], level: &Level, spawns: &SquadSpawns, player: &mut Player, squad: &mut Squad, game: &Game) {
    let shown = tr.log_clock;
    let by = tr.label(tr.live[i].t.name);
    let ClassState::Ai(ai) = &tr.live[i].state else { return };
    for &o in objects {
        let name = tr.warp_object(o, spawns);
        let unit = if player.trigger_name == name && name != 0 && !player.stand_in {
            (!player.absent).then_some(&mut *player)
        } else {
            squad.0.iter_mut().find(|m| m.trigger_name == name && name != 0 && !m.absent)
        };
        match unit {
            Some(u) if u.brain.is_some() && !u.dead => ai_triggers::push(u, ai, &by, level, game),
            Some(_) => {
                if tr.log {
                    println!("t {shown:.2}: {by}: {} has no brain or is dead: no goals", tr.label(name));
                }
            }
            None => {
                if tr.log {
                    println!("t {shown:.2}: {by}: {} isn't in the world: no goals", tr.label(if name != 0 { name } else { o }));
                }
            }
        }
    }
}

/// An expression-trigger's OPERATE in the world (0x207030, #326): its first object, a spawn-trigger's
/// copy (`Triggers::warp_object`, as the warp's and the ai-trigger's: the handler reads the
/// spawn-trigger's copy at +0xc4, 0x2070d1), is a character in the world whose face takes the trigger's
/// expression (`faces::expression`: the setter 0x207115) and keeps it. One that isn't there (a spawn not
/// made yet, a squad member whose copy hasn't come) gets nothing. The handler has no check of the dead
/// flag, and neither has this.
fn expression_set(tr: &Triggers, i: usize, object: u32, expression: usize, spawns: &SquadSpawns, player: &mut Player, squad: &mut Squad) {
    let shown = tr.log_clock;
    let by = tr.label(tr.live[i].t.name);
    let name = tr.warp_object(object, spawns);
    let unit = if player.trigger_name == name && name != 0 && !player.stand_in {
        (!player.absent).then_some(&mut *player)
    } else {
        squad.0.iter_mut().find(|m| m.trigger_name == name && name != 0 && !m.absent)
    };
    match unit {
        Some(u) => {
            if tr.log {
                println!("t {shown:.2}: {by}: {} takes {}", unit_name(u), faces::EFE_NAMES.get(expression).copied().unwrap_or("?"));
            }
            faces::expression(u, expression, &by);
        }
        None => {
            if tr.log {
                println!("t {shown:.2}: {by}: {} isn't in the world: no expression", tr.label(if name != 0 { name } else { object }));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A live trigger named `name` of element `tag`, enabled, answering `entries` (signal, action:
    /// every time) and sending to `targets`, in `state` (the hint side's tests use it too, play_hints.rs).
    pub(super) fn live(tag: u32, name: u32, class: Class, state: ClassState, entries: &[(i64, i64)], targets: &[u32]) -> Live {
        let entries = entries.iter().map(|&(signal, action)| data::Entry { kind: 0, signal, action, match_id: 0, disable_when_spent: false,
                                                                         limit: i64::from(i32::MAX), used: 0, extra: vec![] }).collect();
        let t = Trigger { tag, name, enabled: true, disable_after_entry: false, disable_after_event: false, die_after_event: false, dead: false, id: 0,
                          entries, targets: targets.to_vec(), objects: vec![], transform: None, class, element: Default::default() };
        Live { t, enabled: true, dead: false, die_once: false, disable_once: false, first_done: false, state }
    }

    /// `BF_TRIGGER_BODY` (#488's review): unset the demo's cylinder, `type` the characters' own, two numbers
    /// over 0 one body for all, anything else the demo's.
    #[test]
    fn the_body_hook_reads_type_or_two_numbers() {
        assert_eq!(parse_body(None), Body::Demo);
        assert_eq!(parse_body(Some("type")), Body::Type);
        assert_eq!(parse_body(Some(" Type ")), Body::Type);
        assert_eq!(parse_body(Some("0.5,2")), Body::Fixed(0.5, 2.0));
        assert_eq!(parse_body(Some("0.5, 2.0")), Body::Fixed(0.5, 2.0));
        for bad in ["", "0.5", "0,2", "0.5,-1", "a,b", "0.5,2,3"] {
            assert_eq!(parse_body(Some(bad)), Body::Demo, "{bad:?}");
        }
    }

    /// A modal pause's first frame runs the triggers (the buttons and AI events of the frame are read
    /// only there: #40's re-review), the following ones stand unless they bring input only `run`
    /// reads (`pending`), and the first frame after it runs again, as does the first of the next
    /// pause. A hand-over between two modal pauses in one frame (the pause menu closes, the BACK press
    /// of the next frame opens the objectives menu: `modal` stays true, `stood` too) is no first frame
    /// but brings the press, so it runs.
    #[test]
    fn the_first_frame_of_a_modal_pause_runs() {
        let mut stood = false;
        let frames = [false, true, true, true, false, false, true, true, false, true];
        let ran: Vec<bool> = frames.iter().map(|&m| !stands(m, &mut stood, false)).collect();
        assert_eq!(ran, [true, true, false, false, true, true, true, false, true, true]);
        // the hand-over: the pause menu's pause (frames 1-3), then the objectives menu's opens in the
        // frame the first lets go of (modal stays true), carrying the BACK press (pending)
        let mut stood = false;
        let pause = [(true, false), (true, false), (true, false), (true, true), (true, false), (false, false)];
        let ran: Vec<bool> = pause.iter().map(|&(m, p)| !stands(m, &mut stood, p)).collect();
        assert_eq!(ran, [true, false, false, true, false, true], "the first frame, the pending one, and the frame no pause holds");
        // a pending frame in the middle of a pause doesn't make the next one a first frame
        let mut stood = false;
        assert!(!stands(true, &mut stood, false));
        assert!(!stands(true, &mut stood, true));
        assert!(stands(true, &mut stood, false));
    }

    /// sdm_e34's STAMINA POWER chain (#278) cut down to its relay and timer: the spawn-trigger's
    /// OPERATED (the copy as the subject) through relay h_f106c777 (h_f49c30af) binds the copy to
    /// timer h_0021e47f, so the copy's PICKUP_OBJECT starts it (0x201310, FUN_001fe6c0); the next
    /// copy's OPERATED moves the binding to it.
    #[test]
    fn a_relay_binds_the_copy_to_its_timer() {
        let (relay, timer) = (0xF106_C777, 0x0021_E47F);
        let mut tr = Triggers::default();
        tr.live.push(live(data::H_RELAY, relay, Class::Relay { keep: true }, ClassState::Relay { keep: true }, &[(sig::OPERATED, act::OPERATE)], &[timer]));
        tr.live.push(live(h("timer-trigger"), timer, Class::Other,
                          ClassState::Timer { running: false, looping: false, stops: true, initial: 30.0, current: 30.0, subject: 0 },
                          &[(sig::PICKUP_OBJECT, act::OPERATE)], &[]));
        tr.by_name.extend([(relay, 0), (timer, 1)]);
        let copy = MADE_UP_COPY + 1;
        tr.deliver(0, Ev { signal: sig::OPERATED, id: 0, subject: copy, data: -1 });
        assert_eq!(tr.listeners.get(&copy), Some(&vec![1]));
        assert_eq!(tr.live[1].t.objects, vec![copy]);
        tr.object_event(copy, Ev { signal: sig::PICKUP_OBJECT, id: 0, subject: 0, data: -1 });
        assert!(matches!(tr.live[1].state, ClassState::Timer { running: true, .. }));
        let next = copy + 1;
        tr.deliver(0, Ev { signal: sig::OPERATED, id: 0, subject: next, data: -1 });
        assert_eq!(tr.listeners.get(&next), Some(&vec![1]));
        assert!(tr.listeners.get(&copy).is_none_or(|l| l.is_empty()));
        // (an event without a subject binds nothing)
        tr.deliver(0, Ev::new(sig::OPERATED, 0));
        assert_eq!(tr.live[1].t.objects, vec![next]);
    }

    /// #631: an effect copy's user parameter. The template itself keeps its type's (FUN_0021c380 at
    /// the set-up, clamped to 0..1), a clone takes the template placement's h_eec9dd8d as it is
    /// (0x21a5d0), and a placement without one gives its type's.
    #[test]
    fn an_effect_copys_user_parameter_is_its_types_or_its_clones_placements() {
        assert_eq!(copy_user(1.0, Some(0.0), false), 1.0, "the pad's template itself: its type's 1, whatever its placement says");
        assert_eq!(copy_user(0.0, Some(1.0), false), 0.0, "powerup_spawn's type has 0");
        assert_eq!(copy_user(1.002869, Some(1.0), false), 1.0, "clamped, as FUN_0021c380 does");
        assert_eq!(copy_user(1.0, Some(0.3), true), 0.3, "a clone: the placement's");
        assert_eq!(copy_user(0.0, Some(1.0), true), 1.0, "a clone takes the placement's 1 over its type's 0");
        assert_eq!(copy_user(1.0, None, true), 1.0, "a placement with none");
    }

    /// #392: a spawn-trigger a script moves (e40's `trigger_spawn_enemyone`, attached to the dropship)
    /// makes its next copy where it is now, not where the level placed it (FUN_00209620 reads the
    /// trigger's own transform at the spawn); a trigger without a transform isn't given one.
    #[test]
    fn a_moved_spawn_trigger_spawns_where_it_is_now() {
        let (spawn, template, router) = (0xFE9C_F606, 0x1C39_8007, 0x0202_2CE6);
        let mut tr = Triggers::default();
        let class = Class::Spawn { template, copy_name: 0, ai_point: 0, fade: 1.0, delay: 0.0, rearm: true, member_check: true };
        let state = ClassState::Spawn { armed: true, rearm: true, pending: 0.0, delay: 0.0, template, copy_name: 0, fade: 1.0, copy: 0, member: None, check: true };
        let mut l = live(h("spawn-trigger"), spawn, class, state, &[(sig::USER_SIGNAL1, act::OPERATE)], &[]);
        l.t.transform = Some(Mat4::from_translation(Vec3::new(226.34, 42.10, -33.97)));
        tr.live.push(l);
        tr.live.push(live(h("router-trigger"), router, Class::Other, ClassState::Other, &[], &[]));
        tr.by_name.extend([(spawn, 0), (router, 1)]);
        tr.known.insert(template);
        let under_the_ship = Mat4::from_translation(Vec3::new(68.32, 37.24, -24.90));
        tr.set_transform(spawn, under_the_ship);
        tr.set_transform(router, under_the_ship);
        assert_eq!((tr.transform(spawn), tr.transform(router)), (Some(under_the_ship), None));
        tr.deliver(0, Ev::new(sig::USER_SIGNAL1, 0));
        assert!(matches!(tr.acts.as_slice(), [Act::Spawn { at, .. }] if *at == under_the_ship), "the copy is made under the ship");
    }

    /// #262 (0x20b730): a property trigger's OPERATE gives its first object its reticule-action; one
    /// disabled does nothing. e34's two consoles are fed by a router that hears both (h_1bbd1197), so
    /// either's USE_OBJECT reaches both property triggers, each acting on its own console.
    #[test]
    fn a_property_trigger_takes_its_object_out_of_use() {
        let (console_a, console_b, prop_a, prop_b, router) = (0x0000_000A, 0x0000_000B, 0x0000_0010, 0x0000_0011, 0x0000_0020);
        let property = |name: u32, object: u32| {
            let mut l = live(data::H_PROPERTY, name, Class::Property { reticule: 0, flag: false, kind: 0, time: 0.0 }, ClassState::Property { reticule: 0 },
                             &[(sig::USE_OBJECT, act::OPERATE)], &[]);
            l.t.objects = vec![object];
            l
        };
        let mut tr = Triggers::default();
        tr.live.push(property(prop_a, console_a));
        tr.live.push(property(prop_b, console_b));
        tr.live.push(live(h("router-trigger"), router, Class::Router { filters: false, out_signal: -1 }, ClassState::Router { filters: false, out_signal: -1 },
                          &[], &[prop_a, prop_b]));
        tr.by_name.extend([(prop_a, 0), (prop_b, 1), (router, 2)]);
        tr.listeners.insert(console_a, vec![2, 0]);
        tr.listeners.insert(console_b, vec![2, 1]);
        tr.object_event(console_a, Ev { signal: sig::USE_OBJECT, id: 0, subject: 7, data: -1 });
        let sets: Vec<(u32, u32, i64)> = tr.take_reticules().iter().map(|r| (r.trigger, r.object, r.action)).collect();
        // (its own trigger and the router's: the other console's too; each entry counted)
        assert!(sets.contains(&(prop_a, console_a, 0)) && sets.contains(&(prop_b, console_b, 0)), "{sets:?}");
        assert_eq!(tr.live[0].t.entries[0].used, 2);
        assert!(tr.take_reticules().is_empty());
        // (a disabled one answers with its base actions only)
        tr.live[1].enabled = false;
        tr.object_event(console_b, Ev { signal: sig::USE_OBJECT, id: 0, subject: 7, data: -1 });
        assert!(tr.take_reticules().iter().all(|r| r.object != console_b));
    }

    /// #326 (0x207030): an expression-trigger's OPERATE, which e06's script sends as USER_SIGNAL1, asks for its
    /// expression on its first object's character and counts the entry; its action 4 (STOP) counts
    /// the use and asks nothing; one disabled answers with its base actions only.
    #[test]
    fn an_expression_trigger_asks_for_its_expression_on_its_first_object() {
        let (trigger, brutus_spawn, other) = (h("trigger_expression_brutus"), 0x1464_0A2E, 0x18DA_3153);
        let mut l = live(h("expression-trigger"), trigger, Class::Expression { expression: 0 }, ClassState::Expression { expression: 0 },
                         &[(sig::USER_SIGNAL1, act::OPERATE), (sig::USER_SIGNAL2, act::STOP)], &[]);
        l.t.objects = vec![brutus_spawn, other];
        let mut tr = Triggers::default();
        tr.live.push(l);
        tr.by_name.insert(trigger, 0);
        tr.deliver(0, Ev::new(sig::USER_SIGNAL1, 0));
        assert!(matches!(tr.acts.as_slice(), [Act::Expression { trigger: 0, object, expression: 0 }] if *object == brutus_spawn), "the first object only");
        assert_eq!(tr.live[0].t.entries[0].used, 1);
        // (STOP: counted, nothing asked)
        tr.acts.clear();
        tr.deliver(0, Ev::new(sig::USER_SIGNAL2, 0));
        assert!(tr.acts.is_empty());
        assert_eq!(tr.live[0].t.entries[1].used, 1);
        // (disabled: the base's actions alone, which an OPERATE isn't)
        tr.live[0].enabled = false;
        tr.deliver(0, Ev::new(sig::USER_SIGNAL1, 0));
        assert!(tr.acts.is_empty());
        // (a trigger that lists no object has nobody to ask for, and still counts the entry)
        tr.live[0].enabled = true;
        tr.live[0].t.objects.clear();
        tr.deliver(0, Ev::new(sig::USER_SIGNAL1, 0));
        assert!(tr.acts.is_empty());
        assert_eq!(tr.live[0].t.entries[0].used, 2);
    }

    /// #326: the expression reaches the character the object's spawn-trigger made: the squad's copy by its trigger
    /// name, and sets it as the game's setter does (the target the expression, the old target shown); a
    /// character whose copy isn't in the world and one whose spawn-trigger has made no copy yet get
    /// nothing, and a dead one gets it all the same (the handler has no check of the dead flag).
    #[test]
    fn an_expression_reaches_the_character_its_spawn_trigger_made() {
        let (spawn, copy) = (0x1464_0A2E, 0x7E00_0001);
        let spawner = |copy: u32| live(h("spawn-trigger"), spawn, Class::Other,
            ClassState::Spawn { armed: false, rearm: false, pending: 0.0, delay: 0.0, template: 1, copy_name: 0, fade: 0.0, copy, member: None, check: false }, &[], &[]);
        let mut tr = Triggers::default();
        tr.live.push(spawner(copy));
        tr.by_name.insert(spawn, 0);
        let (mut player, mut squad) = (Player::new(1), Squad(vec![Player::new(0)]));
        player.facial = faces::test_face();
        squad.0[0].facial = faces::test_face();
        squad.0[0].trigger_name = copy;
        let spawns = SquadSpawns::default();
        let fields = |squad: &Squad| squad.0[0].facial.expression_fields();
        expression_set(&tr, 0, spawn, 0, &spawns, &mut player, &mut squad);
        assert_eq!(fields(&squad), (0, faces::BASE));
        assert_eq!(player.facial.expression_fields(), (faces::BASE, faces::BASE), "the others' faces are theirs");
        // (not in the world: nothing; its spawn-trigger's copy not made: nothing)
        squad.0[0].facial = faces::test_face();
        squad.0[0].absent = true;
        expression_set(&tr, 0, spawn, 0, &spawns, &mut player, &mut squad);
        assert_eq!(fields(&squad), (faces::BASE, faces::BASE));
        squad.0[0].absent = false;
        tr.live[0] = spawner(0);
        expression_set(&tr, 0, spawn, 0, &spawns, &mut player, &mut squad);
        assert_eq!(fields(&squad), (faces::BASE, faces::BASE));
        // (no check of the dead flag: the handler has none)
        tr.live[0] = spawner(copy);
        squad.0[0].dead = true;
        expression_set(&tr, 0, spawn, 4, &spawns, &mut player, &mut squad);
        assert_eq!(fields(&squad), (4, faces::BASE));
    }

    /// #481: m09_b's console h_1b2a7b46 and its turret h_0bd989d6 cut down to the chain the level's
    /// data wires (the names are the BXML's; the log of `BF_TRIGGER_LOG=1` has the same lines): the
    /// console's USE_OBJECT goes through trigger_router460 to the turret-trigger h_15b4528a, whose
    /// OPERATE takes the turret over for the character the player controls, whichever it is (no skill
    /// is asked, unlike e05's consoles), at every use and for nobody else; the turret's DESTROYED goes
    /// through trigger_router627 to the property trigger h_021c48c9, which takes the console's
    /// reticule-action away (the console goes dead), and the turret-trigger, which hears the
    /// turret's DESTROYED too and answers signal 14 only, gives nobody the dead turret. The property
    /// trigger lists the console among its objects too (h_0b6b92ba in levels-m09_b.xml), so it hears
    /// every use of it, and its one entry, DESTROYED, has to leave the console alone. The console's
    /// sound-trigger and the four spawn-triggers the use router also feeds are left out: they aren't
    /// this chain.
    #[test]
    fn an_m09_console_gives_its_turret_and_dies_with_it() {
        let (console, turret, trigger, property) = (0x1B2A_7B46, 0x0BD9_89D6, 0x15B4_528A, 0x021C_48C9);
        let (use_router, death_router) = (h("trigger_router460"), h("trigger_router627"));
        let (player, other) = (0x30, 0x31);
        let router = |name: u32, targets: &[u32]| {
            live(h("router-trigger"), name, Class::Router { filters: false, out_signal: -1 }, ClassState::Router { filters: false, out_signal: -1 }, &[], targets)
        };
        let mut tr = Triggers::default();
        tr.player_name = player;
        let mut take = live(h("turret-trigger"), trigger, Class::Other, ClassState::Other, &[(sig::USE_OBJECT, act::OPERATE)], &[]);
        take.t.objects = vec![turret];
        let mut prop = live(data::H_PROPERTY, property, Class::Property { reticule: 0, flag: false, kind: 0, time: 0.0 }, ClassState::Property { reticule: 0 },
                            &[(sig::DESTROYED, act::OPERATE)], &[]);
        prop.t.objects = vec![console];
        tr.live.extend([take, prop, router(use_router, &[trigger]), router(death_router, &[property])]);
        tr.by_name.extend([(trigger, 0), (property, 1), (use_router, 2), (death_router, 3)]);
        // who hears the console, as the level has it: the use router and the property trigger (which
        // lists the console among its objects); who hears the turret: the death router and the take-over
        tr.listeners.insert(console, vec![2, 1]);
        tr.listeners.insert(turret, vec![3, 0]);
        let used = |subject: u32| Ev { signal: sig::USE_OBJECT, id: 0, subject, data: -1 };
        // the player's character uses it, twice (nothing counts a console's uses): the turret each time
        for _ in 0..2 {
            tr.object_event(console, used(player));
            let takes: Vec<(u32, u32, u32)> = tr.take_turrets().iter().map(|t| (t.trigger, t.turret, t.subject)).collect();
            assert_eq!(takes, [(trigger, turret, player)]);
        }
        // an event whose subject isn't the character the player controls gives nobody the turret: the
        // turret-trigger's own rule (0x200f50), which no use of a reticule-action 1 console meets in play
        // (the AI never uses one) but e05's ordered bypass does (#145 take13)
        tr.object_event(console, used(other));
        assert!(tr.take_turrets().is_empty());
        assert!(tr.take_reticules().is_empty(), "a use doesn't touch the console's reticule-action");
        // the turret's death: the console goes dead, the turret-trigger answers 14 only
        tr.object_event(turret, Ev { signal: sig::DESTROYED, id: 0, subject: turret, data: -1 });
        let sets: Vec<(u32, u32, i64)> = tr.take_reticules().iter().map(|r| (r.trigger, r.object, r.action)).collect();
        assert_eq!(sets, [(property, console, 0)]);
        assert!(tr.take_turrets().is_empty());
    }

    /// Without h_f49c30af the binding lasts the event only (the teleporter pads' relays,
    /// FUN_001fea10): the warp's OPERATE took its occupant as the event passed (`Act::Warp`), and
    /// it has none after.
    #[test]
    fn a_relay_without_keep_unbinds_after() {
        let (relay, warp) = (0x0000_0001, 0x0000_0002);
        let mut tr = Triggers::default();
        tr.live.push(live(data::H_RELAY, relay, Class::Relay { keep: false }, ClassState::Relay { keep: false }, &[], &[warp]));
        tr.live.push(live(h("warp-trigger"), warp, Class::Other, ClassState::Warp { point: 0, fade: 0.0 }, &[(sig::ENTER_DETECTOR, act::OPERATE)], &[]));
        tr.by_name.extend([(relay, 0), (warp, 1)]);
        tr.deliver(0, Ev { signal: sig::ENTER_DETECTOR, id: 0, subject: 7, data: -1 });
        assert!(matches!(&tr.acts[..], [Act::Warp { trigger: 1, objects }] if *objects == vec![7]));
        assert!(tr.live[1].t.objects.is_empty());
        assert!(tr.listeners.get(&7).is_none_or(|l| l.is_empty()));
    }

    /// #936: a squad deathmatch's bot is nobody to a teleporter pad's plate (`Triggers::pads`). sdm_e34's pair: the
    /// ground plate's targets are its relay (to its warp) and a router (to the far plate), the far plate's its relay and
    /// the ground plate, and each plate turns itself off as the other sends it ENTER_DETECTOR. A bot on the ground plate
    /// sets nothing off, so the far plate stays on for a player; the player is warped and turns it off as ever, and it
    /// comes on again as he leaves it. Where no pads are named (every other map) the bot is warped.
    #[test]
    fn a_squad_deathmatchs_bot_is_nobody_to_a_pads_plates() {
        let [a, relay_a, warp_a, router, b, relay_b, warp_b] = [0x201, 0x202, 0x203, 0x204, 0x205, 0x206, 0x207];
        let filter = Filter { characters: true, alignment: -1, ..Default::default() };
        let size = Vec3::new(0.75, 2.0, 0.75);
        let plate = |name: u32, targets: &[u32], x: f32| {
            let class = Class::Detector { volume: Volume::Plate(size), filter: filter.clone(), keep_when_disabled: true, phantom: 0, damage: None };
            let state = ClassState::Detector { volume: Volume::Plate(size), filter: filter.clone(), keep: true, occupants: vec![], damage: None };
            let mut p = live(h("plate-detector"), name, class, state, &[(sig::ENTER_DETECTOR, act::DISABLE)], targets);
            p.t.transform = Some(Mat4::from_translation(Vec3::X * x));
            p
        };
        let relay = |name: u32, to: u32| live(data::H_RELAY, name, Class::Relay { keep: false }, ClassState::Relay { keep: false }, &[], &[to]);
        let warp = |name: u32| live(h("warp-trigger"), name, Class::Other, ClassState::Warp { point: 0, fade: 0.0 }, &[(sig::ENTER_DETECTOR, act::OPERATE)], &[]);
        let passes_on = Class::Router { filters: false, out_signal: -1 };
        let mut tr = Triggers::default();
        tr.live = vec![plate(a, &[relay_a, router], 0.0), relay(relay_a, warp_a), warp(warp_a),
                       live(h("router-trigger"), router, passes_on, ClassState::Router { filters: false, out_signal: -1 }, &[], &[b]),
                       plate(b, &[relay_b, a], 100.0), relay(relay_b, warp_b), warp(warp_b)];
        tr.by_name = tr.live.iter().enumerate().map(|(i, l)| (l.t.name, i)).collect();
        tr.pads = HashSet::from([a, b]);
        let (bot, player) = (MADE_UP_UNIT + 100, MADE_UP_UNIT + 3);
        let actor = |name: u32, x: f32, is_bot: bool| Actor { name, kind: 0, squad_type: false, human: !is_bot, team: 0, feet: Vec3::new(x, -1.0, 0.0),
                                                              height: BODY_HEIGHT, radius: BODY_RADIUS, bot: is_bot };
        // (15 frames of both plates' updates, and the warps they asked for)
        let run = |tr: &mut Triggers, actors: &[Actor]| -> Vec<Vec<u32>> {
            for _ in 0..15 {
                tr.detector_update(0, 1.0 / 15.0, actors);
                tr.detector_update(4, 1.0 / 15.0, actors);
            }
            std::mem::take(&mut tr.acts).into_iter().filter_map(|a| match a { Act::Warp { objects, .. } => Some(objects), _ => None }).collect()
        };
        assert!(run(&mut tr, &[actor(bot, 0.0, true)]).is_empty(), "the bot isn't warped");
        assert!(tr.live[4].enabled, "and the far plate stays on");
        assert_eq!(run(&mut tr, &[actor(bot, 0.0, true), actor(player, 0.3, false)]), [vec![player]], "the player alone is, the bot beside him");
        assert!(!tr.live[4].enabled, "the far plate off, as ever");
        // (the warp put him on the far one; he walks off it: on again)
        assert!(run(&mut tr, &[actor(bot, 0.0, true), actor(player, 100.0, false)]).is_empty());
        assert!(run(&mut tr, &[actor(bot, 0.0, true), actor(player, 105.0, false)]).is_empty());
        assert!(tr.live[4].enabled);
        tr.pads.clear();
        assert_eq!(run(&mut tr, &[actor(bot, 0.0, true)]), [vec![bot]], "a deathmatch arena's bot goes by its pads");
    }

    /// #858's review: a character counted into a teleporter pad's plate while it's off (the pair's
    /// warp turned it off, and h_e25d95e3 keeps its occupants, silently) gets no ENTER_DETECTOR when
    /// the plate turns itself on as the one the warp put there leaves (FUN_001f8db0: its inside time
    /// stays at -1), however long it stands there; out 0.2 s (in sum) and back in, it gets one 0.1 s
    /// in, and the warp's OPERATE takes it: the walk's step off and back (nav.rs `PadWait`).
    #[test]
    fn a_silent_occupant_gets_no_enter_when_its_plate_comes_on() {
        let (plate, relay, warp) = (0x0000_0101, 0x0000_0102, 0x0000_0103);
        let filter = Filter { characters: true, alignment: -1, ..Default::default() };
        let size = Vec3::new(0.75, 2.0, 0.75);
        let class = Class::Detector { volume: Volume::Plate(size), filter: filter.clone(), keep_when_disabled: true, phantom: 0, damage: None };
        let state = ClassState::Detector { volume: Volume::Plate(size), filter, keep: true, occupants: vec![], damage: None };
        let mut pad = live(h("plate-detector"), plate, class, state, &[], &[relay]);
        pad.t.transform = Some(Mat4::IDENTITY);
        let mut tr = Triggers::default();
        tr.live.push(pad);
        tr.live.push(live(data::H_RELAY, relay, Class::Relay { keep: false }, ClassState::Relay { keep: false }, &[], &[warp]));
        tr.live.push(live(h("warp-trigger"), warp, Class::Other, ClassState::Warp { point: 0, fade: 0.0 }, &[(sig::ENTER_DETECTOR, act::OPERATE)], &[]));
        tr.by_name.extend([(plate, 0), (relay, 1), (warp, 2)]);
        let actor = |name: u32, x: f32| Actor { name, kind: 0, squad_type: false, human: false, team: 1, feet: Vec3::new(x, -1.0, 0.0), height: BODY_HEIGHT,
                                                radius: BODY_RADIUS, bot: false };
        let (landed, walker) = (MADE_UP_UNIT + 100, MADE_UP_UNIT + 101);
        let dt = 1.0 / 15.0;
        let warped = |tr: &mut Triggers| -> Vec<Vec<u32>> {
            std::mem::take(&mut tr.acts).into_iter().filter_map(|a| match a { Act::Warp { objects, .. } => Some(objects), _ => None }).collect()
        };
        // (the pair's warp put one on it and turned it off; the walker comes on too: both silent)
        tr.live[0].enabled = false;
        for _ in 0..15 {
            tr.detector_update(0, dt, &[actor(landed, 0.0), actor(walker, 0.3)]);
        }
        assert!(warped(&mut tr).is_empty() && !tr.live[0].enabled);
        // (the one put there walks off: out 0.2 s, the plate on again; the walker stays 2 s on it)
        for _ in 0..30 {
            tr.detector_update(0, dt, &[actor(landed, 5.0), actor(walker, 0.3)]);
        }
        assert!(tr.live[0].enabled, "on again as the one put there left");
        assert!(warped(&mut tr).is_empty(), "no ENTER for the walker counted in while it was off");
        // (the walker steps off 0.3 s, out of the box grown by its radius, and back: 0.1 s in, warped)
        for _ in 0..5 {
            tr.detector_update(0, dt, &[actor(landed, 5.0), actor(walker, 2.0)]);
        }
        assert!(warped(&mut tr).is_empty());
        for _ in 0..3 {
            tr.detector_update(0, dt, &[actor(landed, 5.0), actor(walker, 0.3)]);
        }
        assert_eq!(warped(&mut tr), [vec![walker]]);
    }

    /// #488's review: a damage sphere enabled while nobody is in it (B0's and B1's, whose victim comes
    /// in later) asks for its victims' list to start again on the frame it is enabled, not on its
    /// first hit; once an enabling, not every frame; and again after it has been off.
    #[test]
    fn a_damage_sphere_enabled_while_empty_restarts_its_victims_list() {
        let name = 0x0000_0521;
        let filter = Filter { characters: true, alignment: -1, ..Default::default() };
        let damage = Some(data::PlateDamage { amount: 20.0, falloff: 0, damage_type: 10 });
        let class = Class::Detector { volume: Volume::Sphere(5.0), filter: filter.clone(), keep_when_disabled: false, phantom: 0, damage: damage.clone() };
        let state = ClassState::Detector { volume: Volume::Sphere(5.0), filter, keep: false, occupants: vec![], damage };
        let mut sphere = live(data::H_DAMAGE_SPHERE, name, class, state, &[], &[]);
        sphere.t.transform = Some(Mat4::IDENTITY);
        let mut tr = Triggers::default();
        tr.live.push(sphere);
        tr.by_name.insert(name, 0);
        let actor = |feet: Vec3| Actor { name: 7, kind: 0, squad_type: true, human: true, team: 0, feet, height: BODY_HEIGHT, radius: BODY_RADIUS, bot: false };
        let (far, near) = (Vec3::new(30.0, -1.0, 0.0), Vec3::new(1.0, -1.0, 0.0));
        let dt = 1.0 / 15.0;
        // (enabled, nobody in it: the restart is asked at once, with no hit to carry it)
        tr.detector_update(0, dt, &[actor(far)]);
        assert_eq!(std::mem::take(&mut tr.plate_restarts).len(), 1);
        assert!(tr.plate_hits.is_empty());
        // (still enabled: not asked again, the victim stepping in or not)
        tr.detector_update(0, dt, &[actor(far)]);
        tr.detector_update(0, dt, &[actor(near)]);
        assert!(tr.plate_restarts.is_empty());
        assert_eq!(tr.plate_hits.len(), 1, "the victim in the ball is hit on its first frame in");
        // (off, then on again with the victim out of it: asked again)
        tr.live[0].enabled = false;
        tr.detector_update(0, dt, &[actor(far)]);
        assert!(tr.plate_restarts.is_empty());
        tr.live[0].enabled = true;
        tr.detector_update(0, dt, &[actor(far)]);
        assert_eq!(tr.plate_restarts.len(), 1);
    }

    /// The join (#265): Cogburn's place 4 is the left (Hawk's slot 2), Stout's 3 the bottom (Brutus's
    /// slot 0), Gonzales's 2 the right (Flint's slot 1); a type with no place in 1-4 doesn't join.
    #[test]
    fn a_squad_type_takes_the_slot_of_its_place() {
        let (tex, squad) = (Player::new(3), Squad(vec![]));
        let marine = 0xA5A5_0001;
        assert_eq!(join_slot(4, marine, &tex, &squad), Ok(2));
        assert_eq!(join_slot(3, marine, &tex, &squad), Ok(0));
        assert_eq!(join_slot(2, marine, &tex, &squad), Ok(1));
        assert!(join_slot(1, marine, &tex, &squad).is_err(), "Tex's own place is held by Tex");
        assert!(join_slot(0, marine, &tex, &squad).is_err());
        assert!(join_slot(5, marine, &tex, &squad).is_err());
    }

    /// 0x8d430 refuses a copy while a living member of its type is in the squad, the controlled
    /// character counted; a dead one is replaced (the demo's join takes the dead one's slot only when
    /// it's free, which a body in the squad doesn't leave), and a copy of another type isn't refused.
    #[test]
    fn a_living_member_of_the_type_refuses_the_join() {
        let marine = 0xA5A5_0001;
        let cogburn = || {
            let mut u = Player::new(2);
            u.kind = marine;
            u
        };
        let mut tex = Player::new(3);
        let squad = Squad(vec![cogburn()]);
        let refused = join_slot(3, marine, &tex, &squad);
        assert!(refused.as_ref().is_err_and(|e| e.contains("living member")), "{refused:?}");
        // (the controlled character counts too)
        tex.kind = marine;
        assert!(join_slot(3, marine, &tex, &Squad(vec![])).is_err());
        // (another type is not refused by it)
        assert_eq!(join_slot(3, 0xA5A5_0002, &Player::new(3), &squad), Ok(0));
        // (a dead one doesn't refuse; its slot still counts as held)
        let mut dead = cogburn();
        dead.dead = true;
        let refused = join_slot(4, marine, &Player::new(3), &Squad(vec![dead]));
        assert!(refused.as_ref().is_err_and(|e| e.contains("holds slot 2")), "{refused:?}");
    }

    /// The demo's own refusal: a slot a member holds (an absent one included) isn't given away, and
    /// a test map NPC or a level character outside the squad holds none.
    #[test]
    fn a_held_slot_is_not_given_away() {
        let marine = 0xA5A5_0001;
        let mut hawk = Player::new(2);
        hawk.absent = true;
        let squad = Squad(vec![hawk]);
        let refused = join_slot(4, marine, &Player::new(3), &squad);
        assert!(refused.as_ref().is_err_and(|e| e.contains("holds slot 2")), "{refused:?}");
        let mut npc = Player::new(2);
        npc.npc = Some(testtools::Npc { id: 1, fight: true, face: 0.0, follow: false });
        assert_eq!(join_slot(4, marine, &Player::new(3), &Squad(vec![npc])), Ok(2));
    }

    /// 0x20b3c0: a population trigger counts the living characters and sends TRUE when its count is
    /// at most its threshold, else FALSE, with its own id (its entry's match-id here); with
    /// h_e053c159 it counts only the characters outside the player-controlled squad. m03_c's five
    /// threshold-0 triggers pass once no other living character is left.
    #[test]
    fn a_population_trigger_counts_the_living_characters() {
        let (pop, target) = (0x00B3_2F46, 0xE04E_CAC1);
        let mut tr = Triggers::default();
        let mut pop_live = live(data::H_POPULATION, pop, Class::Population { threshold: 0, skip_squad: true },
                                ClassState::Population { threshold: 0, skip_squad: true },
                                &[(sig::TIMER_PULSE, act::OPERATE), (sig::DESTROYED, act::OPERATE)], &[target]);
        pop_live.t.id = 7;
        tr.live.push(pop_live);
        let mut target_live = live(h("timer-trigger"), target, Class::Other, ClassState::Other,
                                   &[(sig::TRUE, act::OPERATE), (sig::FALSE, act::OPERATE)], &[]);
        for e in &mut target_live.t.entries {
            e.match_id = 7;
        }
        tr.live.push(target_live);
        tr.by_name.extend([(pop, 0), (target, 1)]);
        let used = |tr: &Triggers| (tr.live[1].t.entries[0].used, tr.live[1].t.entries[1].used);
        let (mut living, mut living_other) = (5, 2);
        tr.living = living;
        tr.living_other = living_other;
        let mut ev = Ev { signal: sig::TIMER_PULSE, id: 0, subject: 42, data: -1 };
        // two others alive, threshold 0, skip squad: FALSE (the event keeps its subject and data)
        tr.deliver(0, ev);
        assert_eq!(used(&tr), (0, 1));
        // none other alive: TRUE
        (living, living_other) = (5, 0);
        tr.living = living;
        tr.living_other = living_other;
        tr.live[1].t.entries.iter_mut().for_each(|e| e.used = 0);
        ev.subject = 43;
        tr.deliver(0, ev);
        assert_eq!(used(&tr), (1, 0));
        // threshold 50: two others is at most 50: TRUE; without the squad skip the three squad
        // characters count too, so a threshold of 0 fails with the same others
        tr.live[0].state = ClassState::Population { threshold: 50, skip_squad: true };
        tr.living_other = 2;
        tr.live[1].t.entries.iter_mut().for_each(|e| e.used = 0);
        tr.deliver(0, ev);
        assert_eq!(used(&tr), (1, 0));
        tr.live[0].state = ClassState::Population { threshold: 0, skip_squad: false };
        tr.living = 3;
        tr.living_other = 0;
        tr.live[1].t.entries.iter_mut().for_each(|e| e.used = 0);
        tr.deliver(0, ev);
        assert_eq!(used(&tr), (0, 1));
        // DESTROYED (a death's event) is counted with the same current counts: none other alive
        // at threshold 0 is TRUE
        tr.live[0].state = ClassState::Population { threshold: 0, skip_squad: true };
        tr.living = 4;
        tr.living_other = 0;
        tr.live[1].t.entries.iter_mut().for_each(|e| e.used = 0);
        ev.signal = sig::DESTROYED;
        tr.deliver(0, ev);
        assert_eq!(used(&tr), (1, 0));
    }

    /// #858: a warp finds its object by the name the detectors know it by (`actor_name`): a
    /// character no trigger names (a deathmatch's player and bots, whose pads' relays bind the
    /// plate's occupant) by its made-up one, a named one by its trigger name as before; none for
    /// the name 0, one not in the world, or the controlled character standing in for another.
    #[test]
    fn a_warp_finds_a_character_no_trigger_names() {
        let mut bot = Player::new(1);
        bot.npc = Some(testtools::Npc { id: 3, fight: true, face: 0.0, follow: false });
        let (mut player, mut squad) = (Player::new(0), Squad(vec![bot, Player::new(2)]));
        let found = |player: &mut Player, squad: &mut Squad, name: u32| {
            warp_unit(player, squad, name).map(|(u, controlled)| (u.who(), controlled))
        };
        assert_eq!(found(&mut player, &mut squad, MADE_UP_UNIT), Some((Who::Squad(0), true)), "the player, unnamed");
        assert_eq!(found(&mut player, &mut squad, MADE_UP_UNIT + 103), Some((Who::Npc(3, squad.0[0].kind), false)), "a bot, NPC 3");
        assert_eq!(found(&mut player, &mut squad, MADE_UP_UNIT + 2), Some((Who::Squad(2), false)));
        assert_eq!(found(&mut player, &mut squad, 0), None);
        // (a named character by its trigger name, never its made-up one)
        squad.0[1].trigger_name = 0x0B11_A9E5;
        assert_eq!(found(&mut player, &mut squad, 0x0B11_A9E5), Some((Who::Squad(2), false)));
        assert_eq!(found(&mut player, &mut squad, MADE_UP_UNIT + 2), None);
        // (not in the world; the player standing in for another)
        squad.0[0].absent = true;
        assert_eq!(found(&mut player, &mut squad, MADE_UP_UNIT + 103), None);
        player.stand_in = true;
        assert_eq!(found(&mut player, &mut squad, MADE_UP_UNIT), None);
    }
}
