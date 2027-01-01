//! The Phoenix (#982, its first part): what the library builds from the player's own files (`bf_viewer::phoenix`: the wreck of e40 and
//! e06 made whole, its rooms, its ramp, its furniture, the collision) made ready for a map (play_ship_kit.rs); play_ships.rs stands it
//! there, lights it and answers what the game asks about it. The map editor places it (#1016, play_placed_ships.rs), and the test hook
//! `BF_PHOENIX` parks one. Where neither does, every map is as it was, the wrecks of e40 and e06 among them. A pilot flies it
//! (play_ship_flight.rs) and its legs and ramp move (play_ship_gear.rs). Its guns don't, nobody else sits in its seats, and the AI knows no
//! way through it (the parts of #982 that come later).
//! viewer/docs/maps/phoenix.md has the whole of it.
//!
//!  - **How it stands**: on its legs, leaning with the ground under them, its ramp let down to the ground
//!    (`ship_rooms::stand`, `ship_rooms::ramp::turn`).
//!  - **How it is drawn**: its hull by the map's own lights, from both sides, as the wreck is open where it broke; its rooms by the
//!    ship's lamps alone, all of them together, as they are open to each other. Walls, trim and floors have pictures of the troop ship's hull,
//!    from the player's files. The ramp belongs to both (`coated`).
//!
//! Test hooks: every Phoenix's guns are turned by `BF_TEST_SHIP_TURRET=<turn>,<tilt>` (`Aim`), its engines work by `BF_TEST_SHIP_STATE`
//! (play_ship_jets.rs), and `BF_TEST_SHIP_WRECK` brings it down (play_ship_wreck.rs).

use std::path::Path;
use std::time::Instant;

use bf_viewer::phoenix::hull::{GROUND as SOLE, PLATES};
use bf_viewer::phoenix::jets::JETS;
use bf_viewer::phoenix::props::{furnish, lamps, props};
use bf_viewer::phoenix::ramp::Coat;
use bf_viewer::phoenix::rooms::{Finish, Room};
use bf_viewer::phoenix::{ramp, turret, wants, wreck, Ship};
use bf_viewer::ship_rooms::furniture::{kinds, Stock};
use bf_viewer::ship_rooms::ramp::Ramp;
use bf_viewer::ship_rooms::Sheet;
use bf_viewer::troop_ship::{TRIM_MATERIAL, WALL_MATERIAL};

use super::ship_kit::{corners, count, faces, mesh, Body, Built, Gangway, Looks, Model, Part, Picture, Piece, Wreck, DARK, HAZARD, STEEL};
use super::ships::{numbers, Indoor, Shade};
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
/// BF_PHOENIX=<x>,<z>[,<yaw>]: a Phoenix parked on the map's ground with the middle of its front hull's rear end, over the
/// ramp's foot, at (x, z), turned `yaw` degrees counterclockwise seen from above; at 0, or without one, its nose points toward -z and its
/// ramp goes down toward +z. It is 35 m long, from its guns 13 m in front of that place to its engines 22 m behind it, 26 m across and 9.5 m
/// high, and stands on a nose leg 10 m in front of the place and two skids 6 to 7 m either side of its middle, 7 to 14 m behind: the
/// hook's user picks a place where that is level and empty.
pub(super) const HOOK: &str = "BF_PHOENIX";

/// BF_TEST_SHIP_TURRET=<turn>,<tilt>: the guns of every Phoenix on the map turned so many degrees to the right and tilted so many up, as far as
/// they go (`turret::placed`), for pictures. Without it they point straight ahead and level. Nothing turns them in the game yet.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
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

/// What a finish of the rooms' is drawn with.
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

/// Puts the ramp's parts among what is drawn of the ship. Its underside is drawn as the belly round it is, which it is a part of while it is shut
/// (`ship.hull` has that), by the map's lights. The rest of it is lit by the ship's lamps, as the floor is that it is a part of then: by the map's
/// its top was a dark patch in that. And let down it lies under the ship, where those lamps are what shines on it.
fn coated(looks: &mut Looks<Room>, hull: &[Sheet], parts: ramp::Parts) {
    let indoor = hull.iter().any(|s| s.material == PLATES && s.indoor);
    for ((_, coat), tris) in parts {
        let plain = match coat {
            Coat::Plates => {
                let under = looks.dressed(&[Sheet { material: PLATES, indoor, tris }], None, |_| ());
                looks.ramp.extend(under);
                continue;
            }
            Coat::Grate => picture(Finish::Plate),
            Coat::Steel => Picture::Plain(STEEL),
            Coat::Yellow => Picture::Plain(HAZARD),
            Coat::Stripes | Coat::Ribs | Coat::Dark => Picture::Plain(DARK),
        };
        let look = looks.finish(coat.material().map_or(plain, |id| Picture::Game(id, None)), Some(Room::Inside), false);
        looks.ramp.push(Part { mesh: mesh(&tris), look });
    }
}

/// The ramp: Reloaded's own, which hangs on its pistons.
struct RampLeaf {
    /// which of its pieces each part of it belongs to (`coated`), in their order
    pieces: Vec<ramp::Piece>,
    /// the box round the rooms (`ship_kit::corners`)
    rooms: [Vec3; 2],
}

impl Gangway for RampLeaf {
    fn turns(&self) -> (f32, f32) {
        (ramp::LEAST, ramp::MOST)
    }

    fn foot(&self, down: f32) -> Vec3 {
        ramp::foot(down)
    }

    fn poses(&self, down: f32) -> Vec<Transform> {
        self.pieces.iter().map(|&piece| ramp::pose(piece, down)).collect()
    }

    fn solid(&self, down: f32) -> Vec<([Vec3; 3], u8)> {
        ramp::solid(down)
    }

    fn walls(&self, down: f32) -> Vec<([Vec3; 3], u8)> {
        ramp::walls(down)
    }

    fn way_round(&self, down: f32, ship: Transform) -> Option<Ramp> {
        ramp::way_round(down, ship, self.rooms.into_iter())
    }
}

/// The ship built from the player's files in `dir` (`Model::build`), with its wreck where it is to be brought down (`falls`).
pub(super) fn build(base: Game, dir: &Path, falls: bool) -> Result<Built, String> {
    let (began, name) = (Instant::now(), Model::Phoenix.name());
    let also: Vec<_> = wants().into_iter().chain(falls.then_some(wreck::SURFACE)).collect();
    let stock = Stock::read(&base, dir, kinds(&props()), &also);
    let read_ms = began.elapsed().as_secs_f32() * 1000.0;
    let ship = Ship::read(&stock.props)?;
    let missing = stock.missing().chain(ship.lacks.iter().map(|(what, why)| (*what, why.as_str())));
    let mut said: Vec<String> = missing.map(|(what, why)| format!("{name}: goes without its {what}: {why}")).collect();
    let (mut furniture, wrecked) = (furnish(&stock, &ship), falls.then(|| wreck::Wreck::read(&stock.props)).flatten());
    said.push(format!("{name}: {} of {} props put down; read {}", furniture.count, props().len(), stock.props.summary()));
    // what is drawn: the outside, the guns, the rooms, the ramp, the glass, the furniture
    let mut looks = Looks::new(stock.props.materials, &[Room::Inside]);
    ships::gear::hull(&mut looks, &ship.hull, Model::Phoenix);
    let (outside, rooms, ramp) = (looks.parts.len(), faces(&ship.faces), ramp::parts());
    // (its guns, each of their pieces about the point it turns on)
    let (aim, guns) = (Aim::from_env(), ship.turret.iter().flat_map(|t| &t.pieces));
    for p in guns.clone() {
        let parts = looks.dressed(&p.drawn, None, |look| look.base_color = (look.base_color.to_linear() * GUNS).with_alpha(1.0).into());
        looks.pieces.push(Piece { name: p.joint.name(), at: turret::placed(p.joint, aim.turn, aim.tilt), parts });
    }
    let (guns, of_guns) = (guns.map(|p| count(&p.drawn)).sum::<usize>(), looks.pieces.iter().map(|p| p.parts.len()).sum::<usize>());
    if let Some(wreck) = wrecked {
        let parts = looks.dressed(&wreck.drawn, None, |_| ());
        looks.wreck = Some(Wreck { parts, solid: wreck.solid, lies: |at, yaw, ground| wreck::lies(at, yaw, ground) });
    }
    for (&((room, finish), both), tris) in &rooms {
        let look = looks.finish(picture(finish), Some(room), both);
        looks.parts.push(Part { mesh: mesh(tris), look });
    }
    let (pieces, of_ramp) = (ramp.keys().map(|(piece, _)| *piece).collect::<Vec<_>>(), ramp.values().map(Vec::len).sum::<usize>());
    coated(&mut looks, &ship.hull, ramp);
    looks.glass(&ship.glass, GLASS);
    let rooms_too = looks.parts.len();
    let of_furniture = furniture.shapes.parts.iter().map(|p| p.indices.len() / 3).sum::<usize>();
    ships::gear::switch(&mut looks, &mut furniture, Room::Inside, ships::gear::PHOENIX_PANEL);
    looks.furniture(&furniture);
    let more = looks.parts.len() + looks.screens.len() - rooms_too;
    let (hull, glass, of_rooms) = (count(&ship.hull), ship.glass.len(), rooms.values().map(Vec::len).sum::<usize>());
    let guns_solid = ship.turret.as_ref().map(|t| t.solid(aim.turn, aim.tilt)).unwrap_or_default();
    let body = Body {
        ramp: Box::new(RampLeaf { rooms: corners(&ship.faces), pieces }), solid: [ship.solid, guns_solid, furniture.solid].concat(), blocker: [ship.blocker, furniture.blocker].concat(),
        feet: ship.feet, sole: SOLE, lamps: looks.lamps(&lamps()), rooms: 1, indoor: INDOOR, shade: Some(SHADE), jets: Some(&JETS), hangs: 0.0,
    };
    said.push(format!("{name}: {} parts ({outside} the hull, {of_guns} the guns, {} the ramp, {more} the furniture), triangles: hull {hull}, guns {guns}, rooms {of_rooms}, ramp {of_ramp}, \
                       glass {glass}, furniture {of_furniture}; collision {} and {} for people alone, without the ramp's; read in {read_ms:.0} ms, all built in {:.0} ms",
                      rooms_too + of_guns + looks.ramp.len() + more, looks.ramp.len(), body.solid.len(), body.blocker.len(),
                      began.elapsed().as_secs_f32() * 1000.0));
    looks.built(body, said)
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
