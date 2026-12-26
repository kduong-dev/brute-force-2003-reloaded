//! The troop ship with rooms inside, parked on a map's ground by the test hook `BF_TROOP_SHIP` (#983, its
//! first part): what the library builds from the player's own files (`bf_viewer::troop_ship`: the hull, the
//! rooms, the open door, the furniture, the collision) stood on the ground, drawn, lit and made solid. Without the hook
//! nothing here is added to the game: no system, no resource, and every map is as it was, the parked ships
//! of e10 and sdm_e10 among them. The ship doesn't fly, its door and ramp don't move, nobody sits in its
//! seats and the AI knows no way through it (the parts of #983 that come later).
//! viewer/docs/maps/troop-ship.md has the whole of it.
//!
//!  - **Where it stands** (`park`): over the hook's place, on its feet, leaning with the ground under them,
//!    its ramp let down to the ground (`ship_rooms::stand`, `troop_ship::ramp_turn`).
//!  - **How it is drawn**: outside, the game's hull and ramp by the map's own lights, as a level draws a
//!    placed object (LU_GEOSET, the light-usage of the levels' own four ships). Inside, by the ship's lamps
//!    alone: the hold, the main deck and the upper deck have a light buffer each (`level_scene::lamp_buffer`)
//!    with that deck's lamps in it, since a lamp shines through walls (the game's lamps cast no shadow), and
//!    a weak light of the rooms' own (`INDOOR`) in place of the map's sun, by the same swap that lights a
//!    level's indoor scenery (lamps.wgsl `indoor_swap`). The rooms' walls have the pictures of the hold's
//!    walls and of the hull's trim, from the player's files.
//!  - **The furniture** (`troop_ship::props`) is the game's own props, read on a thread of their own from other levels'
//!    archives by the loader made for the hummer's cab (#984, bf/props.rs), put together into a mesh a room and
//!    material, each drawn as the levels draw it (the screens scroll by the liquids' clock), and as solid as the
//!    game has it. One that can't be read is said in the log and left out.
//!  - **What it stops**: the whole of it is one placed object of the arena (`Arena::place_with_blocker`, as the
//!    map editor's scenery is), which characters, shots, grenades, corpses, decals and the follow camera meet as
//!    they meet a level's; its rails, and upright walls along the hull's leaning ones, round its furniture, at the ramp's
//!    sides and at its way in, hold characters alone, as the levels' blockers do. A jump under its ceilings is held as one in a cave is
//!    (`ceiling_over`, play.rs `under_rock`): most of its rooms are lower than a jump is high. What goes off at a ceiling or a
//!    leaning wall is put on the floor under it, not on the deck above or the ground outside (`under_the_deck`).
//!  - **The cameras** stay under its ceilings too where the character is taller than the body he is moved as: the follow camera's
//!    pivot (`under_ceiling`) and the first-person view's eyes (`eyes_under_ceiling`).
//!  - **The AI** goes round its ramp on the ground (`round_the_ramp`), which holds whoever walks under it.
//!  - **The characters' light** (play.rs `lamp_characters`): the ship's lamps join the level's for them. On the
//!    flat test floor, which has no level to join, they are lit by the floor's lights alone.
//!
//! Test hooks: `BF_TROOP_SHIP=<x>,<z>[,<yaw>]` parks it (`Berth`); `BF_TEST_SHIP_WALK` starts the player
//! at a place in it and walks him through its rooms (`Walk`).

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::RwLock;
use std::time::Instant;

use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::Face;
use bevy::render::storage::ShaderStorageBuffer;
use bf_viewer::bf::level::{LevelLamp, LU_GEOSET};
use bf_viewer::level_scene::{indoor_lit, indoor_pair_into, lamp_buffer, lamps_of, liquid_materials, material, outdoor_pair_into, spawn_object_parts, Lamps,
                             LevelLamps, LevelMaterial, LiquidMaterial, ObjectPart};
use bf_viewer::ship_rooms::clip::{fan, Vertex};
use bf_viewer::ship_rooms::furniture::{kinds, Stock};
use bf_viewer::ship_rooms::ramp::Ramp;
use bf_viewer::ship_rooms::{bounced, ceiling, over_a_floor, short_of, stand, Lamp, Sheet, MOST_LEAN};
use bf_viewer::troop_ship::props::{furnish, lamps, props};
use bf_viewer::troop_ship::rooms::{Finish, Room};
use bf_viewer::troop_ship::{ramp_turn, ramp_walls, Files, Ship, SHIP_LEVEL, TRIM_MATERIAL, WALL_MATERIAL};

use super::*;

/// The rooms' own light besides their lamps, in the place of the map's sun (linear, 1 a texture as bright as it
/// is): a weak one from the left over the nose (the way toward it, its colour), so that a wall, a floor and a
/// ceiling are told apart where no lamp reaches, and the ambient. A fit to the design's pictures, with the lamps'
/// strengths (`troop_ship::props::lamps`): their light from all round is that bright and that blue.
const INDOOR: (Vec3, [f32; 3], [f32; 3]) = (Vec3::new(-0.35, 0.8, -0.5), [0.1, 0.1, 0.13], [0.8, 0.95, 1.2]);
/// How much of the ship's lamps the characters take (of their linear colours). The lamps are as strong as the walls
/// need them, several to a wall, while a character is lit by all of them at once, the other decks' too, and by the
/// map's sun besides (play.rs `lamp_characters`): in full they would make him 2 to 4 times as bright as he is. At this
/// share they add 0.15 of his texture in the gunner's room to 0.45 in the crew room, about what the levels' own lamps
/// do. Reloaded's own.
const CHARACTER_SHARE: f32 = 0.12;
/// How bright the floors' picture is against the walls', which is the same one (`Finish::Plate`). The design's.
const PLATE: f32 = 0.8;
/// The plain dark grey of the ribs and of the cockpit's dash (`Finish::Dark`; linear). The design's.
const DARK: LinearRgba = LinearRgba::rgb(0.035, 0.04, 0.045);
/// The plain yellow of the edges of the stairs and the steps, their rails, the door frames and the gun racks' bars
/// (`Finish::Hazard`; linear). The design's.
const HAZARD: LinearRgba = LinearRgba::rgb(0.5, 0.33, 0.03);
/// The windscreen's middle plate: a pale blue glass seen through from both sides (linear, its opacity last).
/// The design's.
const GLASS: LinearRgba = LinearRgba::new(0.1, 0.3, 0.5, 0.3);
/// The material of the lit face of the lamps' fixtures: the one of theirs without a picture.
const LAMP_FACE: u32 = 0xF30B_D4A8;
/// What that face is drawn with: a warm white that takes no light (linear). The design's, and as the hummer's cab has it (#984).
const LAMP_LIGHT: LinearRgba = LinearRgba::rgb(1.0, 0.93, 0.8);
/// The name the ship's lamps have among a level's (`Level::lamps`), to know them by. Reloaded's own.
const LAMP_NAME: &str = "bf_troop_ship_lamp";

/// The parked ship's number in the arena (`Arena::place_with_blocker`), what `ceiling_over` looks for; NO_SHIP without one.
static SHIP_OBJECT: AtomicU32 = AtomicU32::new(NO_SHIP);
/// SHIP_OBJECT while none is parked: no object's number.
const NO_SHIP: u32 = u32::MAX;
/// The parked ship's ramp, for `round_the_ramp`; an old ship's while SHIP_OBJECT is none.
static RAMP: RwLock<Option<Ramp>> = RwLock::new(None);

/// The numbers of a hook's value, separated by commas; None if one of them isn't a number.
fn numbers(v: &str) -> Option<Vec<f32>> {
    v.split(',').map(|x| x.trim().parse::<f32>().ok().filter(|f| f.is_finite())).collect()
}

/// BF_TROOP_SHIP=<x>,<z>[,<yaw>]: a troop ship parked on the map's ground with its middle, between its
/// landing legs, at (x, z), turned `yaw` degrees counterclockwise seen from above; at 0, or without one, its
/// nose and its ramp point toward -z, the ramp's foot 13 m in front of its middle. It is 54 m long and 37 m across
/// the wings, and it stands on its legs within 8 m either side of the middle, 4 m behind it and 18 m in front: the
/// hook's user picks a place where that is level and empty, or a tree of the map's grows through its rooms.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
struct Berth {
    at: Vec2,
    yaw: f32,
}

impl Berth {
    /// The hook from the environment; None when it isn't set or doesn't read (said).
    fn from_env() -> Option<Berth> {
        let v = std::env::var("BF_TROOP_SHIP").ok()?;
        let berth = Berth::parse(&v);
        if berth.is_none() {
            eprintln!("BF_TROOP_SHIP={v:?}: wants <x>,<z>[,<yaw>]: no ship");
        }
        berth
    }

    /// `from_env` on a value, so that a test can read it without the environment.
    fn parse(v: &str) -> Option<Berth> {
        match numbers(v)?[..] {
            [x, z] => Some(Berth { at: Vec2::new(x, z), yaw: 0.0 }),
            [x, z, yaw] => Some(Berth { at: Vec2::new(x, z), yaw: yaw.to_radians() }),
            _ => None,
        }
    }
}

/// A place `Walk` goes to: (x, z) in the ship's frame, and how long he stands there (s).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Stop {
    at: Vec2,
    wait: f32,
}

/// BF_TEST_SHIP_WALK=<x>,<z>,<y>[;<x>,<z>[,<s>]...], in the ship's own frame (x to its right, z to its tail, y
/// up): the player starts on the floor under (x, y, z) in the parked ship and, from 1 s on (BF_TEST_GO_AT), runs
/// straight to each place after it in turn, the camera behind him, standing there `s` seconds before he goes on;
/// at the last he stands. Prints each arrival, "stuck" where he comes no nearer for STUCK s, and at the last stop in
/// how many frames a wall stood between him and the camera. The stick and the camera's heading are the hook's all
/// the while; with BF_TEST_GOTO its other hooks go on too (BF_TEST_WALK, BF_TEST_JUMP, BF_TEST_FIRE, BF_CAMERA_PITCH).
#[derive(Resource, Clone, Debug, PartialEq)]
struct Walk {
    from: Vec3,
    stops: Vec<Stop>,
    /// the ship's frame in the world, once it is parked
    ship: Option<Transform>,
    /// the stop he is going to or standing at
    next: usize,
    /// since when he has stood there (`Player::sim_time`)
    there: Option<f32>,
    /// the nearest he has come to it, and when
    nearest: (f32, f32),
    /// how the camera has fared on the way: the frames, those with a wall between it and the middle of him, and how
    /// far behind one it was at most (m)
    camera: (usize, usize, f32),
}

/// How near (m) the walk comes to a stop before it is there: a runner turns in 0.87 m (7.8 m/s at TURN_RATE), so one much nearer
/// would have him circle a stop beside him for good. The test's own, tried: with it all seven who walk through the ship on its page
/// (viewer/docs/maps/troop-ship.md) get to every stop.
const NEAR: f32 = 0.6;
/// How long (s) he comes no nearer before the walk says he is stuck. The test's own.
const STUCK: f32 = 1.5;

impl Walk {
    /// The hook from the environment; None when it isn't set or doesn't read (said).
    fn from_env() -> Option<Walk> {
        let v = std::env::var("BF_TEST_SHIP_WALK").ok()?;
        let walk = Walk::parse(&v);
        if walk.is_none() {
            eprintln!("BF_TEST_SHIP_WALK={v:?}: wants <x>,<z>,<y>[;<x>,<z>[,<s>]...]: no walk");
        }
        walk
    }

    /// `from_env` on a value.
    fn parse(v: &str) -> Option<Walk> {
        let mut places = v.split(';').map(numbers);
        let from = match places.next()??[..] {
            [x, z, y] => Vec3::new(x, y, z),
            _ => return None,
        };
        let stops = places.map(|p| match p?[..] {
            [x, z] => Some(Stop { at: Vec2::new(x, z), wait: 0.0 }),
            [x, z, wait] => Some(Stop { at: Vec2::new(x, z), wait }),
            _ => None,
        }).collect::<Option<Vec<Stop>>>()?;
        Some(Walk { from, stops, ship: None, next: 0, there: None, nearest: (f32::MAX, 0.0), camera: (0, 0, 0.0) })
    }

    /// Where `at` (in the world) is in the ship's frame, once it is parked.
    fn aboard(&self, at: Vec3) -> Option<Vec3> {
        Some(self.ship?.compute_affine().inverse().transform_point3(at))
    }

    /// The way from `at` to the stop he is going to, along the ship's decks: (x, z) in the world.
    fn way(&self, at: Vec3) -> Option<Vec2> {
        let to = self.stops.get(self.next)?.at - self.aboard(at)?.xz();
        Some((self.ship?.rotation * Vec3::new(to.x, 0.0, to.y)).xz())
    }
}

/// The ship parked as a map starts and, with its hook, the walk through it. Both only with BF_TROOP_SHIP, so a run
/// without it has the schedules it had.
pub fn plugin(app: &mut App) {
    let Some(berth) = Berth::from_env() else { return };
    app.insert_resource(berth).add_systems(OnEnter(AppState::Playing), park.after(setup));
    if let Some(route) = Walk::from_env() {
        // (the walk starts again with the map)
        app.insert_resource(route.clone())
            .add_systems(OnEnter(AppState::Playing), (move |mut walk: ResMut<Walk>| *walk = route.clone()).before(park))
            // (after the stick is read, as the hooks that hold it are, and before the characters step)
            .add_systems(Update, walk.after(doors).before(update_player).run_if(in_state(AppState::Playing)));
    }
}

/// What the ship's materials are made with: the files they are read from, the assets they go in, the map's lights
/// for what is outside and each space's own for what is inside, and those made so far, by the game's material.
struct Looks<'a> {
    game: Game,
    materials: &'a mut Assets<LevelMaterial>,
    images: &'a mut Assets<Image>,
    map: Lamps,
    rooms: HashMap<Room, Lamps>,
    made: HashMap<u32, Handle<LevelMaterial>>,
}

impl Looks<'_> {
    /// The game's material `id` as the levels draw it (`level_scene::material`), lit by `lights`.
    fn of(&mut self, id: u32, lights: Lamps) -> LevelMaterial {
        let made = material(&mut self.game, self.images, self.materials, &self.map, &mut self.made, id, false, true);
        LevelMaterial { base: self.materials.get(&made).map(|m| m.base.clone()).unwrap_or_default(), extension: lights }
    }

    /// What one of the props' materials is drawn with in the light of `room`: as the levels draw it, but for the lamps' own face.
    fn prop(&mut self, id: u32, room: Room) -> LevelMaterial {
        let lights = self.rooms[&room].clone();
        if id == LAMP_FACE {
            return LevelMaterial { base: StandardMaterial { base_color: LAMP_LIGHT.into(), unlit: true, ..default() }, extension: lights };
        }
        self.of(id, lights)
    }

    /// The parts of the game's mesh `sheets`, placed by `at`: lit by the lamps of `room`, or outside (None) by the
    /// map's lights, each geoset by the pair its own flag says (LU_GEOSET, as the levels' ships are).
    fn sheets(&mut self, meshes: &mut Assets<Mesh>, sheets: &[Sheet], room: Option<Room>, at: Transform) -> Vec<ObjectPart> {
        sheets.iter().map(|s| {
            let lights = match room {
                Some(r) => self.rooms[&r].clone(),
                None => Lamps { indoor: indoor_lit(LU_GEOSET, s.indoor), ..self.map.clone() },
            };
            let look = self.of(s.material, lights);
            self.part(meshes, mesh(&s.tris), look, at, s.material)
        }).collect()
    }

    /// What a finish of the rooms' is drawn with, in the light of `room`: a picture of the game's or a plain
    /// colour, from its front alone or from `both` sides (`Look::sheet`).
    fn finish(&mut self, finish: Finish, room: Room, both: bool) -> LevelMaterial {
        let lights = self.rooms[&room].clone();
        let mut look = match finish {
            Finish::Wall | Finish::Plate => self.of(WALL_MATERIAL, lights),
            Finish::Trim => self.of(TRIM_MATERIAL, lights),
            Finish::Dark | Finish::Hazard => {
                let colour = if finish == Finish::Dark { DARK } else { HAZARD };
                LevelMaterial { base: StandardMaterial { base_color: colour.into(), perceptual_roughness: 0.9, reflectance: 0.2, ..default() }, extension: lights }
            }
        };
        if finish == Finish::Plate {
            look.base.base_color = LinearRgba::rgb(PLATE, PLATE, PLATE).into();
        }
        (look.base.cull_mode, look.base.double_sided) = (Some(Face::Back).filter(|_| !both), both);
        look
    }

    /// One part of the ship, ready to be put under its root.
    fn part(&mut self, meshes: &mut Assets<Mesh>, mesh: Mesh, look: LevelMaterial, at: Transform, id: u32) -> ObjectPart {
        ObjectPart { mesh: meshes.add(mesh), indoor: look.extension.indoor, material: self.materials.add(look), at, slide: None, name: 0, material_id: id }
    }
}

/// A mesh of these triangles, each corner with a normal and a place on its picture of its own.
fn mesh(tris: &[[Vertex; 3]]) -> Mesh {
    let corners = || tris.iter().flatten();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners().map(|c| c.at.to_array()).collect::<Vec<_>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, corners().map(|c| c.normal.to_array()).collect::<Vec<_>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, corners().map(|c| c.uv.to_array()).collect::<Vec<_>>())
        .with_inserted_indices(Indices::U32((0..3 * tris.len() as u32).collect()))
}

/// The light buffer of one of the ship's spaces: its lamps (`troop_ship::props::lamps`) where the ship stands
/// (`at`), and INDOOR in place of the map's sun, `suns` (the way toward each and its colour, as
/// `level_scene::spawn_lighting` or the flat floor made bevy's lights: lamps.wgsl's `outdoor_light` knows them by
/// both).
fn room_lights(room: Room, at: &Transform, suns: &[(Vec3, [f32; 3])]) -> ShaderStorageBuffer {
    let own: Vec<LevelLamp> = lamps().iter().filter(|l| l.room == room).map(|l| LevelLamp { indoor: true, ..level_lamp(l, at, 1.0) }).collect();
    let mut buffer = lamp_buffer(&own);
    outdoor_pair_into(&mut buffer, suns);
    let (toward, key, ambient) = INDOOR;
    indoor_pair_into(&mut buffer, &[(at.rotation * toward, written(key, 1.0))], Some(written(ambient, 1.0)));
    buffer
}

/// `share` of a linear colour as the levels' files write a lamp's: sRGB numbers, over 1 for one brighter than 1.
fn written(colour: [f32; 3], share: f32) -> [f32; 3] {
    let [r, g, b] = colour.map(|c| c * share);
    let c = Srgba::from(LinearRgba::rgb(r, g, b));
    [c.red, c.green, c.blue]
}

/// One of the ship's lamps where the ship stands (`at`), at `share` of its strength, as a level's lamp that lights
/// neither pair's surfaces.
fn level_lamp(l: &Lamp<Room>, at: &Transform, share: f32) -> LevelLamp {
    LevelLamp { kind: 0, name: bf_viewer::bf::hash::h(LAMP_NAME), at: at.transform_point(l.at), color: written(l.colour, share), range: l.range, falloff: 3,
                indoor: false, outdoor: false, parent: 0 }
}

/// The ground's height at (x, z): the terrain's, else the highest floor there (as `player_at_start` puts a
/// character), else the flat test floor's.
fn ground(at: Vec2) -> f32 {
    world::arena().and_then(|a| a.ground(at.x, at.y).or_else(|| a.floor_below(at.x, at.y, f32::MAX, world::Body::Player).map(|f| f.0))).unwrap_or(GROUND)
}

/// Parks the ship as the map starts, once the map is up (`setup`): reads it and its furniture from the player's files,
/// stands it on the ground, spawns what is drawn of it, puts its collision in the arena and its lamps with the level's
/// for the characters. It goes with the map (`end_play`: its entities aren't in the map's first snapshot, the arena is
/// the map's).
#[allow(clippy::too_many_arguments)]
fn park(mut commands: Commands, berth: Res<Berth>, game: Res<GameData>, mut map: ResMut<MapLevel>, level_lamps: Option<Res<LevelLamps>>,
        suns: Query<(&DirectionalLight, &Transform)>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<LevelMaterial>>,
        mut liquids: ResMut<Assets<LiquidMaterial>>, mut images: ResMut<Assets<Image>>, mut buffers: ResMut<Assets<ShaderStorageBuffer>>,
        walk: Option<ResMut<Walk>>, mut player: ResMut<Player>) {
    SHIP_OBJECT.store(NO_SHIP, Ordering::Relaxed);
    let began = Instant::now();
    let (mut game, base) = (game.0.scenery_base(), game.0.scenery_base());
    // (its furniture comes from four other archives, on threads of their own meanwhile)
    let stock = std::thread::spawn(move || Stock::read(&base, &data_dir(), kinds(&props())));
    let read = game.load_scenery(&data_dir(), SHIP_LEVEL).map_err(|e| e.to_string()).and_then(|_| Files::read(&game));
    let read_ms = began.elapsed().as_secs_f32() * 1000.0;
    let (files, ship) = match read.and_then(|f| f.build().map(|s| (f, s))) {
        Ok(built) => built,
        Err(e) => return eprintln!("troop ship: not parked: {e}"),
    };
    let feet = files.feet();
    let at = stand(berth.at, berth.yaw, &feet, bf_viewer::troop_ship::GROUND, ground);
    let down = ramp_turn(|turn| at.transform_point(files.ramp_foot(turn)), |p| ground(p.xz()));
    // its lights: the map's for the outside, each space's own for the inside
    let suns: Vec<(Vec3, [f32; 3])> = suns.iter().map(|(light, t)| { let c = light.color.to_srgba(); (t.back().as_vec3(), [c.red, c.green, c.blue]) }).collect();
    let outside = match (map.0.as_ref(), level_lamps) {
        (Some(_), Some(l)) => Lamps { lamps: l.0.clone(), ..default() },
        _ => lamps_of(None, &mut buffers),
    };
    let rooms = [Room::Hold, Room::Main, Room::Upper]
        .map(|r| (r, Lamps { lamps: buffers.add(room_lights(r, &at, &suns)), indoor: true, ..default() })).into_iter().collect();
    let mut looks = Looks { game, materials: &mut materials, images: &mut images, map: outside, rooms, made: HashMap::new() };
    // what is drawn
    let mut parts = looks.sheets(&mut meshes, &ship.hull, None, Transform::IDENTITY);
    parts.extend(looks.sheets(&mut meshes, &files.ramp_sheets(), None, files.ramp_at(down)));
    parts.extend(looks.sheets(&mut meshes, &ship.hold, Some(Room::Hold), Transform::IDENTITY));
    parts.extend(looks.sheets(&mut meshes, &ship.lining, Some(Room::Upper), Transform::IDENTITY));
    let outside_and_hold = parts.len();
    for ((room, finish, both), tris) in faces(&ship) {
        let look = looks.finish(finish, room, both);
        parts.push(looks.part(&mut meshes, mesh(&tris), look, Transform::IDENTITY, 0));
    }
    let glass = StandardMaterial { base_color: GLASS.into(), alpha_mode: AlphaMode::Blend, perceptual_roughness: 0.2, cull_mode: None, double_sided: true, ..default() };
    let glass = LevelMaterial { base: glass, extension: looks.map.clone() };
    parts.push(looks.part(&mut meshes, mesh(&ship.pane), glass, Transform::IDENTITY, 0));
    let rooms_too = parts.len();
    // the furniture, in the light of the room it stands in; the screens' picture moves, by its material's own class
    let waited = Instant::now();
    let stock = stock.join().map_err(|_| eprintln!("troop ship: its furniture's reader panicked: it goes without")).ok();
    let waited_ms = waited.elapsed().as_secs_f32() * 1000.0;
    let (mut furniture, mut screens) = (Default::default(), vec![]);
    if let Some(stock) = stock {
        for (name, why) in stock.missing() {
            eprintln!("troop ship: goes without its {name}: {why}");
        }
        furniture = furnish(&stock, &ship);
        println!("troop ship: {} of {} props put down; read {}, {waited_ms:.0} ms of it waited for", furniture.count, props().len(), stock.props.summary());
        (looks.game, looks.made) = (stock.props.materials, HashMap::new());
        let mut moving = HashMap::new();
        for part in &furniture.shapes.parts {
            let (room, id) = part.look;
            match liquid_materials(&mut looks.game, looks.images, &mut liquids, &mut moving, id, false, [0.0; 3]) {
                Some(passes) => screens.push((meshes.add(part.mesh()), passes)),
                None => {
                    let look = looks.prop(id, room);
                    parts.push(looks.part(&mut meshes, part.mesh(), look, Transform::IDENTITY, id));
                }
            }
        }
    }
    let root = commands.spawn((at, Visibility::default(), Name::new("troop ship"))).id();
    spawn_object_parts(&mut commands, &parts, root, |p| p.material.clone());
    for (mesh, pass) in screens.iter().flat_map(|(mesh, passes)| passes.iter().map(move |p| (mesh, p))) {
        commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(pass.clone()), Transform::IDENTITY, NotShadowCaster, ChildOf(root)));
    }
    // what it stops, and what the AI has to know of it
    let ramp = files.ramp_solid(down);
    let solid = [&ship.solid[..], &ramp, &furniture.solid].concat();
    let blocker = [&ship.blocker[..], &ramp_walls(&ramp), &furniture.blocker].concat();
    let (arena, object) = world::Arena::place_with_blocker(&solid, &blocker, at.compute_matrix(), GROUND);
    *RAMP.write().unwrap_or_else(|e| e.into_inner()) = ship.ramp(&ramp, at);
    SHIP_OBJECT.store(object, Ordering::Relaxed);
    // the characters' light (a map played again has the last ship's lamps)
    if let Some(level) = &mut map.0 {
        level.lamps.retain(|l| l.name != bf_viewer::bf::hash::h(LAMP_NAME));
        // (the outdoor pair's lamps light them, `level_scene::lamp_light_at`; the scenery's own buffer is made already)
        level.lamps.extend(lamps().iter().map(|l| LevelLamp { outdoor: true, ..level_lamp(l, &at, CHARACTER_SHARE) }));
    }
    let lean = (at.rotation * Vec3::Y).angle_between(Vec3::Y).to_degrees();
    let count = |s: &[Sheet]| s.iter().map(|s| s.tris.len()).sum::<usize>();
    let gaps = feet.iter().map(|&f| { let p = at.transform_point(f); p.y - ground(p.xz()) }).fold((f32::MAX, f32::MIN), |(lo, hi), g| (lo.min(g), hi.max(g)));
    println!("troop ship: parked at {:.2}, turned {:.0} deg, leaning {lean:.1} deg; its feet {:.2} to {:.2} m over the ground, its ramp down {:.1} deg",
             at.translation, berth.yaw.to_degrees(), gaps.0, gaps.1, down.to_degrees());
    let of_furniture = furniture.shapes.parts.iter().map(|p| p.indices.len() / 3).sum::<usize>();
    println!("troop ship: {} parts ({} the hull, the ramp and the hold, {} the furniture), triangles: hull {}, ramp {}, hold {}, lining {}, rooms {}, glass {}, \
              furniture {of_furniture}; collision {} ({} the furniture's) and {} for people alone ({}), the arena's {}; read in {read_ms:.0} ms, all in {:.0} ms",
             parts.len() + screens.len(), outside_and_hold, parts.len() + screens.len() - rooms_too, count(&ship.hull), count(&files.ramp_sheets()), count(&ship.hold),
             count(&ship.lining), faces(&ship).values().map(Vec::len).sum::<usize>(), ship.pane.len(), solid.len(), furniture.solid.len(), blocker.len(),
             furniture.blocker.len(), arena.stats().0, began.elapsed().as_secs_f32() * 1000.0);
    if lean > MOST_LEAN {
        eprintln!("troop ship: it leans {lean:.1} degrees, more than the {MOST_LEAN} its rooms are made for: a more level place would do better");
    }
    if let Some(mut walk) = walk {
        start_walk(&mut walk, &mut player, at, &arena);
    }
}

/// The rooms' drawn faces as triangles, by the space whose lamps light them, their finish and whether they are drawn
/// from both sides (a mesh each, in a fixed order).
fn faces(ship: &Ship) -> std::collections::BTreeMap<(Room, Finish, bool), Vec<[Vertex; 3]>> {
    let mut out = std::collections::BTreeMap::<_, Vec<_>>::new();
    for (f, (room, finish)) in ship.faces.iter().filter_map(|f| f.look.drawn.map(|with| (f, with))) {
        let corner = |p: Vec3| Vertex { at: p, normal: f.normal, uv: f.uv(p) };
        out.entry((room, finish, f.look.both)).or_default().extend(fan(&f.points).map(|t| t.map(corner)));
    }
    out
}

/// Puts the player where the walk starts in the ship parked at `ship`: on the floor under it, facing the first stop.
fn start_walk(walk: &mut Walk, player: &mut Player, ship: Transform, arena: &world::Arena) {
    walk.ship = Some(ship);
    let from = ship.transform_point(walk.from);
    let feet = arena.floor_below(from.x, from.z, from.y + STEP_UP, world::Body::Player).map_or(from.y, |f| f.0);
    player.position = Vec3::new(from.x, feet - GROUND, from.z);
    // (no longer on the map's start point, whose walls let him out: `Player::start_wall`)
    (player.prev_xz, player.fall_from, player.start_wall) = (from.xz(), feet, false);
    if let Some(to) = walk.way(from).filter(|to| to.length() > NEAR) {
        player.yaw = (-to.x).atan2(-to.y);
        player.cam_yaw = player.yaw;
    }
    println!("ship walk: starts at {:.2} ({:.2} in the ship)", from.with_y(feet), walk.aboard(from.with_y(feet)).unwrap_or(walk.from));
}

/// The walk's step each frame (`Walk`): the stick and the camera's heading toward the stop he is going to.
fn walk(mut walk: ResMut<Walk>, mut player: ResMut<Player>) {
    let now = player.sim_time;
    player.move_input = Vec2::ZERO;
    let go_at = std::env::var("BF_TEST_GO_AT").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(1.0);
    let at = player.position + Vec3::Y * (GROUND + player.height);
    let (Some(to), Some(feet)) = (walk.way(at).filter(|_| now > go_at), walk.aboard(at)) else { return };
    let stop = walk.stops[walk.next];
    let middle = at + Vec3::Y * (BODY_HEIGHT * 0.5);
    let to_the_camera = player.rig.at - middle;
    let wall = world::arena().and_then(|a| a.ray_normal(middle, to_the_camera.normalize_or(Vec3::Y), to_the_camera.length()));
    let behind = wall.map_or(0.0, |w| to_the_camera.length() - w.0);
    if behind > 0.0 {
        println!("t {now:.2}: ship walk: a wall between him and the camera, which is {behind:.2} m behind it; his feet at {feet:.2} in the ship");
    }
    walk.camera = (walk.camera.0 + 1, walk.camera.1 + (behind > 0.0) as usize, walk.camera.2.max(behind));
    if let Some(since) = walk.there {
        if now - since >= stop.wait {
            (walk.next, walk.there, walk.nearest) = (walk.next + 1, None, (f32::MAX, now));
        }
        return;
    }
    if to.length() < NEAR {
        println!("t {now:.2}: ship walk: at stop {} ({:.2}, {:.2}): his feet at {feet:.2} in the ship", walk.next + 1, stop.at.x, stop.at.y);
        if walk.next + 1 == walk.stops.len() {
            let (frames, walled, far) = walk.camera;
            println!("t {now:.2}: ship walk: done; a wall stood between him and the camera in {walled} of {frames} frames, the camera {far:.2} m behind it at most");
        }
        walk.there = Some(now);
        return;
    }
    if to.length() < walk.nearest.0 - 0.05 {
        walk.nearest = (to.length(), now);
    } else if now - walk.nearest.1 > STUCK {
        println!("t {now:.2}: ship walk: stuck {:.2} m from stop {} ({:.2}, {:.2}): his feet at {feet:.2} in the ship", to.length(), walk.next + 1, stop.at.x, stop.at.y);
        walk.nearest.1 = f32::MAX;
    }
    player.cam_yaw = (-to.x).atan2(-to.y);
    player.move_input = Vec2::Y;
}

/// The lowest face of the parked ship over a body of `radius` that goes from `from` to `to` (x, z), its middle at height
/// `mid`, within `reach` of that (`ship_rooms::ceiling`). What a jump in its rooms is held under (play.rs `under_rock`), as
/// play_editor_volume.rs `ceiling_over` finds a cave's. The game's own step stops at any face over a jump (FUN_00153810
/// sweeps the whole move); in Reloaded only a cave's and this ship's do. None without a ship.
pub(super) fn ceiling_over(a: &world::Arena, from: Vec2, to: Vec2, radius: f32, mid: f32, reach: f32) -> Option<f32> {
    let ship = SHIP_OBJECT.load(Ordering::Relaxed);
    if ship == NO_SHIP || reach <= 0.0 {
        return None;
    }
    ceiling(a, ship, from, to, radius, mid, reach)
}

/// The arena with the parked ship in it, and the ship's number there; None without a ship. The number is looked at first: without
/// the hook nobody who asks goes to the arena for it.
fn parked() -> Option<(Arc<world::Arena>, u32)> {
    let ship = Some(SHIP_OBJECT.load(Ordering::Relaxed)).filter(|s| *s != NO_SHIP)?;
    Some((world::arena()?, ship))
}

/// Where a thrown grenade's step from `from` to `to` (its middle; `radius` is its ball's) meets a face of the parked
/// ship, and that face's normal: the grenade put its radius off it, to bounce there as in a cave
/// (play_grenade.rs `into_rock`), or short of the next face in a corner (`ship_rooms::bounced`). Elsewhere a grenade
/// moves its whole step and is then pushed out of the walls within its radius (`Arena::push_out`), and ceilings aren't
/// looked for: a Frag thrown as hard as can be goes 0.43 m a frame at 60 frames a second, and more at a run. It would go
/// through the ship's walls, 14 cm thick or a single sheet, more often than not, and through every ceiling. None without a ship.
pub(super) fn into_ship(from: Vec3, to: Vec3, radius: f32) -> Option<(Vec3, Vec3)> {
    let (a, ship) = parked()?;
    bounced(&a, ship, from, to, radius)
}

/// Where a grenade's step from `from` ends that everything it met has brought to `to`: there, or short of a face of the
/// parked ship between the two (`ship_rooms::short_of`), as pushed out of one wall it could be past the next in a
/// corner. `to` itself without a ship.
pub(super) fn held_in(from: Vec3, to: Vec3, radius: f32) -> Vec3 {
    parked().map_or(to, |(a, ship)| short_of(&a, ship, from, to, radius))
}

/// How far over a grenade that goes off, a missile's blast or a wound the ground under it is looked for from (m), for the blast's
/// effects, its scorch and the blood: play_grenade.rs `blast`, play_missile.rs `go_off`, play_fx.rs `spawn_decal_alpha`.
const GROUND_LOOK: f32 = 0.5;

/// The point `at` of such a blast or wound, moved so that the look for its ground finds the parked ship's floor under it: off one
/// of its leaning walls (`ship_rooms::over_a_floor`), and lowered where one of its ceilings is less than GROUND_LOOK over it, for the
/// look to start under that, half way up to it. Through the wall the look finds the ground outside: a Frag that went off
/// against the hull by the walkway had its blast under the ship. From over the ceiling it finds the deck above or the roof: a Molotov
/// thrown in the crew room broke on its ceiling and burned on the ship's roof. `at` itself without a ship.
pub(super) fn under_the_deck(at: Vec3) -> Vec3 {
    let Some((a, ship)) = parked() else { return at };
    let at = over_a_floor(&a, ship, at);
    ceiling_over(&a, at.xz(), at.xz(), grenade::GRENADE_RADIUS, at.y, GROUND_LOOK).map_or(at, |c| at.with_y((at.y + c) * 0.5 - GROUND_LOOK))
}

/// Where a shot or a grenade leaves the character `p` whose muzzle or hand is at `at`: there, or, with a face of the
/// parked ship between it and the middle of him, on the near side of that face, a grenade's radius off it. A muzzle
/// reaches 0.5 m past his body and the ship's walls are 14 cm thick, with the next room or the hull's empty space behind
/// them: close to one he would shoot into the next room, and let go of a grenade inside the wall. On the levels it is
/// so at every thin wall. `at` itself without a ship. Reloaded's own.
pub(super) fn in_reach(p: &Player, at: Vec3) -> Vec3 {
    let middle = p.position + Vec3::Y * (GROUND + p.height + BODY_HEIGHT * 0.5);
    into_ship(middle, at, grenade::GRENADE_RADIUS).map_or(at, |(near, _)| near)
}

/// Where one of the AI's at `at` who makes for `to` (both at the height of the hips, as play_avoid.rs `steer` has them) goes first
/// so that the parked ship's ramp doesn't hold him on the ground under it or beside it (`ship_rooms::ramp`), and that ramp, for his
/// feelers to leave out. `to` itself and no ramp aboard the ship, for one who goes up it, and without one.
pub(super) fn round_the_ramp(at: Vec3, to: Vec3) -> (Vec3, Option<Ramp>) {
    if SHIP_OBJECT.load(Ordering::Relaxed) == NO_SHIP {
        return (to, None);
    }
    let (ramp, feet) = (*RAMP.read().unwrap_or_else(|e| e.into_inner()), Vec3::Y * GROUND);
    ramp.and_then(|r| r.way(at + feet, to + feet).map(|p| (p - feet, Some(r)))).unwrap_or((to, None))
}

/// Where those on the ground who follow somebody at `at` get nearest to him when he is in the parked ship's rooms over its ramp: beside
/// that (`Ramp::beside`), and there they stand (play_follow.rs `chase_straight`). `at` itself elsewhere, and without a ship.
pub(super) fn beside_the_ramp(at: Vec3) -> Vec3 {
    if SHIP_OBJECT.load(Ordering::Relaxed) == NO_SHIP {
        return at;
    }
    RAMP.read().unwrap_or_else(|e| e.into_inner()).map_or(at, |r| r.beside(at))
}

/// How far under a ceiling of the ship the follow camera's pivot is held (m, `under_ceiling`): as far as its eye is
/// under a cave's (play_camera.rs EYE_ROOM), which keeps the picture out of it. Reloaded's own.
const PIVOT_ROOM: f32 = 0.15;

/// The follow camera's pivot `at`, held under the ship's ceiling over it, looked for from `from` (a height: the
/// character's middle). It hangs at the height of his head as he stands (`Player::head_height`), and the tallest has
/// that over the upper deck's ceiling: the Seer Priest (2.74 m) had the camera on the ship's roof there. `at` itself
/// without a ship.
pub(super) fn under_ceiling(at: Vec3, from: f32) -> Vec3 {
    let over = parked().and_then(|(a, _)| ceiling_over(&a, at.xz(), at.xz(), 0.0, from, at.y + PIVOT_ROOM - from));
    over.map_or(at, |c| at.with_y(at.y.min(c - PIVOT_ROOM)))
}

/// The eyes `at` of the first-person view (play_first_person.rs `place_eyes`), held that view's OVERHEAD_CLEAR under the ship's
/// ceiling and what hangs from it, over them and as far round them. People are kept under the ceilings as bodies of BODY_HEIGHT
/// (1.9 m), and the eyes of the game's tallest are higher up: the Seer Priest's and Shadoon's 2.3 m over their feet, so where the
/// ceiling is low, and in a jump under any, they would look over it at the hull's inside and the sky. Looked for from inside of that
/// body's top, where nothing of the ship is, `column` its place (x, z) and `feet` its feet's height. `at` itself without a ship.
pub(super) fn eyes_under_ceiling(column: Vec2, at: Vec3, feet: f32) -> Vec3 {
    let Some((a, _)) = parked() else { return at };
    let (room, from) = (first_person::OVERHEAD_CLEAR, at.y.min(feet + BODY_HEIGHT - 0.1));
    ceiling_over(&a, column, at.xz(), room, from, at.y + room - from).map_or(at, |c| at.with_y(at.y.min(c - room)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The two hooks read as their docs say, and a value that doesn't read is none.
    #[test]
    fn the_hooks_read() {
        assert_eq!(Berth::parse("12, -40.5"), Some(Berth { at: Vec2::new(12.0, -40.5), yaw: 0.0 }));
        assert_eq!(Berth::parse("12,-40.5,90").map(|b| b.yaw), Some(90.0f32.to_radians()));
        for bad in ["", "12", "1,2,3,4", "a,b", "1,inf"] {
            assert_eq!(Berth::parse(bad), None, "{bad:?}");
        }
        let walk = Walk::parse("0,-15,-0.9; 0,-4 ;0,0.5,2").expect("a walk");
        assert_eq!(walk.from, Vec3::new(0.0, -0.9, -15.0));
        assert_eq!(walk.stops, [Stop { at: Vec2::new(0.0, -4.0), wait: 0.0 }, Stop { at: Vec2::new(0.0, 0.5), wait: 2.0 }]);
        for bad in ["0,-15", "0,-15,1;2", "0,-15,1;"] {
            assert_eq!(Walk::parse(bad), None, "{bad:?}");
        }
    }

    /// The body the library builds the ship's rooms round and checks them with (`ship_rooms::body`) is the one play.rs moves the
    /// characters as.
    #[test]
    fn the_rooms_are_built_for_this_body() {
        use bf_viewer::ship_rooms::body;
        for (what, theirs, ours) in [
            ("radius", body::RADIUS, BODY_RADIUS), ("height", body::HEIGHT, BODY_HEIGHT), ("step", body::STEP_UP, STEP_UP), ("head room", body::HEAD_ROOM, HEAD_ROOM),
            ("ledge", body::LEDGE, LEDGE_GRACE * BODY_RADIUS), ("ledge's drop", body::LEDGE_DROP, GRACE_DROP), ("take-off", body::TAKE_OFF, JUMP_TAKE_OFF),
            ("gravity", body::GRAVITY, GRAVITY),
        ] {
            assert!((theirs - ours).abs() < 1e-4, "its {what}: {theirs} in the library, {ours} in the game");
        }
    }

    /// The walk's hook puts him on the floor under its first place, and he is no longer one who stands on a map's start point,
    /// whom walls let out (`Player::start_wall`): in the ship he'd go through them.
    #[test]
    fn the_walk_starts_as_anyone_stands() {
        let (mut walk, mut player) = (Walk::parse("1,-15,0;1,-4").expect("a walk"), Player::new(3));
        (player.position, player.start_wall) = (Vec3::new(80.0, 0.0, 5.0), true);
        start_walk(&mut walk, &mut player, Transform::from_xyz(10.0, 2.0, 20.0), &world::Arena::flat(1.5));
        assert_eq!((player.position, player.prev_xz), (Vec3::new(11.0, 1.5 - GROUND, 5.0), Vec2::new(11.0, 5.0)));
        assert!(!player.start_wall, "still as on the map's start point");
    }

    /// The way to a stop is over the ground from where he is, wherever the ship stands and however it is turned.
    #[test]
    fn the_way_is_the_ships() {
        let mut walk = Walk::parse("0,-15,0;0,-4").expect("a walk");
        assert_eq!(walk.way(Vec3::ZERO), None);
        walk.ship = Some(Transform::from_xyz(10.0, 2.0, 20.0).with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)));
        let way = walk.way(Vec3::new(10.0, 0.0, 20.0)).expect("a stop");
        assert!(way.distance(Vec2::new(-4.0, 0.0)) < 1e-4, "turned a quarter to the left the nose is toward -x, {way:.3}");
    }
}
