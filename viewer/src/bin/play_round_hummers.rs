//! Squad deathmatch rounds (#800): the map's hummers at a new round.
//!
//! **What the real game does: nothing.** The game's squad deathmatch has no drivable hummer: the level's `fv_hummer` (sdm_e10,
//! sdm_m03) is a breakable object like a barrel, and the restart (FUN_00088980 -> FUN_00088cf0) takes away only what its sweep names
//! (play_match.rs `restart_world`): a broken hummer stays broken, as every other breakable does. Reloaded's hummer is driven, wrecked
//! and burns (play_vehicles.rs, play_driving.rs, play_vehicle_wreck.rs), so **the product owner's call** (#800): at each new round it
//! goes back to where it was placed, repaired.
//!
//! `reset` does it at the restart, after the sweep, on the world: the ride ends with nobody put out (`vehicles::end_ride`: the round's
//! characters are made afresh), and for each of the map's hummers (`Usables::vehicles`):
//!  - its wreck, if it was swapped for one, taken away with its collision and its fire (`vehicle_wreck::round_reset`), and its own
//!    model drawn again as the level drew it (`put_back`: a level's hummer only);
//!  - its collision put back in the arena at its placement, standing (`Arena::put_back`, `Arena::mend`), made movable again from
//!    there if it was (`Arena::movable`);
//!  - its model's root put there, its scenery record whole with its full hit points (`Scenery::mend`), its car, if it has been driven,
//!    taken up there still, its wheels at rest (`Driving::put_back`: what it carried goes back with it at the next `drive`);
//!  - its damage cues over (`vehicle_damage::round_reset`) and its flood forgotten (`vehicle_liquid::round_reset`).

use std::collections::HashMap;

use bevy::ecs::system::RunSystemOnce;
use bf_viewer::level_scene::{indoor_lit, indoor_material, object_parts, spawn_object_parts, Lamps, LevelLamps, LevelMaterial, LevelObject, Placed};

use super::driving::{self, Driving, Roots};
use super::scenery::Scenery;
use super::usables::Usables;
use super::vehicles::{self, VehicleControl};
use super::*;

/// A hummer `reset` puts back: its arena object (its place in `Level::objects`, or past them for one the map editor put down), its
/// placement's name and where it was placed (`Vehicle::rest`).
type Hummer = (usize, u32, Mat4);

/// The map's hummers back where they were placed, repaired, at a squad deathmatch's new round (see the module notes). Called from
/// play_match.rs `restart_world` after the sweep. Nothing on a map with no hummer.
pub(super) fn reset(world: &mut World) {
    let Some(usables) = world.get_resource::<Usables>() else { return };
    let hummers: Vec<Hummer> = usables.vehicles().map(|v| (v.object, v.name, v.rest)).collect();
    if hummers.is_empty() {
        return;
    }
    vehicles::end_ride(&mut world.resource_mut::<VehicleControl>());
    let again = super::vehicle_wreck::round_reset(world);
    super::vehicle_damage::round_reset(world);
    super::vehicle_liquid::round_reset(world);
    if let Err(e) = world.run_system_once_with(put_back, (hummers, again)) {
        warn!("the round's hummers weren't put back: {e}");
    }
}

/// `reset`'s work on each hummer (`hummers`), as a system run once: its collision, its model (drawn again if the wreck's swap took it
/// away: `again`, by arena object), its scenery record and its car, all at its placement (see the module notes), each said in a line
/// of the match's log.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn put_back(In((hummers, again)): In<(Vec<Hummer>, Vec<u32>)>, mut commands: Commands, mut scenery: ResMut<Scenery>, mut driving: ResMut<Driving>,
            mut game: ResMut<GameData>, map: Res<MapLevel>, lamps: Option<Res<LevelLamps>>, roots: Roots, mut transforms: Query<&mut Transform>,
            (mut meshes, mut materials, mut images): (ResMut<Assets<Mesh>>, ResMut<Assets<LevelMaterial>>, ResMut<Assets<Image>>)) {
    let Some(arena) = world::arena() else { return };
    let lamps = lamps.map(|l| Lamps { lamps: l.0.clone(), ..default() });
    let (mut cache, mut indoor) = (HashMap::new(), HashMap::new());
    for (object, name, rest) in hummers {
        let o = object as u32;
        let was_movable = arena.moving_place(o).is_some();
        arena.put_back(o);
        let b = arena.breakable(object);
        if let Some(b) = b {
            arena.mend(b);
        }
        if was_movable {
            let _ = arena.movable(o, rest);
        }
        // (its own model again where the swap took it away: a level's hummer, drawn as the level drew it)
        let drawn = match (again.contains(&o), map.0.as_ref().and_then(|l| l.objects.get(object)), lamps.as_ref()) {
            (true, Some(p), Some(lamps)) => p.archetype.or_else(|| game.0.object_meshes.get(&p.kind).copied()).map(|arch| {
                let root = commands.spawn((Transform::from_matrix(rest), Visibility::default(), Name::new(format!("h_{:08x}", p.kind)),
                                           Placed { tag: p.tag, kind: p.kind, name: p.name }, LevelObject(o))).id();
                let parts = object_parts(&mut game.0, arch, &mut meshes, &mut materials, &mut images, lamps, &mut cache);
                spawn_object_parts(&mut commands, &parts, root, |part| {
                    if indoor_lit(p.light_usage, part.indoor) { indoor_material(&mut materials, &mut indoor, &part.material) } else { part.material.clone() }
                });
                root
            }),
            _ => None,
        };
        if again.contains(&o) && drawn.is_none() {
            println!("{}: its model can't be drawn again (not a level's hummer, or the level's lights are missing): only its collision is back",
                     vehicles::name_of(name));
        }
        if let Some(mut t) = driving::root_of(&roots, o).and_then(|e| transforms.get_mut(e).ok()) {
            *t = Transform::from_matrix(rest);
        }
        if let Some(b) = b {
            scenery.mend(&game.0, b, Transform::from_matrix(rest), drawn);
        }
        driving.put_back(o, rest);
        println!("match: {} (object {object}) is put back where it was placed, at {:.2}, repaired{}", vehicles::name_of(name),
                 rest.w_axis.truncate(), if drawn.is_some() { ": its wreck taken away and its model drawn again" } else { "" });
    }
}
