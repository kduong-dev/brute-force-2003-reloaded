//! Reloaded's own models on a map (#1022): the Confederation's capital ship first. What they are, their
//! files and how those are read is own_models.rs's in the library; here is what a map does with one. The
//! game has nothing like it: all of this is Reloaded's own (viewer/docs/own-models.md).
//!
//!  - **To the map editor a model is a piece of scenery** (`editor::Thing::Scenery`) of the level
//!    `own_models::SOURCE`: the scenery tool (play_testscenery.rs) lists it in a group of its own before
//!    the levels', shows its see-through copy and puts it down, and the selection, the undo, the light
//!    switch and a map file take it as they take any other. What the tool leaves to this module, by the
//!    piece's level: its parts (`OwnModels::make`: there's no archive to load), where its copy goes
//!    (`spot`) and its row (`row`). A map file names it by its name (play_editor_maps.rs).
//!  - **Two models of it** (`dress`, `detail`): the tool hangs the far one under the thing's root, as it
//!    does any piece's parts, and `dress` the near one beside it; the camera's distance says which shows.
//!  - **Its collision** (`dress`) goes in as closed solids (arena/solids.rs) under a number of its own
//!    (`InArena`), by which the selection moves and deletes it. Once it has been moved and let go of,
//!    `settle` stands it still where it is: a moved thing's triangles are looked through one by one by
//!    everything near it, and the ship's 34,000 are too many to leave so.
//!  - **What a map file has standing on it** is made after it (`hold`, `release`): a character is put on the
//!    floor under its place as it's made, and the models come some seconds into the load, once the
//!    scenery list has been read. They're made before the file's other scenery, of which a large map has
//!    minutes' worth.
//!  - **Its rooms are dark**: what's in its rooms (own_models.rs `OwnModel::rooms`) is flagged indoor, so on
//!    a level it takes the level's indoor light, as a building's rooms do. The test map has none until its
//!    maker gives it one, and lights an indoor surface as an outdoor one till then (play_editor_indoor.rs),
//!    which would have the sun shine into the ship's hall: `rooms_light` keeps the sun and the fill out of
//!    these parts there.
//!    What's left is the map's ambient light, the ship's own lamps, and any light the map's maker puts
//!    in (play_editor_lights.rs). The selection's light switch turns all of it, as any piece's.
//!  - **Its engines' halos** (engine_glow.rs in the library) are hung under the root by `dress`, whichever of
//!    the two models shows, and go where it goes.
//!
//! Test hooks: BF_OWN_DETAIL=<near|far> shows that model at any distance; with BF_TOOLS_LOG each model
//! made, put in, changed to its far one, stood still again and let go of is a line of the log. The scenery tool's
//! hooks name one `reloaded:capital_ship` (BF_TEST_SCENERY, BF_TEST_SCENERY_PLACE).

use std::time::Instant;

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::render::storage::ShaderStorageBuffer;
use bf_viewer::arena::Solids;
use bf_viewer::engine_glow::halo;
use bf_viewer::level_scene::{indoor_lit, indoor_material, indoor_pair_into, no_lights, outdoor_pair_into, pairs_of, spawn_object_parts, touch_materials,
                             Lamps, LevelMaterial, ObjectPart};
use bf_viewer::own_models::{of_piece, OwnModel, Parts, GROUP, MODELS, SOURCE};

use super::*;
use super::editor::{InArena, Placements, Thing};
use super::editor_indoor::floor_pair;
use super::editor_lighting::{FloorLight, LightingUpdate, MapLight, MapLit};
use super::editor_select::{Asks, Remake, Selection};
use super::testscenery::PlacedScenery;
use super::testtools::{Spot, AIR_MIN_HEIGHT, AIR_RANGE, PICK_RANGE};

/// How far either side of a model's `far_from` the camera has to be for the near and the far one to
/// change places (a share of it): one that stands about there doesn't have them change back and forth.
/// Reloaded's own.
const SLACK: f32 = 0.05;

/// How long a moved model has to stay where it is before it's stood still again (`settle`; frames, a
/// third of a second at 60 a second): the selection's keys move it a step at a time, and standing the
/// ship still again takes some 60 ms. Reloaded's own.
const STILL_FRAMES: u32 = 20;

/// How far (m) the editor's pointer reaches where one of these models is on the map (`pick_reach`): from
/// where the selection's F puts the camera, twice its box from corner to corner off its middle
/// (play_editor_select.rs `look_at`: 1,690 m for the ship), to its far end, 440 m on. Reloaded's own.
const FAR_REACH: f32 = 2200.0;

/// One model made on this map: its two models' parts, its collision, and its box (its own frame).
struct Made {
    model: &'static OwnModel,
    parts: Parts,
    solids: Solids,
    lo: Vec3,
    hi: Vec3,
}

/// The models made on this map, once each however many are placed (`make`), and their lights: the inside
/// parts' indoor materials (`indoor_material`'s cache) and, on the test map, the light buffer of theirs
/// (`rooms_light`) and the pairs last written in it.
#[derive(Resource, Default)]
pub(super) struct OwnModels {
    made: HashMap<u32, Made>,
    indoor: HashMap<AssetId<LevelMaterial>, Handle<LevelMaterial>>,
    rooms: Option<Handle<ShaderStorageBuffer>>,
    written: Option<Vec<u8>>,
    /// a map file's things that wait for the models it has (`hold`)
    held: Option<Held>,
}

/// A map file's things held back until the models it has are in the arena (`OwnModels::hold`).
struct Held {
    /// the models' numbers in the map's listing
    models: Vec<u32>,
    things: Vec<Remake>,
}

/// The stores a model's parts are made in (`OwnModels::make`).
pub(super) struct Stores<'a> {
    pub(super) meshes: &'a mut Assets<Mesh>,
    pub(super) materials: &'a mut Assets<LevelMaterial>,
    pub(super) images: &'a mut Assets<Image>,
    pub(super) buffers: &'a mut Assets<ShaderStorageBuffer>,
}

impl OwnModels {
    /// A new map: nothing is made on it yet (the last one's lights aren't its own).
    pub(super) fn start(&mut self) {
        *self = OwnModels::default();
    }

    /// The parts the scenery tool draws of the model whose key is `kind`, its far one's (its see-through
    /// copy, and what `dress` hangs the near one beside), the model made the first time a map wants it:
    /// lit by the map's `lamps`, the parts inside it on the test map (`flat`) by the rooms' buffer. Made at
    /// once and not on a thread, as an archive is loaded: it takes some 0.2 s, once a map, and a capture's
    /// frames don't hang on when a thread is done. None (said on the console) for a model the program
    /// hasn't got or can't read, which the tool then takes for a piece with nothing to draw.
    pub(super) fn make(&mut self, kind: u32, flat: bool, lamps: &Lamps, stores: Stores, log: bool) -> Vec<ObjectPart> {
        if let Some(m) = self.made.get(&kind) {
            return m.parts.far.clone();
        }
        let Some(model) = of_piece(SOURCE, kind) else {
            eprintln!("own models: none has the key h_{kind:08x}");
            return vec![];
        };
        let t = Instant::now();
        let inside = if flat {
            Lamps { lamps: self.rooms.get_or_insert_with(|| stores.buffers.add(no_lights())).clone(), ..default() }
        } else {
            lamps.clone()
        };
        let made = model.parts(stores.meshes, stores.materials, stores.images, lamps, &inside).and_then(|parts| Ok((parts, model.solids()?)));
        let (parts, solids) = match made {
            Ok(m) => m,
            Err(why) => {
                eprintln!("own models: {} can't be read: {why}", model.name);
                return vec![];
            }
        };
        let (lo, hi) = solids.triangles().iter().flatten().fold((Vec3::MAX, Vec3::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
        if log {
            let (tris, n) = solids.size();
            println!("own models: {} made in {:.0} ms: {} near parts, {} far, {tris} collision triangles in {n} solids, its box {lo:.1} .. {hi:.1}", model.name,
                     t.elapsed().as_secs_f32() * 1000.0, parts.near.len(), parts.far.len());
        }
        let far = parts.far.clone();
        self.made.insert(kind, Made { model, parts, solids, lo, hi });
        far
    }

    /// Of `things`, what a map file's load asks the tools for (play_editor_maps.rs `load_things`), those to
    /// ask for now: all of them, unless one of these models is among them. Then the models come first, and
    /// the characters and the objects wait for them (`release`): each comes down on the floor under it as
    /// it's made, and one saved on a ship's deck would be under the ship, and be saved there. They wait as
    /// long as it takes: if a model never came they'd be told as not made when the load gives up waiting
    /// (LOAD_WAIT), and kept in the map as the file has them. What an earlier file's load still waits for is
    /// let go of: this one takes its place.
    pub(super) fn hold(&mut self, things: Vec<Remake>) -> Vec<Remake> {
        self.held = None;
        let own = |r: &Remake| matches!(&r.thing, Thing::Scenery { zone, kind, .. } if of_piece(zone, *kind).is_some());
        let models: Vec<u32> = things.iter().filter(|r| own(r)).map(|r| r.id).collect();
        if models.is_empty() {
            return things;
        }
        let (mut at_once, things): (Vec<Remake>, _) = things.into_iter().partition(|r| matches!(r.thing, Thing::Scenery { .. } | Thing::Light(_)));
        at_once.sort_by_key(|r| !own(r));
        self.held = Some(Held { models, things });
        at_once
    }
}

/// A placed model with everything it has (`dress`): its key, the root of its near model, its far model's
/// parts, which of the two shows (None before `detail` first says), and, while the selection moves it,
/// where it was last and for how many frames it has been there (`settle`).
#[derive(Component)]
struct Dressed {
    kind: u32,
    near: Entity,
    far: Vec<Entity>,
    shows_far: Option<bool>,
    moved: Option<(Mat4, u32)>,
}

/// The models' schedule: after the staying effects' (play_editor_effects.rs `StaysUpdate`, after the
/// selection's and the map files'), so what the scenery tool put down and the selection moved this frame
/// is seen to in it; before the map lighting's (`LightingUpdate`), whose light switch then finds the near
/// parts. Outside `Update` for the same reason as theirs (a system added there moves the order of
/// unrelated ones: play_editor_select.rs `SelectUpdate`).
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ModelsUpdate;

/// The models' state and systems, each frame of a test session. Added after play_editor_indoor.rs's (its
/// schedules come before that one's, and `rooms_light` goes in it).
pub fn plugin(app: &mut App) {
    app.init_schedule(ModelsUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(super::editor_effects::StaysUpdate, ModelsUpdate);
    bf_viewer::engine_glow::plugin(app);
    app.init_resource::<OwnModels>()
        .add_systems(ModelsUpdate, (dress, release, detail, settle).chain().run_if(super::testtools::active))
        .add_systems(ModelsUpdate, forget.run_if(not(super::testtools::active)))
        .add_systems(LightingUpdate, rooms_light.after(MapLit).run_if(super::testtools::active));
}

/// Lets go of the models the test map had made once it's left: their meshes and pictures would be kept through
/// the menus and the game's levels, till the next test map began (`OwnModels::start`). A system of this
/// module's own schedule: one in `OnExit(Playing)` would move the others there about.
fn forget(mut own: ResMut<OwnModels>) {
    if own.made.is_empty() {
        return;
    }
    own.start();
    if std::env::var("BF_TOOLS_LOG").is_ok() {
        println!("own models: let go of with their map");
    }
}

/// A model the scenery tool just put down (its root, with the far parts under it) given the rest: its near
/// model beside them, the parts inside it lit as an indoor part is (`indoor_lit`, as the tool does the far
/// ones), its engines' halos, and its collision in the map's (`Arena::stand_solids`), under the number the
/// selection moves and deletes it by.
fn dress(mut commands: Commands, mut own: ResMut<OwnModels>, new: Query<(Entity, &PlacedScenery, &Transform, Option<&Children>), Without<Dressed>>,
         mut materials: ResMut<Assets<LevelMaterial>>, mut meshes: ResMut<Assets<Mesh>>, player: Res<Player>) {
    for (root, piece, at, children) in &new {
        if of_piece(&piece.zone, piece.kind).is_none() {
            continue;
        }
        let own = &mut *own;
        let Some(m) = own.made.get(&piece.kind) else { continue };
        let near = commands.spawn((Transform::default(), Visibility::Hidden, Name::new(format!("{} near", m.model.name)), ChildOf(root))).id();
        let lit = m.model.piece().light_usage;
        spawn_object_parts(&mut commands, &m.parts.near, near, |part| {
            if indoor_lit(lit, part.indoor) { indoor_material(&mut materials, &mut own.indoor, &part.material) } else { part.material.clone() }
        });
        let far = children.map_or(vec![], |c| c.iter().collect());
        for at in m.model.halos() {
            commands.spawn((halo(&mut meshes, at), ChildOf(root)));
        }
        let (t, rest) = (Instant::now(), at.compute_matrix());
        let object = world::Arena::stand_solids(&m.solids, rest, None, GROUND);
        if std::env::var("BF_TOOLS_LOG").is_ok() {
            println!("t {:.2}: own models: {} put in at {:.2} as arena object {object} in {:.0} ms; arena {} triangles", player.sim_time, m.model.name, at.translation,
                     t.elapsed().as_secs_f32() * 1000.0, world::arena().map_or(0, |a| a.stats().0));
        }
        commands.entity(root).insert((Dressed { kind: piece.kind, near, far, shows_far: None, moved: None }, InArena { object, rest }));
    }
}

/// Asks the tools for what a map file has besides its models (`OwnModels::hold`) once each of those is in the
/// arena. The selection waits for them from now, as `load_things` had it wait from the load's start: a slow
/// disk may take longer over the scenery list than it waits (play_editor_select.rs MAKE_WAIT), and what's
/// asked for after that it lets go of.
fn release(mut own: ResMut<OwnModels>, placements: Res<Placements>, standing: Query<(), With<Dressed>>, mut asks: ResMut<Asks>,
           mut selection: ResMut<Selection>, player: Res<Player>) {
    let stands = |id: &u32| placements.get(*id).and_then(|p| p.entity).is_some_and(|e| standing.contains(e));
    if !own.held.as_ref().is_some_and(|h| h.models.iter().all(stands)) {
        return;
    }
    let things = own.held.take().map_or(vec![], |h| h.things);
    selection.loading(things.iter().map(|r| r.id), super::editor_freeze::hooks_clock(&player));
    asks.remake.extend(things);
}

/// How far (m) `eye` is from the box `lo`..`hi` that stands at `at` (never scaled): 0 inside it.
fn off_box(eye: Vec3, at: &Transform, lo: Vec3, hi: Vec3) -> f32 {
    let p = at.compute_affine().inverse().transform_point3(eye);
    (p - p.clamp(lo, hi)).length()
}

/// Whether a model whose far one is as good as its near one from `from` m on shows its far one: `off` m off
/// its box in a view `fov` high (rad), now showing the far one or not (`far_now`). A narrower view than the
/// follow camera's (FOV_Y), a scope's, draws it larger, as one nearer by: `off` counts as much shorter. The
/// two change places a SLACK of the way past `from`.
fn far_wanted(off: f32, fov: f32, from: f32, far_now: bool) -> bool {
    let seen_from = off * (fov * 0.5).tan() / (FOV_Y * 0.5).tan();
    seen_from > from * if far_now { 1.0 - SLACK } else { 1.0 + SLACK }
}

/// Shows each placed model's near or far one by the camera's distance from its box (`far_wanted`), or the
/// one BF_OWN_DETAIL names. The player's camera's, for whatever draws the map: a thumbnail's draws a model
/// of its own (play_thumbs_build.rs).
fn detail(own: Res<OwnModels>, mut placed: Query<(&mut Dressed, &Transform)>, cam: Query<(&Transform, &Projection), With<MainCamera>>,
          mut shown: Query<&mut Visibility>, player: Res<Player>, mut hook: Local<Option<Option<bool>>>) {
    if placed.is_empty() {
        return;
    }
    let fixed = *hook.get_or_insert_with(|| match std::env::var("BF_OWN_DETAIL").as_deref() {
        Ok("near") => Some(false),
        Ok("far") => Some(true),
        _ => None,
    });
    let Ok((eye, projection)) = cam.single() else { return };
    let fov = if let Projection::Perspective(p) = projection { p.fov } else { FOV_Y };
    for (mut d, at) in &mut placed {
        let Some(m) = own.made.get(&d.kind) else { continue };
        let off = off_box(eye.translation, at, m.lo, m.hi);
        let far = fixed.unwrap_or_else(|| far_wanted(off, fov, m.model.far_from, d.shows_far == Some(true)));
        if d.shows_far == Some(far) {
            continue;
        }
        let mut show = |e: Entity, on: bool| {
            if let Ok(mut v) = shown.get_mut(e) {
                *v = if on { Visibility::Inherited } else { Visibility::Hidden };
            }
        };
        show(d.near, !far);
        d.far.iter().for_each(|&e| show(e, far));
        d.shows_far = Some(far);
        if std::env::var("BF_TOOLS_LOG").is_ok() {
            println!("t {:.2}: own models: {}'s {} model shown, {off:.0} m off its box", player.sim_time, m.model.name, if far { "far" } else { "near" });
        }
    }
}

/// Stands a moved model still again (`Arena::stand_solids`) where the selection left it: let go of (no
/// `Held`, a drag's mark) and in one place for STILL_FRAMES. It's met the same before and after; what
/// changes is that nothing has to look through all of its triangles.
fn settle(mut commands: Commands, own: Res<OwnModels>, mut placed: Query<(Entity, &mut Dressed, &InArena, Has<super::pickups::Held>)>, player: Res<Player>) {
    if placed.is_empty() {
        return;
    }
    let Some(arena) = world::arena() else { return };
    let mut still = vec![];
    for (root, mut d, c, held) in &mut placed {
        let Some(at) = arena.moving_place(c.object) else {
            if d.moved.is_some() {
                d.moved = None;
            }
            continue;
        };
        let frames = d.moved.filter(|m| m.0 == at && !held).map_or(0, |m| m.1 + 1);
        d.moved = Some((at, frames));
        if frames >= STILL_FRAMES {
            still.push((root, d.kind, c.object, at));
        }
    }
    // (let go of first: the arena is changed in place only while nothing else holds it)
    drop(arena);
    for (root, kind, object, at) in still {
        let Some(m) = own.made.get(&kind) else { continue };
        let t = Instant::now();
        world::Arena::stand_solids(&m.solids, at, Some(object), GROUND);
        commands.entity(root).insert(InArena { object, rest: at });
        if std::env::var("BF_TOOLS_LOG").is_ok() {
            println!("t {:.2}: own models: {} stands still at {:.2} (arena object {object}) in {:.0} ms", player.sim_time, m.model.name, at.w_axis.truncate(),
                     t.elapsed().as_secs_f32() * 1000.0);
        }
    }
}

/// The light of the rooms on the test map (see the module's notes): their buffer's outdoor pair is always
/// the floor's key and fill, which the parts that wear it leave out (lamps.wgsl `indoor_swap`), and its
/// indoor pair and ambient the map's indoor light where it has one, else none, so they're left with the
/// map's ambient. (`Indoor::flat_lamps`, every other placed piece's, is left empty until the map has an
/// indoor light, and leaves nothing out.) Written, and the materials touched, only when that changes, as
/// play_editor_indoor.rs `flat_lights` does.
fn rooms_light(mut own: ResMut<OwnModels>, ml: Res<MapLight>, map: Res<MapLevel>, floor: Query<(&FloorLight, &DirectionalLight, &Transform)>,
               mut buffers: ResMut<Assets<ShaderStorageBuffer>>, mut materials: ResMut<Assets<LevelMaterial>>) {
    let Some(rooms) = own.rooms.clone().filter(|_| map.0.is_none()) else { return };
    let mut wanted = no_lights();
    outdoor_pair_into(&mut wanted, &floor_pair(&floor));
    if let Some((pair, ambient)) = ml.indoor_pair() {
        indoor_pair_into(&mut wanted, &pair, Some(ambient));
    }
    let header = pairs_of(&wanted).map(<[u8]>::to_vec);
    if own.written == header {
        return;
    }
    if let Some(b) = buffers.get_mut(&rooms) {
        *b = wanted;
    }
    own.written = header;
    touch_materials(&mut materials);
}

// ---------------------------------------------------------------------------------------------
// What the editor's tools ask about a model

/// How far (m) from the camera a new model `size` m across goes with the tools' distance at `air` (m,
/// `Tools::air`): half its size and up to its whole size more, so its middle is never nearer than that, by
/// the share `air` is of its range. At the distance the tools start with, 4 m of 40, it's six tenths: 480 m
/// for the ship.
fn ahead(size: f32, air: f32) -> f32 {
    size * (0.5 + air / AIR_RANGE.1)
}

/// Where the pointer's or the crosshair's ray, from `origin` along unit `dir`, puts a new model `size` m
/// across. A piece goes a few metres in front of the camera (testtools.rs `spot_at`), which would be inside
/// a ship: this goes `ahead` along the ray, whatever stands in between; in the free camera in the air there,
/// if that's over the terrain, else, and always for the follow camera, on the terrain that far the way the
/// ray heads.
pub(super) fn spot(size: f32, origin: Vec3, dir: Vec3, freecam: bool, air: f32) -> Spot {
    let far = ahead(size, air);
    let on_ground = |p: Vec3| Vec3::new(p.x, super::editor_select::terrain_y(p.x, p.z), p.z);
    let at = origin + dir * far;
    let below = on_ground(at);
    if freecam && at.y - below.y >= AIR_MIN_HEIGHT {
        return Spot::Air { at, below };
    }
    Spot::Ground(on_ground(origin + Vec3::new(dir.x, 0.0, dir.z).normalize_or(Vec3::NEG_Z) * far))
}

/// What the scenery tool's panel says a click does with a new model `size` m across, `at` being what it
/// aims with ("the pointer").
pub(super) fn spot_words(size: f32, air: f32, at: &str) -> String {
    format!("a click: placed {:.0} m away along {at}, on the ground if that's under it", ahead(size, air))
}

/// The ring drawn round the foot of a new model `size` m across that hangs in the air (m, its radius): a
/// piece's, a third of a metre (testtools.rs MARK_RING), can't be seen as far off as a ship is put.
pub(super) fn ring(size: f32) -> f32 {
    size * 0.02
}

/// `model`'s row in the scenery tool's list: its title and size in Reloaded's own group, its name to search
/// by (the title and the group are searched anyway), its picture made as a piece's.
pub(super) fn row(model: &OwnModel) -> super::editor_screen::ListRow {
    super::editor_screen::ListRow {
        label: model.title.to_string(),
        category: GROUP.to_string(),
        detail: format!("{:.0} m", model.size),
        keys: model.name.to_string(),
        thumb: super::thumbs::Thumb::Scenery { archive: SOURCE.to_string(), archetype: model.key() },
    }
}

/// How far (m) the editor's pointer finds and drags things on this map (`editor_select::pick`): PICK_RANGE,
/// or FAR_REACH once one of these models is placed, which is seen whole from farther than that and has to be
/// taken hold of from there.
pub(super) fn pick_reach(placements: &Placements) -> f32 {
    let own = |t: &Thing| matches!(t, Thing::Scenery { zone, .. } if zone == SOURCE);
    if placements.list.iter().any(|p| own(&p.thing)) { FAR_REACH } else { PICK_RANGE }
}

/// Every model as a piece of the scenery tool's, in the list's order.
pub(super) fn pieces() -> Vec<bf_viewer::bf::pieces::Piece> {
    MODELS.iter().map(|m| m.piece()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The far model comes a little past the distance it's good from and goes a little under it, so a
    /// camera about there keeps the one it has; a scope, which draws the ship larger, keeps the near one
    /// farther off.
    #[test]
    fn the_far_model_comes_and_goes_with_some_slack() {
        let far = |off, now| far_wanted(off, FOV_Y, 600.0, now);
        assert_eq!([far(500.0, false), far(620.0, false), far(640.0, false)], [false, false, true]);
        assert_eq!([far(640.0, true), far(580.0, true), far(560.0, true)], [true, true, false]);
        let scoped = |off| far_wanted(off, FOV_Y / 4.0, 600.0, false);
        assert_eq!([scoped(700.0), scoped(2000.0), scoped(3000.0)], [false, false, true]);
    }

    /// The camera's distance is from the model's box however it's turned, and nothing inside it.
    #[test]
    fn the_distance_is_from_its_box() {
        let (lo, hi) = (Vec3::new(-360.0, 0.0, -113.0), Vec3::new(440.0, 153.0, 113.0));
        let at = Transform::from_xyz(100.0, 10.0, -50.0).with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2));
        // (turned a quarter to the left its bow points to -z)
        let off = |p: Vec3| off_box(p, &at, lo, hi);
        assert!(off(Vec3::new(100.0, 60.0, -400.0)) < 1e-3);
        assert!((off(Vec3::new(100.0, 60.0, -590.0)) - 100.0).abs() < 1e-3);
        assert!((off(Vec3::new(313.0, 60.0, -50.0)) - 100.0).abs() < 1e-3);
        assert!((off(Vec3::new(100.0, 263.0, -50.0)) - 100.0).abs() < 1e-3);
    }

    /// A new ship goes its distance in front of the camera and never over it: on the ground that far ahead
    /// from the follow camera and wherever the pointer is on the ground, in the air where it's over the
    /// horizon; the tools' distance takes it from 420 m to 1,200 m.
    #[test]
    fn a_new_model_goes_well_in_front_of_the_camera() {
        assert_eq!([1.0, 4.0, 40.0].map(|ahead_by| ahead(800.0, ahead_by).round()), [420.0, 480.0, 1200.0]);
        let eye = Vec3::new(10.0, 60.0, 20.0);
        for pitch in [-80f32, -45.0, -10.0] {
            let dir = Quat::from_rotation_y(0.7) * Quat::from_rotation_x(pitch.to_radians()) * Vec3::NEG_Z;
            for freecam in [true, false] {
                let Spot::Ground(p) = spot(800.0, eye, dir, freecam, 4.0) else { panic!("not on the ground at {pitch} degrees") };
                assert!((Vec2::new(p.x - eye.x, p.z - eye.z).length() - 480.0).abs() < 0.01 && p.y == GROUND, "{p}");
            }
        }
        let up = Quat::from_rotation_x(0.1) * Vec3::NEG_Z;
        assert!(matches!(spot(800.0, eye, up, true, 4.0), Spot::Air { at, below } if (at - eye).length() > 479.9 && below.y == GROUND));
        assert!(matches!(spot(800.0, eye, up, false, 4.0), Spot::Ground(p) if p.y == GROUND));
    }

    /// A map file's things are asked for in the file's order on a map without one of these models, and none
    /// waits. With one the model comes first however late the file has it, the rest of the scenery in the
    /// file's order after it, and the character and what else came before it wait for it.
    #[test]
    fn a_loaded_maps_guards_wait_for_the_ship() {
        let ask = |id: u32, thing: Thing| Remake { id, thing, at: Vec3::ZERO, yaw: 0.0, air: false, same: true };
        let piece = |id: u32, zone: &str, kind: u32| {
            ask(id, Thing::Scenery { zone: zone.into(), kind, archetype: kind, light: super::super::editor_indoor::LightUse::Level })
        };
        let guard = |id: u32| {
            ask(id, Thing::Npc { id, kind: 3, team: 1, fight: true, follow: false, frozen: false, placement: None, weapon: None })
        };
        let ids = |things: &[Remake]| things.iter().map(|r| r.id).collect::<Vec<_>>();
        let mut own = OwnModels::default();
        let asked = own.hold(vec![guard(1), piece(2, "sdm_e34", 7), guard(3), piece(4, "e34", 8)]);
        assert_eq!(ids(&asked), [1, 2, 3, 4]);
        assert!(own.held.is_none());
        let ship = bf_viewer::own_models::by_name("capital_ship").expect("the ship").key();
        let asked = own.hold(vec![guard(1), piece(2, "sdm_e34", 7), guard(3), piece(4, "e34", 8), piece(5, SOURCE, ship), piece(6, "e34", 9)]);
        assert_eq!(ids(&asked), [5, 2, 4, 6]);
        let held = own.held.as_ref().expect("the guards wait");
        assert_eq!((ids(&held.things), &held.models[..]), (vec![1, 3], &[5][..]));
        // (the next file has no ship: what the last one's still waited for is let go of)
        assert_eq!(ids(&own.hold(vec![guard(7)])), [7]);
        assert!(own.held.is_none());
    }

    /// The pointer reaches farther only on a map with one of these models on it.
    #[test]
    fn the_pointer_reaches_a_ship_from_afar() {
        let mut placements = Placements::default();
        let piece = |zone: &str| Thing::Scenery { zone: zone.into(), kind: 1, archetype: 1, light: super::super::editor_indoor::LightUse::Level };
        assert_eq!(pick_reach(&placements), PICK_RANGE);
        placements.add_as(1, piece("sdm_e34"), Vec3::ZERO, 0.0, false, None);
        assert_eq!(pick_reach(&placements), PICK_RANGE);
        placements.add_as(2, piece(SOURCE), Vec3::ZERO, 0.0, false, None);
        assert_eq!(pick_reach(&placements), FAR_REACH);
    }
}
