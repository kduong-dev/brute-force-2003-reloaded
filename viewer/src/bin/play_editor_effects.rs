//! The map editor's effects that stay (#691, of the map creation epic #190): an effect of the object
//! tool's put with its Once / Stays toggle on Stays (play_testtools.rs `Tools::effect_stays`: J or the
//! tool's fifth button with an effect picked, BF_TEST_STAYS) is a placement, which runs on where it's
//! put and starts again as it ends, in edit mode and in play, and is saved with the map. Demo tooling:
//! the game has no editor. How the effect runs and starts again is the game's effect object's
//! (viewer/docs/code-map/effects-ale.md).
//!
//!  - **What it is** (`Staying`, on the placement's root): one of the object tool's effects, by its
//!    entry's kind (play_editor.rs `Thing::Object`): an effect type with damage areas (`Kind::Effect`),
//!    an effect type the effects group puts on a body (`Kind::Body`: the Vengar aura, pshield; placed
//!    at the spot, not on a character: neither needs a body, the body is only where it rides, so no entry
//!    works only on a body and none is refused), or an unused ALE effect (`Kind::Ale`). Its root
//!    (`PlacedId`) is where it was put, turned as the copy was: on the ground, or hung in the air in the
//!    free camera.
//!  - **A run of it** (`start_run`): what the effect object makes as it's made (0x21a180,
//!    FUN_00219fc0): an effect type's ALE effects, each from its creation-time (`StartAfter`), one at or
//!    past the type's max-life never, the first run at the type's user parameter (clamped to 0..1:
//!    FUN_0021c380 at 0x21a1fc) and the later ones at the one a restart sets (RESTART_USER; 0 for one
//!    play_triggers.rs `held_out` holds out), and its light effect (FUN_0021d040); an ALE effect alone at
//!    0. Each runs once (`AleEffect::once`) by the game's count, shapes and facing
//!    (`load_recorded_facing`, as a Once start's), one with an emitter that never ends by the placed
//!    effects' rules (`load_placed`, with the type's bounding sphere for its distance LOD), as a
//!    trigger's copy runs (play_triggers.rs `spawn_copy`). Its sounds, its push to the loose bodies, its
//!    damage areas and its shakes are play_effects.rs `start_effects`' (an `EffectSpawn` whose `holder`
//!    is the root, started in the next frame's `Update`): the areas hurt as any effect's do (#373's
//!    rule, `area_damage`), from where the root is, and the sounds play as a Once start's (2D, by the
//!    distance: #617 is to place them).
//!  - **Starting again** (`runs`): when every ALE effect of the run has made all it will
//!    (`AleEffect::emitting_done`) and none of its particles is left, it starts again: the run's effects
//!    and its light taken away, a new run made, its sounds, areas and shakes from their start. That is the
//!    effect object's own rule for a type with h_0d5e990b: its tick finds all eight ALE slots empty
//!    (0x21bc34) and, the type restarting, calls FUN_0021c500 (0x21bc4d -> 0x21b9bb), which makes the
//!    slots again (FUN_00219fc0), restarts the light (FUN_0021d040) and sets the age to 0, so the sounds
//!    (FUN_0021abe0) and the damage areas (FUN_0021ade0) keyed on it come again. Stays runs every effect
//!    as one of such a type (the demo's: the levels' 31 types with the flag are ambient ones whose
//!    emitters never end). One whose emitter never ends (a fire, x_sconce_flame, the firehound's body)
//!    never starts again: it runs on, as a level's placed fire does. The light effect isn't one of the
//!    slots (the object's +0xec), so it isn't waited for. A run waiting for its creation-time holds the
//!    restart, as its slot does. The type's max-life would end a run too (the tick's life test,
//!    0x21b8e0); every type the menu has lives 1e8 s or more, so it isn't counted. MIN_CYCLE keeps an
//!    effect that shows nothing from starting again every frame (the demo's).
//!  - **Its marker** (`Marker`): a small ball, unlit, in edit mode only (an effect has no model), by
//!    which the selection picks it (play_editor_select.rs, #187: `Class::Hung`, as a breakable: on the
//!    ground or hanging where it's put; moved, turned, copied, pasted, deleted and undone as any placed
//!    thing). Its runs aren't its children: they're kept at its root each frame (`runs`), and when the
//!    root goes (a delete, the undo of its placing, the map's end) they're taken away at once with every
//!    particle (`TakenAway`: the effect object's destructor, FUN_0021a4d0), its areas and shakes with them
//!    (`EffectsAtWork::follow_holders`).
//!  - **How many**: no cap of its own (the demo's): each run's particles come out of the effects' shared
//!    budgets (ale_fx.rs MAX_PARTICLES, MAX_PLACED_PARTICLES), so many fires on a map thin each other.
//!  - **Saved** with the map (play_editor_maps.rs): the object words `effect` (an effect type, by its
//!    hash) and `ale_effect` (an ALE effect, by its name's hash); the file's version stays 1, and an
//!    older demo skips such an entry and keeps it.
//!
//! Test hooks: BF_TEST_STAYS=<s>[,stays|once] (play_testtools.rs), then BF_TEST_PLACE as for any object
//! (or a click with the object menu open); BF_TOOLS_LOG prints each one placed and each run started.

use std::collections::HashSet;
use std::sync::Arc;

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::ecs::system::SystemParam;
use bevy::pbr::NotShadowCaster;
use bf_viewer::ale_fx::{AleAssets, AleEffect, AleParticle, Compiled, StartAfter, TakenAway};

use super::*;
use super::editor::{no_number, PlacedId, Placements, Thing};
use super::editor_select::Asks;
use super::effects::{EffectSpawn, EffectSpawns, EffectsAtWork};
use super::testtools::{Kind, Spot, Tools, MESSAGE_TIME};

/// A placed effect's marker's radius (m): the lights' bulbs' (play_editor_lights.rs BULB_RADIUS), big
/// enough to click from across a room. The demo's.
const MARKER_RADIUS: f32 = 0.2;
/// The marker's colour, unlit: a flame's orange, apart from the lights' bulbs (their light's hue, white
/// at first). The demo's.
const MARKER_COLOUR: Color = Color::srgb(1.0, 0.45, 0.1);
/// The least time (s, the effects' clock) a run lasts before its effect starts again: the demo's guard,
/// so that an effect whose run ends at once (one that shows nothing, its particles all cut by the
/// budget) doesn't start again, with its sounds, every frame. The game's has none (its tick restarts a
/// flagged type the tick its slots are empty, 0x21bc34). Under every run the menu's effects make, whose
/// emitters last 0.3 s and more and their particles longer (the runs measured with BF_TOOLS_LOG: pshield's
/// 1.20 s, the shortest, exp-gascan's 1.73 s, the Molotov cloud's 3.00 s, the gas main's 11.87 s).
const MIN_CYCLE: f32 = 0.5;
/// The user parameter a staying effect's later runs are at: the effect object's +0xb8, which its restart
/// (FUN_0021c500) copies into the parameter the ALE effects are read at, +0xbc (0x21c556), after it has
/// made the new run's ALE effects; the next tick hands it to them (FUN_0021c330 at 0x21b9f8, as it differs
/// from the one handed last, +0xc0). The constructor sets +0xb8 to 1 (FUN_0021a310 at 0x21a3c5) and the
/// set-up from the type leaves it (its h_0c88c46c, clamped, goes to +0xbc alone: FUN_0021c380 at
/// 0x21a1fc); only a level placement's copy changes it (its h_eec9dd8d: 0x21a6b3, 0x21c0ac), and a
/// staying effect has none. So the first run is at the type's parameter and every later one at 1 (three
/// of the menu's 44 types have 0: the Orbital Beam's h_ff8e79d6, h_e11f7a1c, h_05194eca; Vengar's aura
/// too). The light effect isn't one of the eight slots FUN_0021c330 hands it to: it reads +0xbc as it
/// starts (FUN_0021d040 at 0x21d0f1), which the restart does before it sets +0xbc, so its second run is
/// at the type's parameter too and the third on at this.
const RESTART_USER: f32 = 1.0;
/// The step of a run's random seed from one run to the next (the golden ratio's 32 bits, the demo's), so
/// each run of an effect differs, as the game's from its one generator; the first run's is a Once start's
/// at the same place (play_effects.rs `start_effects`).
const RUN_SEED: u32 = 0x9E37_79B9;

/// One effect to place with Stays this frame (`Requests`): the object tool's entry (its label and kind),
/// where it goes (on the ground, or in the air where it hangs) and its turn (rad).
pub(super) struct Request {
    pub(super) label: String,
    pub(super) kind: Kind,
    pub(super) spot: Spot,
    pub(super) yaw: f32,
}

/// The effects to place with Stays this frame: the object tool's clicks and hooks (play_testtools.rs
/// `object_tool`, in `Update`), made by `make` in this frame's `StaysUpdate`.
#[derive(Resource, Default)]
pub(super) struct Requests(pub(super) Vec<Request>);

/// A staying effect's root (see the module's notes): what it is (the object tool's entry's kind and
/// label), the run under way (its ALE effects, and its light effect apart: the tick doesn't wait for
/// it), how many runs have started, and its run's age (s, the effects' clock: `frame_dt`, which the map
/// editor's freeze holds at 0).
#[derive(Component)]
pub(super) struct Staying {
    kind: Kind,
    label: String,
    effects: Vec<Entity>,
    light: Option<Entity>,
    started: u32,
    age: f32,
}

/// One ALE effect (or the light effect) of a staying effect's run: the root it's kept at.
#[derive(Component)]
struct Run(Entity);

/// A staying effect's marker in edit mode (see the module's notes): a child of its root.
#[derive(Component)]
struct Marker;

/// The staying effects' schedule: after the lights' (`LightsUpdate`, after the selection's, the
/// ground's and the map files') and before `PostUpdate`, outside `Update` for the same reason as theirs
/// (a system added there moves the order of unrelated ones: play_editor_select.rs `SelectUpdate`). The
/// object tool's requests are this frame's (it runs in `Update`), the selection's asks (an undo, a redo,
/// a paste) and a map file's (asked in `MapsUpdate`) are made in the frame they're asked, and a run
/// made here starts in this frame's `PostUpdate` (ale_fx.rs `emit`).
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StaysUpdate;

/// The staying effects' systems, in `StaysUpdate` each frame of a test session: the placements made,
/// their runs kept at them and started (again), and the markers shown or hidden. Added after
/// play_editor_lights.rs's (its schedule is put after that one's).
pub fn plugin(app: &mut App) {
    app.init_schedule(StaysUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(super::editor_lights::LightsUpdate, StaysUpdate);
    app.init_resource::<Requests>()
        .add_systems(StaysUpdate, (make.run_if(super::testtools::active), runs.run_if(super::testtools::active),
                                   markers.run_if(super::testtools::active)).chain());
}

/// Makes the staying effects asked for (see the module's notes): the object tool's (`Requests`, each
/// under a new number from `Placements::reserve`; with none left, not placed, saying so) and the
/// selection's and a map file's (`Asks::remake` of an effect kind, each under its number): its root, its
/// marker (shown in edit mode), listed in `Placements`. Its first run starts in `runs`, this frame.
#[allow(clippy::too_many_arguments)]
fn make(mut commands: Commands, mut requests: ResMut<Requests>, mut asks: ResMut<Asks>, mut placements: ResMut<Placements>, mut status: ResMut<UsePanel>,
        tools: Res<Tools>, player: Res<Player>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>,
        mut looks: Local<Option<(Handle<Mesh>, Handle<StandardMaterial>)>>) {
    // (what to make: the entry's label and kind, where, its turn, whether it hangs, and its number if it has one)
    let mut make: Vec<(String, Kind, Vec3, f32, bool, Option<u32>)> =
        requests.0.drain(..).map(|r| (r.label, r.kind, r.spot.at(), r.yaw, matches!(r.spot, Spot::Air { .. }), None)).collect();
    for r in asks.take(|t| matches!(t, Thing::Object { kind, .. } if kind.is_effect())) {
        if let Thing::Object { label, kind, .. } = r.thing {
            make.push((label, kind, r.at, r.yaw, r.air, Some(r.id)));
        }
    }
    if make.is_empty() {
        return;
    }
    let log = std::env::var("BF_TOOLS_LOG").is_ok();
    let (mesh, look) = looks.get_or_insert_with(|| {
        (meshes.add(Sphere::new(MARKER_RADIUS).mesh().uv(16, 8)), materials.add(StandardMaterial { base_color: MARKER_COLOUR, unlit: true, ..default() }))
    }).clone();
    for (label, kind, at, yaw, air, id) in make {
        // (a new one takes the next number, an asked one keeps its own; with none left it isn't placed)
        let Some(number) = id.or_else(|| placements.reserve()) else {
            let why = no_number("place", &label);
            println!("effects: {why}");
            status.message = Some((why, MESSAGE_TIME));
            continue;
        };
        let place = Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw));
        let root = commands.spawn((Name::new(format!("placed {label} (stays)")), place, Visibility::default(), PlacedId(number),
                                   Staying { kind, label: label.clone(), effects: vec![], light: None, started: 0, age: 0.0 })).id();
        // (sitting on the point the effect is at, so on the ground it isn't half in it)
        commands.spawn((Name::new("effect marker"), Marker, Mesh3d(mesh.clone()), MeshMaterial3d(look.clone()), NotShadowCaster,
                        Transform::from_translation(Vec3::Y * MARKER_RADIUS), if tools.edit { Visibility::Inherited } else { Visibility::Hidden }, ChildOf(root)));
        placements.add_as(number, Thing::Object { label: label.clone(), kind, team: None }, at, yaw, air, Some(root));
        // (the selection says what its undo or paste did: play_editor_select.rs)
        if id.is_none() {
            status.message = Some((format!("Placed {label} (stays)"), MESSAGE_TIME));
        }
        if log {
            println!("t {:.2}: effects: placed {number} {label} ({kind:?}) at {at:.2}{} turned {:.0} deg: it stays", player.sim_time,
                     if air { " (hangs)" } else { "" }, yaw.to_degrees());
        }
    }
}

/// What a run is made with: the commands, the game's data (its effect types, the ALE library), the
/// effects' compiled assets and their textures, and the effect spawns its sounds, areas and shakes go to.
#[derive(SystemParam)]
struct Maker<'w, 's> {
    commands: Commands<'w, 's>,
    game: ResMut<'w, GameData>,
    ale: Option<ResMut<'w, AleAssets>>,
    images: ResMut<'w, Assets<Image>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
    spawns: ResMut<'w, EffectSpawns>,
}

/// The staying effects' runs each frame (see the module's notes): each run kept at its root (its
/// transform and its world one written, as ale_fx.rs `follow_camera` keeps an effect, so it emits from
/// where the root is this frame), and taken away with its particles once its root is gone; their areas
/// and shakes put where their roots are (`EffectsAtWork::follow_holders`); a new root's first run
/// started, and a run that has ended (every ALE effect done, `AleEffect::emitting_done`, with no
/// particle left, MIN_CYCLE s at least) started again (`start_run`).
#[allow(clippy::type_complexity)]
fn runs(time: Res<Time>, player: Res<Player>, mut roots: Query<(Entity, &Transform, &PlacedId, &mut Staying)>,
        mut made: Query<(Entity, &Run, Option<&AleEffect>, &mut Transform, &mut GlobalTransform), Without<Staying>>, particles: Query<&AleParticle>,
        mut work: ResMut<EffectsAtWork>, mut maker: Maker) {
    for (e, run, _, mut at, mut global) in &mut made {
        match roots.get(run.0) {
            Ok((_, root, ..)) => {
                *at = Transform { translation: root.translation, rotation: root.rotation, scale: Vec3::ONE };
                *global = GlobalTransform::from(*at);
            }
            // (the effect object's destructor takes its slots' effects at once, their particles too)
            Err(_) => {
                maker.commands.entity(e).try_insert(TakenAway);
            }
        }
    }
    work.follow_holders(|h| roots.get(h).ok().map(|r| r.1.translation));
    if roots.is_empty() {
        return;
    }
    let dt = frame_dt(&time);
    let log = std::env::var("BF_TOOLS_LOG").is_ok();
    // the runs that have made all they will (their particles may be out yet): the roots whose runs may
    // have ended, and the effects with a particle out, looked for only then
    let emitted = |s: &Staying| !s.effects.is_empty() && s.age >= MIN_CYCLE
        && s.effects.iter().all(|&e| made.get(e).map_or(true, |m| m.2.is_none_or(AleEffect::emitting_done)));
    let mut out: Option<HashSet<Entity>> = None;
    for (root, place, id, mut s) in &mut roots {
        s.age += dt;
        let first = s.started == 0;
        if !first {
            if !emitted(&s) {
                continue;
            }
            let out = out.get_or_insert_with(|| particles.iter().map(AleParticle::source).collect());
            if s.effects.iter().any(|e| out.contains(e)) {
                continue;
            }
        }
        let age = s.age;
        let what = start_run(&mut maker, root, *place, &mut s);
        if log {
            let again = if first { String::new() } else { format!(" again, after {age:.2} s") };
            println!("t {:.2}: effects: placement {} {} starts{again} (run {}): {what}", player.sim_time, id.0, s.label, s.started);
        }
    }
}

/// Starts a run of staying effect `s` at `place` (its root `root`): the last run's effects and light
/// taken away (`TakenAway`; their particles are all gone but for the light's), then a run made as the
/// module's notes say, its sounds, areas and shakes asked of `start_effects` (`EffectSpawn::holder`).
/// What it made, in words, for the log: an effect type's run ends with its user parameter, and an effect
/// run at another (one held out at 0, the light's on a second run) has its own after its name.
fn start_run(m: &mut Maker, root: Entity, place: Transform, s: &mut Staying) -> String {
    for e in s.effects.drain(..).chain(s.light.take()) {
        m.commands.entity(e).try_insert(TakenAway);
    }
    s.started += 1;
    s.age = 0.0;
    // (by place, as a Once start's seeds are, and by run)
    let seed = (place.translation.x * 977.0 + place.translation.z * 131.0) as u32 ^ (s.started - 1).wrapping_mul(RUN_SEED);
    let Some(ale) = m.ale.as_deref_mut() else { return "no ALE assets".into() };
    let game = &mut m.game.0;
    // (each ALE effect: its name hash, its creation-time, compiled, its user parameter, whether it never ends)
    let mut plan: Vec<(u32, f32, Arc<Compiled>, f32, bool)> = vec![];
    let mut light = None;
    let mut bounds = None;
    // (an effect type's run's user parameter, for the log: each effect run at another says so)
    let mut run_user = None;
    match s.kind {
        Kind::Body(t) | Kind::Effect(t) => {
            let Some(def) = game.effect_type_defs.get(&t).cloned() else { return format!("no effect type h_{t:08x}") };
            // (the user parameter, the object's +0xbc: the type's, clamped, for the first run; RESTART_USER
            // for the later runs' ALE effects, and for the light's from the third run on: see RESTART_USER)
            let first = def.user.clamp(0.0, 1.0);
            let user = if s.started == 1 { first } else { RESTART_USER };
            let light_user = if s.started <= 2 { first } else { RESTART_USER };
            run_user = Some(user);
            let starts = def.starts.iter().copied().chain(std::iter::repeat(0.0));
            for (&e, start) in def.effects.iter().zip(starts) {
                // (none made at or past the type's max-life: its object has ended by then, as `start_effects`
                // and `spawn_placed_effects` leave it out)
                if e == 0 || start >= def.max_life {
                    continue;
                }
                let Some(c) = ale.load_recorded_facing(game, &mut m.images, &mut m.materials, e) else { continue };
                let held = super::triggers::held_out(&c);
                let endless = c.endless() && !held;
                let c = if endless { ale.load_placed(game, &mut m.images, &mut m.materials, e).unwrap_or(c) } else { c };
                plan.push((e, start, c, if held { 0.0 } else { user }, endless));
            }
            // its light effect, with its ALE effects' rules (the placed ones' beside one that never ends)
            if def.light != 0 {
                let endless = plan.iter().any(|p| p.4);
                let c = if endless {
                    ale.load_placed(game, &mut m.images, &mut m.materials, def.light)
                } else {
                    ale.load_recorded_facing(game, &mut m.images, &mut m.materials, def.light)
                };
                light = c.map(|c| (def.light, c, light_user, endless));
            }
            bounds = def.bounds;
            // (its user parameter only for the log: `start_effects` makes no ALE effect for a holder)
            m.spawns.0.push(EffectSpawn { rotation: place.rotation, holder: Some(root), user, ..EffectSpawn::new(t, place.translation) });
        }
        Kind::Ale(h) => {
            if let Some(c) = ale.load_recorded_facing(game, &mut m.images, &mut m.materials, h) {
                let endless = c.endless() && !super::triggers::held_out(&c);
                let c = if endless { ale.load_placed(game, &mut m.images, &mut m.materials, h).unwrap_or(c) } else { c };
                plan.push((h, 0.0, c, 0.0, endless));
            }
        }
        _ => {}
    }
    let mut names = vec![];
    let other = |u: f32| if run_user.is_some_and(|r| r != u) { format!(" (at {u:.2})") } else { String::new() };
    for (k, (effect, start, c, user, endless)) in plan.into_iter().enumerate() {
        names.push(format!("{}{}{}", c.name, if endless { " (no end)" } else { "" }, other(user)));
        let mut run = AleEffect::once(c, user, seed ^ k as u32);
        if endless {
            run = run.with_lod_sphere(bounds);
        }
        run.active = start <= 0.0;
        let mut e = m.commands.spawn((place, GlobalTransform::from(place), Visibility::default(), run, Run(root),
                                      Name::new(format!("staying effect h_{effect:08x}"))));
        if start > 0.0 {
            e.insert(StartAfter(start));
        }
        s.effects.push(e.id());
    }
    if let Some((effect, c, user, endless)) = light {
        names.push(format!("light {}{}", c.name, other(user)));
        let mut run = AleEffect::once(c, user, seed ^ RUN_SEED);
        if endless {
            run = run.with_lod_sphere(bounds);
        }
        s.light = Some(m.commands.spawn((place, GlobalTransform::from(place), Visibility::default(), run, Run(root),
                                         Name::new(format!("staying light h_{effect:08x}")))).id());
    }
    match (names.is_empty(), run_user) {
        (true, _) => "nothing to run".into(),
        (false, Some(u)) => format!("{}, at user parameter {u:.2}", names.join(", ")),
        (false, None) => names.join(", "),
    }
}

/// The staying effects' markers shown in edit mode and hidden in play (an effect has no model), where
/// it changed: play shows the effect alone.
fn markers(tools: Res<Tools>, mut markers: Query<&mut Visibility, With<Marker>>) {
    let want = if tools.edit { Visibility::Inherited } else { Visibility::Hidden };
    for mut v in &mut markers {
        if *v != want {
            *v = want;
        }
    }
}
