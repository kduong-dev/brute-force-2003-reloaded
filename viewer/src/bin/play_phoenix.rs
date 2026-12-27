//! The Phoenix (#982, its first part), parked on a map's ground by the test hook `BF_PHOENIX`: what the library builds from the
//! player's own files (`bf_viewer::phoenix`: the wreck of e40 and e06 made whole, its rooms, its ramp, its furniture, the
//! collision) made ready for play_ships.rs, which lights and draws it, makes it solid and answers what the game asks about it. Without
//! the hook nothing here is added to the game: no system, no resource, and every map is as it was, the wrecks of e40 and e06 among
//! them. The ship doesn't fly, its legs, its ramp and its guns don't move, nobody sits in its seats or fires those, and the AI knows no
//! way through it (the parts of #982 that come later).
//! viewer/docs/maps/phoenix.md has the whole of it.
//!
//!  - **Where it stands** (`park`): over the hook's place, on its legs, leaning with the ground under them, its ramp let down to the
//!    ground (`ship_rooms::stand`, `ship_rooms::ramp::turn`).
//!  - **How it is drawn**: its hull and its ramp by the map's own lights, the hull from both sides, as the wreck is open where it broke; its
//!    rooms by the ship's lamps alone, all of them together, as they are open to each other. Walls, trim and floors have pictures of
//!    the troop ship's hull, from the player's files.
//!
//! Test hooks: `BF_PHOENIX=<x>,<z>[,<yaw>]` parks it (`Phoenix`), its guns turned by `BF_TEST_SHIP_TURRET=<turn>,<tilt>` (`Aim`);
//! `BF_TEST_SHIP_WALK` walks the player through it (play_ships.rs), `BF_TEST_SHIP_STATE` has its engines work (play_ship_jets.rs) and
//! `BF_TEST_SHIP_WRECK` brings it down (play_ship_wreck.rs).

use std::time::Instant;

use bf_viewer::phoenix::hull::GROUND as SOLE;
use bf_viewer::phoenix::jets::JETS;
use bf_viewer::phoenix::props::{furnish, lamps, props};
use bf_viewer::phoenix::rooms::{Finish, Room};
use bf_viewer::phoenix::wreck::{self, lies};
use bf_viewer::phoenix::{ramp, turret, wants, Ship};
use bf_viewer::ship_rooms::furniture::{kinds, Stock};
use bf_viewer::ship_rooms::ramp::turn;
use bf_viewer::ship_rooms::stand;
use bf_viewer::troop_ship::{TRIM_MATERIAL, WALL_MATERIAL};

use super::ships::{count, faces, ground, mesh, numbers, park_as, Berth, Indoor, Looks, Parking, Picture, Piece, Ready, Shade, Yard, DARK, HAZARD};
use super::*;

/// The rooms' light besides their lamps: with the lamps' strengths (`phoenix::props::lamps`) and the brightness of the walls', the
/// trim's and the floors' pictures below a fit to the design's pictures, the same patches of seven of them measured in both (the walls come
/// out a fourth brighter and the ceilings a fourth darker, the rails and seats alike): darker than the troop ship, and most of it from all
/// round, as in those. At their share the lamps, a fourth as strong as the troop ship's, light a character as much as those do.
const INDOOR: Indoor = Indoor { ambient: [0.6, 0.7, 0.85], key: [0.05, 0.05, 0.065], characters: 0.55 };
/// How bright the walls' picture is drawn, and the trim's (`INDOOR`).
const WALL: LinearRgba = LinearRgba::rgb(1.7, 1.7, 1.7);
/// See `WALL`.
const TRIM: LinearRgba = LinearRgba::rgb(1.5, 1.5, 1.5);
/// The material of the floors: a steel grate (texture h_fec29f28), one of the troop ship's hull's. The design's.
const PLATE_MATERIAL: u32 = 0x1EB4_77E3;
/// The tint of its picture, which is brown by itself: the design's steel blue (`INDOOR`).
const PLATE: LinearRgba = LinearRgba::rgb(0.6, 0.72, 1.2);
/// The plain red of buttons and levers (linear). The design's.
const RED: LinearRgba = LinearRgba::rgb(0.5, 0.03, 0.02);
/// How much light of its own the outside gives off, and what it takes of the map's lights for that (`Shade`).
/// The game's lamps throw nothing back: what no light falls on has the map's weak ambient alone, on some maps none, and as
/// the wreck's plates are dark and flat most of the ship was black then, where the round hull of a troop ship on the same spot isn't.
/// Reloaded's own, a fit to that one: by day, on sdm_e40, of 255, the middle grey of what is seen of it from the left and the right is 32 and
/// 37 (21 and 29 without this; the troop ship's 32 and 42), from before its nose 26 to 28 (8 to 9; 29 to 35), from above 58 (56; 53); by
/// night, on sdm_e01, from the left 31 (29) and from before its nose 26 (29). From below it is 26 and 16 (4 without; 5): there its plates are
/// to be seen.
const SHADE: Shade = Shade { glow: 0.16, taken: 0.75 };
/// The windows: a dark blue glass seen through from both sides (linear, its opacity last). The design's.
const GLASS: LinearRgba = LinearRgba::new(0.06, 0.16, 0.26, 0.3);
/// How bright its guns' pictures are drawn (of their linear colours): on the human bases, where the gun stands in the open, they are
/// twice as bright as the wreck's plates that it hangs among here. The draft's.
const GUNS: f32 = 0.5;
/// Its name in the log.
const NAME: &str = "Phoenix";

/// BF_PHOENIX=<x>,<z>[,<yaw>]: the Phoenix parked on the map's ground with the middle of its front hull's rear end, over the
/// ramp's foot, at (x, z), turned `yaw` degrees counterclockwise seen from above; at 0, or without one, its nose points toward -z and its
/// ramp goes down toward +z. It is 35 m long, from its guns 13 m in front of that place to its engines 22 m behind it, 26 m across and 9.5 m
/// high, and stands on a nose leg 10 m in front of the place and two skids 6 to 7 m either side of its middle, 7 to 14 m behind: the
/// hook's user picks a place where that is level and empty.
#[derive(Resource, Clone, Copy, Debug)]
struct Phoenix(Berth, Aim);

/// BF_TEST_SHIP_TURRET=<turn>,<tilt>: the Phoenix's guns turned so many degrees to the right and tilted so many up as it is parked, as far
/// as they go (`turret::placed`), for pictures. Without it they point straight ahead and level. Nothing turns them in the game yet.
#[derive(Clone, Copy, Debug, Default)]
struct Aim {
    turn: f32,
    tilt: f32,
}

impl Aim {
    /// The hook from the environment; at rest when it isn't set or doesn't read (said).
    fn from_env() -> Aim {
        let Ok(v) = std::env::var("BF_TEST_SHIP_TURRET") else { return Aim::default() };
        match numbers(&v).as_deref() {
            Some(&[turn, tilt]) => Aim { turn, tilt },
            _ => {
                eprintln!("BF_TEST_SHIP_TURRET={v:?}: wants <turn>,<tilt>: the guns are at rest");
                Aim::default()
            }
        }
    }
}

/// Parks the ship as a map starts, with its hook; whether that is set. (After the troop ship, where both are parked.)
pub(super) fn plugin(app: &mut App) -> bool {
    let Some(berth) = Berth::from_env("BF_PHOENIX") else { return false };
    app.insert_resource(Phoenix(berth, Aim::from_env())).add_systems(OnEnter(AppState::Playing), park.after(setup).after(troop_ship::park).in_set(Parking));
    true
}

/// What a finish of the rooms' and the ramp's is drawn with.
fn picture(finish: Finish) -> Picture {
    match finish {
        Finish::Wall => Picture::Game(WALL_MATERIAL, Some(WALL)),
        Finish::Trim => Picture::Game(TRIM_MATERIAL, Some(TRIM)),
        Finish::Post => Picture::Game(TRIM_MATERIAL, None),
        Finish::Plate => Picture::Game(PLATE_MATERIAL, Some(PLATE)),
        Finish::Dark => Picture::Plain(DARK),
        Finish::Hazard => Picture::Plain(HAZARD),
        Finish::Red => Picture::Plain(RED),
    }
}

/// Parks the ship as the map starts, once the map is up (`setup`): reads it and its furniture from the player's files,
/// stands it on the ground and puts it on the map (`Yard::place`).
fn park(mut yard: Yard, berth: Res<Phoenix>) {
    park_as(NAME, None);
    let (began, Phoenix(berth, aim)) = (Instant::now(), *berth);
    let also: Vec<_> = wants().into_iter().chain(yard.falls().then_some(wreck::SURFACE)).collect();
    let stock = Stock::read(&yard.game.0.scenery_base(), &data_dir(), kinds(&props()), &also);
    let read_ms = began.elapsed().as_secs_f32() * 1000.0;
    let ship = match Ship::read(&stock.props) {
        Ok(ship) => ship,
        Err(e) => return eprintln!("{NAME}: not parked: {e}"),
    };
    for (name, why) in stock.missing().chain(ship.lacks.iter().map(|(name, why)| (*name, why.as_str()))) {
        eprintln!("{NAME}: goes without its {name}: {why}");
    }
    let (lamps, furniture) = (lamps(), furnish(&stock, &ship));
    println!("{NAME}: {} of {} props put down; read {}", furniture.count, props().len(), stock.props.summary());
    let down_as = yard.falls().then(|| wreck::Wreck::read(&stock.props)).flatten();
    let at = yard.raised(stand(berth.at, berth.yaw, &ship.feet, SOLE, ground));
    let down = turn(|turn| at.transform_point(ramp::foot(turn)), |p| ground(p.xz()), ramp::MOST);
    // what is drawn: the outside, the rooms with the ramp's own faces, the glass, the furniture
    let lights = yard.lights(&[Room::Inside], &lamps, INDOOR, &at);
    let inside = lights.1.values().map(|l| l.lamps.clone()).collect();
    let (materials, ours) = (stock.props.materials, [&ship.faces[..], &ramp::faces(down).faces].concat());
    let (mut looks, meshes) = (Looks::new(materials, &mut yard.materials, &mut yard.images, lights), &mut yard.meshes);
    let mut parts = looks.sheets(meshes, &ship.hull, None, Transform::IDENTITY, |look| (look.cull_mode, look.double_sided) = (None, true));
    let (outside, rooms) = (parts.len(), faces(&ours));
    let mut lifted: Vec<_> = parts.iter().map(|p| p.material.clone()).collect();
    for (&((room, finish), both), tris) in &rooms {
        let look = looks.finish(picture(finish), Some(room).filter(|r| *r == Room::Inside), both);
        parts.push(looks.part(meshes, mesh(tris), look, Transform::IDENTITY, 0));
        lifted.extend(parts.last().filter(|_| room == Room::Outside).map(|p| p.material.clone()));
    }
    parts.push(looks.glass(meshes, &ship.glass, GLASS));
    // (its guns, each of their pieces about the point it turns on)
    let darker = |look: &mut StandardMaterial| look.base_color = (look.base_color.to_linear() * GUNS).with_alpha(1.0).into();
    let guns: Vec<Piece> = ship.turret.iter().flat_map(|t| &t.pieces).map(|p| {
        Piece { name: p.joint.name(), at: turret::placed(p.joint, aim.turn, aim.tilt), parts: looks.sheets(meshes, &p.drawn, None, Transform::IDENTITY, darker) }
    }).collect();
    lifted.extend(guns.iter().flat_map(|p| &p.parts).map(|p| p.material.clone()));
    let wreck = down_as.map(|w| ship_wreck::Wreck { at: lies(berth.at, berth.yaw, ground), parts: looks.sheets(meshes, &w.drawn, None, Transform::IDENTITY, |_| ()), solid: w.solid });
    let rooms_too = parts.len();
    let (more, screens) = looks.furniture(meshes, &mut yard.liquids, &furniture);
    parts.extend(more);
    // what it stops, and what the AI has to know of it
    let ramp_solid = ramp::solid(down);
    let guns_solid = ship.turret.as_ref().map(|t| t.solid(aim.turn, aim.tilt)).unwrap_or_default();
    let solid = [&ship.solid[..], &guns_solid, &ramp_solid, &furniture.solid].concat();
    let blocker = [&ship.blocker[..], &ramp::walls(down), &furniture.blocker].concat();
    let way_round = ramp::way_round(down, at, ship.faces.iter().flat_map(|f| &f.points).copied());
    let of_guns = guns.iter().map(|p| p.parts.len()).sum::<usize>();
    let all = parts.len() + screens.len() + of_guns;
    let arena = yard.place(Ready { name: NAME, at, yaw: berth.yaw, parts, screens, pieces: guns, jets: Some(&JETS), wreck, rooms: inside, lifted: Some((SHADE, lifted)), solid: &solid, blocker: &blocker, ramp: way_round, down,
                                   lamps: &lamps, indoor: INDOOR, feet: &ship.feet });
    let of_furniture = furniture.shapes.parts.iter().map(|p| p.indices.len() / 3).sum::<usize>();
    println!("{NAME}: {all} parts ({outside} the hull, {of_guns} the guns, {} the furniture), triangles: hull {}, guns {}, rooms and ramp {}, glass {}, furniture {of_furniture}; \
              collision {} ({} the furniture's) and {} for people alone ({}), the arena's {}; read in {read_ms:.0} ms, all in {:.0} ms",
             all - of_guns - rooms_too, count(&ship.hull), ship.turret.iter().flat_map(|t| &t.pieces).map(|p| count(&p.drawn)).sum::<usize>(), rooms.values().map(Vec::len).sum::<usize>(), ship.glass.len(), solid.len(), furniture.solid.len(), blocker.len(),
             furniture.blocker.len(), arena.stats().0, began.elapsed().as_secs_f32() * 1000.0);
    yard.go_aboard(NAME, at, &arena);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The outside's own light goes with the map's suns: none where there are none, and never as much as it takes of theirs.
    #[test]
    fn the_outside_glows_no_brighter_than_the_day() {
        let colour = LinearRgba::rgb(0.5, 0.4, 0.3);
        for daylight in [Vec3::ZERO, Vec3::new(0.3, 0.5, 0.7), Vec3::ONE] {
            let mut look = StandardMaterial { base_color: colour.into(), ..default() };
            SHADE.lift(&mut look, colour, daylight);
            let (lit, own) = (look.base_color.to_linear().to_vec3() * daylight, look.emissive.to_vec3());
            assert!(own.abs_diff_eq(colour.to_vec3() * daylight * SHADE.glow, 1e-5), "in {daylight}: {own}");
            assert!((lit + own).cmple(colour.to_vec3() * daylight).all(), "in {daylight}: {lit} and {own}");
        }
    }
}
