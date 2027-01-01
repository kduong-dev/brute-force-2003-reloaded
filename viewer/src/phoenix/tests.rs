//! Checks of the Phoenix (#982), each on two of them: one built from a made-up wreck and a made-up troop ship of a few boxes, which
//! needs none of the game's files and has no furniture, and the one from the player's files with its props in it, where the game's data
//! is there (BF_DATA_DIR, else ../Brute Force/data). Those of the furniture and the grenades' are on that one alone. What they share with
//! the troop ship's is `crate::ship_rooms::checks`.

use std::path::PathBuf;

use bevy::math::{Mat4, Quat, Vec2, Vec3Swizzles};

use super::front::{BED, BELLY, JOINT, OPENING};
use super::hull::{GROUND, SOLES};
use super::props::{furnish, props, CONSOLE_TOPS, SEATS};
use super::rooms::{COCKPIT, DECK, HOLD, REAR, REAR_BAY, SCREENS, SHELF, STANDING, WAY_IN};
use super::*;
use crate::arena::{Arena, Mover};
use crate::bf::character::Game;
use crate::ship_rooms::body::{HEIGHT, RADIUS, STEP_UP};
use crate::ship_rooms::checks::{by_square, eight_ways, every_chair_is_a_seat, geoset, grenades_stay_in, leaning, leap, meet, plate, searched, seats_are_right, sees_out, side_by_side, step, stride, walk, ways, windows_are_glass, Jumps, Search, Site, EVERY, SOME,
                                SOME_ON_A_SLOPE, STRIDE};
use crate::ship_rooms::clip::{area, fan};
use crate::ship_rooms::furniture::{kinds, Furniture, Stock};
use crate::ship_rooms::walls::{Look, Walls, OVERHANG};
use crate::ship_rooms::{ceiling, MOST_LEAN};

/// A ship to check: built, how far its ramp is let down on level ground (rad), and its furniture; and what it's called.
struct Parked {
    name: &'static str,
    ship: Ship,
    down: f32,
    furniture: Furniture<rooms::Room>,
}

/// How far the ramp is let down on level ground.
fn on_level_ground() -> f32 {
    crate::ship_rooms::ramp::turn(ramp::foot, |_| GROUND, ramp::MOST)
}

/// Closed boxes, each from corner to corner, their faces out.
fn boxes(all: &[((f32, f32, f32), (f32, f32, f32))]) -> Vec<[Vec3; 3]> {
    let mut out = Walls::default();
    all.iter().for_each(|&(lo, hi)| out.slab(lo.into(), hi.into(), Look::new(())));
    out.faces.iter().flat_map(|f| fan(&f.points).collect::<Vec<_>>()).collect()
}

/// The pieces of the made-up wreck, by what the ship's builder calls them: a body over the hold, a neck on the front hull's roof, an engine
/// pod, a side pod and the winglet beside that, a box each about where the game's is (numbers of this test's own).
const MADE_UP: [(&str, ((f32, f32, f32), (f32, f32, f32))); 5] = [("body", ((-3.6, -2.4, 0.0), (3.6, 1.0, 12.5))), ("neck", ((-1.3, -0.05, -5.2), (1.3, 1.1, 1.2))), ("engine pod", ((2.0, -1.0, 13.0), (5.0, 2.0, 22.0))),
    ("side pod", ((6.4, -0.8, -7.0), (10.0, 1.6, 1.0))), ("winglet", ((10.4, 0.9, -6.8), (12.8, 1.3, 0.5)))];

/// The made-up wreck's arm: as much of one as the wreck has, with its corners just where `arm` looks for the game's.
fn made_up_arm() -> Vec<[Vec3; 3]> {
    let [bend, end] = [arm::BEND, arm::END].map(|(x, round)| round.map(|(y, z)| Vec3::new(x, y, z)));
    let [r1, r2, r9] = arm::ROOT.map(Vec3::from);
    let along = [0, 1, 2, 5, 6, 7, 8].map(|i| [bend[i], bend[(i + 1) % 9], end[(i + 1) % 9], end[i]]);
    let strips = along.into_iter().chain([[r1, r2, bend[1], bend[0]], [r1, bend[0], bend[8], r9]]);
    strips.flat_map(|[a, b, c, d]| [[a, b, c], [a, c, d]]).chain([[r9, bend[8], bend[7]]]).collect()
}

/// A made-up wreck, laid as the game's lies, but for its piece called `without`.
fn made_up_wreck(without: &str) -> Vec<Geoset> {
    let mut wreck = boxes(&MADE_UP.iter().filter(|p| p.0 != without).map(|p| p.1).collect::<Vec<_>>());
    if without != "arm" {
        wreck.extend(made_up_arm());
    }
    vec![geoset(hull::PLATES, &wreck.iter().map(|t| t.map(hull::laid_down)).collect::<Vec<_>>())]
}

/// A made-up troop ship: what is taken from the game's for the legs, a box each, and something with the ports' material.
fn made_up_troop_ship() -> Vec<Geoset> {
    let parts = boxes(&[((-0.3, -0.98, -17.6), (0.4, 2.6, -16.6)), ((-0.5, -0.98, -17.4), (-0.35, 0.2, -16.7)), ((3.4, -0.94, -1.0), (4.6, 5.0, 0.8)), ((6.0, -0.94, -4.5), (7.5, -0.2, 3.5))]);
    let ports = plate(&[Vec3::new(5.0, 4.0, -9.0), Vec3::new(5.0, 5.0, -9.0), Vec3::new(5.0, 5.0, -3.0)], Vec3::X);
    vec![geoset(1, &parts), geoset(hull::PORTS, &ports)]
}

/// A made-up missile rack: one box each for the body and the nozzle of the missile where the game's has its first.
fn made_up_rack() -> Vec<Geoset> {
    let (middle, _, nose) = pods::ONE;
    let one = |half: f32, x: (f32, f32)| boxes(&[((x.0, middle.x - half, middle.y - half), (x.1, middle.x + half, middle.y + half))]);
    vec![geoset(pods::MISSILE[0], &one(0.15, (-2.5, nose + 1.5))), geoset(pods::MISSILE[1], &one(0.1, (-2.55, -2.5)))]
}

/// The ship out of the made-up meshes.
fn made_up() -> Parked {
    let ship = Ship::build(&made_up_wreck(""), &made_up_troop_ship(), &made_up_rack()).expect("a ship of boxes");
    Parked { name: "made up", ship, down: on_level_ground(), furniture: Furniture::default() }
}

/// The game's own data directory; None (said) where it isn't there.
fn data() -> Option<PathBuf> {
    let dir = std::env::var_os("BF_DATA_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("../Brute Force/data"));
    let there = dir.join(format!("{}.tgz", WRECK.from[0])).is_file();
    if !there {
        eprintln!("no game data at {}: only the made-up ship is checked", dir.display());
    }
    there.then_some(dir)
}

/// The ship out of the game's own files, and one of each kind of prop in it; None without them.
fn read() -> Option<(Stock, Ship)> {
    let dir = data()?;
    let stock = Stock::read(&Game::load(&dir).expect("the game's data").scenery_base(), &dir, kinds(&props()), &wants());
    assert_eq!(stock.props.missing, [], "not found");
    let ship = Ship::read(&stock.props).expect("the ship's meshes");
    assert_eq!(ship.lacks, [], "it goes without");
    Some((stock, ship))
}

/// The same with its ramp down and its furniture in it.
fn real() -> Option<Parked> {
    let (stock, ship) = read()?;
    let furniture = furnish(&stock, &ship);
    assert_eq!(furniture.count, props().len(), "props put down");
    Some(Parked { name: "the game's", furniture, ship, down: on_level_ground() })
}

/// Both ships to check.
fn ships() -> Vec<Parked> {
    std::iter::once(made_up()).chain(real()).collect()
}

/// What is drawn of a ship.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Seen {
    Hull,
    Glass,
    Room,
    Ramp,
    Prop,
}

impl Parked {
    /// The ship as bf_play's play_phoenix.rs puts it on the map: its collision, its guns' at rest, its ramp's turned `down` and its
    /// furniture's, and its blocker with the ramp's and the furniture's; leaning so, its frame turned about its origin. On level ground
    /// (None), or on ground that leans as it does and is so high in its frame.
    fn on(&self, ground: Option<f32>, down: f32, lean: Quat) -> (Arena, u32) {
        let at = Mat4::from_quat(lean);
        let floor = match ground {
            None => Arena::flat(GROUND),
            Some(y) => {
                let field = plate(&[(-60.0, -60.0), (-60.0, 60.0), (60.0, 60.0), (60.0, -60.0)].map(|(x, z)| Vec3::new(x, y, z)), Vec3::Y);
                Arena::flat(-30.0).with_piece(&field.into_iter().map(|t| (t, 0)).collect::<Vec<_>>(), at).0
            }
        };
        let guns = self.ship.turret.as_ref().map(|t| t.solid(0.0, 0.0)).unwrap_or_default();
        let (a, object) = floor.with_piece(&[&self.ship.solid[..], &guns, &ramp::solid(down), &self.furniture.solid].concat(), at);
        (a.with_blocker(&[&self.ship.blocker[..], &ramp::walls(down), &self.furniture.blocker].concat(), at, object, None), object)
    }

    /// The ship on level ground.
    fn arena(&self) -> Arena {
        self.on(None, self.down, Quat::IDENTITY).0
    }

    /// Every drawn triangle, with what it is and whether its back is drawn too.
    fn seen(&self) -> Vec<([Vec3; 3], Seen, bool)> {
        let ours = |faces: &[Face<Paint>], seen: Seen| faces.iter().filter(|f| f.look.drawn.is_some()).flat_map(|f| fan(&f.points).map(|t| (t, seen, f.look.both)).collect::<Vec<_>>()).collect::<Vec<_>>();
        let mut out: Vec<_> = self.ship.hull.iter().flat_map(|s| &s.tris).map(|t| (t.map(|c| c.at), Seen::Hull, true)).collect();
        out.extend(self.ship.glass.iter().map(|t| (t.map(|c| c.at), Seen::Glass, true)));
        out.extend(ours(&self.ship.faces, Seen::Room));
        out.extend(ramp::parts().into_iter().flat_map(|((piece, _), tris)| {
            let at = ramp::pose(piece, self.down);
            tris.into_iter().map(move |t| (t.map(|c| at.transform_point(c.at)), Seen::Ramp, false))
        }));
        out.extend(self.furniture.shapes.parts.iter().flat_map(|p| p.indices.chunks_exact(3).map(|t| ([t[0], t[1], t[2]].map(|i| Vec3::from(p.positions[i as usize])), Seen::Prop, false))));
        out
    }

    /// Whether a look goes into the recess of the console in the hold's rear wall, which without furniture is a hole.
    fn into_the_recess(&self, o: Vec3, d: Vec3) -> bool {
        let p = o + d * ((HOLD.0 - o.z) / d.z);
        self.furniture.count == 0 && d.z > 0.0 && (REAR_BAY.0..REAR_BAY.1).contains(&p.x) && (DECK + SCREENS.0..DECK + SCREENS.1).contains(&p.y)
    }
}

/// How wide (half) the ship is inside at `z`, for one at height `y`, and up to what height: the cockpit as far as its windows' glass, the
/// cabin, the way into the hold, or the hold, over its shelves or between the walls under them.
fn room_at(y: f32, z: f32) -> (f32, f32) {
    if z < JOINT {
        let [_, front, side, _] = cockpit::GLASS.corners(y);
        (front.lerp(side, ((z - front.z) / (side.z - front.z)).min(1.0)).x, rooms::PIT.high.1)
    } else if z < WAY_IN.1 {
        let s = if z < REAR { rooms::lining(z) } else { rooms::way_in(z) };
        (s.half(y), s.ceiling().y)
    } else {
        (if y < SHELF.1 { WAY_IN.0 } else { SHELF.0 }, HOLD.1)
    }
}

impl Site for Parked {
    fn name(&self) -> &str {
        self.name
    }

    fn leaning(&self, lean: Quat) -> (Arena, u32) {
        self.on(None, self.down, lean)
    }

    fn drawn(&self) -> Vec<[Vec3; 3]> {
        self.seen().into_iter().map(|t| t.0).collect()
    }

    /// (Inside the rooms, as far as the recesses of the consoles go.)
    fn inside(&self, p: Vec3) -> f32 {
        let (half, high) = room_at(p.y, p.z);
        [half - p.x.abs(), p.y - BELLY, high - p.y, p.z - cockpit::GLASS.corners(p.y)[0].z, HOLD.0 + SCREENS.2 - p.z].into_iter().fold(f32::MAX, f32::min)
    }

    fn aboard(&self, p: Vec3) -> bool {
        p.y > DECK - 0.1
    }

    /// (Over the front edge of the opening, where there is no rail, from in front of it or from on the ramp, and down on the ramp or over its
    /// side.)
    fn leaves(&self, from: Vec3, to: Vec3) -> bool {
        (from.z < OPENING.1 + RADIUS || from.x.abs() < OPENING.0 && from.z < OPENING.2) && to.z > OPENING.1 && to.x.abs() < 4.0
    }

    fn by_the_ramp(&self, p: Vec3) -> bool {
        p.x.abs() <= 1.6 && (OPENING.1 - 0.1..3.0).contains(&p.z)
    }

    fn through_the_ramp(&self, from: Vec3, way: Vec3, far: f32) -> bool {
        let ((half, front, back), low) = (OPENING, BELLY - 0.1);
        (0..=(far.min(60.0) / 0.05) as usize).map(|k| from + way * (k as f32 * 0.05)).any(|p| p.x.abs() < half + 0.05 && (low..DECK + 0.05).contains(&p.y) && (front - 0.05..back + 0.05).contains(&p.z))
    }

    /// (There is no edge to step off.)
    fn drop(&self, _p: Vec3) -> Option<f32> {
        None
    }
}

/// Places in every room (x, y, z), at the height of people's eyes and of the camera behind them: in the cabin on both sides of the ramp and at
/// both its ends, over the steps, behind the pilots, over their seats and at the windows, in the way into the hold, and in the hold.
const PLACES: [(f32, f32, f32); 19] = [(2.0, -0.8, -9.9), (-2.4, -0.7, -7.5), (0.0, -1.5, -6.5), (1.35, -1.5, -5.0), (-1.35, -1.2, -3.0), (0.0, -0.8, -3.5), (1.6, -1.4, -2.0), (-1.2, -1.6, -0.6), (0.0, -1.4, -7.4), (0.0, -0.8, -8.0), (-1.4, -0.9, -8.0),
    (0.95, -1.1, -8.7), (0.0, -1.1, -9.3), (0.0, -1.5, 0.6), (-0.1, -1.6, 2.9), (0.0, -1.3, 4.4), (-0.8, -1.4, 5.9), (0.5, -1.7, 5.8), (1.9, -0.4, 5.2)];

/// The ship is put together out of what it is made for: the made-up one stands on three legs, as the game's does, all the corners it stands
/// on within its feet's height of the ground, and its ramp comes down to that. One that lacks a piece is told, and which.
#[test]
fn the_ship_is_whole() {
    for Parked { name, ship, down, furniture } in ships() {
        let (lo, hi) = ship.feet.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        println!("{name}: stands on {} corners, from {lo:.2} to {hi:.2}; its ramp down by {:.1} degrees; {} props", ship.feet.len(), down.to_degrees(), furniture.count);
        let all = ship.hull.iter().flat_map(|s| s.tris.iter().flatten()).map(|c| c.at);
        let (least, most) = all.fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)));
        println!("{name}: its outside is from {least:.2} to {most:.2}");
        assert!(lo.y > SOLES - 0.05 && hi.y < GROUND + 0.1, "{name}: its feet are from {:.2} to {:.2}, the ground is {GROUND:.2}", lo.y, hi.y);
        assert!(lo.x < -4.0 && hi.x > 4.0 && lo.z < -9.0 && hi.z > 7.0, "{name}: it stands from {lo:.1} to {hi:.1}");
        assert!((ramp::foot(down).y - GROUND).abs() < 0.05 && down < ramp::MOST - 0.05, "{name}: the ramp's foot at {:.2}", ramp::foot(down));
    }
    for what in MADE_UP.map(|p| p.0).into_iter().chain(["arm"]) {
        assert_eq!(Ship::build(&made_up_wreck(what), &made_up_troop_ship(), &made_up_rack()).err(), Some(format!("the wreck has no {what}")));
    }
    assert_eq!(Ship::build(&made_up_wreck(""), &[], &[]).err().as_deref(), Some("the troop ship has no legs"));
}

/// Nothing of the ship is open: from places in every room, whatever way one looks, the first thing met is a face of the rooms, a prop or a
/// window, but through the ramp's opening, and none of the rooms' faces from behind. And from outside, all round, nothing of the rooms is
/// seen but through those two, and none of their backs, which aren't drawn: one would look through the hull there.
#[test]
fn nothing_is_seen_through_the_ship() {
    for parked in ships() {
        let (tris, name) = (parked.seen(), parked.name);
        // (the first thing seen, and the first back of the rooms that isn't)
        let first = |o: Vec3, d: Vec3| {
            let (mut seen, mut back) = ((f32::MAX, Seen::Hull), f32::MAX);
            for (t, what, both) in &tris {
                match meet(t, o, d) {
                    Some((far, front)) if (front || *both) && far < seen.0 => seen = (far, *what),
                    Some((far, false)) if *what == Seen::Room && !*both => back = back.min(far),
                    _ => {}
                }
            }
            (seen, back)
        };
        let looks: Vec<(Vec3, Vec3)> = PLACES.iter().flat_map(|&o| ways(900).map(move |d| (Vec3::from(o), d))).collect();
        let open: Vec<String> = side_by_side(&looks, |(o, d)| {
            let ((far, seen), back) = first(o, d);
            let wrong = (seen == Seen::Hull || back < far - 0.005) && !parked.through_the_ramp(o, d, far.min(back)) && !parked.into_the_recess(o, d);
            wrong.then(|| format!("from {o:.2} toward {d:.2}: {seen:?} at {:.2}, a back at {:.2}", o + d * far.min(60.0), o + d * back.min(60.0)))
        }).into_iter().flatten().collect();
        assert!(open.is_empty(), "{name}: {} of {} looks go out of the rooms or meet a face from behind, the first of them:\n{}", open.len(), looks.len(), open[..open.len().min(12)].join("\n"));
        // (from 60 places on a sphere of 40 m, each looking at the box round the rooms in a grid)
        let round: Vec<(Vec3, Vec3)> = ways(60).flat_map(|w| (0..9).flat_map(move |i| (0..6).flat_map(move |j| (0..21).map(move |k| {
            let o = Vec3::new(0.0, -2.0, -2.0) + w * 40.0;
            (o, (Vec3::new(-2.9 + i as f32 * 0.725, -3.2 + j as f32 * 0.62, -9.9 + k as f32 * 0.83) - o).normalize())
        })))).collect();
        let shown: Vec<String> = side_by_side(&round, |(o, d)| {
            let ((far, seen), back) = first(o, d);
            let wrong = (matches!(seen, Seen::Room | Seen::Prop) || back < far - 0.005) && !parked.through_the_ramp(o, d, far.min(back) + 0.2);
            wrong.then(|| format!("from {o:.1} toward {d:.2}: {seen:?} at {:.2}, a back at {:.2}", o + d * far.min(90.0), o + d * back.min(90.0)))
        }).into_iter().flatten().collect();
        assert!(shown.is_empty(), "{name}: {} of {} looks from outside meet a room, the first of them:\n{}", shown.len(), round.len(), shown[..shown.len().min(12)].join("\n"));
    }
}

/// What is seen first of `tris` from `o` that way, and how far off: a face from its front, or from behind where its back is drawn too.
fn sight(tris: &[([Vec3; 3], Seen, bool)], o: Vec3, d: Vec3) -> Option<(f32, Seen)> {
    tris.iter().filter_map(|(t, what, both)| meet(t, o, d).filter(|m| m.1 || *both).map(|m| (m.0, *what))).min_by(|a, b| a.0.total_cmp(&b.0))
}

/// Shut, the ramp is a part of the cabin's floor and of the belly (#1043): its top is level with the one, the plate under it with the other and has
/// the picture that goes on there; what of it goes in under the floor clears the bed it lies in by half a centimetre; and nowhere round it or at
/// its hinge does anyone look past it: what is seen from under the ship is no higher than the floor, and what is seen from over it no lower than the belly.
#[test]
fn the_shut_ramp_closes_the_opening() {
    let parts = ramp::parts();
    let corners = |coat: ramp::Coat| parts.iter().filter(move |((_, c), _)| *c == coat).flat_map(|(_, tris)| tris.iter().flatten());
    // (its floor is in two heights: the upper part level with the deck, up to where it goes down under the floor behind it)
    for c in corners(ramp::Coat::Grate) {
        let lower = c.at.z > OPENING.2;
        assert!(if lower { c.at.y < BED.3 - 0.02 } else { (c.at.y - DECK).abs() < 1e-4 }, "its floor is at {:.3}", c.at);
    }
    for c in corners(ramp::Coat::Plates) {
        assert!((c.at.y - BELLY).abs() < 1e-4, "its underside is at {:.3}", c.at);
    }
    let (half, end, ledge, high) = BED;
    for c in parts.values().flatten().flatten().map(|c| c.at).filter(|p| p.z > OPENING.2 + 0.001) {
        let under = if c.x.abs() > OPENING.0 { ledge } else { high };
        assert!(c.x.abs() < half - 0.005 && c.z < end - 0.005 && c.y < under - 0.0045, "it touches its bed at {c:.3}");
    }
    for mut parked in ships() {
        parked.down = 0.0;
        let (tris, name) = (parked.seen(), parked.name);
        // (the belly's picture goes on across its edge, on both sides of the ship and of the seam where the hold's begins)
        let plates: Vec<_> = parked.ship.hull.iter().filter(|s| s.material == hull::PLATES).flat_map(|s| &s.tris).filter(|t| t.iter().all(|c| (c.at.y - BELLY).abs() < 1e-3)).copied().collect();
        let on = |tris: &[[Vertex; 3]], x: f32, z: f32| tris.iter().find_map(|t| {
            let o = Vec3::new(x, BELLY - 1.0, z);
            meet(&t.map(|c| c.at), o, Vec3::Y)?;
            // (the picture is laid flat: the same in every corner's terms)
            let [a, b, c] = t;
            let (ab, ac, p) = ((b.at - a.at).xz(), (c.at - a.at).xz(), Vec2::new(x, z) - a.at.xz());
            let whole = ab.perp_dot(ac);
            let (u, v) = (p.perp_dot(ac) / whole, ab.perp_dot(p) / whole);
            Some(a.uv + (b.uv - a.uv) * u + (c.uv - a.uv) * v)
        });
        let under = &parts[&(ramp::Piece::Leaf, ramp::Coat::Plates)];
        for (side, z) in [1.0, -1.0].into_iter().flat_map(|side| [-5.5, -3.0, -0.4, 0.3, 1.2].map(|z| (side, z))) {
            let (ours, theirs) = (on(under, side * 0.85, z).expect("the ramp's"), on(&plates, side * 0.875, z).expect("the belly's"));
            assert!(ours.distance(theirs) < 0.01, "{name}: the picture at {side:+.0}, {z:.1} is at {ours:.3} on the ramp and at {theirs:.3} on the belly");
        }
        let past: Vec<String> = (0..=20).flat_map(|i| (0..=82).map(move |k| Vec2::new(-0.9 + 0.09 * i as f32, -6.1 + 0.0925 * k as f32))).flat_map(|p| {
            let through = Vec3::new(p.x, (DECK + BELLY) / 2.0, p.y);
            [(0.0, 0.0), (0.5, 0.0), (-0.5, 0.0), (0.0, 0.7), (0.0, -0.7), (0.3, 0.4), (-0.3, -0.4)].map(|(x, z)| (through, Vec3::new(x, 1.0, z).normalize()))
        }).filter_map(|(through, up)| {
            let (from_under, from_over) = (sight(&tris, through - up * 1.5, up), sight(&tris, through + up * 0.8, -up));
            let (high, low) = (from_under.map(|s| through.y + up.y * (s.0 - 1.5)), from_over.map(|s| through.y + up.y * (0.8 - s.0)));
            let wrong = high.is_none_or(|y| y > DECK - 0.001) || low.is_none_or(|y| y < BELLY - 0.001);
            wrong.then(|| format!("through {through:.2} toward {up:.2}: from under {from_under:?} at {high:.3?}, from over {from_over:?} at {low:.3?}"))
        }).collect();
        assert!(past.is_empty(), "{name}: {} looks go past the shut ramp, the first of them:\n{}", past.len(), past[..past.len().min(12)].join("\n"));
    }
}

/// However far it is down the ramp hangs on its pistons: each cylinder's upper end stays on its post, each rod's end at its lugs, and the rod goes in
/// at least 5 cm into the cylinder, along its middle, and not out at its other end. It is let down all the way, softly: over its last tenth of the time it goes the
/// least.
#[test]
fn the_ramp_hangs_on_its_pistons() {
    let (((x, y, z), long, rod), side) = (ramp::PISTON, 1.0);
    let parts = ramp::parts();
    // (the far end of the rod, from the lug on)
    let lug = ramp::pose(ramp::Piece::Leaf, 0.0).transform_point(Vec3::new(side * x, -3.025, -3.05));
    for k in 0..=100 {
        let down = ramp::MOST * k as f32 / 100.0;
        let [leaf, cylinders, rods] = [ramp::Piece::Leaf, ramp::Piece::Cylinders, ramp::Piece::Rods].map(|piece| ramp::pose(piece, down));
        let post = Vec3::new(side * x, y, z);
        let along = (lug - post).normalize();
        let (top, way) = (cylinders.transform_point(post), cylinders.rotation * along);
        let (end, inner) = (rods.transform_point(lug), rods.transform_point(lug - along * rod));
        assert!(top.distance(post) < 1e-4 && end.distance(leaf.transform_point(lug)) < 1e-4, "down {down:.2}: at {top:.3} and {end:.3}");
        for p in [end, inner] {
            let off = (p - post) - way * (p - post).dot(way);
            assert!(off.length() < 1e-3, "down {down:.2}: the rod is {:.4} m off the cylinder's middle at {p:.3}", off.length());
        }
        let deep = long - (inner - post).dot(way);
        assert!(deep > 0.05 && (inner - post).dot(way) > 0.0 && (end - post).dot(way) > long, "down {down:.2}: the rod is {deep:.2} m in its cylinder");
    }
    // (nothing of the leaf is in the way of what goes with the pistons: they stay over its floor)
    for (piece, tris) in parts.iter().filter(|((p, _), _)| *p != ramp::Piece::Leaf).map(|((p, _), t)| (*p, t)) {
        for down in [0.0, 0.2, 0.47, ramp::MOST] {
            let back = ramp::pose(ramp::Piece::Leaf, down).compute_affine().inverse();
            for c in tris.iter().flatten().map(|c| back.transform_point3(ramp::pose(piece, down).transform_point(c.at))) {
                assert!(c.z < OPENING.1 || c.y > DECK + 0.1, "down {down:.2}: {piece:?} is in the leaf at {c:.3}");
            }
        }
    }
    let way: Vec<f32> = (0..=100).map(|k| ramp::laid_down(k as f32 / 100.0)).collect();
    assert!(way[0] == 0.0 && way[100] == 1.0 && way.windows(2).all(|w| w[1] > w[0]));
    let steps: Vec<f32> = way.chunks_exact(10).map(|w| w[9] - w[0]).collect();
    assert!(steps[..9].iter().all(|s| *s > steps[9]) && way[100] - way[90] < 0.02, "{steps:.3?}");
}

/// The lit square of the ramp's switch is where the game has it on the panel on the hold's left wall (#1043), no corner of it farther from its middle than
/// bf_play takes for one (play_ship_gear.rs `switch`), and it faces into the room.
#[test]
fn the_switch_is_where_the_panel_has_it() {
    let Some((stock, _)) = read() else { return };
    let panel = props().into_iter().find(|p| p.kind.name == "wall panel" && p.at.x < 0.0).expect("the panel");
    let shapes = stock.furnish(&[panel], std::iter::empty(), |_, _| (0.0, 1.0)).shapes;
    let square = shapes.parts.iter().find(|p| p.look.1 == 0x0D0B_1E6D).expect("its square");
    let corners: Vec<Vec3> = square.indices.iter().map(|&i| Vec3::from(square.positions[i as usize])).collect();
    let (lo, hi) = corners.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
    let middle = (lo + hi) / 2.0;
    println!("the square is from {lo:.4} to {hi:.4}, its middle at {middle:.4}");
    assert!(middle.distance(props::SWITCH) < 0.005, "its middle is at {middle:.4}");
    assert!(corners.iter().all(|c| c.distance(middle) < 0.115));
    assert!(square.indices.iter().all(|&i| square.normals[i as usize][0] > 0.9));
}

/// What a shot, a grenade or the camera meets in the rooms is what is seen there: from places in every room, whatever way one looks, what a
/// ray meets of the collision is no farther than 5 cm behind the first solid thing drawn and no nearer than 5 cm in front of the first thing
/// drawn at all, unless it is the slope that stands for the steps. The rooms alone: a prop's own surface is the game's, coarser than what
/// is drawn of it.
#[test]
fn a_shot_meets_what_is_seen() {
    for mut parked in ships() {
        parked.furniture = Furniture::default();
        let (a, name) = (parked.arena(), parked.name);
        let faces = |wanted: fn(&Face<Paint>) -> bool| parked.ship.faces.iter().filter(|f| wanted(f)).flat_map(|f| fan(&f.points).collect::<Vec<_>>()).collect::<Vec<_>>();
        let drawn = parked.drawn();
        let outside = parked.seen().into_iter().filter(|t| matches!(t.1, Seen::Hull | Seen::Glass)).map(|t| t.0).collect();
        let solid = [faces(|f| f.look.drawn.is_some() && f.look.stops == Stops::All), outside].concat();
        let slopes = faces(|f| f.look.drawn.is_none() && f.look.stops == Stops::All);
        let nearest = |tris: &[[Vec3; 3]], o: Vec3, d: Vec3| tris.iter().filter_map(|t| meet(t, o, d)).map(|m| m.0).fold(f32::MAX, f32::min);
        let looks: Vec<(Vec3, Vec3)> = PLACES.iter().flat_map(|&o| ways(1500).map(move |d| (Vec3::from(o), d))).collect();
        let wrong: Vec<String> = side_by_side(&looks, |(o, d)| {
            let (first, wall, slope) = (nearest(&drawn, o, d), nearest(&solid, o, d), nearest(&slopes, o, d));
            if parked.through_the_ramp(o, d, first) || parked.into_the_recess(o, d) {
                return None;
            }
            let stopped = |on: f32| a.ray_normal(o + d * on, d, 60.0).map_or(f32::MAX, |h| h.0 + on);
            let mut hit = stopped(0.0);
            if hit > wall + 0.05 {
                // (the arena's ray looks into its grid every half cell and now and then steps over the corner of one with the wall in it, on
                // any map: found from another start on the way)
                let step = 1.0 / d.xz().length().max(0.02);
                hit = (1..=50).map(|k| k as f32 / 50.0 * step).filter(|&on| on < wall).map(stopped).fold(hit, f32::min);
            }
            let right = hit <= wall + 0.05 && (hit >= first - 0.05 || (hit - slope).abs() < 0.01);
            (!right).then(|| format!("from {o:.1}: stopped at {:.2}, a wall drawn at {:.2}, the first thing at {:.2}", o + d * hit.min(60.0), o + d * wall.min(60.0), o + d * first.min(60.0)))
        }).into_iter().flatten().collect();
        assert!(wrong.is_empty(), "{name}: {} looks, the first of them:\n{}", wrong.len(), wrong[..wrong.len().min(12)].join("\n"));
    }
}

/// The two pilots see the world ahead through all of the front window over their consoles (`sees_out`), at least 18 degrees down and 10 up.
#[test]
fn the_pilots_see_out() {
    let Some(parked) = real() else { return };
    for seat in &SEATS[..2] {
        sees_out(&parked, seat, &cockpit::window(), &parked.ship.glass);
        for eye in seat.eyes() {
            let [low, high] = cockpit::window().seen(eye).map(|p| p.y.atan().to_degrees());
            assert!(low < -18.0 && high > 10.0, "{}: from {eye:.3} he sees from {low:.1} to {high:.1} degrees", seat.name);
        }
    }
}

/// The consoles are at the foot of the pilots' view: the tops of those before them and between them are where `CONSOLE_TOPS` says, and in the picture as they
/// look straight ahead. (But for eyes that are the highest and the furthest ahead at once, which nobody's are: bf_play's play_vehicle_eyes.rs `WINDSCREEN`.)
#[test]
fn the_consoles_are_at_the_foot_of_the_view() {
    /// The lower edge of the picture as one looks straight ahead (the tangent of 27.7 degrees: bf_play's play.rs FOV_Y).
    const FOOT: f32 = 0.525;
    let Some((stock, _)) = read() else { return };
    let (top, far) = CONSOLE_TOPS;
    let mut all = 0;
    for p in props().into_iter().filter(|p| p.kind == crate::ship_rooms::kinds::CONSOLE && p.at.x.abs() < SEATS[1].at.x + 0.1) {
        let alone = stock.furnish(&[p], std::iter::empty(), |_, _| (0.0, 1.0));
        let corners: Vec<Vec3> = alone.shapes.parts.iter().flat_map(|p| &p.positions).map(|p| Vec3::from(*p)).collect();
        let high = corners.iter().map(|c| c.y).fold(f32::MIN, f32::max);
        let edge = corners.iter().filter(|c| c.y > high - 0.002).map(|c| c.z).fold(f32::MAX, f32::min);
        println!("the console at {:.2} is {high:.4} high, as far as {edge:.4}", p.at);
        assert!((high - top).abs() < 0.002 && (edge - far).abs() < 0.002, "the console at {:.2} is {high:.4} high, as far as {edge:.4}", p.at);
        all += 1;
    }
    assert_eq!(all, 4);
    for seat in &SEATS[..2] {
        for eye in &seat.eyes()[..3] {
            let down = (eye.y - top) / (eye.z - far);
            println!("{}: from {eye:.3} they begin {:.1} degrees down", seat.name, down.atan().to_degrees());
            assert!(down < FOOT - 0.03, "{}: from {eye:.3} they begin {:.1} degrees down", seat.name, down.atan().to_degrees());
        }
    }
}

/// Nothing of the ship is before the pilots' front window, neither her nose nor the guns under it, wherever those are turned: whatever way they look out through
/// it over its lip, there is the world.
#[test]
fn the_nose_is_out_of_the_pilots_sight() {
    /// Just before the lip (z).
    const LIP: f32 = -10.91;
    let Some((_, ship)) = read() else { return };
    let guns = ship.turret.as_ref().expect("the game's turret");
    let near = |t: &[Vec3; 3]| t.iter().any(|c| c.z < SEATS[0].at.z);
    let hull: Vec<[Vec3; 3]> = ship.hull.iter().flat_map(|s| &s.tris).map(|t| t.map(|c| c.at)).filter(near).collect();
    let poses = (-3..=3).flat_map(|k| [turret::TILT.0, 0.0, turret::TILT.1].map(|tilt| (k as f32 / 3.0 * turret::TURN, tilt)));
    let guns = poses.flat_map(|(turn, tilt)| guns.pieces.iter().flat_map(move |p| {
        let at = turret::placed(p.joint, turn, tilt);
        p.drawn.iter().flat_map(|s| &s.tris).map(move |t| t.map(|c| at.transform_point(c.at)))
    }));
    let all: Vec<[Vec3; 3]> = hull.into_iter().chain(guns).collect();
    let (low, high) = cockpit::GLASS.high;
    let window = crate::ship_rooms::seats::Window { foot: (low, cockpit::window().top.1), ..cockpit::window() };
    assert_eq!(window.top.0, high);
    let looks: Vec<(Vec3, Vec3)> = SEATS[..2].iter().flat_map(|s| s.eyes()).flat_map(|eye| {
        let [low, high] = window.seen(eye);
        (0..=60).flat_map(move |i| (0..=40).map(move |j| (eye, (low + (high - low) * Vec2::new(i as f32 / 60.0, j as f32 / 40.0)).extend(-1.0).normalize())))
    }).collect();
    let met: Vec<String> = side_by_side(&looks, |(eye, way)| {
        let far = all.iter().filter_map(|t| meet(t, eye, way)).map(|m| m.0).fold(f32::MAX, f32::min);
        let at = eye + way * far.min(60.0);
        (far < 60.0 && at.z < LIP).then(|| format!("from {eye:.2} {:.1} degrees down: {at:.2}", (-way.y / -way.z).atan().to_degrees()))
    }).into_iter().flatten().collect();
    let first = met[..met.len().min(12)].join("\n");
    assert!(met.is_empty(), "{} of {} looks out of the front window meet the ship before it, the first of them:\n{first}", met.len(), looks.len());
}

/// A shot at a window sounds like one at glass, from the cockpit and from outside.
#[test]
fn the_windows_are_glass() {
    for parked in ships() {
        windows_are_glass(parked.name, &parked.arena(), &parked.ship.solid, &parked.ship.glass);
    }
}

/// The furniture stands in the rooms and floats nowhere: every prop comes down to the floor or the shelf under it, a lamp up to the ceiling
/// over it, and what is on a wall to that, or into them, and none is off them by more than 3 cm. No corner of what is drawn of it is out of
/// the rooms by more than the frame of the door is, which stands half in the wall.
#[test]
fn the_furniture_stands_in_the_rooms() {
    let Some((stock, ship)) = read() else { return };
    let cells = rooms::Rooms::build().cells;
    let out_of = |p: Vec3| cells.iter().map(|c| c.0.iter().map(|h| h.n.dot(p) - h.d).fold(0.0, f32::max)).fold(f32::MAX, f32::min);
    let walls: Vec<[Vec3; 3]> = ship.faces.iter().filter(|f| f.look.drawn.is_some()).flat_map(|f| fan(&f.points).collect::<Vec<_>>()).collect();
    for p in props() {
        let alone = stock.furnish(&[p], std::iter::empty(), |_, _| (0.0, 1.0));
        let corners: Vec<Vec3> = alone.shapes.parts.iter().flat_map(|p| &p.positions).map(|p| Vec3::from(*p)).collect();
        let (lo, hi) = corners.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        // (which way it is held from: a crate on a shelf is placed by its middle too, but rests on that)
        let to = match p.kind.name {
            "lamp" => Vec3::Y,
            "wall lamp" => Vec3::Z,
            "wall panel" | "open panel" => Vec3::X * p.at.x.signum(),
            _ => Vec3::NEG_Y,
        };
        // (from in front of the rear wall: the console in that stands half in its recess)
        let middle = (lo + hi) / 2.0;
        let middle = middle.with_z(middle.z.min(HOLD.0 - 0.05));
        let wall = walls.iter().filter_map(|t| meet(t, middle, to)).map(|m| m.0).fold(f32::MAX, f32::min);
        let off = wall - (hi - lo).dot(to.abs()) / 2.0;
        let farthest = corners.iter().map(|c| (out_of(*c), *c)).fold((0.0, Vec3::ZERO), |a, b| if b.0 > a.0 { b } else { a });
        println!("{} at {:.2}: {:+.3} m off what holds it, {:.2} m into a wall at most, at {:.2}", p.kind.name, p.at, off, farthest.0, farthest.1);
        assert!(off < 0.03 && farthest.0 < 0.2, "the {} at {:.2} is {off:+.3} m off what holds it, and {:.2} m in a wall at {:.2}", p.kind.name, p.at, farthest.0, farthest.1);
    }
}

/// Every archive a prop's row names has it, its mesh and its collision surface, and so do those of the pieces the ship itself is made of, so
/// that a player whose first one can't be read has it from the next.
#[test]
fn every_archive_named_has_the_prop() {
    let Some(dir) = data() else { return };
    let base = Game::load(&dir).expect("the game's data").scenery_base();
    for n in 0..5 {
        let from = |all: &'static [&'static str]| all.get(n..=n).unwrap_or(all);
        let named = kinds(&props()).into_iter().map(|k| crate::ship_rooms::furniture::Kind { from: from(k.from), ..k }).collect();
        let ours: Vec<Want> = wants().into_iter().map(|w| Want { from: from(w.from), ..w }).collect();
        let stock = Stock::read(&base, &dir, named, &ours);
        println!("the {n}. choices: {}", stock.props.summary());
        assert_eq!(stock.props.missing, [], "the {n}. choices");
    }
}

/// The way through every room, from the ground behind the ramp and back to it, between the furniture: up the ramp, along the seats on the
/// right to the back of the cabin, into the hold to the door and the consoles, back along the seats on the left, up the steps and from side
/// to side behind the pilots, and out.
fn through_the_ship() -> Vec<(f32, f32, f32)> {
    let (front, back) = ((0.0, -6.6, DECK), (0.0, -0.6, DECK));
    let hold = [(-0.1, 0.0, DECK), (-0.1, 4.0, DECK)];
    let mut route = vec![front, (1.33, -6.5, DECK), (1.33, -0.9, DECK), back];
    route.extend(hold);
    route.extend([(-0.75, 6.0, DECK), (0.5, 6.0, DECK), (0.5, 4.7, DECK), (-0.9, 4.7, DECK), (-0.1, 4.0, DECK), (-0.1, 0.0, DECK)]);
    route.extend([back, (-1.33, -0.9, DECK), (-1.33, -6.5, DECK), front]);
    route.extend([(0.0, -7.8, STANDING), (1.9, -7.8, STANDING), (-1.9, -7.8, STANDING), (0.0, -7.8, STANDING), front, (0.0, 3.5, GROUND)]);
    route
}

/// A body walks up the ramp, through every room and all the way back out: it falls, sticks and stands in a solid nowhere.
#[test]
fn a_body_walks_through_the_ship() {
    for parked in ships() {
        let out = walk(&parked.arena(), Vec3::new(0.0, GROUND, 3.5), &through_the_ship());
        assert!(out.is_ok(), "{}: {}", parked.name, out.unwrap_err());
    }
}

/// Whoever runs along the cabin beside the ramp's opening gets from one end of it to the other without steering round the rails' corners or
/// what stands along the sides, though he starts a little out of line, however the ship leans. (Whoever pushes nearly square against the
/// rails' rear side is held there, as by any wall: the sweep takes the corner for a wall from 4 cm before it.)
#[test]
fn a_straight_run_gets_past_the_rails() {
    let leans: Vec<Quat> = [2.0, 4.0, MOST_LEAN].into_iter().flat_map(|degrees| (0..8).map(move |k| leaning(Quat::from_rotation_y(k as f32 * std::f32::consts::FRAC_PI_4) * Vec3::Z, degrees))).chain([Quat::IDENTITY]).collect();
    let mut all = vec![];
    for parked in ships() {
        let stuck: Vec<String> = side_by_side(&leans, |lean| {
            let (a, mut out) = (parked.leaning(lean).0, vec![]);
            // (how far from the middle he starts, behind the rails and in front of them)
            for (side, k, (z, end)) in [1.0, -1.0].into_iter().flat_map(|side| (9..=13).map(move |k| (side, k, (-0.6, -6.5))).chain((11..=13).map(move |k| (side, k, (-6.6, -0.9))))) {
                let (from, to) = (Vec3::new(side * 0.1 * k as f32, DECK, z), Vec3::new(side * 1.33, DECK, end));
                let (mut at, goal, mut strides) = (lean * from, (lean * to).xz(), 0);
                while at.xz().distance(goal) > 0.2 {
                    let was = at;
                    at = step(&a, at, goal).unwrap_or_else(|e| panic!("{}: from {from:.2}: {e}", parked.name));
                    strides += 1;
                    if at.distance(was) < 0.001 || strides > 400 {
                        let (axis, angle) = lean.to_axis_angle();
                        out.push(format!("leaning {:.0} degrees about {axis:.1}, from {from:.2} to {to:.2} he gets no farther than {:.2}", angle.to_degrees(), lean.inverse() * at));
                        break;
                    }
                }
            }
            out
        }).into_iter().flatten().collect();
        println!("{}: {} runs stuck", parked.name, stuck.len());
        all.extend(stuck.into_iter().map(|run| format!("{}: {run}", parked.name)));
    }
    assert!(all.is_empty(), "{}", all.join("\n"));
}

/// The door at the back of the hold stands shut: its leaves are where the game's own door has them with its joints at rest, and each
/// reaches past the line they meet at into the other.
#[test]
fn the_door_is_shut() {
    /// The game's door, and the names of its frame, its left leaf and its right one.
    const GAMES: (u32, [u32; 3]) = (0x09F4_2AD8, [0x1268_8F2D, 0xF33D_A147, 0x03E7_45FD]);
    let Some(dir) = data() else { return };
    let mut game = Game::load(&dir).expect("the game's data").scenery_base();
    game.load_scenery(&dir, "m08_a").expect("m08_a");
    let door = crate::bf::weapon::WeaponModel::load(&game, GAMES.0).expect("the door");
    let [frame, left, right] = GAMES.1.map(|name| {
        let p = door.parts.iter().find(|p| p.name == name).expect("a part of the door");
        p.geosets.iter().flat_map(|g| &g.positions).fold((Vec3::MAX, Vec3::MIN), |(lo, hi), q| (lo.min(p.offset + Vec3::from(*q)), hi.max(p.offset + Vec3::from(*q))))
    });
    let foot = |(lo, hi): (Vec3, Vec3)| ((lo + hi) / 2.0).with_y(lo.y);
    for ((kind, at), leaf) in props::LEAVES.iter().zip([left, right]) {
        let games = foot(leaf) - foot(frame);
        assert!(games.abs_diff_eq(*at, 0.002), "the {}: the game has it at {games:.4}, not {at:.4}", kind.name);
    }
    assert!(left.1.x > right.0.x, "the left leaf ends at {:.3}, the right one at {:.3}", left.1.x, right.0.x);
}

/// How the ship and its ramp stand for the ramp's checks: level or leaning up to MOST_LEAN with each side down, and the ground there from
/// 0.65 m lower than under its feet, as far as the ramp goes, to 0.25 higher (from 0.3 on the belly behind the opening is too near to the
/// flatter ramp for a head); its ramp let down to that: the lean, how high the ground is in its frame, and the ramp's turn.
fn on_all_grounds() -> Vec<(Quat, f32, f32)> {
    let slopes = [3.0, MOST_LEAN].into_iter().flat_map(|degrees| [Vec3::NEG_Z, Vec3::Z, Vec3::NEG_X, Vec3::X].map(|down| leaning(down, degrees)));
    std::iter::once(Quat::IDENTITY).chain(slopes).flat_map(|lean| [-0.65, -0.3, 0.0, 0.15, 0.25].map(|up| {
        let ground = GROUND + up;
        (lean, ground, crate::ship_rooms::ramp::turn(ramp::foot, |_| ground, ramp::MOST))
    })).collect()
}

/// What a case of `on_all_grounds` is called.
fn case(name: &str, (lean, ground, down): (Quat, f32, f32)) -> String {
    format!("{name}, leaning {:.0} degrees, the ground {:+.2} m, the ramp down {:.0} degrees", lean.angle_between(Quat::IDENTITY).to_degrees(), ground - GROUND, down.to_degrees())
}

/// Whoever walks up the ramp gets aboard wherever across it he starts, straight on or pressed to a side, however the ground lies, and
/// down it again to the ground. Only from its very edge, or pressed to a side low on it, he comes off it beside it.
#[test]
fn the_ramp_takes_everybody_aboard() {
    for parked in ships() {
        let ways = side_by_side(&on_all_grounds(), |how| {
            let ((lean, ground, down), name) = (how, case(parked.name, how));
            let (a, foot) = (parked.on(Some(ground), down, lean).0, ramp::foot(down));
            let slope = (DECK - foot.y) / (OPENING.1 - foot.z);
            let mut ways = 0;
            for (x, aside) in (-6..=6).step_by(2).flat_map(|k| [-1.0, -0.4, 0.0, 0.4, 1.0].map(|aside| (k as f32 * 0.1, aside))) {
                let beside = |p: Vec3| p.y < ground + 0.01 && p.z < foot.z - 0.5;
                let go = |from: Vec3, way: f32, done: &dyn Fn(Vec3) -> bool| {
                    let (mut at, mut strides) = (from, 0);
                    while !done(at) && !beside(at) {
                        // (straight on until he is on the ramp, as that lies, and pushing to that side from there)
                        let on = at.z < foot.z - 0.3 && at.z > OPENING.1;
                        let to = at + Vec3::new(if on { aside } else { 0.0 }, if on { slope * way } else { 0.0 }, way);
                        let next = stride(&a, lean * at, (lean * to).xz(), HEIGHT).unwrap_or_else(|e| panic!("{name}: at {x:.1}, {aside:+.1} aside: {e}"));
                        at = lean.inverse() * next;
                        strides += 1;
                        assert!(strides < 400, "{name}: at {x:.1}, {aside:+.1} aside, he gets no farther than {at:.2}");
                    }
                    at
                };
                let up = go(Vec3::new(x, ground, foot.z + 1.0), -1.0, &|p| p.z < OPENING.1 - 0.5);
                if beside(up) {
                    assert!(aside != 0.0, "{name}: at {x:.1} he comes off it at {up:.2}");
                    continue;
                }
                assert!((up.y - DECK).abs() < 0.02, "{name}: at {x:.1}, {aside:+.1} aside, he is at {up:.2}, not aboard");
                let out = go(up, 1.0, &|p| p.z > foot.z + 0.8 || p.y < ground + 0.01);
                assert!(out.y < ground + 0.02, "{name}: at {x:.1}, {aside:+.1} aside, he doesn't come down: {out:.2}");
                ways += 1;
            }
            ways
        });
        let ways: usize = ways.into_iter().sum();
        println!("{}: {ways} ways up the ramp and down", parked.name);
        assert!(ways > 800, "{}: {ways}", parked.name);
    }
}

/// Whoever comes at the ramp from the side, anywhere along it, gets on it where it is no higher than a step, is held beside it where it is
/// higher, and walks under it where that is higher than his head. Nowhere does he stand in it, with the ramp between his feet and his head.
#[test]
fn nobody_gets_into_the_ramp() {
    for parked in ships() {
        let (a, name) = (parked.arena(), parked.name);
        let (foot, wide) = (ramp::foot(parked.down), 0.68);
        // (how high the ramp's upper side is over the ground there)
        let up = |z: f32| (foot.z - z) / (foot.z - OPENING.1) * (DECK - GROUND - 0.06) + 0.06;
        let (mut on, mut beside, mut under) = (0, 0, 0);
        for (side, z) in (0..=60).flat_map(|k| [-1.0, 1.0].map(|side| (side, foot.z - 0.1 * k as f32))) {
            let mut at = Vec3::new(side * 3.0, GROUND, z);
            for _ in 0..60 {
                at = stride(&a, at, Vec2::new(0.0, z), HEIGHT).unwrap_or_else(|e| panic!("{name}: from the side {side} at {z:.1}: {e}"));
                assert!(at.x.abs() > wide || !(0.05..HEIGHT).contains(&(GROUND + up(at.z) - at.y)), "{name}: from the side {side} at {z:.1}: he stands in the ramp at {at:.2}");
            }
            // (by the wall under its edge, OVERHANG inside that, or by the ramp itself)
            let held = (wide - OVERHANG + RADIUS - 0.02..0.77 + RADIUS + 0.02).contains(&at.x.abs()) && at.y < GROUND + 0.01;
            match up(z) {
                h if h < STEP_UP - 0.05 => { assert!(at.x.abs() < 0.2 && at.y > GROUND + h - 0.05, "{name}: from the side {side} at {z:.1} he doesn't get on it: {at:.2}"); on += 1 }
                h if h > STEP_UP + 0.25 && h < HEIGHT - 0.05 => { assert!(held, "{name}: from the side {side} at {z:.1} he isn't held beside it: {at:.2}"); beside += 1 }
                h if h > HEIGHT + 0.25 => { assert!(at.x.abs() < 0.2 && at.y < GROUND + 0.01, "{name}: from the side {side} at {z:.1} he doesn't get under it: {at:.2}"); under += 1 }
                _ => {}
            }
        }
        println!("{name}: {on} ways onto the ramp, {beside} held beside it, {under} under it");
        assert!(on > 6 && beside > 30 && under > 20, "{name}: {on}, {beside}, {under}");
    }
}

/// Under the hull in front of the ramp nobody is held: whoever walks across there goes straight on, and whoever jumps on the spot comes down
/// where he stood, but for one within a body's radius of the opening's edge: his head reaches the walls over the ramp that lead people
/// up it (`ship_rooms::ramp::lead_in`), as the hull is low there, and they push him clear of them. So it is however the ground lies.
#[test]
fn nobody_is_pushed_under_the_hull_in_front_of_the_ramp() {
    for parked in ships() {
        let jumps: usize = side_by_side(&on_all_grounds(), |how| {
            let ((lean, ground, down), name) = (how, case(parked.name, how));
            let (a, ship) = parked.on(Some(ground), down, lean);
            // (from the hinge to where the ramp comes down to a step over his head, on ground that is no lower than under the ship's feet: the
            // walls under its edges, `ship_rooms::ramp::sides`, go as far up it as they do there)
            let last = OPENING.1 + (DECK - ground.max(GROUND) - HEIGHT - 0.7) / down.tan();
            let mut jumps = 0;
            for z in (0..).map(|k| OPENING.1 - 0.6 + 0.4 * k as f32).take_while(|z| *z < last) {
                let there = |x: f32| lean * Vec3::new(x, ground, z);
                let mut at = there(-2.6);
                while (lean.inverse() * at).x < 2.5 {
                    let was = lean.inverse() * at;
                    at = stride(&a, at, there(2.6).xz(), HEIGHT).unwrap_or_else(|e| panic!("{name}: at {was:.2}: {e}"));
                    let is = lean.inverse() * at;
                    assert!((is.z - z).abs() < 0.01 && is.x > was.x + 0.5 * STRIDE, "{name}: he gets no farther across than {is:.2}");
                }
                for (x, rate) in (-4..=4).flat_map(|i| [15.0, 60.0].map(|rate| (0.4 * i as f32, rate))) {
                    let end = leap(&a, ship, there(x), (Vec2::ZERO, rate)).unwrap_or_else(|e| panic!("{name}: at ({x:.2}, {z:.2}): {e}"));
                    let near = (x.abs() - OPENING.0).abs() < RADIUS + 0.15;
                    assert!(end.distance(there(x)) < if near { RADIUS + 0.05 } else { 0.01 }, "{name}: a jump on the spot at ({x:.2}, {z:.2}), {rate} steps a second, takes him to {:.2}", lean.inverse() * end);
                    jumps += 1;
                }
            }
            jumps
        }).into_iter().sum();
        println!("{}: {jumps} jumps under the hull in front of the ramp", parked.name);
        assert!(jumps > 1000, "{}: {jumps}", parked.name);
    }
}

/// One of the AI's gets wherever he goes on the ground round the ramp by the way that tells him (`ship_rooms::ramp`), and within 2 m of one
/// who is over the ramp or on it, where a squad's follower stands still (bf_play's play_follow.rs CHASE_ARRIVE).
#[test]
fn the_ai_gets_round_the_ramp() {
    for parked in ships() {
        let (a, name) = (&parked.arena(), parked.name);
        let ramp = &ramp::way_round(parked.down, bevy::transform::components::Transform::IDENTITY, parked.ship.faces.iter().flat_map(|f| &f.points).copied()).expect("a ramp let down");
        // (where he is once he is so near to it, or after 40 m)
        let go = |from: Vec2, to: Vec3, near: f32, told: bool| {
            let mut at = from.extend(GROUND).xzy();
            for _ in 0..(40.0 / STRIDE) as usize {
                if at.xz().distance(to.xz()) <= near {
                    break;
                }
                let next = ramp.way(at, to).filter(|_| told).unwrap_or(to);
                at = step(a, at, next.xz()).unwrap_or_else(|e| panic!("{name}: from {from:.1} to {to:.1}: {e}"));
            }
            at
        };
        // (all round the ramp but where it is too low to stand)
        let places: Vec<Vec2> = (-3..=3).flat_map(|i| (-4..=2).map(move |k| Vec2::new(i as f32 * 1.4, k as f32 * 1.6 + 0.3))).filter(|p| p.x.abs() > 1.3 || !(-3.6..1.1).contains(&p.y)).collect();
        let ways: usize = side_by_side(&places, |from| {
            // (the wreck's keels hang down to a metre over the ground from 4 m behind the cabin on, 1.4 to 2.4 m from the middle)
            let round = [(0.0, 3.0), (3.9, 3.0), (-3.9, 3.0), (3.5, -1.0), (-3.5, -1.0), (0.0, -6.0), (2.0, -7.5)].map(|(x, z)| (Vec3::new(x, GROUND, z), 0.1));
            // (his leader in the cabin and the hold over the ramp, and on the ramp itself)
            let over = (0..=6).flat_map(|k| [-1.2, 0.0, 1.2].map(|x| (x, -5.2 + 0.9 * k as f32))).flat_map(|(x, z)| {
                let on_it = a.floor_at(x, z, DECK - 0.6, Mover::Player).map_or(DECK, |f| f.0);
                [DECK, on_it].map(|y| (Vec3::new(x, y, z), 2.0))
            });
            round.into_iter().chain(over).map(|(to, near)| {
                let end = go(from, to, near, true);
                let far = end.xz().distance(to.xz());
                assert!(far <= near, "{name}: from {from:.1} to {to:.1} he gets to {end:.2}, {far:.2} m from it");
            }).count()
        }).into_iter().sum();
        let held = go(Vec2::new(0.0, -5.0), Vec3::new(0.0, GROUND, 9.0), 0.1, false);
        println!("{name}: {ways} ways gone; straight on he is held at {held:.2}");
        assert!(held.z < -0.5, "{name}: straight on he gets to {held:.2}: what is the way round the ramp for?");
    }
}

/// A search on foot from the ground at (x, z) behind the ramp, the ship on level ground.
const fn on_foot(x: f32, z: f32, reach: f32) -> Search {
    Search { lean: Quat::IDENTITY, from: Vec3::new(x, GROUND, z), reach, jumps: None }
}

/// The searches `a_body_is_right_wherever_it_gets` makes: a gap in a floor is found only by one whose places fall in it.
const SEARCHES: [Search; 3] = [on_foot(0.0, 2.0, 0.24), on_foot(0.03, 1.99, 0.222), on_foot(-0.07, 2.1, 0.238)];

/// Searches a ship (`searched`): fails where anything was wrong, or where a body didn't get into every room and to both ends of each.
fn right_everywhere(parked: &Parked, how: Search) {
    let (which, reached) = searched(parked, how);
    for (room, x, y, z) in [("the cabin before the steps", 0.0, DECK, -6.6), ("its right side", 1.4, DECK, -3.5), ("its left side", -1.4, DECK, -3.5), ("its back", 0.0, DECK, -0.6), ("behind the pilots", 0.0, STANDING, -7.8),
                            ("behind the right one", 1.8, STANDING, -7.8), ("behind the left one", -1.8, STANDING, -7.8), ("the way into the hold", 0.0, DECK, 1.8), ("the hold", 0.0, DECK, 4.6), ("the door", -0.7, DECK, 6.0),
                            ("the consoles", 0.5, DECK, 6.0)] {
        assert!(reached.iter().any(|p| p.distance(Vec3::new(x, y, z)) < 0.3), "{which}: nobody gets to {room}");
    }
}

/// Wherever a body can get to in the ship on foot, from the ground behind the ramp, it is right (`searched`), and it gets into every room.
#[test]
fn a_body_is_right_wherever_it_gets() {
    for parked in ships() {
        SEARCHES.into_iter().for_each(|how| right_everywhere(&parked, how));
    }
}

/// And wherever it can get to with running jumps as well: over no rail and onto nothing that stands in the rooms.
#[test]
fn a_body_is_right_wherever_it_jumps() {
    for parked in ships() {
        right_everywhere(&parked, Search { jumps: Some(SOME), ..SEARCHES[0] });
    }
}

/// Searches a ship that leans each of so many `degrees`, with its nose, its tail, its left and its right side down, all at once: from the
/// cabin, as the ramp's foot isn't on level ground then. The game's ship, or without its data the made-up one.
fn right_on_slopes(degrees: &[f32], jumps: Jumps) {
    let parked = &real().unwrap_or_else(made_up);
    std::thread::scope(|threads| {
        for (degrees, down) in degrees.iter().flat_map(|d| [Vec3::NEG_Z, Vec3::Z, Vec3::NEG_X, Vec3::X].map(|down| (d, down))) {
            let how = Search { lean: leaning(down, *degrees), from: Vec3::new(0.0, DECK, -6.6), jumps: Some(jumps), ..SEARCHES[0] };
            threads.spawn(move || right_everywhere(parked, how));
        }
    });
}

/// The same in a ship that leans as far as one may (MOST_LEAN).
#[test]
fn a_body_is_right_on_a_slope() {
    right_on_slopes(&[MOST_LEAN], SOME_ON_A_SLOPE);
}

/// And at less, with a run's jumps from every place, and on level ground with every jump (EVERY). By hand, when the rooms or the way a body
/// moves have changed (viewer/docs/maps/phoenix.md, "Verified", has the command).
#[test]
#[ignore = "takes some minutes"]
fn a_body_is_right_after_every_jump() {
    for parked in ships() {
        right_everywhere(&parked, Search { jumps: Some(EVERY), ..SEARCHES[0] });
    }
    right_on_slopes(&[2.0, 4.0, MOST_LEAN], Jumps { apart: 1, ..SOME_ON_A_SLOPE });
}

/// Every chair in the ship is a seat, and each can be got to, sat down in and left again (`seats_are_right`), on level ground and in a ship that
/// leans as far as one may.
#[test]
fn each_seat_can_be_taken_and_left() {
    every_chair_is_a_seat("the Phoenix", &props(), &SEATS);
    let Some(parked) = real() else { return };
    seats_are_right(&parked, &SEATS, SEARCHES[0]);
    for down in [Vec3::NEG_Z, Vec3::Z, Vec3::X] {
        seats_are_right(&parked, &SEATS, Search { lean: leaning(down, MOST_LEAN), from: Vec3::new(0.0, DECK, -6.6), ..SEARCHES[0] });
    }
}

/// How high the rooms are over whoever walks in them, for the tall ones: over every place a body gets to on foot nothing drawn is lower than
/// this. The Seer Priest (2.74 m from his soles to the top of his head as he stands: his model in his idle clip) and Shadoon (2.72 at a run)
/// stand up in the cabin and in the hold; the Hunter Lord (2.36 at a run) everywhere but at the sides of the way into the hold, where his
/// head is in the ceiling by 8 cm at the most; and everybody of the squad (Tex, 2.23) everywhere.
#[test]
fn the_rooms_are_high_enough() {
    for parked in ships() {
        let (_, reached) = searched(&parked, SEARCHES[0]);
        let tris = by_square(parked.drawn().into_iter());
        let over = |from: Vec3| tris.get(&(from.x.floor() as i32, from.z.floor() as i32)).into_iter().flatten().filter_map(|t| meet(t, from, Vec3::Y)).map(|m| m.0).fold(f32::MAX, f32::min);
        // (from over the steps and what stands on the floor, and at a head's breadth round his middle too)
        let height = |p: Vec3| [Vec3::ZERO, Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z].map(|d| over(p + d * 0.1 + Vec3::Y * 1.2) + 1.2).into_iter().fold(f32::MAX, f32::min);
        for (room, front, back, least) in [("behind the pilots", COCKPIT, -7.7, 2.36), ("the cabin", -7.0, REAR - 0.3, 2.74), ("the way into the hold", REAR, WAY_IN.1, 2.28), ("the hold", WAY_IN.1 + 0.2, HOLD.0, 2.74)] {
            let lowest = reached.iter().filter(|p| (front..back).contains(&p.z) && (p.y - if p.z < -7.7 { STANDING } else { DECK }).abs() < 0.05).map(|p| (height(*p), *p)).min_by(|a, b| a.0.total_cmp(&b.0)).expect("a place in it");
            println!("{}: {room}: {:.2} m high at the least, at {:.2}", parked.name, lowest.0, lowest.1);
            assert!(lowest.0 > least, "{}: {room} is {:.2} m high at {:.2}", parked.name, lowest.0, lowest.1);
        }
        // (and on the ramp, under the edge of its opening: from where that is over his feet)
        let a = parked.arena();
        let on_the_ramp = (0..40).map(|k| OPENING.1 + 0.2 + 0.15 * k as f32).filter_map(|z| a.floor_at(0.0, z, DECK, Mover::Player).filter(|f| f.0 > GROUND + 0.3).map(|f| Vec3::new(0.0, f.0, z)));
        let lowest = on_the_ramp.map(|p| (height(p), p)).min_by(|a, b| a.0.total_cmp(&b.0)).expect("a place on it");
        println!("{}: the ramp: {:.2} m high at the least, at {:.2}", parked.name, lowest.0, lowest.1);
        assert!(lowest.0 > 2.36, "{}: the ramp is {:.2} m high at {:.2}", parked.name, lowest.0, lowest.1);
    }
}

/// A grenade thrown in the rooms stays in the ship, but for one that goes out by the ramp's opening (`grenades_stay_in`): from places in every
/// room, whatever way it is thrown. In the game's ship alone: in the made-up one, which has no furniture, the console's recess in the hold's
/// rear wall is a hole.
#[test]
fn a_grenade_goes_through_no_wall() {
    for parked in ships().into_iter().filter(|p| p.furniture.count > 0) {
        let walls = parked.ship.faces.iter().filter(|f| f.look.drawn.is_some() && f.look.stops == Stops::All).flat_map(|f| fan(&f.points).collect::<Vec<_>>());
        grenades_stay_in(&parked, &PLACES, walls.chain(parked.ship.glass.iter().map(|t| t.map(|c| c.at))), DECK);
    }
}

/// The faces of the rooms are flat, to 2 cm, and each is wound the way it faces: a bent one would be cut in two along one line where it is
/// drawn and along the other where it is met.
#[test]
fn the_rooms_faces_are_flat() {
    for f in rooms::Rooms::build().faces {
        let (n, middle) = (area(&f.points).normalize(), f.points.iter().sum::<Vec3>() / f.points.len() as f32);
        let bent = f.points.iter().map(|p| n.dot(*p - middle).abs()).fold(0.0, f32::max);
        assert!(bent < 0.02, "a face is bent by {bent:.3} m: {:.2?}", f.points);
        assert!(n.dot(f.normal) > 0.99, "a face is wound the wrong way: {:.2?}", f.points);
    }
}

/// The guns can turn and tilt as far as they go (`turret::TURN`, `turret::TILT`) without going through any of the ship, their own housing
/// and the nose leg among that, and at rest they hang higher over the ground than the tallest is (the Seer Priest, 2.74 m): nobody walks
/// into them.
#[test]
fn the_guns_turn_clear_of_the_ship() {
    let Some((_, ship)) = read() else { return };
    let guns = ship.turret.expect("the game's turret");
    // (what of the ship is near them)
    let hull: Vec<[Vec3; 3]> = ship.hull.iter().flat_map(|s| &s.tris).map(|t| t.map(|c| c.at)).filter(|t| t.iter().any(|c| c.z < -6.0 && c.x.abs() < 3.5)).collect();
    let poses: Vec<(f32, f32)> = (-6..=6).flat_map(|k| [turret::TILT.0, -30.0, 0.0, turret::TILT.1].map(|tilt| (k as f32 / 6.0 * turret::TURN, tilt))).collect();
    let through: Vec<String> = side_by_side(&poses, |(turn, tilt)| {
        let moving = |piece: &turret::Piece| { let at = turret::placed(piece.joint, turn, tilt); piece.drawn.iter().flat_map(|s| &s.tris).map(move |t| t.map(|c| at.transform_point(c.at))).collect::<Vec<_>>() };
        let guns: Vec<[Vec3; 3]> = guns.pieces.iter().filter(|p| p.joint != turret::Joint::Ring).flat_map(moving).collect();
        // (an edge of one through a triangle of the other)
        let crossed = |edges: &[[Vec3; 3]], tris: &[[Vec3; 3]]| edges.iter().flat_map(|t| (0..3).map(|i| (t[i], t[(i + 1) % 3]))).filter(|(a, b)| a != b)
            .find_map(|(a, b)| tris.iter().find_map(|t| meet(t, a, (b - a).normalize())).filter(|m| m.0 < a.distance(b)).map(|m| a + (b - a).normalize() * m.0));
        crossed(&guns, &hull).or(crossed(&hull, &guns)).map(|at| format!("turned {turn:.0}, tilted {tilt:.0}: at {at:.2}"))
    }).into_iter().flatten().collect();
    assert!(through.is_empty(), "the guns go through the ship:\n{}", through.join("\n"));
    let lowest = guns.solid(0.0, 0.0).iter().flat_map(|(t, _)| *t).map(|c| c.y).fold(f32::MAX, f32::min);
    println!("at rest they are {:.2} m over the ground", lowest - GROUND);
    assert!(lowest - GROUND > 2.74, "at rest the guns are {:.2} m over the ground", lowest - GROUND);
}

/// What the wreck has open between its pieces is closed on the game's ship, and its side pods' arms go all the way: whoever looks at one of
/// those places from outside meets what is there first, on the left as on the right.
#[test]
fn the_gaps_are_closed() {
    let Some((_, ship)) = read() else { return };
    let hull: Vec<[Vec3; 3]> = ship.hull.iter().flat_map(|s| &s.tris).map(|t| t.map(|c| c.at)).collect();
    // (from where, which way, and where what is met is on that way: between which heights, how far aside or how far back)
    let (down, up, back, out) = (Vec3::NEG_Y, Vec3::Y, Vec3::Z, Vec3::X);
    let all: [(&str, (f32, f32, f32), Vec3, (f32, f32)); 17] = [
        ("the arm's front", (5.0, -0.3, -8.0), back, (-3.7, -3.3)), ("the arm's top at the neck", (3.3, 3.0, -2.6), down, (-0.6, -0.3)), ("the arm's rear at the neck", (3.4, 3.0, -0.44), down, (-1.25, -0.95)),
        ("the winglet's joint", (10.2, 3.0, 0.3), down, (0.6, 1.5)), ("the winglet's joint", (10.2, 3.0, -0.2), down, (0.6, 1.5)), ("the winglet's joint", (10.2, 3.0, -0.6), down, (0.6, 1.5)),
        ("the winglet's joint", (10.2, 3.0, -4.8), down, (0.6, 1.5)), ("the winglet's joint", (10.2, 3.0, -5.5), down, (0.6, 1.5)), ("the winglet's joint", (10.2, 3.0, -6.5), down, (0.6, 1.5)),
        ("the beam between the engines", (0.88, 4.0, 13.5), down, (1.3, 1.5)), ("the one behind it", (0.68, 4.0, 18.65), down, (1.38, 1.58)), ("the engines' mount", (2.5, -0.4, 11.5), back, (12.36, 12.56)),
        ("the armour over the slit in the body", (4.3, 3.0, 7.5), down, (-0.7, -0.4)), ("the collar on the side pod's front", (8.0, 3.0, -7.12), down, (1.48, 1.68)), ("its side", (6.0, 0.5, -7.12), out, (6.36, 6.56)),
        ("the notch beside the hold", (2.8, -5.0, 0.3), up, (-2.3, -2.0)), ("the same farther out", (3.1, -5.0, 0.2), up, (-2.4, -2.1)),
    ];
    let mut wrong = vec![];
    for (side, (what, from, way, (lo, hi))) in [1.0, -1.0].into_iter().flat_map(|side| all.map(|a| (side, a))) {
        let mirror = Vec3::new(side, 1.0, 1.0);
        let (from, way) = (Vec3::from(from) * mirror, way * mirror);
        let far = hull.iter().filter_map(|t| meet(t, from, way)).map(|m| m.0).fold(f32::MAX, f32::min);
        let met = (from + way * far) * mirror;
        let on = met.dot((way * mirror).abs());
        if !(lo..hi).contains(&on) {
            wrong.push(format!("{what}, side {side}: from {from:.2} the first thing met is at {met:.2}, not between {lo:.2} and {hi:.2} on that way"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A pod of four rockets hangs under each side pod's arm: the nose of a rocket is in every tube, and the pylon ends in the arm (the game's,
/// that is: the made-up one's underside is not all there).
#[test]
fn the_rocket_pods_hang_from_the_arms() {
    let pylon = pods::pod().iter().flat_map(|(_, corners)| corners).map(|c| c.at).fold(vec![], |mut top: Vec<Vec3>, at| {
        let highest = top.first().map_or(f32::MIN, |p| p.y);
        if at.y > highest + 0.3 {
            top.clear();
        }
        if at.y > highest - 0.3 && !top.contains(&at) {
            top.push(at);
        }
        top
    });
    assert_eq!(pylon.len(), 4, "the pylon's head: {pylon:.2?}");
    for Parked { name, ship, .. } in ships() {
        let hull: Vec<[Vec3; 3]> = ship.hull.iter().flat_map(|s| &s.tris).map(|t| t.map(|c| c.at)).collect();
        let met = |from: Vec3, way: Vec3| hull.iter().filter_map(|t| meet(t, from, way)).map(|m| m.0).fold(f32::MAX, f32::min);
        for side in [1.0, -1.0] {
            let there = |p: Vec3| p * Vec3::new(side, 1.0, 1.0);
            for head in &pylon {
                // (a little inside its sides, so as not to go along them)
                let head = there(head.lerp(pylon.iter().sum::<Vec3>() / 4.0, 0.2));
                let deep = met(head, Vec3::NEG_Y);
                assert!(deep < 0.1 || name == "made up", "at {head:.2} the pylon's head is {deep:.2} m over the arm's underside");
            }
            for tube in pods::tubes() {
                let nose = met(there(tube.extend(-8.0)), Vec3::Z) - 8.0;
                assert!((-5.6..pods::LONG[0]).contains(&nose), "{name}: a look into the tube at {tube:.2} meets something at z {nose:.2}, before the pod's mouth at {}", pods::LONG[0]);
            }
        }
    }
}

/// Every lift jet's collar goes up into the hull all round, so that nobody looks in over it, and nothing of the ship is under its mouth: it blows
/// past the legs and the pods.
#[test]
fn the_nozzles_go_into_the_hull() {
    let Some((_, ship)) = read() else { return };
    let hull: Vec<[Vec3; 3]> = ship.hull.iter().flat_map(|s| &s.tris).map(|t| t.map(|c| c.at)).collect();
    let met = |from: Vec3, way: Vec3| hull.iter().filter_map(|t| meet(t, from, way)).map(|m| m.0).fold(f32::MAX, f32::min);
    for n in jets::JETS.nozzles() {
        for way in eight_ways() {
            // (2 cm beside the collar, whose wall is 10 cm thick)
            let beside = n.at + (way * (n.radius + 0.12)).extend(-0.5).xzy();
            let under = beside.y + met(beside, Vec3::Y);
            assert!(under < n.top, "{n:?}: at {beside:.2} the hull is {under:.2} high, no lower than the collar's top");
            let rim = n.at + (way * n.radius).extend(-0.02).xzy();
            assert_eq!(met(rim, Vec3::NEG_Y), f32::MAX, "{n:?}: under {rim:.2} it blows on the ship");
        }
    }
}

/// People walk under the ship and round it as over open ground, straight on and with nothing lower over them than the tallest is high (the Seer
/// Priest, 2.74 m): under its guns, its side pods with their rockets and jets, its engines, and on both sides of its legs.
#[test]
fn people_walk_under_and_round_the_ship() {
    let ways = [("under the guns", (-14.0, -11.2), (14.0, -11.2)), ("behind the nose leg", (-14.0, -8.0), (14.0, -8.0)), ("under a side pod", (8.45, -14.0), (8.45, 5.0)),
                ("under its rockets", (5.4, -14.0), (5.4, 5.0)), ("under the engines", (-14.0, 17.0), (14.0, 17.0)), ("before the nose", (-14.0, -14.0), (14.0, -14.0)),
                ("beside it", (13.6, -14.0), (13.6, 25.0)), ("behind the ramp", (0.0, 25.0), (0.0, 3.0))];
    for parked in ships() {
        let (a, ship) = parked.on(None, parked.down, Quat::IDENTITY);
        for (side, (what, from, to)) in [1.0, -1.0].into_iter().flat_map(|side| ways.map(|w| (side, w))) {
            let [from, to] = [from, to].map(|(x, z)| Vec2::new(side * x, z));
            let (mut at, along) = (from.extend(GROUND).xzy(), (to - from).normalize());
            while at.xz().distance(to) > STRIDE {
                let was = at;
                at = step(&a, at, to).unwrap_or_else(|e| panic!("{}: {what}: at {was:.2}: {e}", parked.name));
                assert!((at.xz() - was.xz()).dot(along) > 0.9 * STRIDE && (at.xz() - from).perp_dot(along).abs() < 0.01, "{}: {what}: he is held at {was:.2}", parked.name);
                let low = ceiling(&a, ship, at.xz(), at.xz(), RADIUS, GROUND + 1.0, 1.74);
                assert_eq!(low, None, "{}: {what}: at {at:.2} the ship is that low over him", parked.name);
            }
        }
    }
}

/// Brought down, the ship is the game's wreck and nothing else, lying as the levels' do however the ground leans: over the ship's place, its nose in
/// the ground the way that the ship's pointed, its right side lower than its left, its tail up in the air. What it stops is where it is drawn.
#[test]
fn the_wreck_lies_with_its_nose_in_the_ground() {
    let Some(dir) = data() else { return };
    let props = Props::read(&Game::load(&dir).expect("the game's data").scenery_base(), &dir, &[WRECK, wreck::SURFACE]);
    let wreck = wreck::Wreck::read(&props).expect("the wreck");
    let Thing::Mesh(mesh) = WRECK.thing else { panic!("the wreck is no mesh") };
    let tris = props.meshes[&mesh].iter().map(|g| g.indices.len() / 3).sum::<usize>();
    assert_eq!(wreck.drawn.iter().map(|s| s.tris.len()).sum::<usize>(), tris, "triangles");
    let drawn: Vec<Vec3> = wreck.drawn.iter().flat_map(|s| &s.tris).flatten().map(|c| c.at).collect();
    let round = |all: &[Vec3]| (all.iter().copied().fold(Vec3::MAX, Vec3::min), all.iter().copied().fold(Vec3::MIN, Vec3::max));
    let (seen, stops) = (round(&drawn), round(&wreck.solid.iter().flat_map(|t| t.0).collect::<Vec<_>>()));
    // (its surface goes some way deeper into the ground)
    assert!(seen.0.max(stops.0).abs_diff_eq(seen.0, 0.6) && seen.1.abs_diff_eq(stops.1, 0.6), "drawn from {:.2} to {:.2}, solid from {:.2} to {:.2}", seen.0, seen.1, stops.0, stops.1);
    for (yaw, slope) in [0.0f32, 1.0, -2.5].into_iter().flat_map(|yaw| [Vec2::ZERO, Vec2::new(0.2, 0.0), Vec2::new(-0.1, 0.15)].map(|s| (yaw, s))) {
        let (place, case) = (Vec2::new(30.0, -20.0), format!("turned {yaw}, on ground that rises by {slope}"));
        let ground = |p: Vec2| 12.0 + slope.dot(p - place);
        let at = wreck::lies(place, yaw, ground);
        let there = |p: Vec3| at.transform_point(hull::laid_down(p));
        let over = |p: Vec3| p.y - ground(p.xz());
        assert!(there(Vec3::ZERO).xz().distance(place) < 0.5, "{case}: it lies over {:.2}", there(Vec3::ZERO));
        let (nose, tail) = (there(Vec3::new(0.0, 0.0, -10.0)), there(Vec3::new(0.0, 0.0, 21.0)));
        assert!(over(nose) < -3.0 && over(tail) > 7.0, "{case}: its nose is {:.2} m over the ground, its tail {:.2}", over(nose), over(tail));
        let (way, was) = ((nose - tail).xz().normalize(), (Quat::from_rotation_y(yaw) * Vec3::NEG_Z).xz());
        assert!(way.dot(was) > 0.99, "{case}: its nose points toward {way:.2}, the ship's did toward {was:.2}");
        assert!(over(there(Vec3::X * 5.0)) < over(there(Vec3::NEG_X * 5.0)) - 1.0, "{case}: it isn't on its right side");
        let under = drawn.iter().filter(|p| over(at.transform_point(**p)) < 0.0).count() as f32 / drawn.len() as f32;
        assert!((0.2..0.45).contains(&under), "{case}: {:.0} of 100 corners are in the ground", under * 100.0);
    }
}
