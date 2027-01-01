//! The ships that the map editor places (#1016): the Atlas (#983) and the Phoenix (#982), beside the hummer in the object tool's list. How one
//! is made ready is play_ship_kit.rs's, and how it stands, is lit and is met play_ships.rs's; here is what the editor's tools and the map files
//! do with one. The game has nothing like it: all of this is Reloaded's own (viewer/docs/editor.md).
//!
//!  - **To the tools a ship is an object** (`testtools::Kind::Ship`): the object tool lists it and says where one goes, and the selection, the
//!    undo, the clipboard and a map file (play_editor_maps.rs) take it as they take any other. What they leave to this module is its
//!    making (`Orders`, `Asks`), as that takes other levels' archives and more than a model, and its see-through copy (`ghost`).
//!  - **Made ready once a map and kind** (`receive`, `outfit`): a kit is begun on a thread of its own as soon as the tool's pick is a ship or
//!    one is asked for, and the editor goes on meanwhile; what was asked for waits (`Dock`). A run that repeats itself, a capture, waits for the
//!    thread, so that no frame of it depends on the disk.
//!  - **What is in a ship comes after it** (`Dock::of`, `berth`): a character or an object is put on the floor under its place as it's
//!    made, so of what a map file has, those near one of its ships are asked for once that stands. One saved in a ship's hold would be on the
//!    ground under it, and be saved there. A ship that wasn't on the terrain waits in turn for the file's scenery, which may be what
//!    it stands on.
//!
//! Test hooks: the object tool's (BF_TEST_PLACER, BF_TEST_PLACE), which name one "phoenix" or "atlas"; with BF_TOOLS_LOG each ship placed is a line of
//! the log.

use bf_viewer::level_scene::LevelMaterial;

use super::editor::{no_number, PlacedId, Placements, Thing};
use super::editor_indoor::LightUse;
use super::editor_select::{Asks, Remake, Selection};
use super::ship_kit::{Dress, Kit, Model, Stage, Stock};
use super::ships::{on_the_terrain, settle, Lying, ShipsUpdate, Yard, FAULT_TIME};
use super::testtools::{active, Kind, GHOST_ALPHA, GHOST_GLOW, MESSAGE_TIME};
use super::*;

/// A ship to be put on the map: where the ground under its middle is, and how it is turned (rad).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Order {
    pub(super) model: Model,
    pub(super) at: Vec3,
    pub(super) yaw: f32,
    /// the number that the selection or a map file gave it; None for one that the tool places, which takes the next as it's made
    pub(super) id: Option<u32>,
}

/// What the object tool has for this module each frame, and what it hears back.
#[derive(Resource, Default)]
pub(super) struct Orders {
    /// the ships it places: a click's, a hook's
    pub(super) place: Vec<Order>,
    /// the ship that its open menu has picked, if it has one: where a click would put it (None: nowhere), and how it is turned
    pub(super) pick: Option<(Model, Option<Vec3>, f32)>,
    /// what there is to say of that place, for the tool's panel: the last frame's
    pub(super) note: String,
}

/// Ships that are asked for and don't stand yet: those of one frame, on an entity of their own that goes with the map.
#[derive(Component, Debug, Default)]
struct Dock {
    asked: Vec<Order>,
    /// what a map file has in or by its ships, to be asked of its tools once they stand
    held: Vec<Remake>,
    /// the scenery that was asked for with them, by its numbers
    scenery: Vec<u32>,
}

/// The ship that placed thing `thing` is, if it is one.
pub(super) fn ship_of(thing: &Thing) -> Option<Model> {
    if let Thing::Object { kind: Kind::Ship(model), .. } = thing { Some(*model) } else { None }
}

impl Dock {
    /// The ships of a frame: those the tool places (`place`), and those among what the selection and a map file ask the tools for (`asks`).
    /// Of the rest of that, what lies or stands within a ship's length of one of them is held back; scenery and lights aren't, as they
    /// go where they are put, whatever is there.
    fn of(place: Vec<Order>, asks: &mut Vec<Remake>) -> Dock {
        let mut dock = Dock { asked: place, ..default() };
        let ships: Vec<Order> = asks.iter().filter_map(|r| Some(Order { model: ship_of(&r.thing)?, at: r.at, yaw: r.yaw, id: Some(r.id) })).collect();
        if ships.is_empty() {
            return dock;
        }
        let by_a_ship = |r: &Remake| ships.iter().any(|s| s.at.xz().distance(r.at.xz()) < s.model.long());
        for r in std::mem::take(asks) {
            match &r.thing {
                Thing::Scenery { .. } => {
                    dock.scenery.push(r.id);
                    asks.push(r);
                }
                t if ship_of(t).is_some() => {}
                Thing::Light(_) => asks.push(r),
                _ if by_a_ship(&r) => dock.held.push(r),
                _ => asks.push(r),
            }
        }
        dock.asked.extend(ships);
        dock
    }
}

/// The editor's ships, in the ships' schedule before those that stand are looked after.
pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Orders>()
        .add_systems(ShipsUpdate, (receive, outfit.run_if(any_with_component::<Kit>), berth.run_if(any_with_component::<Dock>), ghost).chain()
            .before(settle).run_if(active));
}

/// Takes the ships that were asked for this frame, and begins the kit of each kind that has none on this map yet, the menu's pick's too.
fn receive(mut commands: Commands, mut orders: ResMut<Orders>, mut asks: ResMut<Asks>, kits: Query<&Kit>, game: Res<GameData>, falls: Option<Res<ship_wreck::Falls>>) {
    if orders.place.is_empty() && orders.pick.is_none() && !asks.remake.iter().any(|r| ship_of(&r.thing).is_some()) {
        return;
    }
    let dock = Dock::of(std::mem::take(&mut orders.place), &mut asks.remake);
    let mut begun: Vec<Model> = kits.iter().map(|k| k.model).collect();
    for model in dock.asked.iter().map(|o| o.model).chain(orders.pick.map(|p| p.0)) {
        if !begun.contains(&model) {
            begun.push(model);
            commands.spawn(Kit::begin(model, &game.0, falls.is_some()));
        }
    }
    if !dock.asked.is_empty() {
        commands.spawn(dock);
    }
}

/// Hands what a kit's thread has built to the game.
fn outfit(mut yard: Yard, mut kits: Query<(Entity, &mut Kit)>) {
    for (on, mut kit) in &mut kits {
        if let Some(built) = kit.built(determinism::on()) {
            yard.unpack(on, &mut kit, built);
        }
    }
}

/// Puts the ships that wait on the map once their kit is ready: those on the terrain first, one on anything else when the scenery that came with it is
/// there. Then what waited for them is asked of its tools. A click where there is no ground under any of a ship's legs puts none there; one
/// that was saved so, or that an undo brings back, is put there again.
#[allow(clippy::too_many_arguments)]
fn berth(mut yard: Yard, mut docks: Query<(Entity, &mut Dock)>, kits: Query<&Kit>, menu: Res<testscenery::Menu>, mut placements: ResMut<Placements>,
         mut asks: ResMut<Asks>, mut selection: ResMut<Selection>, mut status: ResMut<UsePanel>) {
    let log = std::env::var("BF_TOOLS_LOG").is_ok();
    for (on, mut dock) in &mut docks {
        let Dock { asked, held, scenery } = &mut *dock;
        scenery.retain(|id| menu.owes(*id) || asks.remake.iter().any(|r| r.id == *id));
        let arena = world::arena();
        let (sure, others): (Vec<Order>, Vec<Order>) = std::mem::take(asked).into_iter().partition(|o| on_the_terrain(arena.as_deref(), o.at));
        // (let go of: the arena is changed in place only while nothing else holds it)
        drop(arena);
        let sure = sure.into_iter().map(|o| (o, true)).chain(others.into_iter().map(|o| (o, scenery.is_empty())));
        for (order, sure) in sure {
            let Order { model, at, yaw, id } = order;
            let mut say = |what: String, time: f32| if id.is_none() { status.message = Some((what, time)) };
            let stock = match kits.iter().find(|k| k.model == model).map(|k| &k.stage) {
                Some(Stage::Ready(stock)) if sure => stock,
                Some(Stage::Lost(why)) => {
                    say(format!("Can't place the {}: {why}", model.name()), FAULT_TIME);
                    asks.unmade.extend(id.map(|id| (id, why.clone())));
                    continue;
                }
                _ => {
                    say(format!("The {} is being made ready", model.name()), MESSAGE_TIME);
                    asked.push(order);
                    continue;
                }
            };
            let stand = stock.body.over(world::arena().as_deref(), at, yaw, &[]);
            if id.is_none() && stand.nowhere {
                say(format!("Can't place the {} there: no ground under it", model.name()), MESSAGE_TIME);
                continue;
            }
            let Some(number) = id.or_else(|| placements.reserve()) else {
                say(no_number("place", model.title()), MESSAGE_TIME);
                continue;
            };
            let root = yard.launch(model, stock, &stand, Lying::Root(Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw))));
            yard.commands.entity(root).insert(PlacedId(number));
            placements.add_as(number, listed(model), at, yaw, false, Some(root));
            match stand.said() {
                Some(faults) => say(format!("Placed {}: {faults}", model.title()), FAULT_TIME),
                None => say(format!("Placed {}", model.title()), MESSAGE_TIME),
            }
            if log {
                println!("t {:.2}: placed {} as {number} at {at:.2} turned {:.0} deg{}", yard.player.sim_time, model.title(), yaw.to_degrees(),
                         if id.is_none() { "" } else { " (made again)" });
            }
        }
        if asked.is_empty() {
            if !held.is_empty() {
                // (the selection waits for them from now: a slow disk may take longer over a ship than it waits, play_editor_select.rs MAKE_WAIT)
                selection.loading(held.iter().map(|r| r.id), editor_freeze::hooks_clock(&yard.player));
                asks.remake.append(held);
            }
            yard.commands.entity(on).despawn();
        }
    }
}

/// A placed `model` as the editor lists it.
pub(super) fn listed(model: Model) -> Thing {
    Thing::Object { label: model.title().into(), kind: Kind::Ship(model), team: None, light: LightUse::Level }
}

/// The see-through copy of the ship that the object tool's menu has picked: its outside, where a click would put it, and as it would stand there.
#[derive(Component)]
struct Ghost {
    model: Model,
    ramp: Vec<Entity>,
    /// how far its ramp is drawn let down (rad)
    down: f32,
}

/// How far (rad) a see-through copy's ramp turns before it's put there: its foot goes 5 cm. Reloaded's own.
const RAMP_STEP: f32 = 0.007;

/// Shows the see-through copy where the pointer has it, and tells the tool what is wrong with the place.
fn ghost(mut commands: Commands, mut orders: ResMut<Orders>, kits: Query<&Kit>, mut ghosts: Query<(Entity, &mut Ghost, &mut Transform, &mut Visibility)>,
         mut looks: ResMut<Assets<StandardMaterial>>, materials: Res<Assets<LevelMaterial>>) {
    if orders.pick.is_none() && ghosts.is_empty() {
        return;
    }
    let pick = orders.pick.take();
    let mut shown = false;
    for (on, mut ghost, mut at, mut visible) in &mut ghosts {
        let Some((_, place, yaw)) = pick.filter(|p| p.0 == ghost.model) else {
            commands.entity(on).despawn();
            continue;
        };
        shown = true;
        let Some(stock) = stock(&kits, ghost.model) else { continue };
        let stand = place.map(|p| stock.body.over(world::arena().as_deref(), p, yaw, &[]));
        orders.note = stand.as_ref().and_then(|s| s.faults.first().cloned()).unwrap_or_default();
        *visible = if stand.as_ref().is_some_and(|s| !s.nowhere) { Visibility::Inherited } else { Visibility::Hidden };
        let Some(stand) = stand else { continue };
        *at = stand.at;
        if (stand.down - ghost.down).abs() > RAMP_STEP {
            ghost.down = stand.down;
            for (&part, at) in ghost.ramp.iter().zip(stock.body.ramp.poses(stand.down)) {
                commands.entity(part).insert(at);
            }
        }
    }
    let Some((model, ..)) = pick.filter(|_| !shown) else { return };
    orders.note = match kits.iter().find(|k| k.model == model).map(|k| &k.stage) {
        Some(Stage::Ready(stock)) => {
            likeness(&mut commands, model, stock, &mut looks, &materials);
            String::new()
        }
        Some(Stage::Lost(why)) => format!("it can't be made: {why}"),
        _ => "it is being made ready".into(),
    };
}

/// Makes the see-through copy, for the next frame to put in its place and show: what is seen of the ship from outside, each part in its own look as
/// the tools' other copies have theirs (`testtools::ghost_material`; the levels' pictures have a full alpha already, `level_scene::material`).
fn likeness(commands: &mut Commands, model: Model, stock: &Stock, looks: &mut Assets<StandardMaterial>, materials: &Assets<LevelMaterial>) {
    let mut see_through = |dress: &Dress| {
        let base = match dress {
            Dress::Shared(look) => materials.get(look).map(|m| m.base.clone()).unwrap_or_default(),
            Dress::Room(_, base) => base.clone(),
        };
        let base_color = base.base_color.with_alpha(GHOST_ALPHA);
        MeshMaterial3d(looks.add(StandardMaterial { base_color, alpha_mode: AlphaMode::Blend, emissive: GHOST_GLOW, emissive_texture: None, ..base }))
    };
    let root = commands.spawn((Transform::default(), Visibility::Hidden, Name::new(format!("ghost {}", model.name())))).id();
    let still = stock.parts.iter().map(|part| (part, Transform::IDENTITY));
    for ((mesh, dress), at) in still.chain(stock.pieces.iter().flat_map(|piece| piece.parts.iter().map(|part| (part, piece.at)))) {
        if matches!(dress, Dress::Shared(_)) {
            commands.spawn((Mesh3d(mesh.clone()), see_through(dress), at, NotShadowCaster, ChildOf(root)));
        }
    }
    let ramp = stock.ramp.iter().map(|(mesh, dress)| commands.spawn((Mesh3d(mesh.clone()), see_through(dress), Transform::default(), NotShadowCaster, ChildOf(root))).id()).collect();
    commands.entity(root).insert(Ghost { model, ramp, down: f32::MIN });
}

/// The kit of `model` that is ready.
fn stock<'a>(kits: &'a Query<&Kit>, model: Model) -> Option<&'a Stock> {
    kits.iter().find(|k| k.model == model).and_then(Kit::ready)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a frame asks for that has ships in it: those go to the dock, each as it was asked for, with what the tool places. A character and a
    /// thing in one of them or by it wait there; one farther off, and the scenery and the lights wherever they are, stay with their tools in
    /// their order. Without a ship nothing is taken out.
    #[test]
    fn what_is_in_a_ship_waits_for_it() {
        let crate_of = |label: &str| Thing::Object { label: label.into(), kind: Kind::Breakable(7), team: None, light: LightUse::Level };
        let npc = Thing::Npc { id: 1, kind: 2, team: 0, fight: false, follow: false, frozen: false, placement: None, weapon: None };
        let piece = Thing::Scenery { zone: "e34".into(), kind: 3, archetype: 4, light: LightUse::Level, door: default(), lift: None };
        let lamp = Thing::Light(super::editor_lights::Lamp { colour: [1.0; 3], intensity: 1.0, range: 8.0 });
        let asked = |id: u32, thing: &Thing, x: f32, y: f32| Remake { id, thing: thing.clone(), at: Vec3::new(x, y, 0.0), yaw: id as f32, air: false, same: true };
        let (by, off) = (Model::Phoenix.long() - 1.0, Model::Phoenix.long() + 1.0);
        let others = [asked(1, &npc, 0.5, 5.0), asked(2, &piece, 2.0, 0.0), asked(4, &crate_of("by"), by, 0.0), asked(5, &crate_of("off"), off, 0.0), asked(6, &lamp, 1.0, 6.0)];
        let mut asks = others.to_vec();
        asks.insert(2, asked(3, &listed(Model::Phoenix), 0.0, 0.0));
        let clicked = Order { model: Model::Atlas, at: Vec3::X * 500.0, yaw: 0.0, id: None };
        let numbers = |of: &[Remake]| of.iter().map(|r| r.id).collect::<Vec<_>>();

        let dock = Dock::of(vec![clicked], &mut asks);
        assert_eq!(dock.asked, [clicked, Order { model: Model::Phoenix, at: Vec3::ZERO, yaw: 3.0, id: Some(3) }]);
        assert_eq!((numbers(&dock.held), numbers(&asks), dock.scenery), (vec![1, 4], vec![2, 5, 6], vec![2]));

        // (a ship that the tool places has nothing of a map file in it yet)
        let mut asks = others.to_vec();
        let dock = Dock::of(vec![clicked], &mut asks);
        assert_eq!((dock.asked.len(), dock.held.len(), numbers(&asks)), (1, 0, vec![1, 2, 4, 5, 6]));
    }
}
