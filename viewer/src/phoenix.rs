//! The Phoenix (#982, its first part: the ship parked, its rooms walked through): the crashed ship that lies about on e40 and e06,
//! made whole again. The name is Reloaded's own. Reloaded builds it from the player's own files where `BF_PHOENIX` parks it (bf_play's
//! play_phoenix.rs). viewer/docs/maps/phoenix.md has the whole of it. What it is built with is `crate::ship_rooms`, made for the
//! troop ship (#983, `crate::troop_ship`).
//!
//!  - **The wreck** is one mesh (`WRECK`): the right half of a ship without a nose, on its side, its left half torn. The wrecks of
//!    the levels stay as the game has them.
//!  - **What is done to it** (`hull`): it is set level, its right side mirrored onto the left, and closed with plates of our own. The front
//!    hull it lacks is ours too, the cabin's (`front`) and the cockpit's, a square head made like the wreck's engine boxes (`cockpit`), and
//!    the landing legs and a row of round ports are the troop ship's (`TROOP_SHIP`). The numbers for that are the design's, a model made for
//!    #982 and accepted by the product owner; the shapes come from the player's files when the ship is built, and none of them is kept in
//!    the code.
//!  - **What it is armed with**: the human bases' sentry gun, upside down under the nose (`turret`), and a pod of four rockets under each
//!    side pod's arm (`pods`).
//!  - **Its engines** (`jets`): eight lift jets in its underside, and the flames in the ports at its tail.
//!  - **Brought down** (`wreck`) it is the game's wreck again, with nothing of ours.
//!  - **Inside** (`rooms`): a cabin over the ramp, a cockpit, and a hold behind them that goes back into the wreck's own body, all of it
//!    open from end to end, with the game's own props in it (`props`).
//!  - **Its ramp** (`ramp`) hangs in an opening in the cabin's floor and goes down toward the tail.
//!  - **Collision**: the outside as it is drawn, with the world material of the wreck's own surface, and the rooms' faces, one body, open at
//!    the ramp; and a blocker beside it, for people alone (`ship_rooms::walls::Walls::hold`).
//!
//! The ship's frame: x to the right, y up, z to the tail (the nose at -z), in metres.

use bevy::math::Vec3;

use crate::bf::character::Geoset;
use crate::bf::collision::MATERIAL_SLIDE;
use crate::bf::props::{Props, Thing, Want};
use crate::ship_rooms::clip::Vertex;
use crate::ship_rooms::walls::{Face, Stops};
use crate::ship_rooms::{Sheet, HOLLOW_METAL, WINDOW_GLASS};

mod arm;
mod braces;
pub mod cockpit;
mod dress;
pub mod front;
pub mod hull;
pub mod jets;
mod pods;
pub mod props;
pub mod ramp;
pub mod rooms;
#[cfg(test)]
mod tests;
pub mod turret;
pub mod wreck;

use rooms::{Paint, Rooms};
use turret::Turret;

/// The wreck's mesh and the levels that have it (its archetype is h_09515506).
pub const WRECK: Want = Want { thing: Thing::Mesh(0xF95B_42FB), from: &["e40", "e06"] };
/// The mesh of the troop ship's hull (of the compound archetype `crate::troop_ship::SHIP`) and the levels that have it.
pub const TROOP_SHIP: Want = Want { thing: Thing::Mesh(0x014E_C696), from: &["sdm_e10", "e10"] };
/// The world material of its outside: solid metal (WMAT_SOLID_METAL, 3 in the name table at 0x4082e4) that people slide down, as all of
/// the wreck's own surface is.
const OUTSIDE: u8 = 3 | MATERIAL_SLIDE;

/// The ship built: what is drawn, and what it stops (corners in the ship's frame, with their world material). The ramp isn't in it
/// (`ramp`), and its guns are a part of their own.
pub struct Ship {
    /// the outside, by the game's material, to be drawn from both sides
    pub hull: Vec<Sheet>,
    /// the windows' glass
    pub glass: Vec<[Vertex; 3]>,
    /// the rooms
    pub faces: Vec<Face<Paint>>,
    /// the whole ship's collision but the ramp's and the turret's
    pub solid: Vec<([Vec3; 3], u8)>,
    /// what holds people alone
    pub blocker: Vec<([Vec3; 3], u8)>,
    /// what it stands on
    pub feet: Vec<Vec3>,
    /// its guns; None where the player's files haven't all of them
    pub turret: Option<Turret>,
    /// what it goes without, with why
    pub lacks: Vec<(&'static str, String)>,
}

/// What has to be read for the ship besides its furniture: what it can't be built without, and behind that what it goes without where it
/// isn't found.
pub fn wants() -> Vec<Want> {
    [WRECK, TROOP_SHIP, pods::RACK].into_iter().chain(turret::wants()).collect()
}

impl Ship {
    /// The ship out of what was read for it (`wants`). An error says what is missing that it can't be built without.
    pub fn read(props: &Props) -> Result<Ship, String> {
        let mesh = |want: Want, what: &str| {
            let of = |name| props.meshes.get(&name).map(|g| &g[..]);
            let why = || props.missing.iter().find(|(thing, _)| *thing == want.thing).map_or("not read", |(_, why)| why);
            match want.thing {
                Thing::Mesh(name) => of(name).ok_or_else(|| format!("no {what}: {}", why())),
                _ => Err(format!("{what} is no mesh")),
            }
        };
        let rack = mesh(pods::RACK, "missile rack");
        let mut ship = Ship::build(mesh(WRECK, "wreck")?, mesh(TROOP_SHIP, "troop ship")?, rack.as_deref().unwrap_or_default())?;
        ship.lacks.extend(rack.err().map(|why| ("rockets", why)));
        match Turret::read(props) {
            Ok(turret) => ship.turret = Some(turret),
            Err(why) => ship.lacks.push(("guns", why)),
        }
        Ok(ship)
    }

    /// The ship without its guns from the drawn geosets of the wreck, of the troop ship's hull and of the missile rack (without those its
    /// pods' tubes are empty). An error says what one lacks: it isn't what it is taken for.
    pub fn build(wreck: &[Geoset], troop_ship: &[Geoset], rack: &[Geoset]) -> Result<Ship, String> {
        let rooms = Rooms::build();
        let hull = hull::Hull::of(wreck, troop_ship, rack, &rooms.cells)?;
        let both_ways = |([a, b, c], material): ([Vec3; 3], u8)| [([a, b, c], material), ([a, c, b], material)];
        let glass = hull.glass.iter().map(|t| (t.map(|c| c.at), WINDOW_GLASS));
        let outside = hull.triangles().map(|t| (t, OUTSIDE)).chain(glass).flat_map(both_ways);
        let solid = outside.chain(rooms.solid(Stops::All).map(|t| (t, HOLLOW_METAL))).collect();
        let blocker = rooms.solid(Stops::People).map(|t| (t, HOLLOW_METAL)).collect();
        let feet = hull.feet();
        let sheets = hull.sheets.into_iter().filter(|s| !s.tris.is_empty()).collect();
        Ok(Ship { hull: sheets, glass: hull.glass, faces: rooms.faces, solid, blocker, feet, turret: None, lacks: vec![] })
    }
}
