//! Ships with rooms inside, parked on a map's ground by the test hooks `BF_TROOP_SHIP` (#983, play_troop_ship.rs) and
//! `BF_PHOENIX` (#982, play_phoenix.rs): what is alike for both. Each ship's own module has its hook, reads and builds it
//! from the player's own files (the library's `bf_viewer::troop_ship`, `bf_viewer::phoenix`), and hands over what is drawn of
//! it and what it stops; here it is lit, drawn, furnished and made solid, and what the game asks about the ships is answered. Without the
//! hooks nothing here is added to the game: no system, no resource, and every map is as it was.
//! viewer/docs/maps/troop-ship.md and phoenix.md have the whole of them.
//!
//!  - **How they are drawn** (`Looks`, `Yard::lights`): outside by the map's own lights, as a level draws a placed object (LU_GEOSET,
//!    the light-usage of the levels' own troop ships). Inside, by the ship's lamps alone: each space that is lit by itself has a light
//!    buffer (`level_scene::lamp_buffer`) with its own lamps in it, since a lamp shines through walls (the game's lamps cast no
//!    shadow), and a weak light of the rooms' own (`Indoor`) in place of the map's sun, by the same swap that lights a level's indoor
//!    scenery (lamps.wgsl `indoor_swap`). When the map's suns change after a ship was parked, its light is done again (`Sunlit`).
//!  - **The furniture** (`Looks::furniture`) is the game's own props, read from other levels' archives by the loader made for the hummer's
//!    cab (#984, bf/props.rs), put together into a mesh a room and material, each drawn as the levels draw it (the screens scroll by the
//!    liquids' clock), and as solid as the game has it. One that can't be read is said in the log and left out.
//!  - **What they stop** (`Yard::place`): the whole of a ship is one placed object of the arena (`Arena::place_with_blocker`, as the
//!    map editor's scenery is), which characters, shots, grenades, corpses, decals and the follow camera meet as
//!    they meet a level's; what holds people alone does so as the levels' blockers do. A jump under its ceilings is held as one in a cave
//!    is (`ceiling_over`, play.rs `under_rock`): most of the rooms are lower than a jump is high. What goes off at a ceiling or a
//!    leaning wall is put on the floor under it, not on the deck above or the ground outside (`under_the_deck`).
//!  - **The cameras** stay under the ceilings too where the character is taller than the body he is moved as: the follow camera's
//!    pivot (`under_ceiling`) and the first-person view's eyes (`eyes_under_ceiling`).
//!  - **The AI** goes round a ship's ramp on the ground (`round_the_ramp`), which holds whoever walks under it.
//!  - **The characters' light** (play.rs `lamp_characters`): the ships' lamps join the level's for them. On the
//!    flat test floor, which has no level to join, they are lit by the floor's lights alone.
//!  - **The engines** (`Ready::jets`): the flames, the glow and the dust of a ship's jets for what it is doing, none while it is parked
//!    (play_ship_jets.rs, with a test hook that sets it: `BF_TEST_SHIP_STATE`).
//!  - **The wreck** (`Ready::wreck`) takes a ship's place when it is brought down (play_ship_wreck.rs, which nothing but its test hook
//!    does yet: `BF_TEST_SHIP_WRECK`).
//!
//! Test hook: `BF_TEST_SHIP_WALK` starts the player at a place in the parked ship and walks him through its rooms (`Walk`).

use std::hash::Hash;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{RwLock, RwLockReadGuard};

use bevy::ecs::system::SystemParam;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::Face as Side;
use bevy::render::storage::ShaderStorageBuffer;
use bevy::render::view::RenderLayers;
use bf_viewer::bf::level::{LevelLamp, LU_GEOSET};
use bf_viewer::level_scene::{indoor_lit, indoor_pair_into, lamp_buffer, lamps_of, liquid_materials, material, outdoor_pair_into, spawn_object_parts, Lamps,
                             LevelLamps, LevelMaterial, LiquidMaterial, ObjectPart};
use bf_viewer::ship_rooms::clip::{fan, Vertex};
use bf_viewer::ship_rooms::furniture::Furniture;
use bf_viewer::ship_rooms::jets::Jets;
use bf_viewer::ship_rooms::ramp::Ramp;
use bf_viewer::ship_rooms::walls::Face;
use bf_viewer::ship_rooms::{bounced, ceiling, over_a_floor, short_of, Lamp, Sheet, MOST_LEAN};

use super::editor_lighting::{LightingUpdate, MapLit};
use super::*;

/// The way toward the weak light of a ship's rooms (`Indoor::key`), in the ship's frame: from the left over the nose. Reloaded's own.
const KEY: Vec3 = Vec3::new(-0.35, 0.8, -0.5);
/// The plain dark grey of a ship's ribs, dash and frames (linear). The designs'.
pub(super) const DARK: LinearRgba = LinearRgba::rgb(0.035, 0.04, 0.045);
/// The plain yellow of painted edges and rails (linear). The designs'.
pub(super) const HAZARD: LinearRgba = LinearRgba::rgb(0.5, 0.33, 0.03);
/// The materials of the lit faces of the lamps' fixtures, those of theirs without a picture: the ceilings' and the wall lamp's.
const LAMP_FACES: [u32; 2] = [0xF30B_D4A8, 0xED25_FE6A];
/// What that face is drawn with: a warm white that takes no light (linear). The designs', and as the hummer's cab has it (#984).
const LAMP_LIGHT: LinearRgba = LinearRgba::rgb(1.0, 0.93, 0.8);

/// A ship parked on the map, as the game asks for it.
pub(super) struct Parked {
    /// its name in the log, by which it is known when the map starts again
    name: &'static str,
    /// its number in the arena (`Arena::place_with_blocker`)
    object: u32,
    /// its ramp, for `round_the_ramp`
    ramp: Option<Ramp>,
}

/// A ship's light inside besides its lamps, in the place of the map's sun (linear, 1 a texture as bright as it is), and what its characters
/// take of the lamps. Each ship's own module has its own, a fit to the pictures of its design together with its lamps' strengths.
#[derive(Clone, Copy, Debug)]
pub(super) struct Indoor {
    /// from all round
    pub(super) ambient: [f32; 3],
    /// a weak one from one side (KEY), so that a wall, a floor and a ceiling are told apart where no lamp reaches
    pub(super) key: [f32; 3],
    /// How much of the ship's lamps the characters take (of their linear colours). The lamps are as strong as the walls need them, several
    /// to a wall, while a character is lit by all of them at once, the other decks' too, and by the map's sun besides (play.rs
    /// `lamp_characters`): in full the troop ship's would make him 2 to 4 times as bright as he is.
    pub(super) characters: f32,
}

/// How much light of its own a ship's outside gives off: `glow`, a share of its picture in the light of the map's suns (`daylight`), as if
/// the ground and the sky all round it threw that back; and what it takes of the map's lights for that, `taken` (a share), so that it is no
/// brighter where the sun is on it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shade {
    pub(super) glow: f32,
    pub(super) taken: f32,
}

impl Shade {
    /// Lifts what is drawn in `colour` out of the dark, on a map whose suns throw so much light.
    pub(super) fn lift(self, look: &mut StandardMaterial, colour: LinearRgba, daylight: Vec3) {
        look.base_color = (colour * self.taken).with_alpha(colour.alpha).into();
        look.emissive = LinearRgba::from_vec3(colour.to_vec3() * daylight * self.glow);
        look.emissive_texture = look.base_color_texture.clone();
    }
}

/// The suns as lamps.wgsl knows them (`outdoor_light`): the way toward each and its colour.
type SunPair = Vec<(Vec3, [f32; 3])>;

/// Bevy's directional lights: the map's suns (`level_scene::spawn_lighting`, play.rs `test_floor`, the map editor's,
/// play_editor_lighting.rs) and, while it is on, the Vengar view's pair, which has them out (play_vengar.rs `vision_lights`). `shining` leaves
/// out those of the editor's pictures (play_thumbs.rs), which light layers of their own.
type Suns<'w, 's> = Query<'w, 's, (&'static DirectionalLight, &'static Transform, Option<&'static RenderLayers>)>;

/// The lights of `suns` that light the map.
fn shining<'a>(suns: &'a Suns) -> impl Iterator<Item = (&'a DirectionalLight, &'a Transform)> {
    suns.iter().filter(|(.., layers)| layers.is_none_or(|l| l.intersects(&RenderLayers::default()))).map(|(light, at, _)| (light, at))
}

/// The map's suns, for the light buffers of a ship's rooms (`room_lights`).
fn sun_pair(suns: &Suns) -> SunPair {
    shining(suns).map(|(light, t)| { let c = light.color.to_srgba(); (t.back().as_vec3(), [c.red, c.green, c.blue]) }).collect()
}

/// The light that the map's suns together throw on what faces them (linear: 1 shows a picture as bright as it is). Theirs is their colour at
/// an illuminance of PI (`level_scene::spawn_lighting`).
fn daylight(suns: &Suns) -> Vec3 {
    shining(suns).map(|(sun, _)| sun.color.to_linear().to_vec3() * (sun.illuminance / std::f32::consts::PI)).sum()
}

/// What of a parked ship's light goes by the map's suns, on its root: `follow_the_suns` does it again when they change.
#[derive(Component)]
struct Sunlit {
    /// the light buffers of its rooms, and the suns written in them, which the rooms leave out (`room_lights`)
    rooms: Vec<Handle<ShaderStorageBuffer>>,
    suns: SunPair,
    /// what gives off light of its own, each with its colour in full, and the suns' light that was lifted to (`Shade::lift`)
    lifted: Vec<(Handle<LevelMaterial>, LinearRgba)>,
    shade: Shade,
    daylight: Vec3,
}

/// Does the light of the parked ships again when the map's suns are no longer those they were lit by: the map editor's lighting page
/// and a map file's lighting set them after a ship was parked (play_editor_lighting.rs `set_lights`). What their outsides give off goes by
/// the suns' light, the Vengar view's pair's while that is on. Their rooms leave the suns out by the way toward each and its
/// colour, so with others in the sky the map's sun shone into them; in the Vengar view the suns are out, and what was
/// written stays.
fn follow_the_suns(mut ships: Query<&mut Sunlit>, suns: Suns, view: Option<Res<vengar::VengarView>>, mut materials: ResMut<Assets<LevelMaterial>>,
                   mut buffers: ResMut<Assets<ShaderStorageBuffer>>) {
    if ships.is_empty() {
        return;
    }
    let (pair, daylight) = (sun_pair(&suns), daylight(&suns));
    for mut ship in &mut ships {
        if !ship.daylight.abs_diff_eq(daylight, 1e-5) {
            ship.daylight = daylight;
            for (look, colour) in &ship.lifted {
                if let Some(look) = materials.get_mut(look) {
                    ship.shade.lift(&mut look.base, *colour, daylight);
                }
            }
        }
        // (the same suns in another order are no others)
        let same = pair.len() == ship.suns.len() && pair.iter().all(|sun| ship.suns.contains(sun));
        if same || view.as_ref().is_some_and(|v| v.on()) {
            continue;
        }
        ship.suns = pair.clone();
        for room in &ship.rooms {
            if let Some(buffer) = buffers.get_mut(room) {
                outdoor_pair_into(buffer, &pair);
            }
        }
        // (the materials' bind groups hold the buffer as it was: `level_scene::touch_materials`, for these alone)
        let inside: Vec<_> = materials.iter().filter(|(_, m)| ship.rooms.contains(&m.extension.lamps)).map(|(id, _)| id).collect();
        for look in inside {
            materials.get_mut(look);
        }
    }
}

/// The parked ships.
static SHIPS: RwLock<Vec<Parked>> = RwLock::new(vec![]);
/// Whether there is one. It is looked at first: without the hooks nobody who asks goes to the list or to the arena for it.
static ANY: AtomicBool = AtomicBool::new(false);

/// The parked ships; None without one.
fn ships() -> Option<RwLockReadGuard<'static, Vec<Parked>>> {
    ANY.load(Ordering::Relaxed).then(|| SHIPS.read().unwrap_or_else(|e| e.into_inner()))
}

/// The arena with the parked ships in it, and the ships; None without one.
fn parked() -> Option<(Arc<world::Arena>, RwLockReadGuard<'static, Vec<Parked>>)> {
    let ships = ships()?;
    Some((world::arena()?, ships))
}

/// Changes the list of the parked ships: the one of this name goes, and `ship` comes in its place. (Before a ship is built its last one
/// goes without another: on a map played again there is none until it stands.)
pub(super) fn park_as(name: &'static str, ship: Option<Parked>) {
    let mut ships = SHIPS.write().unwrap_or_else(|e| e.into_inner());
    ships.retain(|s| s.name != name);
    ships.extend(ship);
    ANY.store(!ships.is_empty(), Ordering::Relaxed);
}

/// The numbers of a hook's value, separated by commas; None if one of them isn't a number.
pub(super) fn numbers(v: &str) -> Option<Vec<f32>> {
    v.split(',').map(|x| x.trim().parse::<f32>().ok().filter(|f| f.is_finite())).collect()
}

/// Where a hook parks a ship: `<x>,<z>[,<yaw>]`, its middle at (x, z) on the map's ground, turned `yaw` degrees counterclockwise seen from
/// above; at 0, or without one, its nose points toward -z.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Berth {
    pub(super) at: Vec2,
    pub(super) yaw: f32,
}

impl Berth {
    /// The hook `name` from the environment; None when it isn't set or doesn't read (said).
    pub(super) fn from_env(name: &str) -> Option<Berth> {
        let v = std::env::var(name).ok()?;
        let berth = Berth::parse(&v);
        if berth.is_none() {
            eprintln!("{name}={v:?}: wants <x>,<z>[,<yaw>]: no ship");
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
/// up): the player starts on the floor under (x, y, z) in the parked ship (with both parked, in the Phoenix) and, from
/// 1 s on (BF_TEST_GO_AT), runs straight to each place after it in turn, the camera behind him, standing there `s` seconds
/// before he goes on; at the last he stands. Prints each arrival, "stuck" where he comes no nearer for STUCK s, and at the
/// last stop in how many frames a wall stood between him and the camera. The stick and the camera's heading are the hook's all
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

/// The systems that park a ship each as a map starts, once the map is up.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Parking;

/// The ships whose hooks are set and, with its hook, the walk through one. Without a ship nothing is added, so a run without the hooks has
/// the schedules it had.
pub fn plugin(app: &mut App) {
    let parked = [troop_ship::plugin(app), phoenix::plugin(app)];
    if !parked.contains(&true) {
        return;
    }
    ship_jets::plugin(app);
    ship_wreck::plugin(app);
    // (after the map's lighting has set the suns: out of `Update`, whose order it leaves as it is)
    app.add_systems(LightingUpdate, follow_the_suns.after(MapLit).run_if(in_state(AppState::Playing)));
    if let Some(route) = Walk::from_env() {
        // (the walk starts again with the map)
        app.insert_resource(route.clone())
            .add_systems(OnEnter(AppState::Playing), (move |mut walk: ResMut<Walk>| *walk = route.clone()).before(Parking))
            // (after the stick is read, as the hooks that hold it are, and before the characters step)
            .add_systems(Update, walk.after(doors).before(update_player).run_if(in_state(AppState::Playing)));
    }
}

/// What one of a ship's finishes is drawn with: one of the game's materials, its picture as that has it or in this tint (linear, 1 and
/// white as it is), or a plain colour.
#[derive(Clone, Copy, Debug)]
pub(super) enum Picture {
    Game(u32, Option<LinearRgba>),
    Plain(LinearRgba),
}

/// What a ship's materials are made with: the files they are read from, the assets they go in, the map's lights
/// for what is outside and each space's own for what is inside (`Yard::lights`), and those made so far, by the game's material.
pub(super) struct Looks<'a, R> {
    game: Game,
    materials: &'a mut Assets<LevelMaterial>,
    images: &'a mut Assets<Image>,
    pub(super) map: Lamps,
    rooms: HashMap<R, Lamps>,
    made: HashMap<u32, Handle<LevelMaterial>>,
}

impl<'a, R: Copy + Eq + Hash> Looks<'a, R> {
    /// The looks of a ship read from `game`, in these lights.
    pub(super) fn new(game: Game, materials: &'a mut Assets<LevelMaterial>, images: &'a mut Assets<Image>, (map, rooms): (Lamps, HashMap<R, Lamps>)) -> Self {
        Looks { game, materials, images, map, rooms, made: HashMap::new() }
    }

    /// The game's material `id` as the levels draw it (`level_scene::material`), lit by `lights`.
    fn of(&mut self, id: u32, lights: Lamps) -> LevelMaterial {
        let made = material(&mut self.game, self.images, self.materials, &self.map, &mut self.made, id, false, true);
        LevelMaterial { base: self.materials.get(&made).map(|m| m.base.clone()).unwrap_or_default(), extension: lights }
    }

    /// What one of the props' materials is drawn with in the light of `room`: as the levels draw it, but for the lamps' own face.
    fn prop(&mut self, id: u32, room: R) -> LevelMaterial {
        let lights = self.rooms[&room].clone();
        if LAMP_FACES.contains(&id) {
            return LevelMaterial { base: StandardMaterial { base_color: LAMP_LIGHT.into(), unlit: true, ..default() }, extension: lights };
        }
        self.of(id, lights)
    }

    /// The parts of the game's mesh `sheets`, placed by `at`: lit by the lamps of `room`, or outside (None) by the
    /// map's lights, each geoset by the pair its own flag says (LU_GEOSET, as the levels' ships are); as the levels draw them, but for
    /// what `change` does to that.
    pub(super) fn sheets(&mut self, meshes: &mut Assets<Mesh>, sheets: &[Sheet], room: Option<R>, at: Transform, change: impl Fn(&mut StandardMaterial)) -> Vec<ObjectPart> {
        sheets.iter().map(|s| {
            let lights = match room {
                Some(r) => self.rooms[&r].clone(),
                None => Lamps { indoor: indoor_lit(LU_GEOSET, s.indoor), ..self.map.clone() },
            };
            let mut look = self.of(s.material, lights);
            change(&mut look.base);
            self.part(meshes, mesh(&s.tris), look, at, s.material)
        }).collect()
    }

    /// What a finish of the rooms' is drawn with, in the light of `room` or outside (None) by the map's: from its front alone or from
    /// `both` sides (`walls::Look::sheet`).
    pub(super) fn finish(&mut self, picture: Picture, room: Option<R>, both: bool) -> LevelMaterial {
        let lights = room.map_or_else(|| self.map.clone(), |r| self.rooms[&r].clone());
        let mut look = match picture {
            Picture::Game(id, _) => self.of(id, lights),
            Picture::Plain(colour) => {
                LevelMaterial { base: StandardMaterial { base_color: colour.into(), perceptual_roughness: 0.9, reflectance: 0.2, ..default() }, extension: lights }
            }
        };
        if let Picture::Game(_, Some(tint)) = picture {
            look.base.base_color = tint.into();
        }
        (look.base.cull_mode, look.base.double_sided) = (Some(Side::Back).filter(|_| !both), both);
        look
    }

    /// A ship's windows (`glass`, linear, its opacity last): seen through from both sides, in the map's lights.
    pub(super) fn glass(&mut self, meshes: &mut Assets<Mesh>, panes: &[[Vertex; 3]], glass: LinearRgba) -> ObjectPart {
        let glass = StandardMaterial { base_color: glass.into(), alpha_mode: AlphaMode::Blend, perceptual_roughness: 0.2, cull_mode: None, double_sided: true, ..default() };
        let glass = LevelMaterial { base: glass, extension: self.map.clone() };
        self.part(meshes, mesh(panes), glass, Transform::IDENTITY, 0)
    }

    /// One part of a ship, ready to be put under its root.
    pub(super) fn part(&mut self, meshes: &mut Assets<Mesh>, mesh: Mesh, look: LevelMaterial, at: Transform, id: u32) -> ObjectPart {
        ObjectPart { mesh: meshes.add(mesh), indoor: look.extension.indoor, material: self.materials.add(look), at, slide: None, name: 0, material_id: id }
    }

    /// From here on the game's materials are read from `game`.
    pub(super) fn read_from(&mut self, game: Game) {
        (self.game, self.made) = (game, HashMap::new());
    }

    /// A ship's furniture, each prop in the light of the room it stands in: what is drawn as the rest of the ship is, and the screens,
    /// whose picture moves, by their material's own class.
    pub(super) fn furniture(&mut self, meshes: &mut Assets<Mesh>, liquids: &mut Assets<LiquidMaterial>, furniture: &Furniture<R>) -> (Vec<ObjectPart>, Vec<Screen>) {
        let (mut parts, mut screens, mut moving) = (vec![], vec![], HashMap::new());
        for part in &furniture.shapes.parts {
            let (room, id) = part.look;
            match liquid_materials(&mut self.game, self.images, liquids, &mut moving, id, false, [0.0; 3]) {
                Some(passes) => screens.push((meshes.add(part.mesh()), passes)),
                None => {
                    let look = self.prop(id, room);
                    parts.push(self.part(meshes, part.mesh(), look, Transform::IDENTITY, id));
                }
            }
        }
        (parts, screens)
    }
}

/// A screen among a ship's furniture: its mesh and the passes it is drawn in.
pub(super) type Screen = (Handle<Mesh>, Vec<Handle<LiquidMaterial>>);

/// A mesh of these triangles, each corner with a normal and a place on its picture of its own.
pub(super) fn mesh(tris: &[[Vertex; 3]]) -> Mesh {
    let corners = || tris.iter().flatten();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners().map(|c| c.at.to_array()).collect::<Vec<_>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, corners().map(|c| c.normal.to_array()).collect::<Vec<_>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, corners().map(|c| c.uv.to_array()).collect::<Vec<_>>())
        .with_inserted_indices(Indices::U32((0..3 * tris.len() as u32).collect()))
}

/// The light buffer of one of a ship's spaces: its lamps (`own`) where the ship stands (`at`), and the ship's own light (`indoor`) in place
/// of the map's sun, `suns` (the way toward each and its colour, as `level_scene::spawn_lighting` or the flat floor made bevy's lights:
/// lamps.wgsl's `outdoor_light` knows them by both).
fn room_lights<'a, R: 'a>(own: impl Iterator<Item = &'a Lamp<R>>, indoor: Indoor, at: &Transform, suns: &[(Vec3, [f32; 3])]) -> ShaderStorageBuffer {
    let own: Vec<LevelLamp> = own.map(|l| LevelLamp { indoor: true, ..level_lamp(l, at, 1.0, 0) }).collect();
    let mut buffer = lamp_buffer(&own);
    outdoor_pair_into(&mut buffer, suns);
    indoor_pair_into(&mut buffer, &[(at.rotation * KEY, written(indoor.key, 1.0))], Some(written(indoor.ambient, 1.0)));
    buffer
}

/// `share` of a linear colour as the levels' files write a lamp's: sRGB numbers, over 1 for one brighter than 1.
fn written(colour: [f32; 3], share: f32) -> [f32; 3] {
    let [r, g, b] = colour.map(|c| c * share);
    let c = Srgba::from(LinearRgba::rgb(r, g, b));
    [c.red, c.green, c.blue]
}

/// One of a ship's lamps where the ship stands (`at`), at `share` of its strength, as a level's lamp of this `name` that lights
/// neither pair's surfaces.
fn level_lamp<R>(l: &Lamp<R>, at: &Transform, share: f32, name: u32) -> LevelLamp {
    LevelLamp { kind: 0, name, at: at.transform_point(l.at), color: written(l.colour, share), range: l.range, falloff: 3, indoor: false, outdoor: false, parent: 0 }
}

/// The ground's height at (x, z): the terrain's, else the highest floor there (as `player_at_start` puts a
/// character), else the flat test floor's.
pub(super) fn ground(at: Vec2) -> f32 {
    world::arena().and_then(|a| a.ground(at.x, at.y).or_else(|| a.floor_below(at.x, at.y, f32::MAX, world::Body::Player).map(|f| f.0))).unwrap_or(GROUND)
}

/// What it takes of the game to put a ship on the map as that starts.
#[derive(SystemParam)]
pub(super) struct Yard<'w, 's> {
    commands: Commands<'w, 's>,
    pub(super) game: Res<'w, GameData>,
    map: ResMut<'w, MapLevel>,
    level_lamps: Option<Res<'w, LevelLamps>>,
    suns: Suns<'w, 's>,
    pub(super) meshes: ResMut<'w, Assets<Mesh>>,
    pub(super) materials: ResMut<'w, Assets<LevelMaterial>>,
    pub(super) liquids: ResMut<'w, Assets<LiquidMaterial>>,
    pub(super) images: ResMut<'w, Assets<Image>>,
    buffers: ResMut<'w, Assets<ShaderStorageBuffer>>,
    stage: Option<Res<'w, ship_jets::Stage>>,
    falls: Option<Res<'w, ship_wreck::Falls>>,
    walk: Option<ResMut<'w, Walk>>,
    player: ResMut<'w, Player>,
}

/// A piece of a ship that is to move by itself, as its guns are: an entity of its own under the ship's, with what is drawn of it under that.
pub(super) struct Piece {
    /// the entity's name
    pub(super) name: &'static str,
    /// where it is in the ship's frame, about the point it turns on
    pub(super) at: Transform,
    pub(super) parts: Vec<ObjectPart>,
}

/// A ship as its own module has made it ready to be put on the map.
pub(super) struct Ready<'a, R> {
    /// its name in the log
    pub(super) name: &'static str,
    /// where it stands, and how it was turned (rad)
    pub(super) at: Transform,
    pub(super) yaw: f32,
    /// what is drawn of it
    pub(super) parts: Vec<ObjectPart>,
    pub(super) screens: Vec<Screen>,
    pub(super) pieces: Vec<Piece>,
    /// its jets; None for one whose engines show nothing yet
    pub(super) jets: Option<&'static Jets>,
    /// what takes its place once it is brought down; None for one that has no wreck, and while nothing is to bring it down (`Yard::falls`)
    pub(super) wreck: Option<ship_wreck::Wreck>,
    /// the light buffers of its rooms (`Yard::lights`), and those of its materials that give off light of their own
    pub(super) rooms: Vec<Handle<ShaderStorageBuffer>>,
    pub(super) lifted: Option<(Shade, Vec<Handle<LevelMaterial>>)>,
    /// what it stops, and what holds people alone, in its own frame, with their world materials
    pub(super) solid: &'a [([Vec3; 3], u8)],
    pub(super) blocker: &'a [([Vec3; 3], u8)],
    /// what the AI has to know of its ramp, and how far that is turned down (rad)
    pub(super) ramp: Option<Ramp>,
    pub(super) down: f32,
    /// its lamps, the rest of its light inside, and what it stands on, in its own frame
    pub(super) lamps: &'a [Lamp<R>],
    pub(super) indoor: Indoor,
    pub(super) feet: &'a [Vec3],
}

impl Yard<'_, '_> {
    /// Where the ship is that would stand at `at`: there, or as high over that as the test hook for the engines says (`ship_jets::Stage`).
    pub(super) fn raised(&self, at: Transform) -> Transform {
        at.with_translation(at.translation + Vec3::Y * self.stage.as_ref().map_or(0.0, |s| s.height()))
    }

    /// Whether the ships are to be brought down (`ship_wreck::Falls`): only then is a wreck read and made ready.
    pub(super) fn falls(&self) -> bool {
        self.falls.is_some()
    }

    /// The lights of a ship that stands at `at`: the map's for what is outside, and for each of `rooms` its own of the ship's `lamps` with the
    /// rest of its light inside.
    pub(super) fn lights<R: Copy + Eq + Hash>(&mut self, rooms: &[R], lamps: &[Lamp<R>], indoor: Indoor, at: &Transform) -> (Lamps, HashMap<R, Lamps>) {
        let suns = sun_pair(&self.suns);
        let outside = match (self.map.0.as_ref(), &self.level_lamps) {
            (Some(_), Some(l)) => Lamps { lamps: l.0.clone(), ..default() },
            _ => lamps_of(None, &mut self.buffers),
        };
        let own = |r: &R| room_lights(lamps.iter().filter(|l| l.room == *r), indoor, at, &suns);
        let rooms = rooms.iter().map(|r| (*r, Lamps { lamps: self.buffers.add(own(r)), indoor: true, ..default() })).collect();
        (outside, rooms)
    }

    /// Puts a ship on the map: spawns what is drawn of it, puts its collision in the arena and its lamps with the level's
    /// for the characters. It goes with the map (`end_play`: its entities aren't in the map's first snapshot, the arena is
    /// the map's). The arena with the ship in it.
    pub(super) fn place<R>(&mut self, ship: Ready<R>) -> Arc<world::Arena> {
        let (at, name) = (ship.at, ship.name);
        let (shade, lifted) = ship.lifted.unwrap_or((Shade { glow: 0.0, taken: 1.0 }, vec![]));
        let daylight = daylight(&self.suns);
        let lifted = lifted.into_iter().filter_map(|look| {
            let base = &mut self.materials.get_mut(&look)?.base;
            let colour = base.base_color.to_linear();
            shade.lift(base, colour, daylight);
            Some((look, colour))
        }).collect();
        let lit = Sunlit { rooms: ship.rooms, suns: sun_pair(&self.suns), lifted, shade, daylight };
        let root = self.commands.spawn((at, Visibility::default(), Name::new(name), lit)).id();
        spawn_object_parts(&mut self.commands, &ship.parts, root, |p| p.material.clone());
        for piece in &ship.pieces {
            let own = self.commands.spawn((piece.at, Visibility::default(), Name::new(piece.name), ChildOf(root))).id();
            spawn_object_parts(&mut self.commands, &piece.parts, own, |p| p.material.clone());
        }
        for (mesh, pass) in ship.screens.iter().flat_map(|(mesh, passes)| passes.iter().map(move |p| (mesh, p))) {
            self.commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(pass.clone()), Transform::IDENTITY, NotShadowCaster, ChildOf(root)));
        }
        let (arena, object) = world::Arena::place_with_blocker(ship.solid, ship.blocker, at.compute_matrix(), GROUND);
        park_as(name, Some(Parked { name, object, ramp: ship.ramp }));
        if let Some(jets) = ship.jets {
            self.commands.entity(root).insert(ship_jets::Engines::new(jets, object));
        }
        if let Some(wreck) = ship.wreck {
            self.commands.entity(root).insert(ship_wreck::Becomes { name, object, wreck });
        }
        // the characters' light (a map played again has the last ship's lamps)
        if let Some(level) = &mut self.map.0 {
            let name = bf_viewer::bf::hash::h(name);
            level.lamps.retain(|l| l.name != name);
            // (the outdoor pair's lamps light them, `level_scene::lamp_light_at`; the scenery's own buffer is made already)
            level.lamps.extend(ship.lamps.iter().map(|l| LevelLamp { outdoor: true, ..level_lamp(l, &at, ship.indoor.characters, name) }));
        }
        let gaps = ship.feet.iter().map(|&f| { let p = at.transform_point(f); p.y - ground(p.xz()) }).fold((f32::MAX, f32::MIN), |(lo, hi), g| (lo.min(g), hi.max(g)));
        println!("{name}: parked at {:.2}, turned {:.0} deg, leaning {:.1} deg; its feet {:.2} to {:.2} m over the ground, its ramp down {:.1} deg",
                 at.translation, ship.yaw.to_degrees(), lean(&at), gaps.0, gaps.1, ship.down.to_degrees());
        arena
    }

    /// The last of a ship's parking, when all is said about it: whether it leans too much, and the walk through it, with its hook.
    pub(super) fn go_aboard(&mut self, name: &str, at: Transform, arena: &world::Arena) {
        let lean = lean(&at);
        if lean > MOST_LEAN {
            eprintln!("{name}: it leans {lean:.1} degrees, more than the {MOST_LEAN} its rooms are made for: a more level place would do better");
        }
        if let Some(walk) = &mut self.walk {
            start_walk(walk, &mut self.player, at, arena);
        }
    }
}

/// How far a ship that stands at `at` leans (degrees).
fn lean(at: &Transform) -> f32 {
    (at.rotation * Vec3::Y).angle_between(Vec3::Y).to_degrees()
}

/// The faces of a ship's own that are drawn, as triangles, by what they are drawn with and whether from both sides (a mesh each, in a fixed
/// order).
pub(super) fn faces<L: Copy + Ord>(faces: &[Face<L>]) -> std::collections::BTreeMap<(L, bool), Vec<[Vertex; 3]>> {
    let mut out = std::collections::BTreeMap::<_, Vec<_>>::new();
    for (f, with) in faces.iter().filter_map(|f| f.look.drawn.map(|with| (f, with))) {
        let corner = |p: Vec3| Vertex { at: p, normal: f.normal, uv: f.uv(p) };
        out.entry((with, f.look.both)).or_default().extend(fan(&f.points).map(|t| t.map(corner)));
    }
    out
}

/// How many triangles there are in `sheets`, for the log.
pub(super) fn count(sheets: &[Sheet]) -> usize {
    sheets.iter().map(|s| s.tris.len()).sum()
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

/// The lowest face of a parked ship over a body of `radius` that goes from `from` to `to` (x, z), its middle at height
/// `mid`, within `reach` of that (`ship_rooms::ceiling`). What a jump in the rooms is held under (play.rs `under_rock`), as
/// play_editor_volume.rs `ceiling_over` finds a cave's. The game's own step stops at any face over a jump (FUN_00153810
/// sweeps the whole move); in Reloaded only a cave's and these ships' do. None without a ship.
pub(super) fn ceiling_over(a: &world::Arena, from: Vec2, to: Vec2, radius: f32, mid: f32, reach: f32) -> Option<f32> {
    lowest(a, &ships()?, from, to, radius, mid, reach)
}

/// `ceiling_over` among these `ships`.
fn lowest(a: &world::Arena, ships: &[Parked], from: Vec2, to: Vec2, radius: f32, mid: f32, reach: f32) -> Option<f32> {
    ships.iter().filter(|_| reach > 0.0).filter_map(|s| ceiling(a, s.object, from, to, radius, mid, reach)).reduce(f32::min)
}

/// Where a thrown grenade's step from `from` to `to` (its middle; `radius` is its ball's) meets a face of a parked
/// ship, and that face's normal: the grenade put its radius off it, to bounce there as in a cave
/// (play_grenade.rs `into_rock`), or short of the next face in a corner (`ship_rooms::bounced`). Elsewhere a grenade
/// moves its whole step and is then pushed out of the walls within its radius (`Arena::push_out`), and ceilings aren't
/// looked for: a Frag thrown as hard as can be goes 0.43 m a frame at 60 frames a second, and more at a run. It would go
/// through a ship's walls, 14 cm thick or a single sheet, more often than not, and through every ceiling. None without a ship.
pub(super) fn into_ship(from: Vec3, to: Vec3, radius: f32) -> Option<(Vec3, Vec3)> {
    let (a, ships) = parked()?;
    ships.iter().filter_map(|s| bounced(&a, s.object, from, to, radius)).min_by(|x, y| from.distance(x.0).total_cmp(&from.distance(y.0)))
}

/// Where a grenade's step from `from` ends that everything it met has brought to `to`: there, or short of a face of a
/// parked ship between the two (`ship_rooms::short_of`), as pushed out of one wall it could be past the next in a
/// corner. `to` itself without a ship.
pub(super) fn held_in(from: Vec3, to: Vec3, radius: f32) -> Vec3 {
    parked().map_or(to, |(a, ships)| ships.iter().fold(to, |to, s| short_of(&a, s.object, from, to, radius)))
}

/// How far over a grenade that goes off, a missile's blast or a wound the ground under it is looked for from (m), for the blast's
/// effects, its scorch and the blood: play_grenade.rs `blast`, play_missile.rs `go_off`, play_fx.rs `spawn_decal_alpha`.
const GROUND_LOOK: f32 = 0.5;

/// The point `at` of such a blast or wound, moved so that the look for its ground finds a parked ship's floor under it: off one
/// of its leaning walls (`ship_rooms::over_a_floor`), and lowered where one of its ceilings is less than GROUND_LOOK over it, for the
/// look to start under that, half way up to it. Through the wall the look finds the ground outside: a Frag that went off
/// against the troop ship's hull by the walkway had its blast under the ship. From over the ceiling it finds the deck above or the roof: a
/// Molotov thrown in the crew room broke on its ceiling and burned on the ship's roof. `at` itself without a ship.
pub(super) fn under_the_deck(at: Vec3) -> Vec3 {
    let Some((a, ships)) = parked() else { return at };
    let at = ships.iter().fold(at, |at, s| over_a_floor(&a, s.object, at));
    lowest(&a, &ships, at.xz(), at.xz(), grenade::GRENADE_RADIUS, at.y, GROUND_LOOK).map_or(at, |c| at.with_y((at.y + c) * 0.5 - GROUND_LOOK))
}

/// Where a shot or a grenade leaves the character `p` whose muzzle or hand is at `at`: there, or, with a face of a
/// parked ship between it and the middle of him, on the near side of that face, a grenade's radius off it. A muzzle
/// reaches 0.5 m past his body and the ships' walls are 14 cm thick or less, with the next room or the hull's empty space behind
/// them: close to one he would shoot into the next room, and let go of a grenade inside the wall. On the levels it is
/// so at every thin wall. `at` itself without a ship. Reloaded's own.
pub(super) fn in_reach(p: &Player, at: Vec3) -> Vec3 {
    let middle = p.position + Vec3::Y * (GROUND + p.height + BODY_HEIGHT * 0.5);
    into_ship(middle, at, grenade::GRENADE_RADIUS).map_or(at, |(near, _)| near)
}

/// Where one of the AI's at `at` who makes for `to` (both at the height of the hips, as play_avoid.rs `steer` has them) goes first
/// so that the ramp of a parked ship doesn't hold him on the ground under it or beside it (`ship_rooms::ramp`), and that ramp, for his
/// feelers to leave out: the ramp nearest to him. `to` itself and no ramp aboard the ship, for one who goes up it, and without one.
pub(super) fn round_the_ramp(at: Vec3, to: Vec3) -> (Vec3, Option<Ramp>) {
    let Some(ships) = ships() else { return (to, None) };
    let feet = Vec3::Y * GROUND;
    let near = ships.iter().filter_map(|s| s.ramp).min_by(|a, b| a.off(at).total_cmp(&b.off(at)));
    near.and_then(|r| r.way(at + feet, to + feet).map(|p| (p - feet, Some(r)))).unwrap_or((to, None))
}

/// Where those on the ground who follow somebody at `at` get nearest to him when he is in a parked ship's rooms over its ramp: beside
/// that (`Ramp::beside`), and there they stand (play_follow.rs `chase_straight`). `at` itself elsewhere, and without a ship.
pub(super) fn beside_the_ramp(at: Vec3) -> Vec3 {
    ships().map_or(at, |ships| ships.iter().filter_map(|s| s.ramp).fold(at, |at, r| r.beside(at)))
}

/// How far under a ceiling of a ship the follow camera's pivot is held (m, `under_ceiling`): as far as its eye is
/// under a cave's (play_camera.rs EYE_ROOM), which keeps the picture out of it. Reloaded's own.
const PIVOT_ROOM: f32 = 0.15;

/// The follow camera's pivot `at`, held under a ship's ceiling over it, looked for from `from` (a height: the
/// character's middle). It hangs at the height of his head as he stands (`Player::head_height`), and the tallest has
/// that over the troop ship's upper deck's ceiling: the Seer Priest (2.74 m) had the camera on the ship's roof there. `at` itself
/// without a ship.
pub(super) fn under_ceiling(at: Vec3, from: f32) -> Vec3 {
    let over = parked().and_then(|(a, ships)| lowest(&a, &ships, at.xz(), at.xz(), 0.0, from, at.y + PIVOT_ROOM - from));
    over.map_or(at, |c| at.with_y(at.y.min(c - PIVOT_ROOM)))
}

/// The eyes `at` of the first-person view (play_first_person.rs `place_eyes`), held that view's OVERHEAD_CLEAR under a ship's
/// ceiling and what hangs from it, over them and as far round them. People are kept under the ceilings as bodies of BODY_HEIGHT
/// (1.9 m), and the eyes of the game's tallest are higher up: the Seer Priest's and Shadoon's 2.3 m over their feet, so where the
/// ceiling is low, and in a jump under any, they would look over it at the hull's inside and the sky. Looked for from inside of that
/// body's top, where nothing of the ship is, `column` its place (x, z) and `feet` its feet's height. `at` itself without a ship.
pub(super) fn eyes_under_ceiling(column: Vec2, at: Vec3, feet: f32) -> Vec3 {
    let Some((a, ships)) = parked() else { return at };
    let (room, from) = (first_person::OVERHEAD_CLEAR, at.y.min(feet + BODY_HEIGHT - 0.1));
    lowest(&a, &ships, column, at.xz(), room, from, at.y + room - from).map_or(at, |c| at.with_y(at.y.min(c - room)))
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

    /// The body the library builds the ships' rooms round and checks them with (`ship_rooms::body`) is the one play.rs moves the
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

    /// When the map's suns change, a parked ship's outside gives off their light and its rooms leave them out, whatever order they come in;
    /// what lights the editor's pictures is no sun.
    #[test]
    fn a_ships_light_follows_the_suns() {
        use bevy::ecs::system::RunSystemOnce;
        let sun = |colour: [f32; 3], from: Vec3| {
            let [r, g, b] = colour;
            (DirectionalLight { illuminance: std::f32::consts::PI, color: Color::srgb(r, g, b), ..default() }, Transform::from_translation(from).looking_at(Vec3::ZERO, Vec3::Y))
        };
        let (mut materials, mut buffers) = (Assets::<LevelMaterial>::default(), Assets::<ShaderStorageBuffer>::default());
        let (colour, shade) = (LinearRgba::rgb(0.5, 0.4, 0.3), Shade { glow: 0.2, taken: 0.8 });
        let room = buffers.add(lamp_buffer(&[]));
        let base = StandardMaterial { base_color: colour.into(), ..default() };
        let [hull, _wall] = [Handle::default(), room.clone()].map(|lamps| materials.add(LevelMaterial { base: base.clone(), extension: Lamps { lamps, ..default() } }));
        let mut world = World::new();
        world.insert_resource(materials);
        world.insert_resource(buffers);
        world.spawn(Sunlit { rooms: vec![room.clone()], suns: vec![], lifted: vec![(hull.clone(), colour)], shade, daylight: Vec3::ZERO });
        world.spawn((sun([1.0; 3], Vec3::X), RenderLayers::layer(7)));
        let (day, night) = (sun([0.9, 0.8, 0.7], Vec3::new(1.0, 2.0, 0.5)), sun([0.1, 0.1, 0.2], Vec3::new(-1.0, 1.0, 0.0)));
        let [first, second] = [&day, &night].map(|s| world.spawn(s.clone()).id());
        let seen = |world: &mut World, on: &[&(DirectionalLight, Transform)]| {
            world.run_system_once(follow_the_suns).expect("the system");
            let light: Vec3 = on.iter().map(|(sun, _)| sun.color.to_linear().to_vec3()).sum();
            let glow = world.resource::<Assets<LevelMaterial>>().get(&hull).expect("the hull's").base.emissive.to_vec3();
            assert!(glow.abs_diff_eq(colour.to_vec3() * light * shade.glow, 1e-5), "it gives off {glow}, in {light}");
            let mut wanted = lamp_buffer(&[]);
            outdoor_pair_into(&mut wanted, &on.iter().map(|(sun, at)| { let c = sun.color.to_srgba(); (at.back().as_vec3(), [c.red, c.green, c.blue]) }).collect::<Vec<_>>());
            let written = world.resource::<Assets<ShaderStorageBuffer>>().get(&room).and_then(|b| b.data.clone());
            (written == wanted.data, world.get_resource_ref::<Assets<LevelMaterial>>().expect("them").last_changed())
        };
        let (written, at) = seen(&mut world, &[&day, &night]);
        assert!(written, "the suns aren't in the rooms' buffer");
        // (as they were: nothing is touched)
        assert_eq!(seen(&mut world, &[&day, &night]), (true, at));
        // (one turned round: as much light on the hull, and the wall's material goes to the GPU with its buffer)
        let turned = (day.0.clone(), sun([1.0; 3], Vec3::NEG_X).1);
        *world.entity_mut(first).get_mut::<Transform>().expect("a place") = turned.1;
        let (written, later) = seen(&mut world, &[&turned, &night]);
        assert!(written && later != at, "the turned sun isn't in the rooms' buffer, or their material doesn't know");
        // (at night: the first out, the second another)
        world.despawn(first);
        let dark = (sun([0.05, 0.05, 0.1], Vec3::X).0, night.1);
        *world.entity_mut(second).get_mut::<DirectionalLight>().expect("a light") = dark.0.clone();
        assert!(seen(&mut world, &[&dark]).0, "the night's sun isn't in the rooms' buffer");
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
