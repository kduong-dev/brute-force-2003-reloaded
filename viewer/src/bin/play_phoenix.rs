//! The Phoenix (#982, its first part): what the library builds from the player's own files (`bf_viewer::phoenix`: the wreck of e40 and
//! e06 made whole, its rooms, its ramp, its furniture, the collision) made ready for a map (play_ship_kit.rs); play_ships.rs stands it
//! there, lights it and answers what the game asks about it. The map editor places it (#1016, play_placed_ships.rs), and the test hook
//! `BF_PHOENIX` parks one. Where neither does, every map is as it was, the wrecks of e40 and e06 among them. The ship doesn't fly, its legs
//! and its ramp don't move, nobody sits in its seats or fires its guns, and the AI knows no way through it (the parts of #982 that come
//! later).
//! viewer/docs/maps/phoenix.md has the whole of it.
//!
//!  - **How it stands**: on its legs, leaning with the ground under them, its ramp let down to the ground
//!    (`ship_rooms::stand`, `ship_rooms::ramp::turn`).
//!  - **How it is drawn**: its hull and its ramp by the map's own lights, the hull from both sides, as the wreck is open where it broke; its
//!    rooms by the ship's lamps alone, all of them together, as they are open to each other. Walls, trim and floors have pictures of
//!    the troop ship's hull, from the player's files.

use std::path::Path;
use std::time::Instant;

use bf_viewer::phoenix::hull::GROUND as SOLE;
use bf_viewer::phoenix::props::{furnish, lamps, props};
use bf_viewer::phoenix::rooms::{Finish, Room};
use bf_viewer::phoenix::{ramp, Ship, TROOP_SHIP, WRECK};
use bf_viewer::ship_rooms::furniture::{kinds, Stock};
use bf_viewer::ship_rooms::ramp::Ramp;
use bf_viewer::troop_ship::{TRIM_MATERIAL, WALL_MATERIAL};

use super::ship_kit::{corners, count, faces, mesh, Body, Built, Gangway, Looks, Model, Part, Picture, DARK, HAZARD};
use super::ships::{Indoor, Shade};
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
/// BF_PHOENIX=<x>,<z>[,<yaw>]: a Phoenix parked on the map's ground with the middle of its front hull's rear end, over the
/// ramp's foot, at (x, z), turned `yaw` degrees counterclockwise seen from above; at 0, or without one, its nose points toward -z and its
/// ramp goes down toward +z. It is 35 m long, from its guns 13 m in front of that place to its engines 22 m behind it, 26 m across and 9.5 m
/// high, and stands on a nose leg 10 m in front of the place and two skids 6 to 7 m either side of its middle, 7 to 14 m behind: the
/// hook's user picks a place where that is level and empty.
pub(super) const HOOK: &str = "BF_PHOENIX";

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

/// The ramp: Reloaded's own, which hangs on its struts.
struct RampHalves {
    /// the box round the rooms (`ship_kit::corners`)
    rooms: [Vec3; 2],
}

impl RampHalves {
    /// What is drawn of it, by what it is drawn with: the same finishes however far it is down.
    fn faces(down: f32) -> std::collections::BTreeMap<((Room, Finish), bool), Vec<[bf_viewer::ship_rooms::clip::Vertex; 3]>> {
        faces(&ramp::faces(down).faces)
    }
}

impl Gangway for RampHalves {
    fn turns(&self) -> (f32, f32) {
        (ramp::LEAST, ramp::MOST)
    }

    fn foot(&self, down: f32) -> Vec3 {
        ramp::foot(down)
    }

    fn drawn(&self, down: f32) -> Vec<(Mesh, Transform)> {
        RampHalves::faces(down).values().map(|tris| (mesh(tris), Transform::IDENTITY)).collect()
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

/// The ship built from the player's files in `dir` (`Model::build`).
pub(super) fn build(base: Game, dir: &Path) -> Result<Built, String> {
    let (began, name) = (Instant::now(), Model::Phoenix.name());
    let stock = Stock::read(&base, dir, kinds(&props()), &[WRECK, TROOP_SHIP]);
    let read_ms = began.elapsed().as_secs_f32() * 1000.0;
    let ship = Ship::read(&stock.props)?;
    let mut said: Vec<String> = stock.missing().map(|(what, why)| format!("{name}: goes without its {what}: {why}")).collect();
    let furniture = furnish(&stock, &ship);
    said.push(format!("{name}: {} of {} props put down; read {}", furniture.count, props().len(), stock.props.summary()));
    // what is drawn: the outside, the rooms, the ramp, the glass, the furniture
    let mut looks = Looks::new(stock.props.materials, &[Room::Inside]);
    looks.sheets(&ship.hull, None, |look| (look.cull_mode, look.double_sided) = (None, true));
    let (outside, rooms, ramp) = (looks.parts.len(), faces(&ship.faces), RampHalves::faces(ramp::MOST));
    let inside = |room: Room| Some(room).filter(|r| *r == Room::Inside);
    for (&((room, finish), both), tris) in &rooms {
        let look = looks.finish(picture(finish), inside(room), both);
        looks.parts.push(Part { mesh: mesh(tris), look });
    }
    for &((room, finish), both) in ramp.keys() {
        let look = looks.finish(picture(finish), inside(room), both);
        looks.ramp.push(look);
    }
    looks.glass(&ship.glass, GLASS);
    let rooms_too = looks.parts.len();
    looks.furniture(&furniture);
    let of_furniture = furniture.shapes.parts.iter().map(|p| p.indices.len() / 3).sum::<usize>();
    let more = looks.parts.len() + looks.screens.len() - rooms_too;
    let (hull, glass, triangles) = (count(&ship.hull), ship.glass.len(), |of: &std::collections::BTreeMap<_, Vec<_>>| of.values().map(Vec::len).sum::<usize>());
    let body = Body {
        ramp: Box::new(RampHalves { rooms: corners(&ship.faces) }), solid: [ship.solid, furniture.solid].concat(), blocker: [ship.blocker, furniture.blocker].concat(),
        feet: ship.feet, sole: SOLE, lamps: looks.lamps(&lamps()), rooms: 1, indoor: INDOOR, shade: Some(SHADE),
    };
    said.push(format!("{name}: {} parts ({outside} the hull, {} the ramp, {more} the furniture), triangles: hull {hull}, rooms {}, ramp {}, glass {glass}, furniture \
                       {of_furniture}; collision {} and {} for people alone, without the ramp's; read in {read_ms:.0} ms, all built in {:.0} ms",
                      rooms_too + ramp.len() + more, ramp.len(), triangles(&rooms), triangles(&ramp), body.solid.len(), body.blocker.len(), began.elapsed().as_secs_f32() * 1000.0));
    Ok(looks.built(body, said))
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
