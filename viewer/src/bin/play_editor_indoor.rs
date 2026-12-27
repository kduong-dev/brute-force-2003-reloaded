//! The map editor's indoor light (#705, with the map lighting's indoor light, play_editor_lighting.rs,
//! and the ground's shade, play_editor_shade.rs): each placed piece of scenery and object lit as its
//! level lights it, or switched to the map's indoor pair or its outdoor pair by the selection, so a
//! tunnel or a room made of level pieces is lit as the levels light theirs. Demo tooling, not the game
//! (which has no editor): the switch, its words and how a switched part is drawn are the demo's; which
//! pair lights a surface, and what the pairs are, is the game's.
//!
//!  - **What the game does**: each placed object has a light-usage (its game-object's h_1eb6a442, the
//!    names LU_NONE, LU_INDOOR, LU_OUTDOOR and LU_GEOSET at 0x3bf954 for 0 to 3), which the wrapper
//!    material's draw (0x9f3c0: its +0x44 read at 0x9f3ff-0x9f42f) turns into the pair FUN_000dcc10
//!    puts in the vertex program's light slots (c16-c19): the level's indoor pair (its lights of the
//!    type flagged h_e02aba1c) for LU_INDOOR, the outdoor pair (h_1f416687) for LU_OUTDOOR, and for
//!    LU_GEOSET each geoset's own indoor flag; LU_NONE puts none and keeps the last object's (the demo:
//!    the outdoor pair, level_scene.rs `indoor_lit`). Both pairs add to the one ambient the view sets
//!    (c14, FUN_000d9f00 at 0xda19b; vertex program 0x19 at 0x3cf840). Of the levels' 23,670 placed
//!    game-objects, 22,418 are LU_GEOSET, 428 LU_OUTDOOR, 345 LU_INDOOR and 479 have none
//!    (decompiled/xml levels-*.xml); 72 of the LU_GEOSET ones are of a type whose placements are
//!    mostly something else.
//!  - **As its level** (`LightUse::Level`, what a thing is placed with): a piece of scenery by the
//!    light-usage its level gives its type most (bf/pieces.rs `Piece::light_usage`), and where that's
//!    LU_GEOSET by its geosets' own flags (play_testscenery.rs). That's new with #705: the demo lit
//!    every placed piece by the outdoor pair before, so a map file made on a game level before it loads
//!    with its pieces of indoor types lit by the level's indoor pair (the product owner kept that look
//!    in #705's review), and saves again as it was (play_editor_maps.rs `FileThing`). An object of the
//!    object tool's as the tool draws it, as before #705: the hummer by its geosets' flags (LU_GEOSET,
//!    play_placed_vehicles.rs LIGHT_USAGE, its wreck too), the rest (a pickup, a gun, a breakable, a
//!    turret) by the outdoor pair. A copy of a level's own object (the selection's copy and paste) takes
//!    that object's own light-usage where it's LU_INDOOR (indoor) or LU_OUTDOOR or none (outdoor:
//!    `LightUse::of_usage`); one that's LU_GEOSET is pasted as its level, which is its type's most
//!    common light-usage, not its own: the 72 LU_GEOSET placements of a type mostly lit otherwise
//!    (m14_b's h_fdc73242: 27 LU_OUTDOOR, 3 LU_GEOSET) are pasted lit as the type mostly is, and a level
//!    object pasted as the object tool's thing is lit as the tool lights it. The switch has no light of
//!    a placement's own geosets beside its type's (a follow-up).
//!  - **Indoor and Outdoor** (`relight`): every part of the thing by the indoor pair, or every part by
//!    the outdoor one, as LU_INDOOR and LU_OUTDOOR light a level's. A part drawn by a level material
//!    takes its indoor or outdoor copy (`Lamps::indoor`, on the flat test map with its light buffer,
//!    `Indoor::flat_lamps`); one drawn by bevy's standard material (the object tool's models, lit by
//!    the outdoor pair) is drawn indoors by a level material made from it, with the map's light buffer
//!    (a level's lamps of the indoor pair light it then, as they light the level's indoor surfaces),
//!    and outdoors as it was. Back to as its level, each part takes its own material again (`OwnLook`).
//!    Parts made under the thing's root later (a hummer's wheels cut at its first drive, play_driving.rs
//!    `pose_wheels`, which keeps their `OwnLook`) are switched as they come, and so is a turret's stand
//!    (`StandUnder`, a root of its own); what a thing leaves when it's destroyed, under roots of their
//!    own, keeps the light it had then (`LitAs`: a hummer's wreck, play_vehicle_wreck.rs `wreck`; a
//!    breakable's debris and remains, play_scenery.rs `break_scenery`).
//!  - **In a ship's room** (#1016): a thing that lies in the Atlas or the Phoenix is drawn as one switched
//!    indoors, but by the light buffer of the room it is in, the ship's lamps there and its weak light in
//!    place of the map's sun, as the room's walls are (play_ships.rs `Rooms::light_at`): unless it is switched
//!    outdoors, and for as long as it is there. Where it has moved by ROOM_STEP, and each time a ship comes,
//!    stands anew or goes, its room is looked for again, and what was made for a room that is gone is let go.
//!    What a thing leaves when it's broken there goes by its own place in the same way.
//!  - **The map's indoor pair**: on a level its own, in its light buffers, or the map lighting's indoor
//!    light put in them (play_editor_lighting.rs `set_level`); on the flat test map, which has none, the
//!    one light buffer its placed scenery shares (`Indoor::flat_lamps`) keeps the floor's key and fill
//!    as its outdoor pair (lamps.wgsl's `indoor_swap` finds bevy's lights by them) and the map
//!    lighting's indoor light as its indoor pair and ambient (`flat_lights`). With no indoor light set
//!    there, the buffer's pairs are left empty and an indoor surface is lit as an outdoor one, as
//!    before #705: the test map has no indoor light of its own.
//!  - **Characters** take the outdoor pair wherever they stand, as on the demo's levels (#143; the game
//!    gives a character the indoor pair on ground flagged indoor, changing pair at most every 0.8 s:
//!    FUN_0011caa0 at 0x11daf6, viewer/docs/levels/known-gaps.md).
//!
//! Test hooks: BF_EDITOR_EDIT's `light[,<level|indoor|outdoor>]` (play_editor_select.rs: the selected
//! thing's light, the next one or that one) and BF_EDITOR_LIGHTING's `indoor` (play_editor_lighting.rs:
//! the map's indoor light).

use std::collections::{HashMap, HashSet};

use bevy::render::storage::ShaderStorageBuffer;
use bf_viewer::bf::level::{LU_INDOOR, LU_OUTDOOR};
use bf_viewer::level_scene::{indoor_pair_into, no_lights, outdoor_pair_into, pairs_of, touch_materials, Lamps, LevelLamps, LevelMaterial};

use super::*;
use super::editor::Placements;
use super::editor_lighting::{FloorLight, LightingUpdate, MapLight, MapLit};
use super::placed_turrets::StandUnder;
use super::testtools::Session;

/// How a placed piece of scenery or object is lit (#705, the selection's switch, saved in the map file
/// by its `word`): as its level lights it, every part by the map's indoor pair, or every part by its
/// outdoor pair. The demo's words; the game's are its light-usages (LU_GEOSET's geosets, LU_INDOOR,
/// LU_OUTDOOR: the names at 0x3bf954).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) enum LightUse {
    #[default]
    Level,
    Indoor,
    Outdoor,
}

impl LightUse {
    /// Every light, in the switch's order (`next`).
    const ALL: [LightUse; 3] = [LightUse::Level, LightUse::Indoor, LightUse::Outdoor];

    /// Its word in a map file, the hooks and the selection's button.
    pub(super) fn word(self) -> &'static str {
        match self {
            LightUse::Level => "level",
            LightUse::Indoor => "indoor",
            LightUse::Outdoor => "outdoor",
        }
    }

    /// The light a word names (`word`, in any case), if it's one.
    pub(super) fn of_word(w: &str) -> Option<LightUse> {
        LightUse::ALL.into_iter().find(|l| l.word().eq_ignore_ascii_case(w.trim()))
    }

    /// The switch's next: as its level, indoor, outdoor, and round again.
    pub(super) fn next(self) -> LightUse {
        let k = LightUse::ALL.iter().position(|&l| l == self).unwrap_or(0);
        LightUse::ALL[(k + 1) % LightUse::ALL.len()]
    }

    /// What it reads as in a message ("lit as its level", "now lit indoor").
    pub(super) fn words(self) -> &'static str {
        match self {
            LightUse::Level => "as its level",
            LightUse::Indoor => "indoor",
            LightUse::Outdoor => "outdoor",
        }
    }

    /// The light a copy of a level's object takes from that object's light-usage (h_1eb6a442):
    /// LU_INDOOR indoor; LU_OUTDOOR outdoor, and LU_NONE too (the demo lights a level's objects with
    /// none by the outdoor pair, level_scene.rs `indoor_lit`); LU_GEOSET (and a value no level has) as
    /// its level: its type's most common light-usage for a piece of scenery (its geosets' own flags
    /// where that's LU_GEOSET too), the object tool's light for an object (see the module's notes).
    pub(super) fn of_usage(lu: u8) -> LightUse {
        match lu {
            LU_INDOOR => LightUse::Indoor,
            0 | LU_OUTDOOR => LightUse::Outdoor,
            _ => LightUse::Level,
        }
    }
}

/// A part's own material, kept on it while it's drawn by another for its thing's light (`relight`): a
/// level material (its indoor or outdoor copy is drawn), or bevy's standard one (a level material made
/// from it is drawn indoors). A part cut from one keeps it too (play_driving.rs `pose_wheels`, a
/// hummer's wheels), so it goes back to its own material with the rest.
#[derive(Component, Clone)]
pub(super) enum OwnLook {
    Level(Handle<LevelMaterial>),
    Standard(Handle<StandardMaterial>),
}

/// A root that isn't a placement but is drawn by a placed thing's light (#705's review): what the
/// thing left when it was destroyed, switched indoors or outdoors then (`Indoor::light_of`): a hummer's
/// wreck (play_vehicle_wreck.rs `wreck`), a breakable's debris and remains (play_scenery.rs
/// `break_scenery`). `relight` draws its parts by that light as it draws a placed thing's, in a ship's
/// room by its lamps; it keeps it, as nothing can select it to switch it again.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct LitAs(pub(super) LightUse);

/// A light buffer's id.
type BufferId = AssetId<ShaderStorageBuffer>;

/// How a thing's parts are drawn (`switch_parts`): each as its tool drew it, every one by the map's
/// outdoor pair or by its indoor pair, or by the light of the ship's room it lies in (its light buffer,
/// play_ships.rs `Rooms::light_at`, #1016).
#[derive(Clone, Debug, PartialEq)]
enum Light {
    Own,
    Outdoor,
    Indoor,
    Room(Handle<ShaderStorageBuffer>),
}

impl Light {
    /// The light of a thing set to `want` that lies in the ship's room with the light buffer `room`, or in
    /// none: there the room's is its indoor light, and its light as its level's too. One that's switched
    /// outdoors keeps that.
    fn of(want: LightUse, room: Option<Handle<ShaderStorageBuffer>>) -> Light {
        match (want, room) {
            (LightUse::Outdoor, _) => Light::Outdoor,
            (_, Some(room)) => Light::Room(room),
            (LightUse::Indoor, None) => Light::Indoor,
            (LightUse::Level, None) => Light::Own,
        }
    }
}

/// How far (m) a thing moves before the ship's room it lies in is looked for again: a look goes through the
/// ship's collision a few times over. Reloaded's own.
const ROOM_STEP: f32 = 0.25;

/// The indoor light's state: the map it's for (`Session::maps`), the flat test map's light buffer
/// (`flat_lamps`, made once a run) and the pairs last written in it, the placed things whose parts are
/// drawn by a light that isn't their own (their roots, by the light they're set to), and the materials
/// made for them: each level material's indoor and outdoor copies, with the light buffer one takes in
/// place of its own, and each standard material's indoor level materials, by the light buffer (the map's:
/// let go as the next map starts, those for a ship's room when that goes).
#[derive(Resource, Default)]
pub(super) struct Indoor {
    map: usize,
    flat: Option<Handle<ShaderStorageBuffer>>,
    written: Option<Vec<u8>>,
    switched: HashMap<Entity, LightUse>,
    level_copies: HashMap<(AssetId<LevelMaterial>, bool, Option<BufferId>), Handle<LevelMaterial>>,
    standard_copies: HashMap<(AssetId<StandardMaterial>, BufferId), Handle<LevelMaterial>>,
    /// where each thing was when its room was looked for, and that room's light buffer (`room_of`)
    rooms: HashMap<Entity, (Vec3, Option<Handle<ShaderStorageBuffer>>)>,
    /// how often the ships had changed by then (play_ships.rs `Rooms::changes`), and their rooms' buffers
    ships: u32,
    of_ships: HashSet<BufferId>,
}

impl Indoor {
    /// The flat test map's lights for its placed scenery (play_testscenery.rs makes its level materials
    /// with them there): one light buffer for all, with no lamps (the light tool's are bevy's lights),
    /// made the first time; `flat_lights` keeps the floor's key and fill and the map's indoor light in
    /// it.
    pub(super) fn flat_lamps(&mut self, buffers: &mut Assets<ShaderStorageBuffer>) -> Lamps {
        let lamps = self.flat.get_or_insert_with(|| buffers.add(no_lights())).clone();
        Lamps { lamps, ..default() }
    }

    /// The light placed thing `root` is drawn by if it's switched indoors or outdoors (None: as its
    /// level, or no placement's root): what its wreck, debris and remains keep (`LitAs`).
    pub(super) fn light_of(&self, root: Entity) -> Option<LightUse> {
        self.switched.get(&root).copied()
    }

    /// A new map: no thing switched on it yet, and the last map's materials let go.
    fn start(&mut self, maps: usize) {
        self.map = maps;
        self.switched.clear();
        self.level_copies.clear();
        self.standard_copies.clear();
        self.rooms.clear();
    }

    /// The light buffer of the ship's room that the thing with the root `root` lies in, which is at `at`: None
    /// outside. Looked for again only once it has moved by ROOM_STEP.
    fn room_of(&mut self, root: Entity, at: Option<&Transform>, ships: &ships::Rooms) -> Option<Handle<ShaderStorageBuffer>> {
        let at = at.filter(|_| !ships.none())?.translation;
        if let Some((_, room)) = self.rooms.get(&root).filter(|(was, _)| was.distance_squared(at) < ROOM_STEP * ROOM_STEP) {
            return room.clone();
        }
        let room = ships.light_at(at);
        self.rooms.insert(root, (at, room.clone()));
        room
    }

    /// The ships have changed, and `there` are their rooms' light buffers now: each thing's room is to be looked
    /// for again, and the materials made for a room that is gone are let go.
    fn ships_changed(&mut self, there: HashSet<BufferId>) {
        self.rooms.clear();
        let gone: HashSet<BufferId> = std::mem::replace(&mut self.of_ships, there).difference(&self.of_ships).copied().collect();
        self.level_copies.retain(|(.., lamps), _| lamps.is_none_or(|l| !gone.contains(&l)));
        self.standard_copies.retain(|(_, lamps), _| !gone.contains(lamps));
    }
}

/// The indoor light's state and systems, in the map lighting's schedule after it (`LightingUpdate`:
/// the map's lights and its indoor light set first). Added after play_editor_lighting.rs's.
pub fn plugin(app: &mut App) {
    app.init_resource::<Indoor>()
        .add_systems(LightingUpdate, (flat_lights, relight).chain().after(MapLit).run_if(super::testtools::active));
}

/// The flat test map's light buffer (`Indoor::flat_lamps`) as its lights stand (see the module's
/// notes): with an indoor light set on the map (play_editor_lighting.rs `MapLight::indoor_pair`), the
/// floor's key and fill as bevy has them (the way toward each and its sRGB colour: lamps.wgsl's
/// `outdoor_light` knows bevy's lights by both) as its outdoor pair, and the indoor light's pair and
/// ambient; with none, its pairs and ambient empty. Written only when that changes, the level materials
/// touched after (their bind groups hold the buffer as it was prepared: `touch_materials`).
fn flat_lights(mut indoor: ResMut<Indoor>, ml: Res<MapLight>, map: Res<MapLevel>, floor: Query<(&FloorLight, &DirectionalLight, &Transform)>,
               mut buffers: ResMut<Assets<ShaderStorageBuffer>>, mut materials: ResMut<Assets<LevelMaterial>>) {
    let Some(flat) = indoor.flat.clone().filter(|_| map.0.is_none()) else { return };
    let mut wanted = no_lights();
    if let Some((pair, ambient)) = ml.indoor_pair() {
        let mut outdoor: Vec<(usize, (Vec3, [f32; 3]))> = floor.iter().map(|(k, light, at)| {
            let c = light.color.to_srgba();
            (if *k == FloorLight::Key { 0 } else { 1 }, (at.back().as_vec3(), [c.red, c.green, c.blue]))
        }).collect();
        outdoor.sort_by_key(|o| o.0);
        outdoor_pair_into(&mut wanted, &outdoor.into_iter().map(|o| o.1).collect::<Vec<_>>());
        indoor_pair_into(&mut wanted, &pair, Some(ambient));
    }
    let header = pairs_of(&wanted).map(<[u8]>::to_vec);
    if indoor.written == header {
        return;
    }
    if let Some(b) = buffers.get_mut(&flat) {
        *b = wanted;
    }
    indoor.written = header;
    touch_materials(&mut materials);
}

/// What `switch_parts` reads of a part: its level material, its standard one, and its own (`OwnLook`).
type Parts<'w, 's> = Query<'w, 's, (Option<&'static MeshMaterial3d<LevelMaterial>>, Option<&'static MeshMaterial3d<StandardMaterial>>,
                                    Option<&'static OwnLook>)>;

/// The materials a switch draws parts by, as `relight` has them this frame (`switch_parts`): the map's
/// level materials and standard ones, the light buffer an indoor part drawn by bevy's standard
/// material takes (the level's, or the flat test map's: `lamps`), and the flat test map's again where
/// it's the flat test map (`flat`: an indoor copy of a level material takes it there).
struct Looks<'a> {
    materials: &'a mut Assets<LevelMaterial>,
    standard: &'a Assets<StandardMaterial>,
    lamps: Handle<ShaderStorageBuffer>,
    flat: Option<Handle<ShaderStorageBuffer>>,
}

/// Each placed piece of scenery and object drawn by the light it's set to (see the module's notes): for
/// a thing switched indoors or outdoors (play_editor.rs `Thing::light`), and for one in a ship's room
/// (`Light::of`), each part under its root, and under its stand's for a turret on one (`StandUnder`, a root
/// of its own), drawn by the material for that light (`switch_parts`), parts made under them since (a
/// hummer's cut wheels, a breakable's) too; for one switched back to as its level, or out of the room, each
/// part's own material again. A thing never switched is left as its tool drew it. What a switched thing left
/// when it was destroyed (`LitAs`: a hummer's wreck, a breakable's debris and remains) is drawn by the light
/// it had. A ship's own light is play_ships.rs's.
#[allow(clippy::too_many_arguments)]
fn relight(mut commands: Commands, mut indoor: ResMut<Indoor>, placements: Res<Placements>, session: Res<Session>, map: Res<MapLevel>,
           level_lamps: Option<Res<LevelLamps>>, children: Query<&Children>, parts: Parts, stands: Query<(Entity, &StandUnder)>,
           left: Query<(Entity, &LitAs)>, mut materials: ResMut<Assets<LevelMaterial>>, standard: Res<Assets<StandardMaterial>>,
           mut buffers: ResMut<Assets<ShaderStorageBuffer>>, ships: ships::Rooms, places: Query<&Transform>) {
    if indoor.map != session.maps {
        indoor.start(session.maps);
    }
    if indoor.ships != ships.changes() {
        indoor.ships = ships.changes();
        indoor.ships_changed(ships.lights().collect());
    }
    let flat = map.0.is_none();
    // (the light buffer an indoor part drawn by bevy's standard material takes: the level's, or the flat
    // test map's)
    let lamps = match (&level_lamps, flat) {
        (Some(l), false) => l.0.clone(),
        _ => indoor.flat_lamps(&mut buffers).lamps,
    };
    let flat = flat.then(|| lamps.clone());
    let mut looks = Looks { materials: &mut materials, standard: &standard, lamps, flat };
    let indoor = &mut *indoor;
    for p in &placements.list {
        let (Some(root), Some(want)) = (p.entity, p.thing.light()) else { continue };
        let room = if placed_ships::ship_of(&p.thing).is_none() { indoor.room_of(root, places.get(root).ok(), &ships) } else { None };
        let light = Light::of(want, room);
        if light == Light::Own && !indoor.switched.contains_key(&root) {
            continue;
        }
        switch_parts(&mut commands, indoor, &mut looks, root, &light, &children, &parts);
        for (stand, _) in stands.iter().filter(|(_, s)| s.0 == root) {
            switch_parts(&mut commands, indoor, &mut looks, stand, &light, &children, &parts);
        }
        if light == Light::Own {
            indoor.switched.remove(&root);
        } else {
            indoor.switched.insert(root, want);
        }
    }
    for (root, lit) in &left {
        let light = Light::of(lit.0, indoor.room_of(root, places.get(root).ok(), &ships));
        switch_parts(&mut commands, indoor, &mut looks, root, &light, &children, &parts);
    }
    // (a thing deleted, or made again under a root of its own: its old root let go)
    if !indoor.switched.is_empty() {
        let roots: HashSet<Entity> = placements.list.iter().filter_map(|p| p.entity).collect();
        indoor.switched.retain(|e, _| roots.contains(e));
    }
}

/// Each part under `root` drawn by the material for light `want` (`relight`): a level material by its
/// indoor or outdoor copy (`level_copy`), the part's own kept on it (`OwnLook`); a standard one indoors
/// by a level material made from it with `looks.lamps` (`standard_copy`; not an unlit one, which no light
/// reaches), and outdoors as it is; both by the room's light buffer in a ship; as its level, each part's own
/// material again.
fn switch_parts(commands: &mut Commands, indoor: &mut Indoor, looks: &mut Looks, root: Entity, want: &Light, children: &Query<&Children>,
                parts: &Parts) {
    // (the buffer a standard part takes indoors, and the one a level material's indoor copy takes in place of
    // its own)
    let (lamps, into) = match want {
        Light::Room(room) => (room.clone(), Some(room.clone())),
        _ => (looks.lamps.clone(), looks.flat.clone()),
    };
    for e in children.iter_descendants(root) {
        let Ok((level, plain, own)) = parts.get(e) else { continue };
        match (want, own, level, plain) {
            // back to as its level, or a standard part outdoors: its own material again
            (Light::Own | Light::Outdoor, Some(OwnLook::Standard(s)), _, _) => {
                commands.entity(e).remove::<(OwnLook, MeshMaterial3d<LevelMaterial>)>().insert(MeshMaterial3d(s.clone()));
            }
            (Light::Own, Some(OwnLook::Level(m)), _, _) => {
                commands.entity(e).remove::<OwnLook>().insert(MeshMaterial3d(m.clone()));
            }
            (Light::Own, None, _, _) => {}
            // a standard part that is indoors already: only into another light, from one of a ship's rooms to the next
            (_, Some(OwnLook::Standard(s)), now, _) => {
                if now.and_then(|n| looks.materials.get(&n.0)).is_none_or(|m| m.extension.lamps != lamps) {
                    commands.entity(e).insert(MeshMaterial3d(standard_copy(indoor, looks, s, &lamps)));
                }
            }
            // a level material: its copy for the light
            (_, own, Some(now), _) => {
                let mine = match own {
                    Some(OwnLook::Level(m)) => m.clone(),
                    _ => now.0.clone(),
                };
                let copy = level_copy(indoor, looks.materials, &mine, *want != Light::Outdoor, into.as_ref());
                if own.is_none() {
                    commands.entity(e).insert(OwnLook::Level(mine));
                }
                if now.0 != copy {
                    commands.entity(e).insert(MeshMaterial3d(copy));
                }
            }
            // a standard material indoors: a level material made from it
            (Light::Indoor | Light::Room(_), None, None, Some(s)) if looks.standard.get(&s.0).is_some_and(|m| !m.unlit) => {
                let copy = standard_copy(indoor, looks, &s.0, &lamps);
                commands.entity(e).remove::<MeshMaterial3d<StandardMaterial>>().insert((OwnLook::Standard(s.0.clone()), MeshMaterial3d(copy)));
            }
            _ => {}
        }
    }
}

/// The level material that a part with bevy's standard material `own` is drawn by indoors, with the light
/// buffer `lamps`: made from it once a map and buffer (`Indoor::standard_copies`).
fn standard_copy(indoor: &mut Indoor, looks: &mut Looks, own: &Handle<StandardMaterial>, lamps: &Handle<ShaderStorageBuffer>) -> Handle<LevelMaterial> {
    let made = indoor.standard_copies.entry((own.id(), lamps.id()));
    made.or_insert_with(|| {
        let base = looks.standard.get(own).cloned().unwrap_or_default();
        looks.materials.add(LevelMaterial { base, extension: Lamps { lamps: lamps.clone(), indoor: true, ..default() } })
    }).clone()
}

/// Level material `own`'s copy lit by the indoor pair (`indoor`) or by the outdoor one, made once a map
/// (`Indoor::level_copies`): `own` itself where it's lit so already. On the flat test map (`into`, its
/// light buffer) an indoor copy takes that buffer, whose pairs the floor's lights and the map's indoor
/// light are (`flat_lights`): a hummer's or a wreck's materials are made with a buffer of their own. In a
/// ship's room it takes the room's.
fn level_copy(indoor: &mut Indoor, materials: &mut Assets<LevelMaterial>, own: &Handle<LevelMaterial>, lit_indoor: bool,
              into: Option<&Handle<ShaderStorageBuffer>>) -> Handle<LevelMaterial> {
    let key = (own.id(), lit_indoor, into.filter(|_| lit_indoor).map(Handle::id));
    if let Some(c) = indoor.level_copies.get(&key) {
        return c.clone();
    }
    let Some(m) = materials.get(own) else { return own.clone() };
    let buffer = match into {
        Some(f) if lit_indoor => f.clone(),
        _ => m.extension.lamps.clone(),
    };
    let copy = if m.extension.indoor == lit_indoor && m.extension.lamps == buffer {
        own.clone()
    } else {
        let mut c = m.clone();
        c.extension.indoor = lit_indoor;
        c.extension.lamps = buffer;
        materials.add(c)
    };
    indoor.level_copies.insert(key, copy.clone());
    copy
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The switch goes as its level, indoor, outdoor and round; each light's word reads back (in any
    /// case); a level object's light-usage gives its copy the light its level gives it.
    #[test]
    fn the_switch_and_its_words() {
        assert_eq!(LightUse::default(), LightUse::Level);
        assert_eq!([LightUse::Level.next(), LightUse::Indoor.next(), LightUse::Outdoor.next()], [LightUse::Indoor, LightUse::Outdoor, LightUse::Level]);
        for l in LightUse::ALL {
            assert_eq!(LightUse::of_word(l.word()), Some(l));
            assert_eq!(LightUse::of_word(&l.word().to_uppercase()), Some(l));
        }
        assert_eq!(LightUse::of_word("geoset"), None);
        assert_eq!([0, 1, 2, 3, 9].map(LightUse::of_usage), [LightUse::Outdoor, LightUse::Indoor, LightUse::Outdoor, LightUse::Level, LightUse::Level]);
    }

    /// A level material's indoor copy is made once and kept, its outdoor copy is the material itself
    /// where it's lit outdoors already, and on the flat test map an indoor copy takes the map's buffer.
    #[test]
    fn a_material_is_copied_once_for_each_light() {
        let mut materials = Assets::<LevelMaterial>::default();
        let mut buffers = Assets::<ShaderStorageBuffer>::default();
        let mut indoor = Indoor::default();
        let own_buffer = buffers.add(no_lights());
        let own = materials.add(LevelMaterial { base: StandardMaterial::default(), extension: Lamps { lamps: own_buffer.clone(), ..default() } });
        let lit = level_copy(&mut indoor, &mut materials, &own, true, None);
        assert_ne!(lit, own);
        assert!(materials.get(&lit).is_some_and(|m| m.extension.indoor && m.extension.lamps == own_buffer));
        assert_eq!(level_copy(&mut indoor, &mut materials, &own, true, None), lit);
        assert_eq!(level_copy(&mut indoor, &mut materials, &own, false, None), own);
        let flat = indoor.flat_lamps(&mut buffers).lamps;
        indoor.start(1);
        let on_flat = level_copy(&mut indoor, &mut materials, &own, true, Some(&flat));
        assert!(materials.get(&on_flat).is_some_and(|m| m.extension.indoor && m.extension.lamps == flat));
        assert_eq!(indoor.flat_lamps(&mut buffers).lamps, flat);
    }

    /// A thing in a ship's room is lit by that room's lamps where it's lit as its level or indoors, and not
    /// where it's switched outdoors.
    #[test]
    fn a_ships_room_lights_what_isnt_switched_outdoors() {
        let room = Assets::<ShaderStorageBuffer>::default().add(no_lights());
        let lit = |room: Option<&Handle<ShaderStorageBuffer>>| LightUse::ALL.map(|want| Light::of(want, room.cloned()));
        assert_eq!(lit(None), [Light::Own, Light::Indoor, Light::Outdoor]);
        assert_eq!(lit(Some(&room)), [Light::Room(room.clone()), Light::Room(room), Light::Outdoor]);
    }

    /// The parts of a thing in a ship's room, a level material's and one of bevy's standard ones, are drawn by
    /// that room's light buffer, and by the next room's when it's in that; outside each has its own material
    /// again, or the map's indoor light if it's switched indoors. What was made for a room is let go when that
    /// is gone, and nothing else.
    #[test]
    fn a_thing_in_a_ship_takes_its_rooms_light() {
        use bevy::ecs::system::RunSystemOnce;
        let (mut materials, mut standard, mut buffers) = (Assets::<LevelMaterial>::default(), Assets::<StandardMaterial>::default(), Assets::default());
        let [map, hold, cabin] = [(); 3].map(|_| buffers.add(no_lights()));
        let own = materials.add(LevelMaterial { base: default(), extension: Lamps { lamps: map.clone(), ..default() } });
        let plain = standard.add(StandardMaterial::default());
        let mut world = World::new();
        let root = world.spawn_empty().id();
        let two = [world.spawn((MeshMaterial3d(own.clone()), ChildOf(root))).id(), world.spawn((MeshMaterial3d(plain.clone()), ChildOf(root))).id()];
        world.insert_resource(materials);
        world.insert_resource(standard);
        world.init_resource::<Indoor>();
        // (the light buffer each is drawn by, and whether by its indoor lights; None for bevy's own material)
        let drawn = |world: &mut World, light: Light| {
            let lamps = map.clone();
            let draw = move |mut commands: Commands, mut indoor: ResMut<Indoor>, mut materials: ResMut<Assets<LevelMaterial>>, standard: Res<Assets<StandardMaterial>>,
                             children: Query<&Children>, parts: Parts| {
                let mut looks = Looks { materials: &mut materials, standard: &standard, lamps: lamps.clone(), flat: None };
                switch_parts(&mut commands, &mut indoor, &mut looks, root, &light, &children, &parts);
            };
            world.run_system_once(draw).expect("the system");
            two.map(|e| {
                let look = &world.get::<MeshMaterial3d<LevelMaterial>>(e)?.0;
                world.resource::<Assets<LevelMaterial>>().get(look).map(|m| (m.extension.lamps.clone(), m.extension.indoor))
            })
        };
        let by = |lamps: &Handle<ShaderStorageBuffer>| [0, 1].map(|_| Some((lamps.clone(), true)));
        let as_it_was = [Some((map.clone(), false)), None];
        for (light, want) in [(Light::Own, as_it_was.clone()), (Light::Room(hold.clone()), by(&hold)), (Light::Room(cabin.clone()), by(&cabin)), (Light::Indoor, by(&map)),
                              (Light::Room(hold.clone()), by(&hold)), (Light::Outdoor, as_it_was.clone()), (Light::Room(cabin.clone()), by(&cabin)), (Light::Own, as_it_was)] {
            assert_eq!(drawn(&mut world, light.clone()), want, "by {light:?}");
        }
        assert!(world.get::<MeshMaterial3d<LevelMaterial>>(two[0]).is_some_and(|m| m.0 == own) && world.get::<MeshMaterial3d<StandardMaterial>>(two[1]).is_some_and(|m| m.0 == plain));
        assert!(two.iter().all(|&e| world.get::<OwnLook>(e).is_none()));
        let mut indoor = world.resource_mut::<Indoor>();
        let kept = |indoor: &Indoor| [&map, &hold, &cabin].map(|b| indoor.standard_copies.keys().filter(|k| k.1 == b.id()).count() + indoor.level_copies.keys().filter(|k| k.2 == Some(b.id())).count());
        indoor.ships_changed([hold.id(), cabin.id()].into());
        assert_eq!(kept(&indoor), [1, 2, 2]);
        indoor.ships_changed([cabin.id()].into());
        assert_eq!(kept(&indoor), [1, 0, 2]);
        indoor.ships_changed(HashSet::new());
        assert_eq!((kept(&indoor), indoor.level_copies.len()), ([1, 0, 0], 2));
    }
}
