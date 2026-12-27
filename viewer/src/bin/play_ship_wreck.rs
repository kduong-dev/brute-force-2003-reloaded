//! A ship with rooms brought down (#982): its wreck takes its place. A ship's own module hands that over with the ship, as it is to lie
//! (play_ships.rs `Ready::wreck`); here the ship goes, with everything that is drawn of it, its light on the characters, what it stops and
//! what the game asks about it, and the wreck comes, drawn and solid as the levels' own is. That is all of it: what brings a ship down, the
//! blast that is to hide the change, the fall and what becomes of those aboard are later parts. Until then the test hook does it.
//!
//! Test hook: `BF_TEST_SHIP_WRECK=<s>` (`Falls`).

use bf_viewer::level_scene::{spawn_object_parts, ObjectPart};

use super::ships::park_as;
use super::*;

/// BF_TEST_SHIP_WRECK=<s>: `s` seconds after the map has started the parked Phoenix is brought down where it is, and its wreck lies there
/// instead, for pictures. The troop ship has no wreck, and stays.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub(super) struct Falls(f32);

impl Falls {
    /// The hook from the environment; None when it isn't set or doesn't read (said).
    fn from_env() -> Option<Falls> {
        let v = std::env::var("BF_TEST_SHIP_WRECK").ok()?;
        let falls = v.trim().parse::<f32>().ok().filter(|s| *s >= 0.0).map(Falls);
        if falls.is_none() {
            eprintln!("BF_TEST_SHIP_WRECK={v:?}: wants <s>: the ship stays");
        }
        falls
    }
}

/// A ship's wreck, as its own module hands it over with the ship.
pub(super) struct Wreck {
    /// where it is to lie
    pub(super) at: Transform,
    /// what is drawn of it, and what it stops, with the world materials, both in its own frame
    pub(super) parts: Vec<ObjectPart>,
    pub(super) solid: Vec<([Vec3; 3], u8)>,
}

/// The wreck that is to take a ship's place, on the ship's entity.
#[derive(Component)]
pub(super) struct Becomes {
    /// the ship's name, and its number in the arena
    pub(super) name: &'static str,
    pub(super) object: u32,
    pub(super) wreck: Wreck,
}

/// The change, with its hook. Added with the ships alone (play_ships.rs `plugin`).
pub(super) fn plugin(app: &mut App) {
    if let Some(falls) = Falls::from_env() {
        app.insert_resource(falls).add_systems(Update, bring_down.after(update_player).run_if(in_state(AppState::Playing)));
    }
}

/// Brings down each ship that has a wreck when its time has come: the ship goes, and the wreck is there.
fn bring_down(mut commands: Commands, falls: Res<Falls>, time: Res<Time>, ships: Query<(Entity, &Becomes)>, mut stood: Local<HashMap<Entity, f32>>, mut map: ResMut<MapLevel>) {
    // (how long each has stood there; a map played again has another)
    stood.retain(|ship, _| ships.contains(*ship));
    for (ship, Becomes { name, object, wreck }) in &ships {
        let stood = stood.entry(ship).or_default();
        *stood += time.delta_secs();
        if *stood < falls.0 {
            continue;
        }
        commands.entity(ship).despawn();
        park_as(name, None);
        if let Some(level) = &mut map.0 {
            level.lamps.retain(|l| l.name != bf_viewer::bf::hash::h(name));
        }
        if let Some(arena) = world::arena() {
            arena.take_out(*object);
        }
        world::Arena::place(&wreck.solid, wreck.at.compute_matrix(), GROUND);
        let root = commands.spawn((wreck.at, Visibility::default(), Name::new(format!("the wreck of the {name}")))).id();
        spawn_object_parts(&mut commands, &wreck.parts, root, |p| p.material.clone());
        println!("{name}: brought down after {stood:.2} s: its wreck lies at {:.2}", wreck.at.translation);
    }
}
