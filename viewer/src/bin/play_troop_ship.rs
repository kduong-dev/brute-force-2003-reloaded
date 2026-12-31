//! The Atlas, the troop ship with rooms inside (#983, its first part): what the library builds from the player's own files
//! (`bf_viewer::troop_ship`: the hull, the rooms, the open door, the furniture, the collision) made ready for a map
//! (play_ship_kit.rs); play_ships.rs stands it there, lights it and answers what the game asks about it. The map editor places it
//! (#1016, play_placed_ships.rs), and the test hook `BF_TROOP_SHIP` parks one. Where neither does, every map is as it was, the parked
//! ships of e10 and sdm_e10 among them. A pilot flies it (play_ship_flight.rs) and its ramp, inner
//! door and legs move (play_ship_gear.rs). Nobody else sits in its seats and the AI knows no way through it (the parts of #983 that
//! come later).
//! viewer/docs/maps/troop-ship.md has the whole of it.
//!
//!  - **How it stands**: on its feet, leaning with the ground under them, its ramp let down to the ground
//!    (`ship_rooms::stand`, `RampHinge`).
//!  - **How it is drawn**: outside, the game's hull and ramp by the map's own lights. Inside, by the ship's lamps
//!    alone: the hold, the main deck and the upper deck are lit each by itself. The rooms' walls have the pictures of the hold's
//!    walls and of the hull's trim, from the player's files.
//!  - **The furniture** (`troop_ship::props`) is read on a thread of its own from other levels' archives.

use std::path::Path;
use std::time::Instant;

use bf_viewer::ship_rooms::furniture::{kinds, Stock};
use bf_viewer::ship_rooms::ramp::Ramp;
use bf_viewer::troop_ship::props::{furnish, lamps, props};
use bf_viewer::troop_ship::rooms::{Finish, Room};
use bf_viewer::troop_ship::{ramp_walls, Files, GROUND as SOLE, RAMP_TURNS, SHIP_LEVEL, TRIM_MATERIAL, WALL_MATERIAL};

use super::ship_kit::{corners, count, faces, mesh, Body, Built, Gangway, Looks, Model, Part, Picture, DARK, HAZARD};
use super::ships::Indoor;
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

/// BF_TROOP_SHIP=<x>,<z>[,<yaw>]: an Atlas parked on the map's ground with its middle, between its
/// landing legs, at (x, z), turned `yaw` degrees counterclockwise seen from above; at 0, or without one, its
/// nose and its ramp point toward -z, the ramp's foot 13 m in front of its middle. It is 54 m long and 37 m across
/// the wings, and it stands on its legs within 8 m either side of the middle, 4 m behind it and 18 m in front: the
/// hook's user picks a place where that is level and empty, or a tree of the map's grows through its rooms.
pub(super) const HOOK: &str = "BF_TROOP_SHIP";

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

/// The ramp: the game's own, on its hinge.
struct RampHinge {
    files: Files,
    /// the box round the rooms (`ship_kit::corners`)
    rooms: [Vec3; 2],
}

impl Gangway for RampHinge {
    fn turns(&self) -> (f32, f32) {
        RAMP_TURNS
    }

    fn foot(&self, down: f32) -> Vec3 {
        self.files.ramp_foot(down)
    }

    fn drawn(&self, down: f32) -> Vec<(Mesh, Transform)> {
        self.files.ramp_sheets().iter().map(|s| (mesh(&s.tris), self.files.ramp_at(down))).collect()
    }

    fn solid(&self, down: f32) -> Vec<([Vec3; 3], u8)> {
        self.files.ramp_solid(down)
    }

    fn walls(&self, down: f32) -> Vec<([Vec3; 3], u8)> {
        ramp_walls(&self.files.ramp_solid(down))
    }

    fn way_round(&self, down: f32, ship: Transform) -> Option<Ramp> {
        Ramp::of(&self.files.ramp_solid(down), SOLE, ship, self.rooms.into_iter())
    }
}

/// The six physical lift nozzles from the shared Atlas/Phoenix lift-jets design.
/// Use the Atlas collar material, with dark throats and steel lips like the Phoenix.
fn lift_ports(looks: &mut Looks<Room>) {
    use bf_viewer::ship_rooms::{jets::Of, walls::{Look, Walls}};
    let mut ports = Walls::default();
    for nozzle in ship_jets::ATLAS.nozzles() {
        for (kind, points, normal) in nozzle.shape() {
            let finish = match kind { Of::Collar => 0u8, Of::Steel => 1, Of::Dark => 2 };
            ports.face(&points, normal, Look::new(finish).hollow());
        }
    }
    for ((finish, both), triangles) in faces(&ports.faces) {
        let picture = match finish {
            0 => Picture::Game(0xEA6C_B22F, None),
            1 => Picture::Plain(LinearRgba::rgb(0.25, 0.27, 0.30)),
            _ => Picture::Plain(DARK),
        };
        let look = looks.finish(picture, None, both);
        looks.parts.push(Part { mesh: mesh(&triangles), look });
    }
}

/// The ship built from the player's files in `dir` (`Model::build`).
pub(super) fn build(base: Game, dir: &Path) -> Result<Built, String> {
    let (began, name) = (Instant::now(), Model::Atlas.name());
    let (mut game, theirs) = (base.scenery_base(), dir.to_path_buf());
    // (its furniture comes from four other archives, on threads of their own meanwhile)
    let stock = std::thread::spawn(move || Stock::read(&base, &theirs, kinds(&props()), &[]));
    game.load_scenery(dir, SHIP_LEVEL).map_err(|e| e.to_string())?;
    let files = Files::read(&game)?;
    let read_ms = began.elapsed().as_secs_f32() * 1000.0;
    let ship = files.build()?;
    // what is drawn
    let mut looks = Looks::new(game, &[Room::Hold, Room::Main, Room::Upper]);
    ships::gear::hull(&mut looks, &ship.hull, Model::Atlas);
    lift_ports(&mut looks);
    let ramp = files.ramp_sheets();
    looks.ramp = looks.of_sheets(&ramp, None, |_| ());
    looks.sheets(&ship.hold, Some(Room::Hold), |_| ());
    for (i, leaf) in ship.leaves.iter().enumerate() {
        let parts = looks.dressed(leaf, Some(Room::Hold), |m| (m.cull_mode, m.double_sided) = (None, true));
        looks.pieces.push(ship_kit::Piece { name: ships::gear::LEAVES[i], at: ships::gear::leaf_pose(i, 0.), parts });
    }
    looks.sheets(&ship.lining, Some(Room::Upper), |_| ());
    let (outside_and_hold, rooms) = (looks.parts.len() + ramp.len(), faces(&ship.faces));
    for (&((room, finish), both), tris) in &rooms {
        let look = looks.finish(picture(finish), Some(room), both);
        looks.parts.push(Part { mesh: mesh(tris), look });
    }
    looks.glass(&ship.pane, GLASS);
    let rooms_too = looks.parts.len();
    // the furniture, in the light of the room it stands in
    let waited = Instant::now();
    let stock = stock.join().map_err(|_| eprintln!("{name}: its furniture's reader panicked: it goes without")).ok();
    let waited_ms = waited.elapsed().as_secs_f32() * 1000.0;
    let (mut furniture, mut said) = (Default::default(), vec![]);
    if let Some(stock) = stock {
        said.extend(stock.missing().map(|(what, why)| format!("{name}: goes without its {what}: {why}")));
        furniture = furnish(&stock, &ship);
        said.push(format!("{name}: {} of {} props put down; read {}, {waited_ms:.0} ms of it waited for", furniture.count, props().len(), stock.props.summary()));
        looks.read_from(stock.props.materials);
        // Furniture is batched by room and material. Give only the ramp panel's
        // existing square its own material instance, preserving both texture maps.
        for part in &mut furniture.shapes.parts {
            if part.look != (Room::Main, 0x0D0B_1E6D) { continue; }
            let mut square = part.clone();
            square.indices.clear();
            for tri in std::mem::take(&mut part.indices).chunks_exact(3) {
                let on_panel = tri.iter().all(|&i| Vec3::from(part.positions[i as usize]).distance(ships::gear::PANEL) < 0.12);
                if on_panel { square.indices.extend_from_slice(tri); }
                else { part.indices.extend_from_slice(tri); }
            }
            if !square.indices.is_empty() {
                let look = looks.room_look(part.look.1, Room::Main);
                looks.pieces.push(ship_kit::Piece { name: ships::gear::SWITCH, at: Transform::IDENTITY,
                    parts: vec![Part { mesh: square.mesh(), look }] });
            }
        }
        furniture.shapes.parts.retain(|part| !part.indices.is_empty());
        looks.furniture(&furniture);
    }
    let of_furniture = furniture.shapes.parts.iter().map(|p| p.indices.len() / 3).sum::<usize>();
    let more = looks.parts.len() + looks.screens.len() - rooms_too;
    let body = Body {
        solid: [ship.solid, furniture.solid].concat(), blocker: [ship.blocker, furniture.blocker].concat(), feet: files.feet(), sole: SOLE,
        lamps: looks.lamps(&lamps()), rooms: 3, indoor: INDOOR, shade: None, jets: Some(&super::ship_jets::ATLAS), hangs: 0.0,
        ramp: Box::new(RampHinge { rooms: corners(&ship.faces), files }),
    };
    said.push(format!("{name}: {} parts ({outside_and_hold} the hull, the ramp and the hold, {more} the furniture), triangles: hull {}, ramp {}, hold {}, lining {}, rooms {}, \
                       glass {}, furniture {of_furniture}; collision {} and {} for people alone, without the ramp's; read in {read_ms:.0} ms, all built in {:.0} ms",
                      rooms_too + ramp.len() + more, count(&ship.hull), count(&ramp), count(&ship.hold), count(&ship.lining), rooms.values().map(Vec::len).sum::<usize>(),
                      ship.pane.len(), body.solid.len(), body.blocker.len(), began.elapsed().as_secs_f32() * 1000.0));
    looks.built(body, said)
}
