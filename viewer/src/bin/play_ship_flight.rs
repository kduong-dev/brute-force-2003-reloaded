//! Large-ship pilot stations (#974, #975, #982). The two crewed ships use their cockpit furniture.
//! A Shrike pad takes the player straight to its bridge console (#988, #989). Hold use again to fly.
//! Controls are the chopper's. The hull moves as one arena object, with a chase view outside it.
//! The pilot of the two crewed ships sits in his chair as their passengers do, and sees from it in first person
//! (play_ship_seats.rs, #983). A change of character leaves him there and his ship hanging in the air (`hover`),
//! and the player, as whoever he is then, can take the controls from him (`pilots_seat`).
use super::*;
use super::ship_kit::Model;
use bevy::ecs::system::SystemParam;
use bf_viewer::ship_rooms::jets::Flight;
use std::sync::Mutex;

#[path = "play_ship_sound.rs"]
mod sound;

/// The four pilot stations, distinct from scenery with the same meshes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Craft { Atlas, Phoenix, Dropship, ShipX }

impl Craft {
    /// Feet of the pilot, in the ship's frame. The chairs are from troop_ship/props.rs and phoenix/props.rs, the first of each ship's seats.
    /// The two Shrike console locations come from #988 and #989.
    fn seat(self) -> Vec3 {
        match self {
            Self::Atlas => Model::Atlas.seats()[0].at,
            Self::Phoenix => Model::Phoenix.seats()[0].at,
            Self::Dropship => Vec3::new(0.0, -4.72, -17.95),
            Self::ShipX => Vec3::new(0.0, -0.82, -9.35),
        }
    }

    /// The crewed ship it is; None for the Shrikes', which have no seats.
    fn model(self) -> Option<Model> {
        match self {
            Self::Atlas => Some(Model::Atlas),
            Self::Phoenix => Some(Model::Phoenix),
            Self::Dropship | Self::ShipX => None,
        }
    }

    /// Which bridges have a ground teleporter instead of a walk up the ramp.
    fn shrike(self) -> bool { matches!(self, Self::Dropship | Self::ShipX) }

    /// The pilot's use line in the editor's English.
    fn prompt(self) -> &'static str {
        match self {
            Self::Atlas => "to fly the Atlas.",
            Self::Phoenix => "to fly the Phoenix.",
            Self::Dropship => "to fly the Shrike Dropship.",
            Self::ShipX => "to fly the Shrike Ship-X.",
        }
    }

    /// Full speed for both the pilot controls and the engine mix. The heavy ships use e40's 7 m/s (#974).
    fn top_speed(self) -> f32 {
        if matches!(self, Self::ShipX | Self::Phoenix) { 14.0 } else { 7.0 }
    }

    /// Chase distance from the hull lengths in #974, #982 and #983. Reloaded's choice of framing.
    fn distance(self) -> f32 {
        if matches!(self, Self::Atlas | Self::Dropship) { 62.0 } else { 45.0 }
    }
}

/// The moving root carries its own frame (a child on ships that stand on uneven ground).
#[derive(Component, Clone, Copy)]
pub(super) struct Station {
    craft: Craft,
    object: u32,
    frame: Entity,
    bottom: f32,
    pad: Option<Vec3>,
}

impl Station {
    /// The ready room and the pilot's chair come with the ship kit.
    pub(super) fn crew(model: Model, object: u32, frame: Entity, bottom: f32) -> Self {
        let craft = match model { Model::Atlas => Craft::Atlas, Model::Phoenix => Craft::Phoenix };
        Self { craft, object, frame, bottom, pad: None }
    }

    /// A Shrike bridge is only fitted on an editor vehicle. Campaign copies remain scripted.
    pub(super) fn shrike(kind: u32, object: u32, frame: Entity, bottom: f32) -> Self {
        let craft = if kind == placed_vehicles::DROPSHIP { Craft::Dropship } else { Craft::ShipX };
        Self { craft, object, frame, bottom, pad: None }
    }

    /// A shot-down ship loses its boarding pad and its controls.
    pub(super) fn lost(&self, a: &world::Arena) -> bool {
        a.breakable(self.object as usize).is_some_and(|b| a.is_dead(b) || a.is_broken(b) || a.is_gone(b))
    }

    /// Which of the two ships with seats it is (`Craft::model`).
    pub(super) fn model(&self) -> Option<Model> { self.craft.model() }

    /// Its number in the arena.
    pub(super) fn object(&self) -> u32 { self.object }

    /// The entity of its own frame: its root, or a child right under that.
    pub(super) fn frame(&self) -> Entity { self.frame }
}

/// Keep the editor's terrain fitting from putting a flying ship back on its legs.
#[derive(Component)]
pub(super) struct Airborne;

/// The body whose walking, weapons and visibility are held by the pilot seat.
static PILOT: Mutex<Option<Who>> = Mutex::new(None);

/// The same identity test as the hummer's parked driver, including on a change of character.
pub(super) fn piloting(p: &Player) -> bool { PILOT.lock().is_ok_and(|w| *w == Some(p.who())) }

/// For the unit tests: `f` with `who` at a ship's controls. It is the process's, so play_ship_seats.rs's tests, which take turns, are the only ones to ask for it.
#[cfg(test)]
pub(super) fn with_pilot(who: Who, f: impl FnOnce()) {
    *PILOT.lock().unwrap() = Some(who);
    f();
    *PILOT.lock().unwrap() = None;
}

/// Visual engine demand from the pilot controls, independent of the speed used for audio.
#[derive(Default, Clone, Copy)]
struct JetLoad {
    main: f32,
    lift: f32,
}

/// Fraction of lift carried by the wings, from a quarter to full forward speed (#1006).
fn wing_share(speed: f32) -> f32 {
    let blend = ((speed - 0.25) / 0.75).clamp(0., 1.);
    blend * blend * (3. - 2. * blend)
}

/// Reloaded visual tuning. The fans hold a moderate hover, flare to arrest a descent or
/// brake forward motion, and unload as the wings or a dive take over. A descent eases
/// the fans toward ground idle. The rear jets respond to propulsion, never falling speed.
fn jet_load(wing: f32, forward: f32, drive: f32, vy: f32, vertical: f32, dive: f32) -> JetLoad {
    let climb = (vertical / 8.).clamp(-1., 1.);
    let hover = 0.55 - 0.46 * wing;
    let arrest = ((vertical - vy) / 8.).clamp(0., 1.);
    let brake = (forward - drive.max(0.)).clamp(0., 1.);
    let lift = (hover + 0.25 * climb.min(0.)).max(0.09) + climb.max(0.) + arrest + brake;
    JetLoad { main: drive.clamp(0., 1.25), lift: lift.min(1.) * (1. - dive) + 0.018 * dive }
}

/// The player's time at a ship's controls.
#[derive(Clone)]
struct Ride {
    root: Entity,
    /// The fixed ground pad where he boarded a Shrike, to return to, and the way he faced there. The two crewed ships keep the spot
    /// with his seat (play_ship_seats.rs).
    back: Vec3,
    yaw: f32,
    flying: bool,
    released: bool,
    space: bool,
    velocity: Vec3,
    home_y: f32,
    /// Fraction of cruise thrust held until the next wheel or key adjustment on this ride.
    throttle: f32,
    /// Aim and camera offsets for #1006. Classic leaves both at rest.
    aim: flight_aim::Aim,
    /// Targets for the current frame. The jets integrate their own spool time.
    jets: JetLoad,
    /// Nothing is pushed that would move the ship: in the air she stops and stays where she is.
    let_go: bool,
    /// What her instruments read since the last frame's move (`Pilot::reading`).
    read: Option<chopper::Reading>,
    /// Rotation before applying pitch and bank, kept so a pilot can walk on the deck after leaving.
    level: Option<Quat>,
}

impl Ride {
    /// At the controls of the ship `root`, which stands still at height `home_y`, with the use button still down.
    fn new(root: Entity, home_y: f32) -> Self {
        Self { root, back: Vec3::ZERO, yaw: 0., flying: true, released: false, space: false, velocity: Vec3::ZERO, home_y, throttle: 0., aim: default(),
               jets: default(), let_go: false, read: None, level: None }
    }
}

/// A ship in the air whose pilot sits in his seat and is no longer the player's (a change of character), with the controls as he has them.
#[derive(Component)]
pub(super) struct Hovering(Ride);

/// The player's ride from now on at the controls of the ship `root`, which is at `at`: the one of the pilot who has held her in the air until now (`Hovering`), so
/// that she goes on as she does, or a new one. The use button is still down.
fn taken_up(root: Entity, at: &Transform, hovering: &Query<&Hovering>) -> Ride {
    hovering.get(root).map_or_else(|_| Ride::new(root, at.translation.y), |h| Ride { released: false, ..h.0.clone() })
}

/// The controlled ship and the use hold, cleared between maps.
#[derive(Resource, Default)]
pub(super) struct Pilot {
    ride: Option<Ride>,
    target: Option<Entity>,
    wait_release: bool,
    held: f32,
}

impl Pilot {
    /// Percentage shown on the flight HUD. A Shrike visitor has no throttle until taking control.
    pub(super) fn throttle(&self) -> Option<u8> {
        self.ride.as_ref().filter(|r| r.flying).map(|r| (r.throttle * 100.).round() as u8)
    }

    /// Only a controlling pilot may operate equipment on this root.
    pub(super) fn aircraft(&self) -> Option<Entity> {
        self.ride.as_ref().filter(|r| r.flying).map(|r| r.root)
    }

    /// A Shrike bridge visitor still has a boarding prompt until taking the controls.
    pub(super) fn flying(&self) -> bool { self.ride.as_ref().is_some_and(|r| r.flying) }

    /// What the instruments of the ship he flies read, for the HUD on her windscreen (#1036, play_flight_hud.rs), as a chopper's do: her speed across the
    /// ground, how high she is over where she would stand on it, and whether she is keeping herself where she is.
    pub(super) fn reading(&self) -> Option<chopper::Reading> { self.ride.as_ref().filter(|r| r.flying)?.read }

    /// How far round he looks while he holds the free look, from the nose to the left and up (radians): what swings the chase view, and what
    /// he sees from his seat (play_ship_seats.rs `view`).
    pub(super) fn look(&self) -> Vec2 { self.ride.as_ref().map_or(Vec2::ZERO, |r| Vec2::new(r.aim.orbit.x, -r.aim.orbit.y)) }

    /// That look held as `within` has it: with his own eyes it ends where his neck does. The chase view's goes all the way round, and pushed on past his
    /// shoulder it would come in again over the other one.
    pub(super) fn hold_look(&mut self, within: impl FnOnce(Vec2) -> Vec2) {
        let look = within(self.look());
        if let Some(r) = self.ride.as_mut() { r.aim.orbit = Vec2::new(look.x, -look.y); }
    }

    /// The use button's press has done something, here or at another seat of a ship (play_ship_seats.rs `offer`): it must end before a hold begins.
    pub(super) fn spend(&mut self) { self.wait_release = true; }

    /// Whether that press still goes on.
    pub(super) fn spent(&self) -> bool { self.wait_release }
}

/// A ground pad follows its ship's lifetime but stays at the base.
#[derive(Component)]
struct PadMark(Entity);

/// The use prompt follows the other targets, among what else offers the use key (`UseOffers`: play_weapon_pickups.rs runs it after them and
/// before the characters step) and not in `Update`, where one more system changes the others' order (viewer/docs/testtools/captures.md). It
/// comes before a transport's doors', which leaves it the prompt where both are in reach. Flight follows the editor's ship fitting.
pub(super) fn plugin(app: &mut App) {
    sound::plugin(app);
    app.init_resource::<Pilot>()
        .add_systems(OnExit(AppState::Playing), reset)
        .add_systems(weapon_pickups::UseOffers, station.before(chopper_board::door_prompt))
        .add_systems(ships::ShipsUpdate, (bridges, coast, hover, fly).chain().after(ships::settle).run_if(in_state(AppState::Playing)));
}

/// No pilot or pending hold carries into another session, nor do the ships' frames (play_ship_cargo.rs).
fn reset(mut pilot: ResMut<Pilot>, mut frames: ResMut<ship_cargo::Frames>) {
    *pilot = default();
    frames.forget();
    *PILOT.lock().unwrap() = None;
}

/// BF_TEST_USE holds the use button for each span. The bridge also reads it while on-foot input is blocked.
pub(super) fn test_use(now: f32) -> bool {
    std::env::var("BF_TEST_USE").ok().is_some_and(|v| v.split(';').filter_map(|e| {
        let mut it = e.split(',').map(|x| x.trim().parse::<f32>().ok());
        Some((it.next()??, it.next().flatten().unwrap_or(1.0)))
    }).any(|(at, hold)| now >= at && now - at < hold))
}

/// A compact pilot console inside the hull and a luminous pad on the ground. Dimensions and colours are
/// Reloaded's own. Conquest maps carry their pad positions, other placements use ground under the ship.
fn bridges(mut commands: Commands, mut stations: Query<(Entity, &mut Station, &Transform, Option<&editor::PlacedId>)>,
           marks: Query<(Entity, &PadMark)>, files: Option<Res<editor_maps::MapFiles>>,
           mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let Some(a) = world::arena() else { return };
    for (e, mark) in &marks {
        if stations.get(mark.0).map_or(true, |(_, s, _, _)| s.lost(&a)) {
            commands.entity(e).despawn();
        }
    }
    for (root, mut s, at, id) in &mut stations {
        if !s.craft.shrike() || s.pad.is_some() || s.lost(&a) { continue; }
        let p = at.translation;
        let pad = id.and_then(|i| files.as_ref()?.ship_pad(i.0)).or_else(||
            a.floor_below_except(p.x, p.z, p.y + 0.5, world::Body::Player, &[s.object]).map(|(y, _)| Vec3::new(p.x, y, p.z)));
        let Some(pad) = pad else { continue };
        s.pad = Some(pad);
        let glow = materials.add(StandardMaterial { base_color: Color::srgb(0.12, 0.96, 0.8), unlit: true, ..default() });
        let dark = materials.add(StandardMaterial { base_color: Color::srgb(0.08, 0.14, 0.19), unlit: true, ..default() });
        commands.spawn((PadMark(root), Mesh3d(meshes.add(Cylinder::new(1.15, 0.08))), MeshMaterial3d(glow.clone()),
                        Transform::from_translation(pad + Vec3::Y * 0.05)));
        let seat = s.craft.seat();
        // The bridge's two rows of backlit keys and side gauges are Reloaded's own.
        for side in [-1.0, 1.0] {
            for i in 0..7 {
                let x = side * (0.12 + 0.12 * i as f32);
                for z in [-0.95, -0.76] {
                    commands.spawn((Mesh3d(meshes.add(Cuboid::new(0.08, 0.022, 0.09))), MeshMaterial3d(glow.clone()),
                                    Transform::from_translation(seat + Vec3::new(x, 1.11, z)), ChildOf(root)));
                }
                commands.spawn((Mesh3d(meshes.add(Cuboid::new(0.15, 0.018, 0.02))), MeshMaterial3d(glow.clone()),
                                Transform::from_translation(seat + Vec3::new(side * 0.75, 1.17 + i as f32 * 0.072, -1.45)), ChildOf(root)));
            }
        }
        for (size, offset, lit) in [
            ((3.8, 0.1, 3.6), (0., -0.05, 0.), false),
            ((2.8, 1.05, 0.6), (0., 0.53, -0.86), false),
            ((2.7, 0.04, 0.54), (0., 1.08, -0.86), false),
            ((3.5, 2.5, 0.15), (0., 1.26, -1.55), false),
            ((0.34, 0.018, 0.04), (0., 1.43, -1.46), true),
            ((0.018, 0.19, 0.04), (0., 1.43, -1.46), true),
            ((0.7, 0.5, 0.6), (0., 0.25, 0.1), false),
            ((0.7, 1.1, 0.1), (0., 0.9, 0.42), false),
        ] {
            commands.spawn((Mesh3d(meshes.add(Cuboid::new(size.0, size.1, size.2))),
                MeshMaterial3d(if lit { glow.clone() } else { dark.clone() }),
                Transform::from_translation(seat + Vec3::from(offset)), ChildOf(root)));
        }
        if log() { println!("ship: {:?} boarding pad at {pad:.2}", s.craft); }
    }
}

/// Move the ship's collision with its root. A ship that has stood anew (`ships::settle` after a landing, a stop of the ramp or
/// the legs) lies in the arena's cells again, so it is made movable from where it stood, `from`, before its next move.
pub(super) fn shift(a: &world::Arena, object: u32, from: &Transform, to: &Transform) {
    if !a.move_object(object, to.compute_matrix()) && a.movable(object, from.compute_matrix()).is_ok() {
        a.move_object(object, to.compute_matrix());
    }
}

/// The drawn characters, moved with the deck under them. Ships move after the frame's characters are placed.
type Bodies<'w, 's> = Query<'w, 's, &'static mut Transform, (Without<Station>, Without<MainCamera>)>;

/// How far over a deck someone in a jump still goes along with the ship (m): the height of its rooms. Reloaded's own.
pub(super) const JUMP_REACH: f32 = 3.;

/// Take whoever stands on the hull along with its move, before the arena moves it: `Arena::carry` gives them the root's own travel
/// across the ground on the next step, and this the rest, the height and the swing of a turn or a bank. Without it a deck that sinks
/// or climbs over half a metre in a frame (STEP_UP) leaves them behind. Someone in a jump gets the whole move, as `carry` passes them by.
fn lift<'a>(a: &world::Arena, object: u32, from: &Transform, to: &Transform, units: impl Iterator<Item = &'a mut Player>,
            mut bodies: Option<&mut Bodies>) {
    if from == to { return; }
    let back = from.compute_affine().inverse();
    for u in units {
        // (who sits in the ship goes with his seat: play_ship_seats.rs `keep`)
        if u.dead || u.absent || piloting(u) || ship_seats::sits(u) { continue; }
        let (feet, who) = (u.position.y + GROUND + u.height.max(0.), world::Mover::of(u.controlled));
        let top = feet + STEP_UP;
        if a.floor_kind(u.position.x, u.position.z, top, who).is_none_or(|f| f.2 != Some(object))
            || a.floor_at(u.position.x, u.position.z, top, who).is_none_or(|f| feet - f.0 > JUMP_REACH) { continue; }
        let mut by = ride_along(&back, to, Vec3::new(u.position.x, feet, u.position.z));
        if !u.action.airborne() { by -= (to.translation - from.translation).with_y(0.); }
        u.position += by;
        u.prev_xz += by.xz();
        u.fall_from += by.y;
        if let Some(mut body) = u.loaded.as_ref().and_then(|l| bodies.as_mut()?.get_mut(l.root).ok()) { body.translation += by; }
    }
}

/// How far a point fixed to the ship goes when the ship moves to `to`. `back` takes the world into the ship's frame before the move.
fn ride_along(back: &bevy::math::Affine3A, to: &Transform, p: Vec3) -> Vec3 { to.transform_point(back.transform_point3(p)) - p }

/// The existing vehicle log covers the large ships as well.
fn log() -> bool { std::env::var_os("BF_VEHICLE_LOG").is_some() }

/// The actual point of use. Reloaded allows room to stand behind a fixed cockpit chair.
pub(super) fn near(feet: Vec3, target: Vec3) -> bool {
    feet.xz().distance(target.xz()) <= 1.9 && (feet.y - target.y).abs() <= 1.0
}

/// The ship's frame in the world with its root at `at`: the root itself, or a child that has kept its place under it since the last frame was drawn.
fn frame_of(root: Entity, s: &Station, at: &Transform, drawn: &Query<&GlobalTransform>) -> Transform {
    let under = || Some(drawn.get(s.frame).ok()?.reparented_to(drawn.get(root).ok()?));
    if root == s.frame { *at } else { under().map_or(*at, |local| at.mul_transform(local)) }
}

/// The use button at the large ships' seats: after the test hook's turn (play_ship_seats.rs `seat_them`) the pilot's seat (`pilots_seat`), then the others
/// (its `offer`), each with what the one before has left it. So they are calls from here, and the target ring as it was drawn last (`drawn`,
/// `ship_seats::ring_on`) is the same one for both. The two share the player, the prompt and the stations, so each takes its own from a `ParamSet`. The
/// commands are outside it: it doesn't pass on to bevy, which sets its sync points by that, that it has any.
fn station(mut commands: Commands, mut seats: ParamSet<(PilotsSeat, ship_seats::Offer)>, mut drawn: Local<Ring>) {
    ship_seats::seat_them(&mut seats.p1());
    pilots_seat(&mut commands, seats.p0(), *drawn);
    ship_seats::offer(seats.p1(), *drawn);
    *drawn = seats.p0().panel.ring;
}

/// What the pilot's seat reads and changes (`pilots_seat`), but for its commands.
#[derive(SystemParam)]
struct PilotsSeat<'w, 's> {
    pilot: ResMut<'w, Pilot>,
    player: ResMut<'w, Player>,
    squad: ResMut<'w, Squad>,
    panel: ResMut<'w, UsePanel>,
    time: Res<'w, Time>,
    stations: Query<'w, 's, (Entity, &'static Station, &'static mut Transform)>,
    frames: Query<'w, 's, &'static GlobalTransform>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    tr: Option<Res<'w, triggers::Triggers>>,
    blocks: driving::Blocks<'w>,
    exit: vehicles::GetOut<'w, 's>,
    ctl: Res<'w, vehicles::VehicleControl>,
    first: Res<'w, first_person::FirstPerson>,
    targets: Option<ResMut<'w, usables::Usables>>,
    guns: Option<ResMut<'w, weapon_pickups::Guns>>,
    ships: Query<'w, 's, &'static mut ships::Ship>,
    /// the use button was down last frame
    was_down: Local<'s, bool>,
    airborne: Query<'w, 's, (), With<Airborne>>,
    hovering: Query<'w, 's, &'static Hovering>,
    game: Res<'w, GameData>,
}

/// Offer the normal use hold beside the seat. The pad and its bridge take separate holds, with a release in between. In the two crewed ships it is the
/// pilot's seat as long as no other is nearer (play_ship_seats.rs `pick`), and the one who was left at the controls has them again as soon as he is the player.
/// Somebody else takes them from him with the same hold, and is told from whom (`displace`). Who can't sit there is refused by its `offer`. Any other target
/// goes before it, but for a gun in a ship that falls (`goes_first`).
fn pilots_seat(commands: &mut Commands, seat: PilotsSeat, drawn: Ring) {
    let PilotsSeat { mut pilot, mut player, mut squad, mut panel, time, mut stations, frames, keys, tr, blocks, mut exit, ctl, first, mut targets, mut guns,
                     mut ships, mut was_down, airborne, hovering, game } = seat;
    let dt = frame_dt(&time);
    let pressed = exit.key(paused()) || (!exit.cursor_up() && tr.as_ref().is_some_and(|t| t.pad_press(vehicles::VB_X)));
    let down = keys.pressed(KeyCode::KeyE) || tr.as_ref().is_some_and(|t| t.button(vehicles::VB_X)) || test_use(player.sim_time);
    let press_panel = down && !*was_down;
    *was_down = down;
    let active = dt > 0.0 && blocks.held() == driving::Held::None;
    let Some(arena) = world::arena() else { return };
    if let Some(mut r) = pilot.ride.take() {
        let ship = stations.get(r.root).ok();
        let lost = ship.is_none_or(|(_, s, _)| s.lost(&arena));
        if !lost && !piloting(&player) && !script::in_cutscene() && ship_seats::relieve(&squad) {
            if log() { println!("ship: the pilot is left at the controls at {:.2}", ship.map_or(Vec3::ZERO, |s| s.2.translation)); }
            if airborne.contains(r.root) {
                r.throttle = 0.;
                commands.entity(r.root).insert(Hovering(r));
            }
            *PILOT.lock().unwrap() = None;
            *pilot = Pilot { wait_release: down, ..default() };
            return;
        }
        // (a new round's body has his name and sits nowhere)
        let crewed = ship.is_some_and(|(_, s, _)| !s.craft.shrike());
        let ended = lost || player.dead || player.absent || !piloting(&player) || script::in_cutscene() || (crewed && ship_seats::flies(&player).is_none());
        let mut leave = ended;
        if active && !ended {
            if r.flying {
                leave = r.released && pressed;
            } else {
                let (_, s, _) = ship.unwrap();
                panel.prompt = Some(Prompt::Special { glyph: true, text: format!("{} Tap to return.", s.craft.prompt()) });
                if r.released && down {
                    pilot.held += dt;
                    panel.held = pilot.held;
                    if pilot.held >= weapon_pickups::HOLD {
                        r.flying = true;
                        r.released = false;
                        pilot.held = 0.0;
                        player.rig.cut = true;
                        if log() { println!("ship: {:?} has the controls", s.craft); }
                    }
                } else if !down && pilot.held > 0.0 {
                    // A tap on the bridge returns to the pad.
                    leave = true;
                }
            }
            if !down { r.released = true; }
        }
        if !leave {
            pilot.ride = Some(r);
            return;
        }
        // (beside his chair, in a ship that is level for it: he looks for the place in her so before she is. With no room there he keeps the controls, and
        // neither she nor anybody aboard has moved)
        let who = PILOT.lock().unwrap().unwrap_or(player.who());
        let level = r.level.filter(|_| airborne.contains(r.root));
        let place = stations.get(r.root).ok().filter(|_| crewed && !lost).and_then(|(_, s, now)| {
            let then = level.map_or(*now, |level| now.with_rotation(level));
            let [frame, leans] = [&then, now].map(|at| frame_of(r.root, s, at, &frames));
            let look = || ship_seats::way_out(&arena, who, s.object, &frame, &leans, &player, &squad);
            // (she may lie in the arena's cells: `shift`)
            if level.is_some() && arena.movable(s.object, now.compute_matrix()).is_ok() {
                arena.with_object_at(s.object, then.compute_matrix(), look)
            } else {
                look()
            }
        });
        if crewed && !ended && place.is_none() {
            panel.message = Some((ship_seats::NO_ROOM.into(), 2.0));
            pilot.ride = Some(r);
            return;
        }
        if let (Some(level), Ok((_, s, mut at))) = (level, stations.get_mut(r.root)) {
            let from = *at;
            at.rotation = level;
            lift(&arena, s.object, &from, &at, std::iter::once(&mut *player).chain(squad.0.iter_mut()), None);
            shift(&arena, s.object, &from, &at);
        }
        // Shrikes can be exactly at their powered hover floor with no Airborne marker.
        if !lost && r.flying && (airborne.contains(r.root) || stations.get(r.root).is_ok_and(|(_, s, _)| s.craft.shrike())) {
            commands.entity(r.root).insert((Airborne, Falling(r.velocity)));
            if log() { println!("ship: released with velocity {:.2}", r.velocity); }
        }
        // (the body in the seat, which isn't the player's any more after a change of character. A dead pilot's is put out of it by
        // play_ship_seats.rs `keep`)
        let own = player.who();
        if let Some(body) = std::iter::once(&mut *player).chain(squad.0.iter_mut()).find(|u| piloting(u) && !u.absent && !u.dead) {
            if ship_seats::flies(body).is_some() {
                let plays = body.who() == own;
                ship_seats::leave_the_controls(body, place, plays);
            } else if !crewed {
                testtools::teleport(body, r.back, r.yaw);
            }
        }
        if let Some(u) = targets.as_mut() { u.hold_over(); }
        *PILOT.lock().unwrap() = None;
        *pilot = Pilot { wait_release: down, ..default() };
        if log() { println!("ship: pilot released at {:.2}", player.position); }
        return;
    }
    // Who was left at the controls has them as soon as the player is him.
    if let Some(root) = ship_seats::at_the_controls(&player).filter(|_| !player.dead && !player.absent && !script::in_cutscene()) {
        if let Some((_, s, at)) = stations.get(root).ok().filter(|(_, s, at)| !s.lost(&arena) && arena.movable(s.object, at.compute_matrix()).is_ok()) {
            *pilot = Pilot { ride: Some(taken_up(root, at, &hovering)), ..default() };
            commands.entity(root).remove::<Hovering>();
            *PILOT.lock().unwrap() = Some(player.who());
            ship_seats::take_over(&player);
            player.use_held = false;
            player.leave_scope();
            player.rig.cut = true;
            if log() { println!("ship: {:?} has its pilot back at {:.2}", s.craft, at.translation); }
        }
        return;
    }
    // The E/X that released the controls must come up before a new boarding hold can start.
    pilot.wait_release &= down;
    if pilot.wait_release || stations.is_empty() { return; }
    let feet = player.position + Vec3::Y * GROUND;
    let offer = active && !player.dead && !player.absent && player.loaded.is_some() && !script::blocks_input(&player)
        && player.scope < 0.5 && player.special.is_none() && ctl.driver().is_none() && !ship_seats::sits(&player);
    if offer && goes_first(&panel, false) && !score_board::is_open() && skills::lets_act(&player) {
        for (root, s, _) in stations.iter() {
            if s.craft.shrike() || s.lost(&arena) { continue; }
            let (Ok(frame), Ok(mut ship)) = (frames.get(s.frame), ships.get_mut(root)) else { continue };
            let local = frame.affine().inverse().transform_point3(feet + Vec3::Y * player.height);
            if let Some((point, closed)) = ship.ramp_panel(local, press_panel) {
                let text = if closed { "to open the ramp." } else { "to close the ramp." };
                panel.prompt = Some(Prompt::Press(text));
                panel.target = Some(frame.transform_point(point));
                panel.target_id = root.to_bits();
                panel.ring.colour = RingColour::Usable;
                pilot.target = None;
                pilot.held = 0.;
                return;
            }
        }
    }
    let fits = |m: &Player, model: Model, seat: usize| vehicle_seated::can_sit(m, &game.0, vehicle_riders::Seat::Ship(model, seat));
    let candidate = offer.then(|| stations.iter().find_map(|(e, s, at)| {
        let falls = s.model().is_some() && airborne.contains(e) && !hovering.contains(e) && ship_seats::pilot_of(e, &squad).is_none();
        if !goes_first(&panel, falls) { return None; }
        let point = if let Some(model) = s.model() {
            let frame = frames.get(s.frame).ok()?.compute_transform();
            let his = ship_seats::pick(&arena, e, model, &frame, &player, &squad) == Some(0) && fits(&player, model, 0);
            his.then(|| frame.transform_point(s.craft.seat()))?
        } else {
            s.pad.filter(|&pad| near(feet, pad))?
        };
        (!s.lost(&arena)).then_some((e, s, at, point))
    })).flatten();
    let Some((root, s, at, point)) = candidate else {
        pilot.target = None;
        pilot.held = 0.0;
        return;
    };
    let bridge = s.craft.shrike();
    let text: String = match ship_seats::pilot_of(root, &squad) {
        _ if bridge => "to board the Shrike bridge.".into(),
        Some(other) => format!("to take the controls from {}.", weapon_pickups::character_name(other, &game.0)),
        None => s.craft.prompt().into(),
    };
    // (the gun whose prompt gives way takes nothing of this press: `goes_first`)
    if let Some(g) = guns.as_mut().filter(|_| panel.prompt.is_some()) { g.hold_over(); }
    panel.prompt = Some(Prompt::Special { glyph: true, text });
    panel.target = Some(point + Vec3::Y * 0.8);
    if bridge {
        panel.ring.colour = RingColour::Usable;
    } else {
        panel.target_id = ship_seats::target_id(root, 0);
        ship_seats::ring_on(&mut panel, drawn, RingColour::Usable, dt);
    }
    if pilot.target != Some(root) {
        pilot.target = Some(root);
        pilot.held = 0.0;
        if log() { println!("ship: {:?} prompt at {point:.2}", s.craft); }
    }
    if !player.use_held || !skills::lets_act(&player) {
        pilot.held = 0.0;
        return;
    }
    pilot.held += dt;
    panel.held = pilot.held;
    if pilot.held < weapon_pickups::HOLD { return; }
    pilot.held = 0.0;
    if let Err(why) = arena.movable(s.object, at.compute_matrix()) {
        panel.message = Some(("Ship collision unavailable.".into(), 2.0));
        warn!("ship: can't fly {:?}: {why:?}", s.craft);
        return;
    }
    let frame = frame_of(root, s, at, &frames);
    if s.model().is_some_and(|model| !ship_seats::displace(&arena, (root, model), s.object, frame, &mut squad, |m, seat| fits(m, model, seat))) {
        panel.message = Some((ship_seats::NO_ROOM_FOR_HIM.into(), 2.0));
        pilot.spend();
        return;
    }
    pilot.ride = Some(Ride { back: feet, yaw: player.yaw, flying: !bridge, ..taken_up(root, at, &hovering) });
    commands.entity(root).remove::<Hovering>();
    *PILOT.lock().unwrap() = Some(player.who());
    if let Some(model) = s.model() {
        let from = frame.compute_affine().inverse().transform_point3(feet + Vec3::Y * player.height);
        ship_seats::sit(&mut player, (root, model), 0, frame, Some(from), true, first.is_on());
        // (the picture is the ship's from outside from this frame on: the seat's prompt and its ring have no place in it)
        panel.prompt = None;
        panel.ring = Ring::default();
    }
    player.use_held = false;
    player.leave_scope();
    player.rig.cut = true;
    if log() { println!("ship: pilot aboard {:?} at {:.2}", s.craft, at.translation); }
}

/// Whether the pilot's seat may be offered where the other targets have left the panel as it is: where none of them has it, and in a ship that falls (`falls`:
/// in the air, with nobody at her controls) instead of a gun that lies there. A pilot who dies at the controls leaves his by the seat (play_ship_cargo.rs),
/// and with the gun's prompt first, as it is anywhere else, nobody could catch her. Reloaded's own.
fn goes_first(panel: &UsePanel, falls: bool) -> bool {
    match panel.prompt {
        None => panel.target.is_none(),
        Some(Prompt::Swap { .. } | Prompt::Refuse { .. }) => falls,
        Some(_) => false,
    }
}

/// The pilot looks down the local negative z axis.
fn heading(at: &Transform) -> f32 {
    let nose = at.rotation * Vec3::NEG_Z;
    (-nose.x).atan2(-nose.z)
}

/// Reloaded's arcade handling. The 7 m/s cruise comes from e40 (#974). Ship X is lighter and faster.
/// Climb and descent use the chopper's 8 m/s. The turn rates, response and 90 m ceiling are tuning choices.
fn steer(at: &mut Transform, r: &mut Ride, craft: Craft, c: chopper::Controls, dt: f32, floor: f32) {
    let light = matches!(craft, Craft::ShipX | Craft::Phoenix);
    let speed = craft.top_speed();
    let turn = if light { 0.65 } else { 0.4 };
    let yaw = heading(at) - c.turn * turn * dt;
    let forward = Quat::from_rotation_y(yaw) * Vec3::NEG_Z;
    let want = forward * (speed * c.forward) + Vec3::Y * (8.0 * c.climb);
    let along = r.velocity.dot(forward) / speed;
    r.let_go = c.forward == 0. && c.climb == 0.;
    r.jets = jet_load(wing_share(along), along, c.forward, r.velocity.y, want.y, 0.);
    r.velocity = r.velocity.lerp(want, 1.0 - (-4.0 * dt).exp());
    if r.velocity.length_squared() < 0.0001 { r.velocity = Vec3::ZERO; }
    if !craft.shrike() && at.translation.y <= floor + 0.01 && r.velocity.y <= 0.0 {
        r.velocity = Vec3::ZERO;
        return;
    }
    at.rotate_y(-c.turn * turn * dt);
    at.translation += r.velocity * dt;
    at.translation.y = at.translation.y.clamp(floor, floor.max(r.home_y + 90.0));
    if at.translation.y == floor { r.velocity = Vec3::ZERO; }
}

/// The projected nose has no heading in a vertical dive. Use the saved level rotation instead.
fn course(at: &Transform, r: &Ride) -> f32 {
    heading(&Transform::from_rotation(r.level.unwrap_or(at.rotation)))
}

/// Reloaded tuning: five percent per notch, or four seconds across the range on the keyboard.
/// Keep fine scroll fractions. The pixel scale is shared with the on-foot item wheel.
fn throttle_input(value: f32, lines: f32, keys: &ButtonInput<KeyCode>, dt: f32) -> f32 {
    let up = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let down = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    let next = value + lines * 0.05 + (up as i8 - down as i8) as f32 * 0.25 * dt;
    if next < 0.00001 { 0. } else { next.min(1.) }
}

/// At level pitch the throttle sets cruise speed. Keep the old pitch authority in a hover,
/// taper it to a quarter at full power and direct thrust down as the nose goes vertical.
/// Rising trades speed for height. The climb penalty and dive headroom are Reloaded tuning.
fn thrust(throttle: f32, forward: f32, dive: f32, vy: f32) -> f32 {
    let horizontal = (dive * std::f32::consts::FRAC_PI_2).cos().max(0.);
    let climb = (vy / 8.).clamp(0., 1.);
    throttle * horizontal * (1. - 0.2 * climb) + forward * (1. - 0.75 * throttle)
}

/// #1006 adapted to VTOL. The wing share rises smoothly from a quarter to full cruise.
/// At speed the bank turns the velocity with the fuselage, while slip and braking take longer.
/// Near the ground reduce lean to keep the wing tips clear. These responses are Reloaded choices.
fn vtol(at: &mut Transform, r: &mut Ride, craft: Craft, input: flight_aim::Push, dt: f32, floor: f32) {
    let top = craft.top_speed();
    // Only forward airspeed provides wing lift. Sliding or reversing stays in hover mode.
    let old = course(at, r);
    let forward = Quat::from_rotation_y(old) * Vec3::NEG_Z;
    let along = r.velocity.dot(forward) / top;
    let wing = wing_share(along);
    let c = r.aim.step(input, dt, wing);
    r.let_go = c.forward == 0. && c.climb == 0. && r.throttle == 0. && r.aim.slide == 0. && r.aim.roll.abs() < 0.01;
    let light = matches!(craft, Craft::ShipX | Craft::Phoenix);
    let rate = if light { 0.86 } else { 0.58 };
    let delta = -rate * flight_aim::TURN_SCALE * dt * (c.turn * (1. - wing) + r.aim.roll * wing * 0.75);
    let facing = Quat::from_rotation_y(old + delta);
    let height = (at.translation.y - floor).max(0.);
    let clear = (height / 10.).clamp(0., 1.);
    let slide = r.aim.slide * (0.65 - 0.55 * wing);
    // Leave at least a half hull length to recover. Use the same sizes as the collision sweep.
    let span = if light { 17. } else { 26. };
    let (boost, lift) = r.aim.dive_power(c.climb, height, span);
    let drive = thrust(r.throttle, c.forward, r.aim.dive(), r.velocity.y) + boost * 8. / top;
    let target = facing * Vec3::new(slide, 0., -drive).clamp_length_max(drive.max(1.)) * top;
    let across = Quat::from_rotation_y(delta * wing) * r.velocity.with_y(0.);
    let drift = across.lerp(target, 1. - (-(2.6 - 2.0 * wing) * dt).exp());
    let dive = r.aim.dive() * ((height - span) / span).clamp(0., 1.);
    let vertical = lift * 8. - r.aim.sink() * clear * (0.6 - 0.4 * wing) - 10. * dive;
    // The tail still pushes along the nose when throttle or W powers a vertical dive.
    let down = (r.throttle + c.climb.max(0.)) * dive;
    r.jets = jet_load(wing, along, drive.max(0.).hypot(down), r.velocity.y, vertical, dive);
    let vy = r.velocity.y + (vertical - r.velocity.y).clamp(-12. * dt, 12. * dt);
    if !craft.shrike() && height <= 0.01 && vy <= 0. {
        r.velocity = Vec3::ZERO;
        return;
    }
    r.velocity = drift.with_y(vy);
    if r.velocity.length_squared() < 0.0001 { r.velocity = Vec3::ZERO; }
    let ceiling = floor.max(r.home_y + 90.);
    at.translation += r.velocity * dt;
    at.translation.y = at.translation.y.clamp(floor, ceiling);
    if at.translation.y >= ceiling { r.velocity.y = r.velocity.y.min(0.); }
    if at.translation.y <= floor {
        r.velocity.y = 0.;
        if !craft.shrike() { r.velocity = Vec3::ZERO; }
    }
    let level = Quat::from_rotation_y(delta) * r.level.unwrap_or(at.rotation);
    r.level = Some(level.normalize());
    let clearance = ((at.translation.y - floor) / 10.).clamp(0., 1.);
    let pitch = -r.aim.nose(0.19 - 0.11 * wing, at.translation.y - floor, span) * clearance;
    let roll = -r.aim.roll * (0.18 + 0.27 * wing) * clearance;
    at.rotation = (level * Quat::from_rotation_x(pitch) * Quat::from_rotation_z(roll)).normalize();
}

/// World velocity handed off by the pilot. Each hull can fall independently.
#[derive(Component)]
struct Falling(Vec3);

/// Reloaded uses the same gravitational acceleration as its shells, without engine braking.
fn ballistic(v: &mut Vec3, dt: f32) -> Vec3 {
    let step = (*v - Vec3::Y * (0.5 * flight_aim::GRAVITY * dt)) * dt;
    v.y -= flight_aim::GRAVITY * dt;
    step
}

/// Continue after release, including while another pilot is still boarding a Shrike bridge.
#[allow(clippy::too_many_arguments)]
fn coast(mut commands: Commands, time: Res<Time>, mut pilot: ResMut<Pilot>, mut player: ResMut<Player>, mut squad: ResMut<Squad>,
         mut ships: Query<(Entity, &Station, &mut Transform, &mut Falling, Option<&ships::Ship>), Without<MainCamera>>,
         mut cameras: Query<&mut Transform, With<MainCamera>>, mut bodies: Bodies) {
    let dt = frame_dt(&time);
    if dt <= 0. || ships.is_empty() { return; }
    let Some(a) = world::arena() else { return };
    for (root, s, mut at, mut fall, hull) in &mut ships {
        if s.lost(&a) || at.translation.y < driving::OUT_OF_WORLD {
            commands.entity(root).remove::<Falling>();
            continue;
        }
        if let Some(r) = pilot.ride.as_mut().filter(|r| r.root == root && r.flying) {
            r.velocity = fall.0;
            commands.entity(root).remove::<Falling>();
            continue;
        }
        let (drop, pitch) = hull.map_or((0., 0.), ships::Ship::landing);
        let start = at.translation;
        let step = ballistic(&mut fall.0, dt);
        let mut next = *at;
        next.translation += step.with_y(0.);
        // A wall stops forward travel but the ship can still drop alongside it.
        if blocked(&a, s, *at, next, drop) {
            next.translation = start;
            fall.0 = Vec3::Y * fall.0.y;
        }
        let p = next.translation;
        let floor = a.floor_below_except(p.x, p.z, start.y + drop + 0.5, world::Body::Player, &[s.object])
            .map_or(f32::NEG_INFINITY, |(y, _)| y + s.bottom - drop);
        next.translation.y = (start.y + step.y).max(floor);
        // Keep 5 mm of clearance, including on the next probe. Arena rays
        // ignore the first millimetre and would lose a closer support at rest.
        if let Some(fraction) = sweep(&a, s, *at, next, drop, 0.005) {
            // A wing can rest on a neighbour well above the ground under the gear.
            // Keep checking for support in case it moves. Fitting to the ground here
            // would drop the deck out from under the pilot.
            if log() && step.y < 0. && fall.0.y < -flight_aim::GRAVITY * dt {
                println!("ship: {:?} caught above ground at {:.2}", s.craft, start);
            }
            next.translation = start.lerp(next.translation, fraction);
            fall.0 = Vec3::ZERO;
        } else if next.translation.y <= floor && fall.0.y <= 0. {
            next.rotate_local_x(pitch);
            commands.entity(root).remove::<(Airborne, Falling)>();
            if log() { println!("ship: {:?} touched down without pilot at {:.2}", s.craft, next.translation); }
        }
        if next == *at { continue; }
        let height = player.position.y;
        lift(&a, s.object, &at, &next, std::iter::once(&mut *player).chain(squad.0.iter_mut()), Some(&mut bodies));
        shift(&a, s.object, &at, &next);
        let dy = player.position.y - height;
        if let Some(mut view) = cameras.single_mut().ok().filter(|_| dy != 0.) { camera::carry_deck(&mut player, &mut view, dy); }
        *at = next;
    }
}

/// The ships whose pilot the player has left in his seat (`Hovering`): with his hands off the controls each slows down and hangs in the air, as it
/// does under the player. Whoever is aboard goes with it. It falls once nobody is at the controls any more, and is the player's own again once
/// he is him.
#[allow(clippy::too_many_arguments)]
fn hover(mut commands: Commands, time: Res<Time>, pilot: Res<Pilot>, mut player: ResMut<Player>, mut squad: ResMut<Squad>,
         mut ships: Query<(Entity, &Station, &mut Transform, &mut Hovering, Option<&ships::Ship>), Without<MainCamera>>,
         mut cameras: Query<&mut Transform, With<MainCamera>>, mut engines: Query<&mut Flight>, mut bodies: Bodies) {
    let dt = frame_dt(&time);
    if dt <= 0. || ships.is_empty() { return; }
    let Some(a) = world::arena() else { return };
    for (root, s, mut at, mut held, hull) in &mut ships {
        if s.lost(&a) || pilot.ride.as_ref().is_some_and(|r| r.root == root) {
            commands.entity(root).remove::<Hovering>();
            continue;
        }
        if !ship_seats::manned(root) {
            commands.entity(root).remove::<Hovering>().insert((Airborne, Falling(held.0.velocity)));
            if log() { println!("ship: {:?} has nobody at the controls at {:.2}", s.craft, at.translation); }
            continue;
        }
        let (before, lean) = (*at, hull.map_or((0., 0.), ships::Ship::landing));
        let floor = floor_under(&a, s, &before, lean.0, held.0.home_y);
        let next = flown(&a, s, &mut held.0, &before, lean, floor, |at, r| vtol(at, r, s.craft, default(), dt, floor));
        if let Ok(mut engine) = engines.get_mut(s.frame) { engine.height = (next.translation.y - floor).max(0.); }
        if next == before { continue; }
        let height = player.position.y;
        lift(&a, s.object, &before, &next, std::iter::once(&mut *player).chain(squad.0.iter_mut()), Some(&mut bodies));
        shift(&a, s.object, &before, &next);
        let dy = player.position.y - height;
        if let Some(mut view) = cameras.single_mut().ok().filter(|_| dy != 0.) { camera::carry_deck(&mut player, &mut view, dy); }
        *at = next;
        if next.translation.y <= floor + 0.01 {
            commands.entity(root).remove::<(Airborne, Hovering)>();
            if log() { println!("ship: {:?} stands under its pilot at {:.2}", s.craft, next.translation); }
        }
    }
}

/// How high the root of `s` at `at` is (y) when it stands on the ground under it with its gear folded by `drop`; None over none. The Shrikes keep 3 m over that.
fn ground_under(a: &world::Arena, s: &Station, at: &Transform, drop: f32) -> Option<f32> {
    let p = at.translation;
    let (ground, ..) = a.floor_below_except(p.x, p.z, p.y + drop + 0.5, world::Body::Player, &[s.object])?;
    Some(ground + s.bottom - drop + if s.craft.shrike() { 3.0 } else { 0.0 })
}

/// The lowest that the root of `s` at `at` may go with its gear folded by `drop`: on the ground (`ground_under`), or with none 30 m under `home_y`.
fn floor_under(a: &world::Arena, s: &Station, at: &Transform, drop: f32, home_y: f32) -> f32 {
    ground_under(a, s, at, drop).unwrap_or(home_y - 30.0)
}

/// Where a frame's flight takes the ship `s` from `before`, by `step`, the handling (`vtol`, `steer`), over `floor` (`floor_under`). Its gear's landing lean
/// (drop, pitch) is out of the way of that. A move that meets an obstacle isn't made, and stops it.
fn flown(a: &world::Arena, s: &Station, r: &mut Ride, before: &Transform, (drop, pitch): (f32, f32), floor: f32, step: impl FnOnce(&mut Transform, &mut Ride)) -> Transform {
    let mut next = *before;
    // Remove the landing lean before integrating flight. The flight spring and
    // Classic yaw must never accumulate the hull's ground angle.
    if drop > 0. {
        next.rotation = r.level.unwrap_or_else(|| Quat::from_rotation_y(heading(before)));
    }
    let level = r.level;
    step(&mut next, r);
    if drop > 0. {
        // Settle onto both supports over the last four metres (Reloaded tuning).
        let t = (1. - (next.translation.y - floor) / 4.).clamp(0., 1.);
        next.rotate_local_x(pitch * t * t * (3. - 2. * t));
    }
    if !blocked(a, s, *before, next, drop) { return next; }
    r.level = level;
    r.velocity = Vec3::ZERO;
    *before
}

/// A piloted move is refused if any part of its sweep meets an obstacle.
fn blocked(a: &world::Arena, s: &Station, from: Transform, to: Transform, drop: f32) -> bool {
    sweep(a, s, from, to, drop, 0.).is_some()
}

/// First obstructed fraction of the step across nose, tail, centre and wing tips.
/// Half spans are conservative estimates from the exterior sizes in #974, #982 and #983.
fn sweep(a: &world::Arena, s: &Station, from: Transform, to: Transform, drop: f32, clearance: f32) -> Option<f32> {
    if from == to { return None; }
    let (width, length) = match s.craft {
        Craft::Atlas => (19.0, 26.0),
        Craft::Phoenix => (14.0, 17.0),
        Craft::Dropship => (16.0, 26.0),
        Craft::ShipX => (16.0, 17.0),
    };
    let y = if s.craft.shrike() { 0.0 } else { 3.0 - s.bottom + drop };
    [(0.0, 0.0), (width, 0.0), (-width, 0.0), (0.0, length), (0.0, -length)].into_iter().filter_map(|(x, z)| {
        let p = Vec3::new(x, y, z);
        let start = from.transform_point(p);
        let step = to.transform_point(p) - start;
        let length = step.length();
        if length == 0. || (clearance == 0. && length <= 0.0001) { return None; }
        let hit = a.ray_past_object(start, step / length, length + clearance, s.object)?;
        Some(((hit - clearance) / length).clamp(0., 1.))
    }).reduce(f32::min)
}

/// Move the arena object and its visible root together. Crew ships stand again on landing. The Shrike craft
/// keep a hover gap, including over maps with no ground beneath their starting positions.
#[allow(clippy::too_many_arguments)]
pub(super) fn fly(aim_input: flight_aim::Input, mut commands: Commands, mut pilot: ResMut<Pilot>, (mut player, mut squad): (ResMut<Player>, ResMut<Squad>), time: Res<Time>,
       mut ships: Query<(Entity, &Station, &mut Transform, Has<Airborne>, Option<&ships::Ship>), Without<MainCamera>>,
       mut cameras: Query<&mut Transform, With<MainCamera>>, frames: Query<&GlobalTransform>, mut engines: Query<&mut Flight>,
       keys: Res<ButtonInput<KeyCode>>, mut pad: ResMut<turret_gun::Pad>, pads: Query<&Gamepad>, blocks: driving::Blocks,
       mut hook: Local<Option<Vec<(f32, chopper::Controls)>>>, mut bodies: Bodies) {
    let Some(r) = pilot.ride.as_mut() else { return };
    let Ok((root, s, mut at, airborne, hull)) = ships.get_mut(r.root) else { return };
    let Some(arena) = world::arena() else { return };
    let dt = frame_dt(&time);
    let held = blocks.held();
    let now = player.sim_time;
    let (before, lean) = (*at, hull.map_or((0., 0.), ships::Ship::landing));
    let ground = ground_under(&arena, s, &before, lean.0);
    let floor = ground.unwrap_or(r.home_y - 30.0);
    if r.flying && dt > 0.0 && held == driving::Held::None {
        r.space = chopper::space_climbs(r.space, &keys, true);
        let schedule = hook.get_or_insert_with(|| chopper::parse_fly(&std::env::var("BF_TEST_PILOT").unwrap_or_default()));
        let hook = chopper::fly_hook(schedule, now);
        let next = flown(&arena, s, r, &before, lean, floor, |next, r| if aim_input.settings.classic_flight {
            let c = chopper::controls(&mut pad, now, &keys, &pads, hook, held, r.space);
            if let Some(level) = r.level.take() { next.rotation = level; }
            r.aim = default();
            r.throttle = 0.;
            steer(next, r, s.craft, c, dt, floor);
        } else {
            if !score_board::is_open() {
                r.throttle = throttle_input(r.throttle, aim_input.items.ship_wheel, &keys, dt);
            }
            let input = aim_input.read(&mut pad, &keys, &pads, now, dt, held, hook, true);
            vtol(next, r, s.craft, input, dt, floor);
        });
        if next != before {
            *at = next;
            lift(&arena, s.object, &before, &at, squad.0.iter_mut(), Some(&mut bodies));
            shift(&arena, s.object, &before, &at);
            let up = at.translation.y > floor + 0.01;
            if up && !airborne { commands.entity(root).insert(Airborne); }
            if !up && airborne { commands.entity(root).remove::<Airborne>(); }
            if log() {
                let pitch = (at.rotation * Vec3::NEG_Z).y.clamp(-1., 1.).asin().to_degrees();
                println!("ship: {:?} at {:.2}, yaw {:.2}, speed {:.2}, pitch {pitch:.1}, throttle {:.0}%, across {:.2}, lift demand {:.2}, rear demand {:.2}",
                         s.craft, at.translation, course(&at, r), r.velocity.length(), r.throttle * 100., r.velocity.xz().length(), r.jets.lift, r.jets.main);
            }
        }
    } else { r.space = false; }
    r.read = Some(chopper::Reading { speed: r.velocity.xz().length(), height: ground.map(|y| (at.translation.y - y).max(0.)),
                                     hovers: r.let_go && at.translation.y > floor + 0.01 });
    // A Shrike can already be high above its pad before any input. Never raise dust far below the hull.
    if let Ok(mut engine) = engines.get_mut(s.frame) {
        engine.height = (at.translation.y - floor + if s.craft.shrike() { 3.0 } else { 0.0 }).max(0.0);
    }
    let ship = at.compute_matrix();
    let frame = if root == s.frame { ship } else {
        ship * before.compute_matrix().inverse() * frames.get(s.frame).map_or(before.compute_matrix(), GlobalTransform::compute_matrix)
    };
    let seat = frame.transform_point3(s.craft.seat());
    let yaw = course(&at, r);
    testtools::teleport(&mut player, seat, yaw);
    if blocks.flying() || script::in_cutscene() { return; }
    if let Ok(mut camera) = cameras.single_mut() {
        let forward = Quat::from_rotation_y(yaw) * Vec3::NEG_Z;
        if r.flying {
            let focus = at.translation + Vec3::Y * 5.0;
            // Follow the actual dive while keeping the chase boom short of the vertical pole.
            let down = (at.rotation * Vec3::Z).y.clamp(0., 1.);
            let follow = (down - 0.2).max(0.) * 1.1;
            let orbit = Quat::from_rotation_y(yaw + r.aim.orbit.x)
                * Quat::from_rotation_x(-(r.aim.orbit.y + follow).min(1.1));
            let boom = orbit * Vec3::new(0., 0.36, 1.) * s.craft.distance();
            let dir = boom.normalize();
            let reach = arena.ray_past_object(focus, dir, boom.length(), s.object).map_or(boom.length(), |d| (d - 0.3).max(1.0));
            *camera = Transform::from_translation(focus + dir * reach).looking_at(focus, Vec3::Y);
        } else {
            let eye = seat + Vec3::Y * 1.49;
            *camera = Transform::from_translation(eye).looking_at(eye + forward - Vec3::Y * 0.16, Vec3::Y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The free look with his own eyes ends at his shoulder however long he pushes on, and comes away from it at the first push back (`hold_look`).
    #[test]
    fn a_held_look_ends_at_his_shoulder() {
        for side in [-1., 1.] {
            let mut pilot = Pilot { ride: Some(Ride::new(Entity::PLACEHOLDER, 0.)), ..default() };
            let mut push = |by: f32| {
                pilot.ride.as_mut().unwrap().aim.step(flight_aim::Push::look_test(by), 1. / 15., 0.);
                pilot.hold_look(vehicle_eyes::held);
                pilot.look().x
            };
            let end = (0..40).fold(0., |_, _| push(side * 0.2));
            // (1.75 radians: play_vehicle_eyes.rs `limits`)
            assert!((end + side * 1.75).abs() < 0.001, "{end}");
            assert!((push(side * -0.2) - end - side * 0.2).abs() < 0.001);
        }
    }

    /// One second of free flight preserves lateral drift and integrates the climb through its apex.
    #[test]
    fn release_trajectory() {
        for frames in [15, 60, 120] {
            let mut v = Vec3::new(7., 4., -3.);
            let mut p = Vec3::ZERO;
            for _ in 0..frames { p += ballistic(&mut v, 1. / frames as f32); }
            assert!(p.distance(Vec3::new(7., -0.905, -3.)) < 0.0001);
            assert!(v.distance(Vec3::new(7., -5.81, -3.)) < 0.0001);
        }
    }

    /// A gun by the pilot's seat has the prompt first, one he can take or not, but where the ship falls. What is used, or any other target, keeps it there too.
    #[test]
    fn a_falling_ship_s_seat_goes_before_a_gun() {
        let gun = Prompt::Swap { name: "Confed LZR-23".into(), shots: None };
        let refused = Prompt::Refuse { who: "Tex".into(), name: "pistol".into() };
        for (prompt, target, still, falling) in [
            (None, None, true, true),
            (Some(gun), Some(Vec3::Y), false, true),
            (Some(refused), Some(Vec3::Y), false, true),
            // (the gun he is taking up has no prompt)
            (None, Some(Vec3::Y), false, false),
            (Some(Prompt::Press("to close the ramp.")), Some(Vec3::Y), false, false),
            (Some(Prompt::Activate("panel".into())), Some(Vec3::Y), false, false),
        ] {
            let panel = UsePanel { prompt, target, ..default() };
            assert_eq!((goes_first(&panel, false), goes_first(&panel, true)), (still, falling), "{:?}", panel.prompt);
        }
    }

    /// Someone on the deck goes down with a falling ship and round with a turning one.
    #[test]
    fn the_crew_keep_their_place_on_the_deck() {
        let from = Transform::from_xyz(5., 40., -3.);
        let on = Vec3::new(5., 42., 5.);
        let back = from.compute_affine().inverse();
        let down = Transform::from_xyz(5., 38.2, -3.);
        assert!(ride_along(&back, &down, on).distance(Vec3::NEG_Y * 1.8) < 0.0001);
        let turned = from.with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2));
        assert!((on + ride_along(&back, &turned, on)).distance(Vec3::new(13., 42., -3.)) < 0.0001);
    }

    /// A ship that stood anew after a landing is met where it flies next, not where it stood.
    #[test]
    fn a_second_takeoff_takes_the_collision_along() {
        let deck = [([Vec3::new(-5., 1., -5.), Vec3::new(-5., 1., 5.), Vec3::new(5., 1., 5.)], 2u8)];
        let a = world::Arena::flat(0.);
        let (a, ship) = a.with_piece(&deck, Mat4::IDENTITY);
        let from = Transform::IDENTITY;
        let to = Transform::from_xyz(30., 10., 0.);
        assert!(!a.move_object(ship, to.compute_matrix()), "it lies in the cells");
        shift(&a, ship, &from, &to);
        let deck_at = |x: f32| a.floor_kind(x - 2., 2., 50., world::Mover::Player).and_then(|f| f.2);
        assert_eq!((deck_at(0.), deck_at(30.)), (None, Some(ship)));
    }

    /// A pilot behind either crew ship's chair can board. Feet on another deck cannot.
    #[test]
    fn the_prompt_is_on_the_pilots_deck() {
        for craft in [Craft::Atlas, Craft::Phoenix] {
            let seat = craft.seat();
            assert!(near(seat + Vec3::Z * 1.2, seat));
            assert!(!near(seat - Vec3::Y * 3.0, seat));
            assert!(!near(seat + Vec3::Z * 3.0, seat));
        }
    }

    /// Wheel lines and trackpad pixels feed the same persistent, bounded setting.
    #[test]
    fn wheel_throttle() {
        use bevy::input::mouse::MouseScrollUnit;
        let mut keys = ButtonInput::default();
        let mut scroll = AccumulatedMouseScroll { unit: MouseScrollUnit::Line, delta: Vec2::Y * 5. };
        let quarter = throttle_input(0., itembox::wheel_lines(&scroll), &keys, 1. / 15.);
        assert_eq!(quarter, 0.25);
        scroll.unit = MouseScrollUnit::Pixel;
        scroll.delta.y = 5. * itembox::WHEEL_PIXELS;
        assert_eq!(throttle_input(quarter, itembox::wheel_lines(&scroll), &keys, 1. / 60.), 0.5);
        scroll.delta.y = 0.;
        assert_eq!(throttle_input(quarter, itembox::wheel_lines(&scroll), &keys, 4.), quarter);
        keys.press(KeyCode::ShiftLeft);
        assert_eq!(throttle_input(quarter, itembox::wheel_lines(&scroll), &keys, 4.), 1.);
        keys.release(KeyCode::ShiftLeft);
        keys.press(KeyCode::ControlLeft);
        assert_eq!(throttle_input(quarter, itembox::wheel_lines(&scroll), &keys, 2.), 0.);
        keys.release(KeyCode::ControlLeft);
        scroll.delta.y = -30. * itembox::WHEEL_PIXELS;
        assert_eq!(throttle_input(1., itembox::wheel_lines(&scroll), &keys, 0.1), 0.);
    }

    /// Level cruise holds its setting, a dive gains speed and returning to idle brakes to hover.
    #[test]
    fn persistent_cruise() {
        for craft in [Craft::Atlas, Craft::Phoenix, Craft::Dropship, Craft::ShipX] {
            for fps in [15, 30, 60] {
                let mut r = Ride { released: true, throttle: 0.5, ..Ride::new(Entity::PLACEHOLDER, 0.) };
                let mut at = Transform::from_xyz(0., 40., 0.);
                let dt = 1. / fps as f32;
                for _ in 0..5 * fps { vtol(&mut at, &mut r, craft, default(), dt, 0.); }
                assert!((-r.velocity.z / craft.top_speed() - 0.5).abs() < 0.001);
                assert_eq!(at.translation.y, 40.);
                r.throttle = 1.;
                for _ in 0..5 * fps { vtol(&mut at, &mut r, craft, flight_aim::Push::test(0., 1., 0.), dt, 0.); }
                assert!(-r.velocity.z > craft.top_speed() && at.translation.y < 40.);
                r.throttle = 0.;
                for _ in 0..9 * fps { vtol(&mut at, &mut r, craft, default(), dt, 0.); }
                assert_eq!(r.velocity, Vec3::ZERO);
            }
        }
        assert!(thrust(1., 0., 0., 8.) < thrust(1., 0., 0., 0.));
        assert!(thrust(1., 0., 1., -10.) < 0.001);
    }

    /// Cruise unloads the fans on both sizes of ship. Braking, climbing and pulling
    /// out of a dive call for lift even before velocity has caught up with the pilot.
    #[test]
    fn jet_load_tracks_propulsion() {
        let hover = jet_load(0., 0., 0., 0., 0., 0.);
        let cruise = jet_load(1., 1., 1., 0., 0., 0.);
        let brake = jet_load(1., 1., 0., 0., 0., 0.);
        let climb = jet_load(0., 0., 0., 8., 8., 0.);
        let dive = jet_load(0., 0., 0., -11., -11., 1.);
        let recover = jet_load(0., 0., 0., -11., 0., 0.);
        assert!(dive.lift < 0.02 && dive.lift < cruise.lift && cruise.lift < hover.lift);
        assert!(climb.lift == 1. && brake.lift == 1. && recover.lift == 1.);
        assert!(cruise.main > hover.main && hover.main == climb.main && dive.main == 0.);
        assert!(jet_load(0., 0., 0., -8., -8., 0.).lift < hover.lift);
    }

    /// A ship at altitude can point straight down without reversing its heading at the pole.
    #[test]
    fn vertical_dive_keeps_course() {
        for craft in [Craft::Atlas, Craft::Phoenix, Craft::Dropship, Craft::ShipX] {
            let mut r = Ride { released: true, ..Ride::new(Entity::PLACEHOLDER, 0.) };
            let mut at = Transform::from_xyz(0., 90., 0.).with_rotation(Quat::from_rotation_y(1.2));
            for _ in 0..90 {
                vtol(&mut at, &mut r, craft, flight_aim::Push::dive_test(0.), 1. / 30., 0.);
                assert!((course(&at, &r) - 1.2).abs() < 0.001);
            }
            assert!((at.rotation * Vec3::NEG_Z).y < -0.9999 && r.velocity.y < -9.);
            assert!(r.jets.lift < 0.02 && r.jets.main < 0.01);
            // Restore clearance and hold W at full throttle through the same dive.
            at.translation.y = 90.;
            r.throttle = 1.;
            for _ in 0..30 {
                vtol(&mut at, &mut r, craft, flight_aim::Push::dive_test(1.), 1. / 30., 0.);
            }
            assert!(r.velocity.y < -19. && r.velocity.with_y(0.).length() < 0.01);
            assert!(r.jets.lift < 0.02 && r.jets.main >= 1.);
            r.throttle = 0.;
            for _ in 0..360 {
                vtol(&mut at, &mut r, craft, flight_aim::Push::test(-1., 0., 0.), 1. / 30., 0.);
            }
            assert_eq!(at.translation.y, 0.);
            assert!((at.rotation * Vec3::Y).y > 0.999);
        }
    }

    /// At each capture rate a slide holds heading, cruise banks into a turn, and release settles the ship.
    #[test]
    fn vtol_hover_cruise_and_landing() {
        for craft in [Craft::Atlas, Craft::Phoenix, Craft::Dropship, Craft::ShipX] {
            for fps in [15, 30, 60] {
                let mut r = Ride { released: true, ..Ride::new(Entity::PLACEHOLDER, 0.) };
                let mut at = Transform::IDENTITY;
                let mut fly = |lift, forward, slide, seconds| {
                    let input = flight_aim::Push::test(lift, forward, slide);
                    for _ in 0..seconds * fps { vtol(&mut at, &mut r, craft, input, 1. / fps as f32, 0.); }
                    (at, r.velocity)
                };
                fly(1., 0., 0., 4);
                let (hover, v) = fly(0., 0., 1., 2);
                assert!(v.x > 0.5 * craft.top_speed() && heading(&hover).abs() < 0.001);
                let (cruise, v) = fly(0., 1., 0., 4);
                assert!(-v.z > 0.9 * craft.top_speed() && cruise.translation.y < hover.translation.y);
                let (bank, _) = fly(0., 1., 1., 1);
                assert!(heading(&bank) < -0.1 && (bank.rotation * Vec3::X).y < -0.1);
                let (level, v) = fly(0., 0., 0., 7);
                assert_eq!(v, Vec3::ZERO);
                assert!((level.rotation * Vec3::Y).distance(Vec3::Y) < 0.001);
                assert_eq!(fly(-1., 0., 0., 6).0.translation.y, 0.);
            }
        }
    }

    /// The four ships climb, steer, hover with the controls released and never descend below their limit.
    #[test]
    fn all_four_ships_respond_to_the_pilot() {
        for craft in [Craft::Atlas, Craft::Phoenix, Craft::Dropship, Craft::ShipX] {
            let mut r = Ride { released: true, ..Ride::new(Entity::PLACEHOLDER, 0.) };
            let mut at = Transform::IDENTITY;
            let mut push = |c: chopper::Controls, seconds: usize| {
                for _ in 0..seconds * 30 { steer(&mut at, &mut r, craft, c, 1.0 / 30.0, 0.0); }
                at
            };
            assert!(push(chopper::Controls { climb: 1.0, ..default() }, 1).translation.y > 5.0);
            let moved = push(chopper::Controls { forward: 1.0, turn: 0.5, ..default() }, 1);
            assert!(moved.translation.z < -4.0 && heading(&moved) < -0.1);
            let hover = push(default(), 3);
            assert_eq!(push(default(), 1), hover);
            assert_eq!(push(chopper::Controls { climb: -1.0, ..default() }, 3).translation.y, 0.0);
        }
    }
}
