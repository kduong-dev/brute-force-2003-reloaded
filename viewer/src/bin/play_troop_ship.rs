//! The troop ship with rooms inside, parked on a map's ground by the test hook `BF_TROOP_SHIP` (#983, its
//! first part): what the library builds from the player's own files (`bf_viewer::troop_ship`: the hull, the
//! rooms, the open door, the furniture, the collision) made ready for play_ships.rs, which lights and draws it, makes it solid and
//! answers what the game asks about it. Without the hook nothing here is added to the game: no system, no resource, and every map is as
//! it was, the parked ships of e10 and sdm_e10 among them. The ship doesn't fly, its door and ramp don't move, nobody sits in its
//! seats and the AI knows no way through it (the parts of #983 that come later).
//! viewer/docs/maps/troop-ship.md has the whole of it.
//!
//!  - **Where it stands** (`park`): over the hook's place, on its feet, leaning with the ground under them,
//!    its ramp let down to the ground (`ship_rooms::stand`, `troop_ship::ramp_turn`).
//!  - **How it is drawn**: outside, the game's hull and ramp by the map's own lights. Inside, by the ship's lamps
//!    alone: the hold, the main deck and the upper deck are lit each by itself. The rooms' walls have the pictures of the hold's
//!    walls and of the hull's trim, from the player's files.
//!  - **The furniture** (`troop_ship::props`) is read on a thread of its own from other levels' archives.
//!
//! Test hooks: `BF_TROOP_SHIP=<x>,<z>[,<yaw>]` parks it (`TroopShip`); `BF_TEST_SHIP_WALK` walks the player through it (play_ships.rs).

use std::time::Instant;

use bf_viewer::ship_rooms::furniture::{kinds, Stock};
use bf_viewer::ship_rooms::stand;
use bf_viewer::troop_ship::props::{furnish, lamps, props};
use bf_viewer::troop_ship::rooms::{Finish, Room};
use bf_viewer::troop_ship::{ramp_turn, ramp_walls, Files, SHIP_LEVEL, TRIM_MATERIAL, WALL_MATERIAL};

use super::ships::{count, faces, ground, mesh, park_as, Berth, Indoor, Looks, Parking, Picture, Ready, Yard, DARK, HAZARD};
use super::*;

/// The rooms' light besides their lamps: a fit to the design's pictures, with the lamps' strengths (`troop_ship::props::lamps`), as bright
/// and as blue as theirs is from all round. At its share the lamps add 0.15 of a character's texture in the gunner's room to 0.45 in the
/// crew room, about what the levels' own lamps do; that is Reloaded's own.
const INDOOR: Indoor = Indoor { ambient: [0.8, 0.95, 1.2], key: [0.1, 0.1, 0.13], characters: 0.12 };
/// How bright the floors' picture is against the walls', which is the same one (`Finish::Plate`). The design's.
const PLATE: LinearRgba = LinearRgba::rgb(0.8, 0.8, 0.8);
/// The windscreen's middle plate: a pale blue glass seen through from both sides (linear, its opacity last).
/// The design's.
const GLASS: LinearRgba = LinearRgba::new(0.1, 0.3, 0.5, 0.3);
/// Its name in the log.
const NAME: &str = "troop ship";

/// BF_TROOP_SHIP=<x>,<z>[,<yaw>]: a troop ship parked on the map's ground with its middle, between its
/// landing legs, at (x, z), turned `yaw` degrees counterclockwise seen from above; at 0, or without one, its
/// nose and its ramp point toward -z, the ramp's foot 13 m in front of its middle. It is 54 m long and 37 m across
/// the wings, and it stands on its legs within 8 m either side of the middle, 4 m behind it and 18 m in front: the
/// hook's user picks a place where that is level and empty, or a tree of the map's grows through its rooms.
#[derive(Resource, Clone, Copy, Debug)]
pub(super) struct TroopShip(Berth);

/// Parks the ship as a map starts, with its hook; whether that is set.
pub(super) fn plugin(app: &mut App) -> bool {
    let Some(berth) = Berth::from_env("BF_TROOP_SHIP") else { return false };
    app.insert_resource(TroopShip(berth)).add_systems(OnEnter(AppState::Playing), park.after(setup).in_set(Parking));
    true
}

/// What a finish of the rooms' is drawn with.
fn picture(finish: Finish) -> Picture {
    match finish {
        Finish::Wall => Picture::Game(WALL_MATERIAL, None),
        Finish::Plate => Picture::Game(WALL_MATERIAL, Some(PLATE)),
        Finish::Trim => Picture::Game(TRIM_MATERIAL, None),
        Finish::Dark => Picture::Plain(DARK),
        Finish::Hazard => Picture::Plain(HAZARD),
    }
}

/// Parks the ship as the map starts, once the map is up (`setup`): reads it and its furniture from the player's files,
/// stands it on the ground and puts it on the map (`Yard::place`).
pub(super) fn park(mut yard: Yard, berth: Res<TroopShip>) {
    park_as(NAME, None);
    let (began, berth) = (Instant::now(), berth.0);
    let (mut game, base) = (yard.game.0.scenery_base(), yard.game.0.scenery_base());
    // (its furniture comes from four other archives, on threads of their own meanwhile)
    let stock = std::thread::spawn(move || Stock::read(&base, &data_dir(), kinds(&props()), &[]));
    let read = game.load_scenery(&data_dir(), SHIP_LEVEL).map_err(|e| e.to_string()).and_then(|_| Files::read(&game));
    let read_ms = began.elapsed().as_secs_f32() * 1000.0;
    let (files, ship) = match read.and_then(|f| f.build().map(|s| (f, s))) {
        Ok(built) => built,
        Err(e) => return eprintln!("{NAME}: not parked: {e}"),
    };
    let (feet, lamps) = (files.feet(), lamps());
    let at = yard.raised(stand(berth.at, berth.yaw, &feet, bf_viewer::troop_ship::GROUND, ground));
    let down = ramp_turn(|turn| at.transform_point(files.ramp_foot(turn)), |p| ground(p.xz()));
    // what is drawn
    let lights = yard.lights(&[Room::Hold, Room::Main, Room::Upper], &lamps, INDOOR, &at);
    let inside = lights.1.values().map(|l| l.lamps.clone()).collect();
    let (mut looks, meshes) = (Looks::new(game, &mut yard.materials, &mut yard.images, lights), &mut yard.meshes);
    let mut parts = looks.sheets(meshes, &ship.hull, None, Transform::IDENTITY, |_| ());
    parts.extend(looks.sheets(meshes, &files.ramp_sheets(), None, files.ramp_at(down), |_| ()));
    parts.extend(looks.sheets(meshes, &ship.hold, Some(Room::Hold), Transform::IDENTITY, |_| ()));
    parts.extend(looks.sheets(meshes, &ship.lining, Some(Room::Upper), Transform::IDENTITY, |_| ()));
    let (outside_and_hold, rooms) = (parts.len(), faces(&ship.faces));
    for (&((room, finish), both), tris) in &rooms {
        let look = looks.finish(picture(finish), Some(room), both);
        parts.push(looks.part(meshes, mesh(tris), look, Transform::IDENTITY, 0));
    }
    parts.push(looks.glass(meshes, &ship.pane, GLASS));
    let rooms_too = parts.len();
    // the furniture, in the light of the room it stands in
    let waited = Instant::now();
    let stock = stock.join().map_err(|_| eprintln!("{NAME}: its furniture's reader panicked: it goes without")).ok();
    let waited_ms = waited.elapsed().as_secs_f32() * 1000.0;
    let (mut furniture, mut screens) = (Default::default(), vec![]);
    if let Some(stock) = stock {
        for (name, why) in stock.missing() {
            eprintln!("{NAME}: goes without its {name}: {why}");
        }
        furniture = furnish(&stock, &ship);
        println!("{NAME}: {} of {} props put down; read {}, {waited_ms:.0} ms of it waited for", furniture.count, props().len(), stock.props.summary());
        let more;
        looks.read_from(stock.props.materials);
        (more, screens) = looks.furniture(meshes, &mut yard.liquids, &furniture);
        parts.extend(more);
    }
    // what it stops, and what the AI has to know of it
    let ramp = files.ramp_solid(down);
    let solid = [&ship.solid[..], &ramp, &furniture.solid].concat();
    let blocker = [&ship.blocker[..], &ramp_walls(&ramp), &furniture.blocker].concat();
    let all = parts.len() + screens.len();
    let arena = yard.place(Ready { name: NAME, at, yaw: berth.yaw, parts, screens, pieces: vec![], jets: None, wreck: None, rooms: inside, lifted: None, solid: &solid, blocker: &blocker, ramp: ship.ramp(&ramp, at), down,
                                   lamps: &lamps, indoor: INDOOR, feet: &feet });
    let of_furniture = furniture.shapes.parts.iter().map(|p| p.indices.len() / 3).sum::<usize>();
    println!("{NAME}: {all} parts ({outside_and_hold} the hull, the ramp and the hold, {} the furniture), triangles: hull {}, ramp {}, hold {}, lining {}, rooms {}, glass {}, \
              furniture {of_furniture}; collision {} ({} the furniture's) and {} for people alone ({}), the arena's {}; read in {read_ms:.0} ms, all in {:.0} ms",
             all - rooms_too, count(&ship.hull), count(&files.ramp_sheets()), count(&ship.hold), count(&ship.lining), rooms.values().map(Vec::len).sum::<usize>(), ship.pane.len(),
             solid.len(), furniture.solid.len(), blocker.len(), furniture.blocker.len(), arena.stats().0, began.elapsed().as_secs_f32() * 1000.0);
    yard.go_aboard(NAME, at, &arena);
}
