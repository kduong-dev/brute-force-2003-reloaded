//! Captures that repeat (#240): two runs of the same build and hooks, on the same machine, save the
//! same frames. The testers compare runs frame by frame (a branch against main, input against
//! none), and a run that differs from itself hides a small regression and makes every diff noisy.
//!
//! What made two runs differ, found with the digests below and a simulation frozen in the middle of
//! an effect (whose frames, re-rendered from one unchanging state, still differed from each other):
//!
//!  - **bevy's indirect drawing** (on where the adapter can do it; the cameras opt out with
//!    `NoIndirectDrawing`): the GPU builds a view's instances with a compute shader (bevy_pbr 0.16.1
//!    `render/mesh_preprocess.wgsl`, `batch_output_index = atomicAdd(..)`) that gives each instance
//!    of a draw batch its slot in the order the GPU's threads reach the atomic, so the quads of one
//!    batch (consecutive see-through items of the same mesh and material: the particles of a burst)
//!    are blended in a different order each frame, and every blend rounds to 8 bits. The tutorial
//!    frozen at captured frame 150 and drawn 49 times gave 5 different pictures (43 of the 48 later
//!    ones differ from the first); two runs differed in 61 and 65 of 420 frames (the bursts and
//!    Brutus's teleport glow, up to 0.06 mean), sdm_e34's in 39 and 38 of 300 (up to 0.46 mean). A
//!    camera with `NoIndirectDrawing` still has its instances built on the GPU, each at the slot
//!    the CPU gave it, in the order the items are sorted: the 49 frozen pictures are one, and
//!    the picture is the old one's (frame 60 of the tutorial: 0.0 difference). (Building them on
//!    the CPU instead, `PbrPlugin::use_gpu_instance_buffer_builder: false`, repeats too but
//!    draws the tutorial's terrain layers wrong: blue water and no ground, 40 mean difference in the
//!    opening; why isn't known.)
//!  - **bevy's parallel visibility check** (`check_visibility`): its `par_iter_mut` fills one queue
//!    a thread and drains them in the order the threads came, so the order of the visible meshes,
//!    which is the draw order of see-through items at exactly the same distance, was another each
//!    frame (with the instances in order, 0 to 3 of 300 frames differed between two runs, in the
//!    teleport glow; measured with the instances built on the CPU). The compute task pool gets no
//!    threads (the calling thread runs every task, in the order they were made).
//!  - **Pipelines built on another thread**: bevy compiles a render pipeline on a worker thread the
//!    first time something needs it and skips the draws that use it until it's ready (the LOADING
//!    cover waits for those the level's meshes need, play_warmup.rs, but an effect's first layers are
//!    needed later: the log of the tutorial's opening shows a new mesh pipeline built as the lava
//!    burst starts, frame 88). How many frames that takes is the machine's: the burst's first
//!    particle, a one-pixel speck, is drawn from frame 91 when the pipeline is compiled as it's
//!    queued, from frame 92 in a run that compiles on a worker thread, and one run of about 60 lacked
//!    it from frames 94-99 as well (not reproduced under load, so not shown to be this).
//!    `RenderPlugin::synchronous_pipeline_compilation` compiles it before the frame's draws.
//!  - **System order**: with the schedules on several threads, which of two systems that don't
//!    conflict runs first, and so the order entities are made in and their ids, changed. The
//!    schedules run on one thread (`ExecutorKind::SingleThreaded`, in the order they were built).
//!  - **Clocks**: the app's clock is advanced by the capture's step every frame (`TimeUpdateStrategy`)
//!    in place of the wall clock, so a system that reads `Res<Time>` instead of `frame_dt` is the
//!    same on every run. Reading it as an absolute time still depends on how many frames came
//!    before the capture (the boot's number varies), so the three that did count from a fixed
//!    frame: the match's clock (`play_match.rs`, the simulation's steps), the squad menu's chevrons
//!    (`play_hud.rs`, from the capture's first frame, `app_clock`) and the front end's animations
//!    (`play_menu.rs` `menu_clock`, from the menu's first frame, as an exact difference: with the
//!    clock at 10 s or 14 s `now - opened` rounds differently in f32, which moved the sliding items
//!    and fading texts by a fraction of a pixel and the edges of their quads by 1-2 levels: 40 and
//!    38 of 260 menu frames differed between runs of the multiplayer path, 0 now).
//!  - **Per-frame counters that the warm-up frames move**: the number of frames before the first
//!    captured one changes from run to run (pipelines compile on other threads, the LOADING cover
//!    waits for them), so a value that changes every frame, not every step of the simulation, differs:
//!    the muzzle flash's roll (`weapon_fx`), now turned only when the simulation steps. And the
//!    same number decided when bevy gave a mesh its `PreviousGlobalTransform` (only while a camera
//!    is active, which the LOADING cover keeps the main one from for a varying number of frames):
//!    the meshes made meanwhile arrived in their table in another order each run, and with it the
//!    order the view draws them in (`vis`): every mesh is made with it (`plugin`).
//!  - **Random orders**: `effect_lights` made a lamp's light for each effect in the order of a
//!    `HashMap`'s keys (a different one in each process: std's hasher is seeded at random), and the
//!    lights are sorted by entity id before they reach the GPU; they're made in birth order now.
//!    The characters' warm-up shells (`play_powerups.rs` `draw_shells`) were made in the order of a
//!    `HashMap` keyed by entity: the characters' order now.
//!    The grenade trail's and the Molotov flame's particle seeds, and the spin a blast gave a loose
//!    body (`play_pickups.rs`), came from the entity's index (different from run to run: the ids of
//!    the entities made after the first captured frame depend on when the GPU read-backs of the
//!    screenshots finish and free theirs): they come from the sim now (a grenade's from the
//!    simulation's time and the throw's own place, speed, type and side, so two let go in one step
//!    play different trails; a flame's from the character and the time its bottle is shown at, so
//!    each bottle a mutant lifts plays another). And the bone a rigid part is attached to
//!    (`bf/character.rs` `attach_rigid`) was the last of those with the most votes in a map's order:
//!    the lowest now.
//!  - **The upload limit behind the LOADING cover** (#1058, play_warmup.rs `UPLOAD`), which a repeating
//!    run leaves out: with 4 MB of a map's images sent a frame, two captures of one build across a
//!    RESTART MISSION of mp1 differed by one pixel in 1 to 5 of 300 frames (up to 4 of 255), where
//!    v0.2.2's repeated. All sent in one frame, they do again. (Which images share a frame then hangs
//!    on what else is sent in it, and a mesh is first listed for drawing when its images are in: by the
//!    code; which image came at another time wasn't traced.)
//!
//! What stays different, and why: entity ids (bevy frees a screenshot's entity when its read-back
//! arrives, which takes the GPU a varying time, and hands the id out again), so nothing may depend
//! on one: no seed, and nothing that iterates a map keyed by them in an order that matters;
//! `BF_CAPTURE_EARLY=1` frames (the LOADING cover's length depends on the pipelines' compile time);
//! and another machine, GPU or driver, which rounds a little otherwise.
//!
//! The switch is on with `BF_CAPTURE` (and with `BF_DETERMINISTIC=1` without it: the drawing and
//! the threads then repeat, the clocks stay the machine's); `BF_DETERMINISTIC=0` turns it off under
//! a capture, to see how it was. It costs no measurable capture speed (300 frames of the tutorial
//! or sdm_e34: 11-14 s, as before, the captured frames at 44-58 a second either way).
//!
//! Test hooks: `BF_STATE_LOG=1` prints a line of digests for every time the simulation reached
//! (`state_log`; `BF_STATE_ALL=1` for every frame, `BF_STATE_DUMP=<group>` lists a group's
//! entities); two runs that should repeat print the same lines, and the first field that differs
//! says what to look at (tools/capture_diff.py; viewer/docs/testtools/captures.md, "Checking that
//! a build repeats"). `BF_CAPTURE_FREEZE=<n>` (play.rs `capture`) holds the simulation from
//! captured frame n on, to see whether the drawing of one state repeats. `BF_SCHEDULE_DUMP=1`
//! (`SCHEDULE_DUMP`) prints the order each schedule runs its systems in, to compare two builds whose
//! captures differ by a frame with no change of their own.

use std::collections::BTreeMap;
use std::time::Duration;

use bevy::app::{PluginGroupBuilder, TaskPoolOptions, TaskPoolPlugin, TaskPoolThreadAssignmentPolicy};
use bevy::ecs::schedule::{ExecutorKind, Schedules};
use bevy::time::{TimeUpdateStrategy, Virtual};
use bf_viewer::digest::{self, Fnv};

use super::*;

/// `BF_DETERMINISTIC`: `0` leaves a capture as bevy runs it, any other value makes a run repeat
/// even without `BF_CAPTURE`.
pub const DETERMINISTIC: &str = "BF_DETERMINISTIC";

/// Test hook (an environment variable): set, the first frame prints every schedule's systems in the
/// order its executor runs them, a line each: `SCHED <schedule> <n> <system>` (`schedule_dump`). Two
/// builds' lists show where a system moved: bevy orders a schedule from its whole graph, so a system
/// added to it can move unrelated ones (#145: six in `Update` put the bolts' hits after the chatter's
/// update, every hit reaction a frame later; play_special_use.rs `SpecialUpdate`). The order is the
/// single-threaded executor's, the one a repeating run uses (`finish`).
pub const SCHEDULE_DUMP: &str = "BF_SCHEDULE_DUMP";

/// Whether this run is made to repeat (see the module notes): under `BF_CAPTURE` unless
/// `BF_DETERMINISTIC=0`, or with `BF_DETERMINISTIC` set to anything else. Read once.
pub fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| wanted(std::env::var(DETERMINISTIC).ok().as_deref(), std::env::var("BF_CAPTURE").is_ok()))
}

/// `on`'s rule for the value of `BF_DETERMINISTIC` (if it's set) and whether `BF_CAPTURE` is.
fn wanted(deterministic: Option<&str>, capture: bool) -> bool {
    match deterministic {
        Some(v) => v.trim() != "0",
        None => capture,
    }
}

/// The window's plugins as a repeating run needs them: the render pipelines are compiled as
/// they're queued, and the compute task pool has no threads (see the module notes). `plugins` as it
/// is when the run doesn't repeat.
pub fn configure(plugins: PluginGroupBuilder) -> PluginGroupBuilder {
    if !on() {
        return plugins;
    }
    plugins
        .set(bevy::render::RenderPlugin { synchronous_pipeline_compilation: true, ..default() })
        .set(TaskPoolPlugin {
            task_pool_options: TaskPoolOptions {
                compute: TaskPoolThreadAssignmentPolicy { min_threads: 0, max_threads: 0, percent: 0.0, on_thread_spawn: None, on_thread_destroy: None },
                ..default()
            },
        })
}

/// What a repeating run needs of the finished app (after every plugin has added its schedules and
/// its clock strategy): each schedule on one thread, and, under `BF_CAPTURE`, the app's clock
/// advanced by the capture's step a frame, unless the front end's capture has already set it
/// (play_menu.rs steps its own); `Time<Virtual>` is let take a step longer than its 0.25 s default.
pub fn finish(app: &mut App) {
    if !on() {
        return;
    }
    for (_, schedule) in app.world_mut().resource_mut::<Schedules>().iter_mut() {
        schedule.set_executor_kind(ExecutorKind::SingleThreaded);
    }
    let capture = std::env::var("BF_CAPTURE").is_ok();
    info!("this run is made to repeat: no indirect drawing, the pipelines compile as they're queued, every schedule runs on one thread{} (BF_DETERMINISTIC=0 turns it off)",
          if capture { ", the clock steps with the capture" } else { "" });
    if capture {
        let step = super::capture_step();
        if matches!(app.world().resource::<TimeUpdateStrategy>(), TimeUpdateStrategy::Automatic) {
            app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(step)));
        }
        app.world_mut().resource_mut::<Time<Virtual>>().set_max_delta(Duration::from_secs_f32(step.max(0.25)));
    }
}

/// Every 3D camera is made with `NoIndirectDrawing` and every mesh with `PreviousGlobalTransform` (a
/// repeating run: see the module notes), and the digest line's system added (only with
/// `BF_STATE_LOG`). The required components have to be registered before the first camera or mesh
/// is made: this runs as the app is built (`register_required`).
pub fn plugin(app: &mut App) {
    if on() {
        register_required(app);
    }
    if digest::enabled() {
        app.add_systems(Last, state_log);
    }
    if std::env::var(SCHEDULE_DUMP).is_ok() {
        app.add_systems(Last, schedule_dump);
    }
}

/// SCHEDULE_DUMP's list, once: every schedule built by then (the main ones but `Last`, which is out of
/// `Schedules` while it runs), each system with its place in the run.
fn schedule_dump(world: &mut World, mut done: Local<bool>) {
    if std::mem::replace(&mut *done, true) {
        return;
    }
    let Some(schedules) = world.get_resource::<Schedules>() else { return };
    for (label, schedule) in schedules.iter() {
        let Ok(systems) = schedule.systems() else { continue };
        for (i, (_, system)) in systems.enumerate() {
            println!("SCHED {label:?} {i} {}", system.name());
        }
    }
}

/// Registers the two required components `plugin` needs, and says how many bevy refused (a warning
/// for each). Bevy refuses a registration once an entity with the component already exists
/// (`RequiredComponentsError::ArchetypeExists`), or a second time (`DuplicateRegistration`): that's
/// a warning here, not the panic `register_required_components` gives, as the demo still runs, only
/// with the draw order it had before (`BF_DETERMINISTIC=0`).
fn register_required(app: &mut App) -> usize {
    let mut refused = 0;
    if let Err(e) = app.try_register_required_components::<Camera3d, bevy::render::view::NoIndirectDrawing>() {
        warn!("this run can't repeat as meant: the 3D cameras keep indirect drawing ({e}); add the plugin before the first camera is made");
        refused += 1;
    }
    if let Err(e) = app.try_register_required_components::<Mesh3d, bevy::pbr::PreviousGlobalTransform>() {
        warn!("this run can't repeat as meant: the meshes don't start with a PreviousGlobalTransform ({e}); add the plugin before the first mesh is made");
        refused += 1;
    }
    refused
}

/// One digest line, after the frame's last system (`Last`), for each time the simulation reached
/// (the frames that wait for the LOADING cover or a menu print none; `BF_STATE_ALL=1` prints them
/// all): `t`, the simulation's time (the f32's bits, the key two runs' lines are paired by), `rnd`
/// the shots' random state, `ale` and `fx` the particles and the effects
/// (`bf_viewer::ale_fx::AleDigest`: count and hash), `lights` the point lights as a count and
/// three hashes (as a set, in the order bevy sorts them, by entity, and with their ids),
/// `mats` the materials and `meshes` the meshes (counts; the materials' colours hashed), `vis` the
/// order the main view will draw the meshes in (a hash of their places, in the order the
/// visibility system listed them), and then, for each kind of entity that has a `GlobalTransform`
/// (a hash of the component names, listed once as a `group` line), `n:set:ids:rows`: how many, and
/// hashes of their places as a set, with each entity's id, and in the order the table holds them.
/// A difference in `ids` alone is entity ids (see the module notes); in any other field, a thing
/// that differs.
fn state_log(world: &mut World, mut last: Local<Option<u32>>, mut frames: Local<u32>, mut named: Local<std::collections::HashSet<u64>>) {
    *frames += 1;
    let Some(time) = world.get_resource::<Player>().map(|p| p.sim_time) else { return };
    if *last == Some(time.to_bits()) && std::env::var("BF_STATE_ALL").is_err() {
        return;
    }
    *last = Some(time.to_bits());
    let random = world.get_resource::<GameRandom>().map_or(0, |r| r.0);
    let ale = world.get_resource::<bf_viewer::ale_fx::AleDigest>().copied().unwrap_or_default();
    // the lights, in bevy's order (point lights sort by their entity)
    let mut lights: Vec<(Entity, [f32; 8])> = vec![];
    let mut query = world.query::<(Entity, &PointLight, &GlobalTransform)>();
    for (e, l, g) in query.iter(world) {
        let c = l.color.to_linear();
        let t = g.translation();
        lights.push((e, [l.intensity, l.range, c.red, c.green, c.blue, t.x, t.y, t.z]));
    }
    lights.sort_by_key(|l| l.0);
    let (mut set, mut seq, mut ids) = (0u64, Fnv::new(), 0u64);
    for (e, v) in &lights {
        set = set.wrapping_add(Fnv::new().floats(v).done());
        seq.floats(v);
        ids = ids.wrapping_add(Fnv::new().u64(e.to_bits()).floats(v).done());
    }
    // the materials (summed: the order they're stored in doesn't count) and how many meshes
    let (mut mats, mut mat_hash) = (0usize, 0u64);
    if let Some(materials) = world.get_resource::<Assets<StandardMaterial>>() {
        for (_, m) in materials.iter() {
            let (c, e) = (m.base_color.to_linear(), m.emissive);
            let mut f = Fnv::new();
            f.floats(&[c.red, c.green, c.blue, c.alpha, e.red, e.green, e.blue, m.perceptual_roughness, m.metallic, m.reflectance, m.depth_bias])
                .u32(m.unlit as u32).u32(m.double_sided as u32).text(&format!("{:?}", m.alpha_mode));
            mats += 1;
            mat_hash = mat_hash.wrapping_add(f.done());
        }
    }
    let meshes = world.get_resource::<Assets<Mesh>>().map_or(0, |m| m.len());
    // the order the views will draw the meshes in: what the visibility system found, by the bits of
    // each one's place (the order of see-through items at one distance follows it)
    let (mut vis_n, mut vis) = (0usize, Fnv::new());
    let mut views = world.query::<&bevy::render::view::VisibleEntities>();
    let lists: Vec<Vec<Entity>> = views.iter(world).map(|v| v.get(std::any::TypeId::of::<Mesh3d>()).to_vec()).collect();
    for e in lists.iter().flatten() {
        if let Some(g) = world.get::<GlobalTransform>(*e) {
            vis.floats(&g.affine().to_cols_array());
        }
        vis_n += 1;
    }
    // the groups of entities with a place; `BF_STATE_DUMP=<group>` also lists that group's entities
    let dump_group = std::env::var("BF_STATE_DUMP").ok().and_then(|v| u32::from_str_radix(v.trim_start_matches('g'), 16).ok());
    let transform = world.component_id::<GlobalTransform>();
    let mut groups: BTreeMap<u64, (usize, u64, u64, Fnv)> = BTreeMap::new();
    for a in world.archetypes().iter() {
        if !transform.is_some_and(|id| a.contains(id)) {
            continue;
        }
        let mut names: Vec<String> = a.components().filter_map(|c| world.components().get_info(c).map(|i| i.name().to_string())).collect();
        names.sort();
        let mut key = Fnv::new();
        for n in &names {
            key.text(n);
        }
        if named.insert(key.done()) {
            println!("group g{:08x} = {}", key.done() as u32, names.join(" "));
        }
        let dump = dump_group == Some(key.done() as u32);
        let entry = groups.entry(key.done()).or_insert((0, 0, 0, Fnv::new()));
        for ae in a.entities() {
            let Some(g) = world.get::<GlobalTransform>(ae.id()) else { continue };
            let m = g.affine().to_cols_array();
            if dump {
                let name = world.get::<Name>(ae.id()).map(|n| n.to_string()).unwrap_or_default();
                println!("dump t={:08x} e={} {name} at {:.4?} m={:.4?}", time.to_bits(), ae.id().index(), g.translation(), &m[..9]);
            }
            entry.0 += 1;
            entry.1 = entry.1.wrapping_add(Fnv::new().floats(&m).done());
            entry.2 = entry.2.wrapping_add(Fnv::new().u64(ae.id().to_bits()).floats(&m).done());
            entry.3.floats(&m);
        }
    }
    let mut line = format!("state f={} t={:08x} rnd={random:08x} ale={}:{:016x} fx={}:{:016x} lights={}:{set:016x}:{:016x}:{ids:016x} mats={mats}:{mat_hash:016x} meshes={meshes} vis={vis_n}:{:016x}",
                           *frames, time.to_bits(), ale.particles, ale.particle_hash, ale.effects, ale.effect_hash, lights.len(), seq.done(), vis.done());
    for (key, (n, set, ids, rows)) in &groups {
        line.push_str(&format!(" g{:08x}={n}:{set:016x}:{ids:016x}:{:016x}", *key as u32, rows.done()));
    }
    println!("{line}");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A capture repeats unless `BF_DETERMINISTIC=0`; without one it does only if asked.
    #[test]
    fn the_switch_follows_the_capture_unless_told() {
        assert!(wanted(None, true));
        assert!(!wanted(None, false));
        assert!(!wanted(Some("0"), true));
        assert!(!wanted(Some(" 0 "), true));
        assert!(wanted(Some("1"), false));
        assert!(wanted(Some(""), false));
    }

    /// A camera or a mesh made before the plugin ran, or the plugin run twice, makes bevy refuse the
    /// registration: `register_required` counts what it refused (a warning each) and the demo goes on,
    /// where `register_required_components` panicked.
    #[test]
    fn a_registration_bevy_refuses_is_counted_not_a_panic() {
        let mut app = App::new();
        assert_eq!(register_required(&mut app), 0, "nothing was made yet: both are registered");
        assert_eq!(register_required(&mut app), 2, "a second time: both are duplicates");
        let mut late = App::new();
        late.world_mut().spawn(Camera3d::default());
        late.world_mut().spawn(Mesh3d(Handle::default()));
        assert_eq!(register_required(&mut late), 2, "a camera and a mesh exist already: both refused");
        let mut camera_only = App::new();
        camera_only.world_mut().spawn(Camera3d::default());
        assert_eq!(register_required(&mut camera_only), 1, "only the camera's is refused");
    }
}
