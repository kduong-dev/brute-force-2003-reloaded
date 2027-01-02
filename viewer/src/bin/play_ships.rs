//! Ships with rooms inside as they stand on a map: the Atlas (#983, play_troop_ship.rs) and the Phoenix (#982, play_phoenix.rs), which the
//! map editor places (#1016, play_placed_ships.rs) and the test hooks `BF_TROOP_SHIP` and `BF_PHOENIX` park. What one is made of is its
//! kit's (play_ship_kit.rs), read from the player's own files once a map and kind; here each ship is stood on the ground, lit, drawn and
//! made solid, and what the game asks about the ships is answered. On a map without a ship nobody who asks goes further than a flag, and
//! no system of these runs. viewer/docs/maps/troop-ship.md and phoenix.md have the whole of them.
//!
//!  - **How they stand** (`Body::stand`, `Yard::launch`): on their feet, leaning with the ground under those, the ramp let down to the ground.
//!    One that the editor has moved, or whose ground has changed, stands anew once it has lain still (`settle`). A ship's own entity goes
//!    with whatever takes it, the map's end, a deletion, an undo, and all it has elsewhere goes with that (`cast_off`).
//!  - **Their light** (`room_lights`): outside the map's. Inside, the ship's lamps alone: each space that is lit by itself has a light
//!    buffer (`level_scene::lamp_buffer`) with its own lamps in it, since a lamp shines through walls (the game's lamps cast no
//!    shadow), and a weak light of the rooms' own (`Indoor`) in place of the map's sun, by the same swap that lights a level's indoor
//!    scenery (lamps.wgsl `indoor_swap`). When the map's suns change after a ship was parked, its light is done again (`Sunlit`).
//!  - **What they stop** (`Yard::moor`): the whole of a ship is one placed object of the arena (`Arena::stand`), which characters, shots,
//!    grenades, corpses, decals and the follow camera meet as
//!    they meet a level's; what holds people alone does so as the levels' blockers do. A jump under its ceilings is held as one in a cave
//!    is (`ceiling_over`, play.rs `under_rock`): most of the rooms are lower than a jump is high. What goes off at a ceiling or a
//!    leaning wall is put on the floor under it, not on the deck above or the ground outside (`under_the_deck`).
//!  - **The cameras** stay under the ceilings too where the character is taller than the body he is moved as: the follow camera's
//!    pivot (`under_ceiling`) and the first-person view's eyes (`eyes_under_ceiling`).
//!  - **The AI** goes round a ship's ramp on the ground (`round_the_ramp`), which holds whoever walks under it.
//!  - **The characters' light** (`Ship::lamps`, play.rs `lamp_characters`): each ship's lamps, in a list of its own, light them beside the
//!    level's, and alone where there is no level, on the flat test floor and the maps made in the editor. None of a ship's is among
//!    `Level::lamps`: the scenery takes its light from those, a piece that the editor puts down too, and the editor's light tool copies them.
//!  - **Their engines** (`Body::jets`): the flames, the glow and the dust of a ship's jets for what it is doing, none while it is parked
//!    (play_ship_jets.rs, with a test hook that sets it: `BF_TEST_SHIP_STATE`).
//!  - **Their wreck** (`Wreck`) takes a ship's place when it is brought down (play_ship_wreck.rs, which nothing but its test hook does yet:
//!    `BF_TEST_SHIP_WRECK`).
//!
//! Test hooks: `BF_TROOP_SHIP` and `BF_PHOENIX` (`Berth`); `BF_TEST_SHIP_WALK` starts the player at a place in a ship and walks him through
//! its rooms (`Walk`).

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{RwLock, RwLockReadGuard};

use bevy::app::MainScheduleOrder;
use bevy::ecs::component::HookContext;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::ecs::system::SystemParam;
use bevy::ecs::world::DeferredWorld;
use bevy::render::storage::ShaderStorageBuffer;
use bevy::render::view::RenderLayers;
use bf_viewer::bf::level::LevelLamp;
use bf_viewer::level_scene::{indoor_pair_into, lamp_buffer, outdoor_pair_into, Lamps, LevelLamps, LevelMaterial, LiquidMaterial};
use bf_viewer::ship_rooms::ramp::{turn, Ramp};
use bf_viewer::ship_rooms::{bounced, ceiling, over_a_floor, short_of, stand, Lamp, MOST_LEAN};

use super::editor::InArena;
use super::editor_lighting::LightingUpdate;
use super::ship_kit::{in_short, Body, Built, Dress, Kit, Model, Stage, Stock, Stores, Wreck};
use super::*;

#[path = "play_ship_gear.rs"]
pub(super) mod gear;

/// The way toward the weak light of a ship's rooms (`Indoor::key`), in the ship's frame: from the left over the nose. Reloaded's own.
const KEY: Vec3 = Vec3::new(-0.35, 0.8, -0.5);
/// A ship that stands on the map, as the game asks for it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Parked {
    /// its number in the arena (`Arena::stand`)
    object: u32,
    /// its ramp, for `round_the_ramp`
    ramp: Option<Ramp>,
    /// a ball round all of its collision: what is farther off has nothing to ask it
    middle: Vec3,
    round: f32,
}

impl Parked {
    /// Whether `at` is within `reach` of what it has.
    fn near(&self, at: Vec3, reach: f32) -> bool {
        self.middle.distance_squared(at) < (self.round + reach).powi(2)
    }
}

/// A ship's light inside besides its lamps, in the place of the map's sun (linear, 1 a texture as bright as it is), and what its characters
/// take of the lamps. Each ship's own module has its own, a fit to the pictures of its design together with its lamps' strengths.
#[derive(Clone, Copy, Debug)]
pub(super) struct Indoor {
    /// from all round
    pub(super) ambient: [f32; 3],
    /// a weak one from one side (KEY), so that a wall, a floor and a ceiling are told apart where no lamp reaches
    pub(super) key: [f32; 3],
    /// How much of the ship's lamps the characters take (of their linear colours; `Ship::lamps`). The lamps are as strong as the walls need them, several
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

/// What of a ship's light goes by the map's suns: `follow_the_suns` does it again when they change. On a ship's own entity for its rooms, and
/// on its kit's for the outside, which all of its kind share.
#[derive(Component)]
pub(super) struct Sunlit {
    /// the light buffers of its rooms, and the suns written in them, which the rooms leave out (`room_lights`)
    rooms: Vec<Handle<ShaderStorageBuffer>>,
    suns: SunPair,
    /// what gives off light of its own, each with its colour in full, and the suns' light that was lifted to (`Shade::lift`)
    lifted: Vec<(Handle<LevelMaterial>, LinearRgba)>,
    shade: Shade,
    daylight: Vec3,
}

/// Does the light of the ships again when the map's suns are no longer those they were lit by: the map editor's lighting page
/// and a map file's lighting set them after a ship was put there (play_editor_lighting.rs `set_lights`). What their outsides give off goes by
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
        touch(&mut materials, &ship.rooms);
    }
}

/// The ships on the map.
static SHIPS: RwLock<Vec<Parked>> = RwLock::new(vec![]);
/// Whether there is one. It is looked at first: on a map without a ship nobody who asks goes to the list or to the arena for it.
static ANY: AtomicBool = AtomicBool::new(false);
/// How often that list has changed: with each ship that comes, stands anew or goes (`Rooms::changes`).
static CHANGES: AtomicU32 = AtomicU32::new(0);

/// The ships on the map; None without one.
fn ships() -> Option<RwLockReadGuard<'static, Vec<Parked>>> {
    ANY.load(Ordering::Relaxed).then(|| SHIPS.read().unwrap_or_else(|e| e.into_inner()))
}

/// The arena with the ships in it, and the ships; None without one.
fn parked() -> Option<(Arc<world::Arena>, RwLockReadGuard<'static, Vec<Parked>>)> {
    let ships = ships()?;
    Some((world::arena()?, ships))
}

/// Changes the list of the ships: the one with this number in the arena goes, and `ship` comes in its place.
fn park_as(object: u32, ship: Option<Parked>) {
    let mut ships = SHIPS.write().unwrap_or_else(|e| e.into_inner());
    ships.retain(|s| s.object != object);
    ships.extend(ship);
    ANY.store(!ships.is_empty(), Ordering::Relaxed);
    CHANGES.fetch_add(1, Ordering::Relaxed);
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
/// up): the player starts on the floor under (x, y, z) in the ship (with both parked, in the Phoenix; without a parked one in the first that the
/// editor or a map file places, once it stands) and, from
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

/// The ships that the test hooks park as a map starts, in the order they are parked in.
#[derive(Resource, Clone, Debug)]
struct Berths(Vec<(Model, Berth)>);

/// The ships' schedule, after the map lighting's: in it a ship is stood where the map editor's tools and the map files have asked for one
/// this frame, stands anew after a move, and takes up the suns as that has set them. Outside `Update` and after all else of the editor's, as
/// a system added among those moves the order of unrelated ones (play_editor_select.rs `SelectUpdate`).
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct ShipsUpdate;

/// The ships that the hooks park, the walk through one, with its hook, and what the ships on a map need from frame to frame.
pub fn plugin(app: &mut App) {
    app.init_schedule(ShipsUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(LightingUpdate, ShipsUpdate);
    app.add_systems(ShipsUpdate, (set_down, settle, follow_the_suns).chain().run_if(in_state(AppState::Playing).and(any_with_component::<Ship>)));
    placed_ships::plugin(app);
    ship_flight::plugin(app);
    app.add_systems(ShipsUpdate, gear::animate.after(ship_flight::fly).run_if(in_state(AppState::Playing)));
    app.add_systems(ShipsUpdate, aboard_lights.after(ship_flight::fly).run_if(in_state(AppState::Playing)));
    ship_jets::plugin(app);
    ship_wreck::plugin(app);
    let hooks = [(Model::Atlas, troop_ship::HOOK), (Model::Phoenix, phoenix::HOOK)];
    let berths: Vec<_> = hooks.into_iter().filter_map(|(model, hook)| Berth::from_env(hook).map(|b| (model, b))).collect();
    if !berths.is_empty() {
        app.insert_resource(Berths(berths)).add_systems(OnEnter(AppState::Playing), park.after(setup));
    }
    if let Some(route) = Walk::from_env() {
        // (the walk starts again with the map)
        app.insert_resource(route.clone())
            .add_systems(OnEnter(AppState::Playing), (move |mut walk: ResMut<Walk>| *walk = route.clone()).before(park))
            // (after the stick is read, as the hooks that hold it are, and before the characters step)
            .add_systems(Update, walk.after(doors).before(update_player).run_if(in_state(AppState::Playing)));
    }
}

/// Parks the hooks' ships as the map starts, once the map is up (`setup`), each kind built there and then.
fn park(mut yard: Yard, berths: Res<Berths>) {
    for &(model, berth) in &berths.0 {
        let (mut kit, on) = (Kit::begin(model, &yard.game.0, yard.falls.is_some()), yard.commands.spawn_empty().id());
        if let Some(built) = kit.built(true) {
            yard.unpack(on, &mut kit, built);
        }
        if let Some(stock) = kit.ready() {
            let place = berth.at.extend(0.0).xzy();
            let stand = stock.body.stand(place, berth.yaw, |p| Some(ground(p)));
            yard.launch(model, stock, &stand, Lying::Berth(berth));
        }
        yard.commands.entity(on).insert(kit);
    }
}

/// The light buffer of one of a ship's spaces: its lamps (`own`) where the ship stands (`at`), and the ship's own light (`indoor`) in place
/// of the map's sun, `suns` (the way toward each and its colour, as `level_scene::spawn_lighting` or the flat floor made bevy's lights:
/// lamps.wgsl's `outdoor_light` knows them by both).
fn room_lights<'a, R: 'a>(own: impl Iterator<Item = &'a Lamp<R>>, indoor: Indoor, at: &Transform, suns: &[(Vec3, [f32; 3])]) -> ShaderStorageBuffer {
    let own: Vec<LevelLamp> = own.map(|l| LevelLamp { indoor: true, ..level_lamp(l, at, 1.0) }).collect();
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

/// One of a ship's lamps where the ship stands (`at`), at `share` of its strength, written as a level's lamps are but for a name: one that lights
/// neither pair's surfaces.
fn level_lamp<R>(l: &Lamp<R>, at: &Transform, share: f32) -> LevelLamp {
    LevelLamp { kind: 0, name: 0, at: at.transform_point(l.at), color: written(l.colour, share), range: l.range, falloff: 3, indoor: false, outdoor: false, parent: 0 }
}

/// The ground's height at (x, z) for a ship that a hook parks: the terrain's, else the highest floor there (as `player_at_start` puts a
/// character), else the flat test floor's. A ship's own floors are none (`own`).
fn ground_but(at: Vec2, own: &[u32]) -> f32 {
    world::arena().and_then(|a| a.ground(at.x, at.y).or_else(|| a.floor_below_except(at.x, at.y, f32::MAX, world::Body::Player, own).map(|f| f.0))).unwrap_or(GROUND)
}

/// `ground_but` for one that isn't there yet.
fn ground(at: Vec2) -> f32 {
    ground_but(at, &[])
}

/// How near (m) to the terrain the place a ship was put at is for the terrain to be what it stands on (`ground_round`).
const ON_THE_TERRAIN: f32 = 0.1;
/// How far (m) over the place a ship was put at a floor under one of its legs may be: a slope of 6 degrees (MOST_LEAN) rises by 2 m from a ship's
/// middle to its farthest leg. What is higher is over it, not under it.
const RISE: f32 = 2.5;

/// Whether a ship put at `place` stands on the terrain there, not on something that stands on it. Without an arena there is only the flat test
/// floor, and what a ship was put on over that isn't there yet: a map file's first piece makes the arena.
pub(super) fn on_the_terrain(a: Option<&world::Arena>, place: Vec3) -> bool {
    a.map_or(Some(GROUND), |a| a.ground(place.x, place.z)).is_some_and(|y| (y - place.y).abs() < ON_THE_TERRAIN)
}

/// The ground's height at `at` (x, z) for a ship that was put at `place` in the editor, on what lies there: the terrain's where that was the
/// terrain, so that a rock or a crate under the ship doesn't lift it; else the floor's that a thing finds there, a landing pad's or a
/// deck's, no more than RISE over that place. Each where the other isn't; None where there is neither. The ship's own floors are none
/// (`own`).
fn ground_round(a: &world::Arena, place: Vec3, own: &[u32], at: Vec2) -> Option<f32> {
    let terrain = a.ground(at.x, at.y);
    let floor = || a.floor_below_except(at.x, at.y, place.y + RISE, world::Body::Thing, own).map(|f| f.0);
    if on_the_terrain(Some(a), place) { terrain.or_else(floor) } else { floor().or(terrain) }
}

/// How a ship stands somewhere, or would.
#[derive(Clone, Debug)]
pub(super) struct Stand {
    /// the ship's frame in the world
    pub(super) at: Transform,
    /// how far its ramp is let down (rad)
    pub(super) down: f32,
    /// from where to where its feet are over the ground (m)
    gaps: (f32, f32),
    /// whether there is ground under none of its legs
    pub(super) nowhere: bool,
    /// what is wrong with the place, in words for whoever makes the map, what weighs most first; none where nothing is. Each fits a line of
    /// the editor's panels (`editor_screen::note_line`)
    pub(super) faults: Vec<String>,
}

impl Stand {
    /// All that is wrong with the place, for the status line and the log.
    pub(super) fn said(&self) -> Option<String> {
        (!self.faults.is_empty()).then(|| self.faults.join("; "))
    }
}

/// How far (m) one of a ship's legs may hang over the ground, or be in it, before the editor says so: a step (STEP_UP). On the hooks' places it is
/// 0.1 at the most. Reloaded's own.
const UNEVEN: f32 = 0.5;
/// How far (m) over the ground the foot of a ramp let down as far as it goes may end before the editor says so: under a step, which people
/// would still get up. Reloaded's own.
const RAMP_SHORT: f32 = 0.3;

impl Body {
    /// How the ship stands over `place` turned `yaw`, on the ground that `ground` gives (x, z); where that gives none, at the place's own height.
    pub(super) fn stand(&self, place: Vec3, yaw: f32, ground: impl Fn(Vec2) -> Option<f32>) -> Stand {
        let bare = Cell::new(0);
        let under = |p: Vec2| ground(p).unwrap_or_else(|| {
            bare.set(bare.get() + 1);
            place.y
        });
        let on_the_ground = stand(place.xz(), yaw, &self.feet, self.sole, under);
        let at = on_the_ground.with_translation(on_the_ground.translation + Vec3::Y * self.hangs);
        let hanging = bare.get();
        let (least, most) = self.ramp.turns();
        let foot = |down: f32| at.transform_point(self.ramp.foot(down));
        let down = turn(foot, |p| ground(p.xz()).unwrap_or(f32::MIN), most);
        let gaps = self.feet.iter().map(|&f| { let p = at.transform_point(f); p.y - under(p.xz()) }).fold((f32::MAX, f32::MIN), |(lo, hi), g| (lo.min(g), hi.max(g)));
        let (lean, end) = (lean(&at), foot(down));
        let short = ground(end.xz()).map(|y| end.y - y);
        let faults = [
            (lean > MOST_LEAN).then(|| format!("too steep: it leans {lean:.0} degrees, {MOST_LEAN:.0} at most")),
            (hanging > 0).then(|| "there is no ground under one of its legs".into()),
            (gaps.1 > UNEVEN).then(|| format!("one of its legs hangs {:.1} m over the ground", gaps.1)),
            (gaps.0 < -UNEVEN).then(|| format!("one of its legs is {:.1} m in the ground", -gaps.0)),
            (down < least).then(|| "the ground at its ramp is too high to get up it".into()),
            short.is_none().then(|| "there is no ground at its ramp's foot".into()),
            short.filter(|s| *s > RAMP_SHORT).map(|s| format!("its ramp ends {s:.1} m over the ground")),
        ];
        Stand { at, down, gaps, nowhere: hanging > 0 && hanging == self.feet.len(), faults: faults.into_iter().flatten().collect() }
    }

    /// `stand` for a ship that the editor put at `place`, on what lies there (`ground_round`); its own floors, where it is there already, are
    /// left out (`own`). Without an arena on the flat test floor.
    pub(super) fn over(&self, a: Option<&world::Arena>, place: Vec3, yaw: f32, own: &[u32]) -> Stand {
        self.stand(place, yaw, |p| a.map_or(Some(GROUND), |a| ground_round(a, place, own, p)))
    }

    /// What the terrain is under the ship's legs and at its ramp's foot where it stands so: when that changes, it stands anew (`settle`).
    fn terrain(&self, a: Option<&world::Arena>, stand: &Stand) -> Vec<Option<f32>> {
        let places = self.feet.iter().copied().chain([self.ramp.foot(stand.down)]).map(|f| stand.at.transform_point(f));
        places.map(|p| a.and_then(|a| a.ground(p.x, p.z))).collect()
    }
}

/// What a ship lies by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Lying {
    /// a hook's berth: its entity is the ship's frame, leaning as it stands
    Berth(Berth),
    /// where the map editor put it: its entity stands upright there, on the ground, for the editor's tools to move and turn, and the ship
    /// leans under it
    Root(Transform),
}

/// A ship on the map: on its entity, which goes with the map as every other does (play.rs `end_play`), and when the editor deletes it. What it has
/// that isn't an entity's goes with it (`cast_off`).
#[derive(Component)]
#[component(on_remove = cast_off)]
pub(super) struct Ship {
    pub(super) model: Model,
    /// its number in the arena
    object: u32,
    /// what its parts hang under, leaning with the ground: its entity itself, or one under that (`Lying`)
    frame: Entity,
    /// its ramp's parts
    ramp: Vec<Entity>,
    /// Pilot-operated undercarriage and ramp, separate on each placement.
    gear: gear::Gear,
    /// its lamps where it stands, as the characters take them (`Body::for_characters`): play.rs `lamp_characters` adds them to the level's
    pub(super) lamps: Vec<LevelLamp>,
    /// which of its rooms each of those is in (`Body::lamps`)
    halls: Vec<usize>,
    /// how it lies and what the terrain is under it (`Body::terrain`), as it was last stood for that
    lies: Lying,
    terrain: Vec<Option<f32>>,
    /// the same as it was last looked at, and for how many frames it has been so (`settle`)
    seen: (Lying, Vec<Option<f32>>, u32),
    /// what is most wrong with the place it stands at (`Stand::faults`), for the editor's selection to say
    pub(super) fault: Option<String>,
}

impl Ship {
    /// Takes up how the ship stands now, as `stand` says where it lies as `lies` says: its lamps go there with it, and `settle` goes by it from here on.
    fn stands(&mut self, body: &Body, stand: &Stand, lies: Lying, arena: &world::Arena) {
        let terrain = body.terrain(Some(arena), stand);
        self.gear.fitted(stand.down);
        self.lamps = body.for_characters(&stand.at);
        self.halls = body.lamps.iter().map(|l| l.room).collect();
        (self.lies, self.terrain, self.seen, self.fault) = (lies, terrain.clone(), (lies, terrain, 0), stand.faults.first().cloned());
    }

    /// Where it lies if its entity is at `at` now: there, for one that the map editor put down; for one that a hook parked, its berth, or
    /// the one that stands it at `at` if that is another than it was stood at (it has flown). `sole` is its body's (`Body::sole`).
    fn lies_at(&self, at: &Transform, sole: f32) -> Lying {
        match self.lies {
            Lying::Root(_) => Lying::Root(*at),
            Lying::Berth(was) => {
                let now = berth_of(at, sole);
                let turn = now.yaw - was.yaw;
                // (the numbers of one that hasn't moved come out of its entity again to a few millionths)
                if was.at.distance(now.at) > 0.01 || turn.sin().abs() > 0.001 || turn.cos() < 0. { Lying::Berth(now) } else { self.lies }
            }
        }
    }

    /// Where its `wreck` lies when it is brought down where it is now: turned as it is, on the ground that it stands on, its own floors
    /// left out.
    pub(super) fn felled<P>(&self, wreck: &Wreck<P>) -> Transform {
        let (own, a) = ([self.object], world::arena());
        match self.lies {
            Lying::Berth(b) => (wreck.lies)(b.at, b.yaw, &|p| ground_but(p, &own)),
            Lying::Root(at) => {
                let place = at.translation;
                (wreck.lies)(place.xz(), turned(&at), &|p| a.as_deref().and_then(|a| ground_round(a, place, &own, p)).unwrap_or(place.y))
            }
        }
    }
}

/// What the map editor asks of the ships for the things that lie in their rooms (play_editor_indoor.rs `relight`).
#[derive(SystemParam)]
pub(super) struct Rooms<'w, 's> {
    ships: Query<'w, 's, (&'static Ship, &'static Sunlit)>,
}

impl Rooms<'_, '_> {
    /// Whether there is no ship on the map.
    pub(super) fn none(&self) -> bool {
        !ANY.load(Ordering::Relaxed)
    }

    /// How often a ship has come, stood anew or gone: when it is another number, what was in a room may be out of it, and what was outside in one.
    pub(super) fn changes(&self) -> u32 {
        CHANGES.load(Ordering::Relaxed)
    }

    /// The light buffers of all the rooms there are.
    pub(super) fn lights(&self) -> impl Iterator<Item = AssetId<ShaderStorageBuffer>> + '_ {
        self.ships.iter().flat_map(|(_, lit)| &lit.rooms).map(Handle::id)
    }

    /// The light buffer of the room that a thing at `at` lies in (`room_at`); None outside, and without a ship.
    pub(super) fn light_at(&self, at: Vec3) -> Option<Handle<ShaderStorageBuffer>> {
        let (a, parked) = parked()?;
        parked.iter().filter(|p| p.near(at, 0.0)).find_map(|p| {
            let (ship, lit) = self.ships.iter().find(|(s, _)| s.object == p.object)?;
            let lamps: Vec<(Vec3, usize)> = ship.lamps.iter().zip(&ship.halls).map(|(l, r)| (l.at, *r)).collect();
            lit.rooms.get(room_at(&a, p.object, &lamps, at)?).cloned()
        })
    }
}

/// Which room of the ship with the number `ship` a thing at `at` lies in, by the lamps (the place of each and its room): that of the nearest one that
/// nothing of the ship is in front of, seen from half way up to the ceiling, as what stands beside a thing puts it in the shade and the lamps of
/// the next deck are no farther; with none in sight that of the nearest one over it. None for what hasn't the ship's floor under it and a
/// ceiling of its over it: it lies outside. Reloaded's own.
fn room_at(a: &world::Arena, ship: u32, lamps: &[(Vec3, usize)], at: Vec3) -> Option<usize> {
    /// How far over the thing's place the looks begin (m): that is often its lowest point, on the floor.
    const OVER: f32 = 0.1;
    /// How far up and down a floor and a ceiling are looked for (m): more than a room is high (the Atlas's engine room, 8.4 m).
    const HIGH: f32 = 15.0;
    let meets = |from: Vec3, way: Vec3, far: f32| a.ray_of(from, way, far, ship, world::Body::Thing).map(|m| m.0);
    let from = at + Vec3::Y * OVER;
    meets(from, Vec3::NEG_Y, HIGH)?;
    let middle = from + Vec3::Y * meets(from, Vec3::Y, HIGH)? * 0.5;
    let nearest = |lamps: &mut dyn Iterator<Item = &(Vec3, usize)>| lamps.min_by(|a, b| a.0.distance_squared(middle).total_cmp(&b.0.distance_squared(middle))).map(|l| l.1);
    let in_sight = |l: &&(Vec3, usize)| (l.0 - middle).try_normalize().is_none_or(|way| meets(middle, way, middle.distance(l.0)).is_none());
    nearest(&mut lamps.iter().filter(in_sight)).or_else(|| nearest(&mut lamps.iter().filter(|l| l.0.y > from.y)))
}

/// Takes what a ship has besides its entities when it goes: its place among the ships the game asks about, and its collision. (At the map's end the
/// arena goes whole before or after this.)
fn cast_off(world: DeferredWorld, context: HookContext) {
    let Some(object) = world.get::<Ship>(context.entity).map(|s| s.object) else { return };
    park_as(object, None);
    world::Arena::strike(object);
}

/// What it takes of the game to stand a ship on the map.
#[derive(SystemParam)]
pub(super) struct Yard<'w, 's> {
    pub(super) commands: Commands<'w, 's>,
    pub(super) game: Res<'w, GameData>,
    /// (to read: nothing of a ship's goes into the level)
    map: Res<'w, MapLevel>,
    level_lamps: Option<Res<'w, LevelLamps>>,
    indoor: ResMut<'w, editor_indoor::Indoor>,
    suns: Suns<'w, 's>,
    pub(super) meshes: ResMut<'w, Assets<Mesh>>,
    pub(super) materials: ResMut<'w, Assets<LevelMaterial>>,
    liquids: ResMut<'w, Assets<LiquidMaterial>>,
    images: ResMut<'w, Assets<Image>>,
    buffers: ResMut<'w, Assets<ShaderStorageBuffer>>,
    /// how high the test hook for the engines has the ships hang, and whether one is to bring them down
    stage: Option<Res<'w, ship_jets::Stage>>,
    falls: Option<Res<'w, ship_wreck::Falls>>,
    walk: Option<ResMut<'w, Walk>>,
    pub(super) player: ResMut<'w, Player>,
}

impl Yard<'_, '_> {
    /// The kit on entity `on` with what was built for it: ready, its outside lit by the map's lights, or lost. The log says which.
    pub(super) fn unpack(&mut self, on: Entity, kit: &mut Kit, built: Result<Built, String>) {
        let mut built = match built {
            Ok(built) => built,
            Err(why) => {
                eprintln!("{}: can't be built: {why}", kit.model.name());
                return kit.stage = Stage::Lost(in_short(&why));
            }
        };
        built.body.hangs = self.stage.as_ref().map_or(0.0, |s| s.height());
        built.said.iter().for_each(|line| println!("{line}"));
        // (the level's buffer, or the one that all of a made map's placed things have)
        let map = match (self.map.0.as_ref(), &self.level_lamps) {
            (Some(_), Some(l)) => Lamps { lamps: l.0.clone(), ..default() },
            _ => self.indoor.flat_lamps(&mut self.buffers),
        };
        let stores = Stores { meshes: &mut self.meshes, materials: &mut self.materials, liquids: &mut self.liquids, images: &mut self.images };
        let stock = Stock::unpack(built, &map, stores);
        if let Some(shade) = stock.body.shade {
            let daylight = daylight(&self.suns);
            for (look, colour) in &stock.lifted {
                if let Some(look) = self.materials.get_mut(look) {
                    shade.lift(&mut look.base, *colour, daylight);
                }
            }
            let lifted = stock.lifted.clone();
            self.commands.entity(on).insert(Sunlit { rooms: vec![], suns: sun_pair(&self.suns), lifted, shade, daylight });
        }
        kit.stage = Stage::Ready(stock);
    }

    /// Spawns what is drawn of `parts` under entity `on`: what is in one of the ship's rooms by that one's light buffer (`rooms`).
    pub(super) fn draw(&mut self, parts: &[(Handle<Mesh>, Dress)], rooms: &[Handle<ShaderStorageBuffer>], on: Entity) {
        for part in parts { self.draw_part(part, Transform::IDENTITY, rooms, on); }
    }

    /// One of those, at `at` under entity `on`: its entity, for one that is to move, and its material, which is this ship's alone where a room's
    /// lamps light it (#1043: the square on the ramp's switch shows what this ship's ramp does).
    fn draw_part(&mut self, (mesh, dress): &(Handle<Mesh>, Dress), at: Transform, rooms: &[Handle<ShaderStorageBuffer>], on: Entity) -> (Entity, Handle<LevelMaterial>) {
        let look = match dress {
            Dress::Shared(look) => look.clone(),
            Dress::Room(r, base) => {
                self.materials.add(LevelMaterial { base: base.clone(), extension: Lamps { lamps: rooms[*r].clone(), indoor: true, ..default() } })
            }
        };
        let drawn = self.commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(look.clone()), at, NotShadowCaster, ChildOf(on))).id();
        (drawn, look)
    }

    /// Puts a new ship on the map as `stand` says: spawns what is drawn of it, its rooms lit by its own lamps, and moors it. Its entity.
    pub(super) fn launch(&mut self, model: Model, stock: &Stock, stand: &Stand, lies: Lying) -> Entity {
        let body = &stock.body;
        let suns = sun_pair(&self.suns);
        let rooms: Vec<Handle<ShaderStorageBuffer>> = (0..body.rooms).map(|r| self.buffers.add(body.room(r, &stand.at, &suns))).collect();
        let (root, frame) = match lies {
            Lying::Berth(_) => {
                let root = self.commands.spawn((stand.at, Visibility::default(), Name::new(model.name()))).id();
                (root, root)
            }
            Lying::Root(at) => {
                let root = self.commands.spawn((at, Visibility::default(), Name::new(format!("placed {}", model.name())))).id();
                (root, self.commands.spawn((under(&at, &stand.at), Visibility::default(), ChildOf(root))).id())
            }
        };
        self.draw(&stock.parts, &rooms, frame);
        let mut gear = gear::Gear::default();
        for piece in &stock.pieces {
            let own = self.commands.spawn((piece.at, Visibility::default(), Name::new(piece.name), ChildOf(frame))).id();
            gear.attach(piece.name, own);
            for part in &piece.parts {
                let (_, look) = self.draw_part(part, Transform::IDENTITY, &rooms, own);
                if let (gear::SWITCH, Dress::Room(_, base)) = (piece.name, &part.1) {
                    gear.square = Some((look, base.emissive));
                }
            }
        }
        for (mesh, pass) in stock.screens.iter().flat_map(|(mesh, passes)| passes.iter().map(move |p| (mesh, p))) {
            self.commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(pass.clone()), Transform::IDENTITY, NotShadowCaster, ChildOf(frame)));
        }
        let ramp = stock.ramp.iter().zip(body.ramp.poses(stand.down)).map(|(part, at)| self.draw_part(part, at, &rooms, frame).0).collect();
        let (object, arena) = self.moor(model, body, stand, None);
        if let Some(jets) = body.jets {
            // (where its parts hang, so that they lean with it)
            self.commands.entity(frame).insert(ship_jets::Engines::new(jets, object));
        }
        let mut ship = Ship { model, object, frame, ramp, gear, lamps: vec![], halls: vec![], lies, terrain: vec![], seen: (lies, vec![], 0), fault: None };
        ship.stands(body, stand, lies, &arena);
        self.commands.entity(root).insert(ship_flight::Station::crew(model, object, frame, match lies { Lying::Root(_) => 0.0, Lying::Berth(_) => -body.sole }));
        self.commands.entity(root).insert((ship, Sunlit { rooms, suns, lifted: vec![], shade: Shade { glow: 0.0, taken: 1.0 }, daylight: Vec3::ZERO }));
        if let Lying::Root(at) = lies {
            self.commands.entity(root).insert(InArena { object, rest: at.compute_matrix() });
        }
        // (the walk through a ship, with its hook: the hooks' own ships come first, the last of them the one)
        if let Some(walk) = self.walk.as_mut().filter(|w| w.ship.is_none() || matches!(lies, Lying::Berth(_))) {
            start_walk(walk, &mut self.player, stand.at, &arena);
        }
        root
    }

    /// Stands the ship on entity `root` anew as `stand` says, where it lies as `lies` says now: the same entities and materials, its ramp
    /// turned, its lamps where it is now.
    fn again(&mut self, root: Entity, ship: &mut Ship, lit: &Sunlit, stock: &Stock, stand: &Stand, lies: Lying) {
        let body = &stock.body;
        let frame = match lies {
            Lying::Berth(_) => stand.at,
            Lying::Root(at) => under(&at, &stand.at),
        };
        self.commands.entity(ship.frame).insert(frame);
        for (&part, at) in ship.ramp.iter().zip(body.ramp.poses(stand.down)) {
            self.commands.entity(part).insert(at);
        }
        for (r, room) in lit.rooms.iter().enumerate() {
            if let Some(buffer) = self.buffers.get_mut(room) {
                *buffer = body.room(r, &stand.at, &lit.suns);
            }
        }
        touch(&mut self.materials, &lit.rooms);
        let (object, arena) = self.moor(ship.model, body, stand, Some(ship.object));
        if let Lying::Root(at) = lies {
            self.commands.entity(root).insert(InArena { object, rest: at.compute_matrix() });
        }
        ship.stands(body, stand, lies, &arena);
    }

    /// Puts what of a ship isn't drawn where it stands: its collision into the arena, under its number there if it has one (`Arena::stand`), and its
    /// ramp and its ceilings among what the game asks the ships. Its number, and the arena with the ship in it.
    fn moor(&mut self, model: Model, body: &Body, stand: &Stand, object: Option<u32>) -> (u32, Arc<world::Arena>) {
        let (at, down) = (stand.at, stand.down);
        let solid = [&body.solid[..], &body.ramp.solid(down)].concat();
        let blocker = [&body.blocker[..], &body.ramp.walls(down)].concat();
        let (arena, object) = world::Arena::stand(&solid, &blocker, at.compute_matrix(), object, GROUND);
        let (lo, hi) = solid.iter().flat_map(|(t, _)| *t).fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)));
        park_as(object, Some(Parked { object, ramp: body.ramp.way_round(down, at), middle: at.transform_point((lo + hi) * 0.5), round: lo.distance(hi) * 0.5 }));
        // (+ 0.0: not "-0" for a ship that isn't turned)
        println!("{}: parked at {:.2}, turned {:.0} deg, leaning {:.1} deg; its feet {:.2} to {:.2} m over the ground, its ramp down {:.1} deg; the arena's {} triangles",
                 model.name(), at.translation, turned(&at).to_degrees() + 0.0, lean(&at), stand.gaps.0, stand.gaps.1, down.to_degrees(), arena.stats().0);
        if let Some(faults) = stand.said() {
            eprintln!("{}: {faults}: a more level place would do better", model.name());
        }
        (object, arena)
    }
}

impl Body {
    /// The light buffer of its room `r` where the ship stands at `at` (`room_lights`).
    fn room(&self, r: usize, at: &Transform, suns: &[(Vec3, [f32; 3])]) -> ShaderStorageBuffer {
        room_lights(self.lamps.iter().filter(|l| l.room == r), self.indoor, at, suns)
    }

    /// All of its lamps where the ship stands at `at`, as strong as the characters take them (`Indoor::characters`), and of the outdoor pair, whose
    /// lamps light them (`level_scene::lamp_light_at`).
    fn for_characters(&self, at: &Transform) -> Vec<LevelLamp> {
        self.lamps.iter().map(|l| LevelLamp { outdoor: true, ..level_lamp(l, at, self.indoor.characters) }).collect()
    }
}

/// The place under `root` of what is at `at` in the world.
fn under(root: &Transform, at: &Transform) -> Transform {
    Transform::from_matrix(root.compute_matrix().inverse() * at.compute_matrix())
}

/// The materials that have one of these light buffers changed, for the renderer: their bind groups hold the buffer as it was
/// (`level_scene::touch_materials`, for these alone).
fn touch(materials: &mut Assets<LevelMaterial>, buffers: &[Handle<ShaderStorageBuffer>]) {
    let theirs: Vec<_> = materials.iter().filter(|(_, m)| buffers.contains(&m.extension.lamps)).map(|(id, _)| id).collect();
    for look in theirs {
        materials.get_mut(look);
    }
}

/// Carry a moving cabin's lights, ceiling checks and ramp along with the hull. Landing hands them back to settle.
fn aboard_lights(mut ships: Query<(&mut Ship, &Sunlit, &Transform), (With<ship_flight::Airborne>, Changed<Transform>)>,
                 frames: Query<&Transform>, kits: Query<&Kit>, mut buffers: ResMut<Assets<ShaderStorageBuffer>>,
                 mut materials: ResMut<Assets<LevelMaterial>>) {
    for (mut ship, lit, at) in &mut ships {
        let Some(stock) = kits.iter().find(|k| k.model == ship.model).and_then(Kit::ready) else { continue };
        let Ok(frame) = frames.get(ship.frame) else { continue };
        let place = match ship.lies {
            Lying::Root(_) => at.mul_transform(*frame),
            Lying::Berth(_) => *at,
        };
        relight(&mut ship, lit, &stock.body, &place, &mut buffers, &mut materials);
    }
}

/// Takes a moving cabin's lights, ceiling checks and ramp along with the hull, whose frame is at `place`.
fn relight(ship: &mut Ship, lit: &Sunlit, body: &Body, place: &Transform, buffers: &mut Assets<ShaderStorageBuffer>,
           materials: &mut Assets<LevelMaterial>) {
    ship.lamps = body.for_characters(place);
    for (i, handle) in lit.rooms.iter().enumerate() {
        if let Some(buffer) = buffers.get_mut(handle) {
            *buffer = body.room(i, place, &lit.suns);
        }
    }
    touch(materials, &lit.rooms);
    let mut parked = SHIPS.write().unwrap_or_else(|e| e.into_inner());
    if let Some(entry) = parked.iter_mut().find(|x| x.object == ship.object) {
        entry.middle = place.translation;
        entry.ramp = None;
    }
}

/// A ship that has been off the ground since it last stood: in the air, or on its way onto its feet (`set_down`). `settle` leaves it be.
#[derive(Component, Default)]
pub(super) struct Descent(Option<Settling>);

/// A ship that has landed, on its way onto its feet (`set_down`).
struct Settling {
    /// its frame in the world where the flight left it, and where it is now
    from: Transform,
    now: Transform,
    /// the frame under its entity (nothing for a hook's ship, whose entity is its frame): the arena moves it as the entity moves, as in flight
    local: Transform,
    /// how it stands at the end, and where it lies then
    stand: Stand,
    lies: Lying,
    /// the angle its ramp opened by as it touched down (rad), and how long it has had and takes (s)
    down: f32,
    time: f32,
    takes: f32,
}

/// How fast the farthest-going foot of a landed ship comes to its place (m/s), and the least and the most that takes (s). Reloaded's own.
const SET_DOWN_SPEED: f32 = 2.0;
const SET_DOWN_TIME: (f32, f32) = (0.4, 1.5);

/// A ship that has flown comes onto its feet as it lands: from where the flight left it, level, to where it stands on the ground under its
/// legs, in about a second and with whoever is aboard. Without it the ship lay level until it had lain still (`settle`) and then stood
/// anew at a stroke (#983). The flight moves a ship on its feet only as it takes off again (`ship_flight::fly`).
#[allow(clippy::too_many_arguments)]
fn set_down(mut yard: Yard, time: Res<Time>, mut squad: ResMut<Squad>,
            mut ships: Query<(Entity, &mut Ship, &Sunlit, Has<ship_flight::Airborne>, Has<pickups::Held>, Option<&mut Descent>)>,
            kits: Query<&Kit>, mut places: Query<&'static mut Transform, (Without<MainCamera>, Without<DirectionalLight>)>,
            mut cameras: Query<&mut Transform, (With<MainCamera>, Without<DirectionalLight>)>, mut status: ResMut<UsePanel>) {
    let dt = frame_dt(&time);
    for (root, mut ship, lit, airborne, held, descent) in &mut ships {
        let ship = &mut *ship;
        if airborne {
            match descent {
                Some(mut descent) => descent.0 = None,
                None => { yard.commands.entity(root).insert(Descent::default()); }
            }
            continue;
        }
        let Some(mut descent) = descent else { continue };
        // One without its legs lies on its belly as the flight put it (`settle` leaves it so too), and one that is dragged is the editor's.
        if held || ship.stowing() || ship.landing().0 > 0. {
            yard.commands.entity(root).remove::<Descent>();
            continue;
        }
        let Some(stock) = kits.iter().find(|k| k.model == ship.model).and_then(Kit::ready) else { continue };
        let Ok(&entity) = places.get(root) else { continue };
        let local = if ship.frame == root { Transform::IDENTITY } else if let Ok(&local) = places.get(ship.frame) { local } else { continue };
        let settling = descent.0.get_or_insert_with(|| {
            let lies = ship.lies_at(&entity, stock.body.sole);
            let stand = stock.body.at(world::arena().as_deref(), lies, ship.object);
            let from = entity.mul_transform(local);
            let far = stock.body.feet.iter().map(|&f| from.transform_point(f).distance(stand.at.transform_point(f))).fold(0., f32::max);
            if std::env::var_os("BF_VEHICLE_LOG").is_some() {
                println!("{}: settles from {:.2}, leaning {:.1} deg, onto its feet at {:.2}, leaning {:.1} deg: {far:.2} m at most",
                         ship.model.name(), from.translation, lean(&from), stand.at.translation, lean(&stand.at));
            }
            let takes = (far / SET_DOWN_SPEED).clamp(SET_DOWN_TIME.0, SET_DOWN_TIME.1);
            Settling { from, now: from, local, lies, down: *ship.gear.turns(), time: 0., takes, stand }
        });
        settling.time += dt;
        let t = (settling.time / settling.takes).min(1.);
        let t = t * t * (3. - 2. * t);
        let (from, to) = (settling.from, settling.stand.at);
        let place = Transform { translation: from.translation.lerp(to.translation, t), rotation: from.rotation.slerp(to.rotation, t), ..default() };
        if let Some(arena) = world::arena() {
            // The arena and whoever is aboard go by the entity's move, as in flight (`ship_flight::shift`).
            let under_it = Transform::from_matrix(settling.local.compute_matrix().inverse());
            let (was, is) = (settling.now.mul_transform(under_it), place.mul_transform(under_it));
            let height = yard.player.position.y;
            ship_flight::lift(&arena, ship.object, &was, &is, std::iter::once(&mut *yard.player).chain(squad.0.iter_mut()), Some(&mut places));
            ship_flight::shift(&arena, ship.object, &was, &is);
            let dy = yard.player.position.y - height;
            if let Some(mut view) = cameras.single_mut().ok().filter(|_| dy != 0.) { camera::carry_deck(&mut yard.player, &mut view, dy); }
        }
        settling.now = place;
        *ship.gear.turns() = settling.down + (settling.stand.down - settling.down) * t;
        if let Ok(mut at) = places.get_mut(ship.frame) { *at = if ship.frame == root { place } else { under(&entity, &place) }; }
        relight(ship, lit, &stock.body, &place, &mut yard.buffers, &mut yard.materials);
        if settling.time >= settling.takes {
            let (stand, lies) = (settling.stand.clone(), settling.lies);
            yard.again(root, ship, lit, stock, &stand, lies);
            yard.commands.entity(root).remove::<Descent>();
            if let Some(faults) = stand.said() {
                status.message = Some((format!("{}: {faults}", ship.model.name()), FAULT_TIME));
            }
        }
    }
}

/// How many frames a ship has to lie still before it stands anew where it is, a third of a second at 60 a second: the editor's keys move it a
/// step at a time and its brushes take the ground up bit by bit, and standing it takes some hundredths of a second. Reloaded's own.
const STILL_FRAMES: u32 = 20;
/// Every how many frames the ground under a ship that lies still is looked at. Reloaded's own.
const LOOK_EVERY: u32 = 8;

/// Stands a ship anew that no longer lies as it was stood: the editor has moved or turned it, or its ground has changed, by the editor's brushes or
/// because a made map's own ground came in after the ship. Not before it has been let go of (`pickups::Held`, a drag's mark) and has lain still for
/// STILL_FRAMES. The status line says what is wrong with its new place, if the editor moved it there.
pub(super) fn settle(airborne: Query<(), With<ship_flight::Airborne>>, descending: Query<(), With<Descent>>, mut yard: Yard, mut ships: Query<(Entity, &mut Ship, &Sunlit, &Transform, Has<pickups::Held>)>, kits: Query<&Kit>, mut status: ResMut<UsePanel>,
          mut frame: Local<u32>) {
    *frame = frame.wrapping_add(1);
    for (k, (root, mut ship, lit, at, held)) in (0..).zip(&mut ships) {
        if airborne.contains(root) || descending.contains(root) || ship.stowing() || ship.landing().0 > 0. { continue; }
        let ship = &mut *ship;
        let Some(stock) = kits.iter().find(|kit| kit.model == ship.model).and_then(Kit::ready) else { continue };
        let lies = ship.lies_at(at, stock.body.sole);
        let calm = ship.seen.2 == 0 && lies == ship.lies;
        if held || (calm && (*frame + k) % LOOK_EVERY != 0) {
            ship.seen.2 = 0;
            continue;
        }
        let arena = world::arena();
        let stand = stock.body.at(arena.as_deref(), lies, ship.object);
        // (the terrain where it lies now is where its legs and its ramp come to stand there)
        let terrain = stock.body.terrain(arena.as_deref(), &stand);
        if lies == ship.lies && terrain == ship.terrain {
            ship.seen.2 = 0;
            continue;
        }
        let still = (lies, &terrain) == (ship.seen.0, &ship.seen.1);
        ship.seen = (lies, terrain, if still { ship.seen.2 + 1 } else { 1 });
        if ship.seen.2 < STILL_FRAMES {
            continue;
        }
        // (let go of first: the arena is changed in place only while nothing else holds it)
        drop(arena);
        let moved = lies != ship.lies;
        yard.again(root, ship, lit, stock, &stand, lies);
        if let Some(faults) = stand.said().filter(|_| moved) {
            status.message = Some((format!("{}: {faults}", ship.model.name()), FAULT_TIME));
        }
    }
}

/// How long the status line says what is wrong with a ship's place (s): longer than a tool's other messages (testtools.rs MESSAGE_TIME), as there is
/// more to read. Reloaded's own.
pub(super) const FAULT_TIME: f32 = 6.0;

impl Body {
    /// How the ship with the number `object` in the arena stands where it lies.
    fn at(&self, a: Option<&world::Arena>, lies: Lying, object: u32) -> Stand {
        match lies {
            Lying::Berth(b) => self.stand(b.at.extend(0.0).xzy(), b.yaw, |p| Some(ground_but(p, &[object]))),
            Lying::Root(at) => self.over(a, at.translation, turned(&at), &[object]),
        }
    }
}

/// The berth that `ship_rooms::stand` lays a ship out from where its frame is at `at`: the place under the middle of its soles, which are
/// `sole` under the frame's origin (a lean carries the origin downhill off that place), and its turn about the world's up alone (on a
/// slope that is not where its nose points across the ground).
fn berth_of(at: &Transform, sole: f32) -> Berth {
    let over = at.translation + at.rotation * (Vec3::Y * sole);
    Berth { at: over.xz(), yaw: 2. * at.rotation.y.atan2(at.rotation.w) }
}

/// How far what stands at `at` is turned, counterclockwise seen from above (rad): by where its nose points.
fn turned(at: &Transform) -> f32 {
    let nose = at.rotation * Vec3::NEG_Z;
    (-nose.x).atan2(-nose.z)
}

/// How far a ship that stands at `at` leans (degrees).
fn lean(at: &Transform) -> f32 {
    (at.rotation * Vec3::Y).angle_between(Vec3::Y).to_degrees()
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

/// The lowest face of a ship over a body of `radius` that goes from `from` to `to` (x, z), its middle at height
/// `mid`, within `reach` of that (`ship_rooms::ceiling`). What a jump in the rooms is held under (play.rs `under_rock`), as
/// play_editor_volume.rs `ceiling_over` finds a cave's. The game's own step stops at any face over a jump (FUN_00153810
/// sweeps the whole move); in Reloaded only a cave's and these ships' do. None without a ship.
pub(super) fn ceiling_over(a: &world::Arena, from: Vec2, to: Vec2, radius: f32, mid: f32, reach: f32) -> Option<f32> {
    lowest(a, &ships()?, from, to, radius, mid, reach)
}

/// `ceiling_over` among these `ships`.
fn lowest(a: &world::Arena, ships: &[Parked], from: Vec2, to: Vec2, radius: f32, mid: f32, reach: f32) -> Option<f32> {
    let (at, far) = (from.extend(mid).xzy(), from.distance(to) + radius + reach);
    ships.iter().filter(|s| reach > 0.0 && s.near(at, far)).filter_map(|s| ceiling(a, s.object, from, to, radius, mid, reach)).reduce(f32::min)
}

/// Where a thrown grenade's step from `from` to `to` (its middle; `radius` is its ball's) meets a face of a parked
/// ship, and that face's normal: the grenade put its radius off it, to bounce there as in a cave
/// (play_grenade.rs `into_rock`), or short of the next face in a corner (`ship_rooms::bounced`). Elsewhere a grenade
/// moves its whole step and is then pushed out of the walls within its radius (`Arena::push_out`), and ceilings aren't
/// looked for: a Frag thrown as hard as can be goes 0.43 m a frame at 60 frames a second, and more at a run. It would go
/// through a ship's walls, 14 cm thick or a single sheet, more often than not, and through every ceiling. None without a ship.
pub(super) fn into_ship(from: Vec3, to: Vec3, radius: f32) -> Option<(Vec3, Vec3)> {
    let (a, ships) = parked()?;
    ships.iter().filter(|s| s.near(from, from.distance(to) + radius)).filter_map(|s| bounced(&a, s.object, from, to, radius)).min_by(|x, y| from.distance(x.0).total_cmp(&from.distance(y.0)))
}

/// Where a grenade's step from `from` ends that everything it met has brought to `to`: there, or short of a face of a
/// parked ship between the two (`ship_rooms::short_of`), as pushed out of one wall it could be past the next in a
/// corner. `to` itself without a ship.
pub(super) fn held_in(from: Vec3, to: Vec3, radius: f32) -> Vec3 {
    parked().map_or(to, |(a, ships)| ships.iter().filter(|s| s.near(from, from.distance(to) + radius)).fold(to, |to, s| short_of(&a, s.object, from, to, radius)))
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
    let at = ships.iter().filter(|s| s.near(at, 0.0)).fold(at, |at, s| over_a_floor(&a, s.object, at));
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

    /// A stood ship gives back the berth that it stands at, on any slope and turned any way. Taken from where its entity is, which a lean
    /// carries downhill off that place, it would stand anew a step further down the slope for ever (#983).
    #[test]
    fn a_stood_ship_gives_back_its_berth() {
        let feet = [Vec3::new(-9., 0., -12.), Vec3::new(9., 0., -12.), Vec3::new(-9., 0., 8.), Vec3::new(9., 0., 8.)];
        let sole = -6.63;
        let ground = |p: Vec2| -1.05 + 0.14 * p.x - 0.05 * p.y;
        for yaw in [0., 0.45, 1.7, 3.1, -2.2] {
            let berth = Berth { at: Vec2::new(3., -30.), yaw };
            let stood = bf_viewer::ship_rooms::stand(berth.at, berth.yaw, &feet, sole, ground);
            let back = berth_of(&stood, sole);
            let turn = back.yaw - yaw;
            assert!(back.at.distance(berth.at) < 0.001 && turn.sin().abs() < 0.0001 && turn.cos() > 0., "{yaw}: {back:?}");
            // (the slope is steep enough that the entity's own place is far off the berth's)
            assert!(stood.translation.xz().distance(berth.at) > 0.5);
        }
    }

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

    /// A ramp for the tests: 6 m of it, level behind the ship until it's turned down.
    struct Plank;

    impl ship_kit::Gangway for Plank {
        fn turns(&self) -> (f32, f32) {
            (0.15, 0.6)
        }
        fn foot(&self, down: f32) -> Vec3 {
            Vec3::new(0.0, -6.0 * down.sin(), 10.0 + 6.0 * down.cos())
        }
        fn poses(&self, _: f32) -> Vec<Transform> {
            vec![]
        }
        fn solid(&self, _: f32) -> Vec<([Vec3; 3], u8)> {
            vec![]
        }
        fn walls(&self, _: f32) -> Vec<([Vec3; 3], u8)> {
            vec![]
        }
        fn way_round(&self, _: f32, _: Transform) -> Option<Ramp> {
            None
        }
    }

    /// A ship for the tests: four legs, 8 m across and 16 m long, on ground that is 2 m under its middle, and that ramp.
    fn on_four_legs() -> Body {
        let feet = [(-4.0, -8.0), (4.0, -8.0), (-4.0, 8.0), (4.0, 8.0)].map(|(x, z)| Vec3::new(x, -2.0, z)).to_vec();
        Body { solid: vec![], blocker: vec![], ramp: Box::new(Plank), feet, sole: -2.0, lamps: vec![], rooms: 0,
               indoor: Indoor { ambient: [0.0; 3], key: [0.0; 3], characters: 0.0 }, shade: None, jets: None, hangs: 0.0 }
    }

    /// What is wrong with a place is said in words: nothing of level ground, whose height the ramp meets; and of the rest what it is, the
    /// leaning in degrees and the legs' and the ramp's gaps in metres, each short enough for a line of the editor's panels at the most it can
    /// be there. Only where no leg has ground under it there is nowhere to stand.
    #[test]
    fn a_ships_place_is_judged() {
        let ship = on_four_legs();
        let stand = |ground: &dyn Fn(Vec2) -> Option<f32>| ship.stand(Vec3::new(0.0, 1.0, 0.0), 0.0, ground);
        let level = stand(&|_| Some(1.0));
        assert_eq!((level.said(), level.nowhere), (None, false));
        assert!((level.at.translation.y - 3.0).abs() < 1e-4 && (level.down - (2.0f32 / 6.0).asin()).abs() < 0.01, "{level:?}");
        // the engines' hook has it hang over that place, with its ramp down as far as it goes
        let up = Body { hangs: 6.0, ..on_four_legs() }.stand(Vec3::new(0.0, 1.0, 0.0), 0.0, |_| Some(1.0));
        assert!((up.at.translation.y - 9.0).abs() < 1e-4 && up.at.rotation == level.at.rotation && up.down > level.down, "{up:?}");
        let slope = 10.0f32.to_radians().tan();
        let cases: [(&str, &dyn Fn(Vec2) -> Option<f32>); 6] = [
            ("too steep: it leans 10 degrees, 6 at most", &|p| Some(p.y * slope)),
            ("there is no ground under one of its legs", &|p| (p.x < 0.0 || p.y > 0.0).then_some(1.0)),
            ("one of its legs hangs 0.8 m over the ground; one of its legs is 0.8 m in the ground", &|p| Some(if p.x * p.y > 0.0 { 1.6 } else { 0.0 })),
            ("the ground at its ramp is too high to get up it", &|p| Some(if p.y > 12.0 { 2.7 } else { 1.0 })),
            ("its ramp ends 1.6 m over the ground", &|p| Some(if p.y > 12.0 { -2.0 } else { 1.0 })),
            ("there is no ground at its ramp's foot", &|p| (p.y < 12.0).then_some(1.0)),
        ];
        for (what, ground) in cases {
            let stand = stand(ground);
            assert_eq!((stand.said().as_deref(), stand.nowhere), (Some(what), false));
            for fault in &stand.faults {
                let most = fault.replace("0.8 m", "20.8 m").replace("1.6 m", "21.6 m");
                assert_eq!(editor_screen::note_line(&most), most);
            }
        }
        let nowhere = stand(&|_| None);
        assert!(nowhere.nowhere && nowhere.said().is_some_and(|s| s.starts_with("there is no ground under")), "{nowhere:?}");
    }

    /// A ship that is put on the terrain stands on that, whatever stands under it; one put on something else, a landing pad, on what is there,
    /// neither on what is over it nor on its own floors, and past the pad's edge on the terrain.
    #[test]
    fn a_ship_stands_on_what_it_was_put_on() {
        let top = |x: f32, z: f32, half: f32, y: f32| {
            let c = |dx: f32, dz: f32| Vec3::new(x + dx * half, y, z + dz * half);
            [([c(-1.0, -1.0), c(-1.0, 1.0), c(1.0, 1.0)], 2), ([c(-1.0, -1.0), c(1.0, 1.0), c(1.0, -1.0)], 2)]
        };
        let put = |a: world::Arena, tris: &[([Vec3; 3], u8)]| a.with_piece(tris, Mat4::IDENTITY);
        let (a, _) = put(world::Arena::flat(0.0), &top(4.0, 8.0, 1.0, 1.0)); // a crate under one of its legs, on the ground
        let (a, pad) = put(a, &top(100.0, 0.0, 20.0, 3.0));
        let (a, _) = put(a, &top(104.0, 8.0, 1.0, 7.0)); // a roof over one of them, on the pad
        let ship = on_four_legs();
        let stand = |x: f32, y: f32, own: &[u32]| ship.over(Some(&a), Vec3::new(x, y, 0.0), 0.0, own);
        assert_eq!([(0.0, 0.0), (100.0, 0.0), (100.0, 3.0)].map(|(x, y)| on_the_terrain(Some(&a), Vec3::new(x, y, 0.0))), [true, true, false]);
        // (on the bare flat floor, before the pad of a map file is there: a ship that was put on it is to wait)
        assert_eq!([GROUND, GROUND + 3.0].map(|y| on_the_terrain(None, Vec3::new(100.0, y, 0.0))), [true, false]);
        for (what, stand, y) in [("the ground", stand(0.0, 0.0, &[]), 2.0), ("the pad", stand(100.0, 3.0, &[]), 5.0), ("not on its own floor", stand(100.0, 3.0, &[pad]), 2.0)] {
            assert_eq!((stand.said(), (stand.at.translation.y * 100.0).round()), (None, y * 100.0), "on {what}");
        }
        let edge = stand(118.0, 3.0, &[]);
        assert!(!edge.nowhere && edge.said().is_some_and(|s| s.starts_with("too steep")), "two of its legs are on the ground beside the pad: {edge:?}");
        let flat = ship.over(None, Vec3::new(5.0, GROUND, 5.0), 0.0, &[]);
        assert_eq!((flat.said(), flat.at.translation.y), (None, GROUND + 2.0));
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

    /// A ship's lamps light the characters beside the level's, from a list of its own: as strong as they take them, where the ship stands now, and no
    /// longer than it is there. (The ship has a number that none has, as the ships that the game asks about are every test's.)
    #[test]
    fn a_ships_lamps_go_with_it() {
        use bf_viewer::level_scene::lamp_light_at;
        let lamp = |at: Vec3, colour: [f32; 3]| Lamp { at, colour, range: 4.0, room: 0 };
        let level = [LevelLamp { outdoor: true, ..level_lamp(&lamp(Vec3::ZERO, [0.0, 0.0, 1.0]), &Transform::IDENTITY, 1.0) }];
        let bare = on_four_legs();
        let body = Body { lamps: vec![lamp(Vec3::Y, [1.0, 0.0, 0.0])], indoor: Indoor { characters: 0.5, ..bare.indoor }, ..bare };
        let arena = world::Arena::flat(0.0);
        let lies = |x: f32| Lying::Root(Transform::from_xyz(x, 0.0, 0.0));
        let stands = |ship: &mut Ship, x: f32| ship.stands(&body, &body.over(Some(&arena), Vec3::X * x, 0.0, &[]), lies(x), &arena);
        // (how red and how blue whoever has his chest there is lit, in hundredths: at the level's lamp, and where the ship's is with the ship here and there)
        let lit = |world: &mut World| {
            let mut ships = world.query::<&Ship>();
            [Vec3::ZERO, Vec3::new(100.0, 3.0, 0.0), Vec3::new(200.0, 3.0, 0.0)].map(|chest| {
                let light = lamp_light_at(&level, &default(), &default(), ships.iter(world).flat_map(|s| &s.lamps), chest);
                (light.xz() * 100.0).round().to_array()
            })
        };
        let (mut world, dark) = (World::new(), [0.0; 2]);
        assert_eq!(lit(&mut world), [[0.0, 100.0], dark, dark]);
        let mut ship = Ship { model: Model::Atlas, object: u32::MAX, frame: Entity::PLACEHOLDER, ramp: vec![], gear: default(), lamps: vec![], halls: vec![], lies: lies(0.0),
                              terrain: vec![], seen: (lies(0.0), vec![], 0), fault: None };
        stands(&mut ship, 100.0);
        let ship = world.spawn(ship).id();
        assert_eq!(lit(&mut world), [[0.0, 100.0], [50.0, 0.0], dark]);
        stands(&mut world.get_mut::<Ship>(ship).expect("the ship"), 200.0);
        assert_eq!(lit(&mut world), [[0.0, 100.0], dark, [50.0, 0.0]]);
        world.despawn(ship);
        assert_eq!(lit(&mut world), [[0.0, 100.0], dark, dark]);
    }

    /// A thing in a ship has the light of the room it is in, whose lamps it sees from its middle, not that of the next room's or the next deck's lamps, however
    /// near; beside a wall that hides them all that of the nearest over it. Outside it has none of them: on the ship's roof, under its hull and beside it.
    #[test]
    fn a_thing_is_in_the_room_whose_lamps_it_sees() {
        // (two decks, 3 m high each, 10 m across and 10 long; the lower one in two rooms with a wall between them at x 0; and lockers nearly as high as
        // the left room, whose front is at x -3.5)
        let mut tris = vec![];
        let mut quad = |p: [Vec3; 4]| tris.extend([[p[0], p[1], p[2]], [p[0], p[2], p[3]], [p[0], p[2], p[1]], [p[0], p[3], p[2]]].map(|t| (t, 2)));
        for y in [1.0, 4.0, 7.0] {
            quad([(-5.0, -5.0), (-5.0, 5.0), (5.0, 5.0), (5.0, -5.0)].map(|(x, z)| Vec3::new(x, y, z)));
        }
        for (x, top) in [(-5.0, 7.0), (5.0, 7.0), (0.0, 4.0), (-3.5, 3.9)] {
            quad([(1.0, -5.0), (1.0, 5.0), (top, 5.0), (top, -5.0)].map(|(y, z)| Vec3::new(x, y, z)));
        }
        let (a, ship) = world::Arena::flat(0.0).with_piece(&tris, Mat4::IDENTITY);
        let lamps = [(Vec3::new(-2.0, 3.5, 0.0), 0), (Vec3::new(2.0, 3.5, 0.0), 1), (Vec3::new(0.0, 6.5, 0.0), 2)];
        for (what, x, y, room) in [("the left room", -1.0, 1.0, Some(0)), ("the right one, beside the wall", 0.3, 1.0, Some(1)), ("on the upper deck, over the left one's lamp", -2.0, 4.0, Some(2)),
                                   ("behind the lockers' front", -4.5, 1.0, Some(0)), ("on the roof", 0.0, 7.0, None), ("under the hull", 0.0, 0.0, None), ("beside it", 6.0, 0.0, None)] {
            assert_eq!(room_at(&a, ship, &lamps, Vec3::new(x, y, 0.0)), room, "{what}");
        }
    }

    /// Where there is no level, on the flat test floor and on a map made in the editor, a ship's lamps light the people in it too, and he is as dark
    /// as before once it is gone. Without a ship nothing is done to him.
    #[test]
    fn a_ships_lamps_light_people_where_there_is_no_level() {
        let (mut world, mut looks) = (World::new(), Assets::<StandardMaterial>::default());
        let skin = looks.add(StandardMaterial { base_color_texture: Some(Handle::default()), ..default() });
        let root = world.spawn_empty().id();
        world.spawn((Mesh3d::default(), MeshMaterial3d(skin.clone()), ChildOf(root)));
        let mut who = Player::new(0);
        who.loaded = Some(Loaded { root, ..weapon_pickups::tests::body(vec![]) });
        let chest = who.position + Vec3::Y * CHEST;
        world.insert_resource(looks);
        world.insert_resource(MapLevel(None));
        world.insert_resource(who);
        world.init_resource::<lamps::LampsOut>();
        world.init_resource::<Squad>();
        let lights = world.register_system(lamp_characters);
        let lit = |world: &mut World| {
            world.run_system(lights).expect("the system");
            let look = world.resource::<Assets<StandardMaterial>>().get(&skin).expect("his skin");
            (look.emissive.to_vec3(), look.emissive_texture.is_some())
        };
        assert_eq!(lit(&mut world), (Vec3::ZERO, false));
        let lies = Lying::Root(Transform::IDENTITY);
        let lamp = LevelLamp { outdoor: true, ..level_lamp(&Lamp { at: chest, colour: [0.8, 0.6, 0.4], range: 4.0, room: 0 }, &Transform::IDENTITY, 1.0) };
        let ship = world.spawn(Ship { model: Model::Atlas, object: u32::MAX, frame: Entity::PLACEHOLDER, ramp: vec![], gear: default(), lamps: vec![lamp], halls: vec![0], lies,
                                      terrain: vec![], seen: (lies, vec![], 0), fault: None }).id();
        let (light, _) = lit(&mut world);
        assert!(light.abs_diff_eq(Vec3::new(0.8, 0.6, 0.4) * CHARACTER_LAMP, 1e-3), "beside a lamp he is lit by {light}");
        world.despawn(ship);
        assert_eq!(lit(&mut world).0, Vec3::ZERO);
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
