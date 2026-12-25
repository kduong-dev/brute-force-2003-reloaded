//! Checks of the troop ship's rooms (#983), each on two ships: one built from a made-up hull of a few flat
//! plates, which needs none of the game's files and has no furniture, and the game's own with its props in it where its
//! data is there (BF_DATA_DIR, else ../Brute Force/data).

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use bevy::math::{Mat4, Quat, Vec3Swizzles};

use super::props::{furnish, props};
use super::rooms::{Room, MAIN_DECK, UPPER_DECK};
use super::*;
use crate::arena::{Arena, Body, Mover};
use crate::ship_rooms::body::{GRAVITY, HEAD_ROOM, HEIGHT, LEDGE, LEDGE_DROP, RADIUS, STEP_UP, TAKE_OFF};
use crate::ship_rooms::clip::area;
use crate::ship_rooms::furniture::{kinds, Furniture, Stock};
use crate::ship_rooms::ramp::sides;
use crate::ship_rooms::{bounced, ceiling, short_of, stand, MOST_LEAN};

/// How far a body goes at a time on foot (m): less than bf_play cuts a walk over the ground into (play.rs GROUND_STEP, 0.12).
const STRIDE: f32 = 0.085;

/// A ship to check: built, with its ramp's collision and its furniture, and what it's called.
struct Parked {
    name: &'static str,
    ship: Ship,
    ramp: Vec<([Vec3; 3], u8)>,
    furniture: Furniture<Room>,
}

/// A geoset of triangles with corners of their own, each facing along its winding.
fn geoset(material: u32, tris: &[[Vec3; 3]]) -> Geoset {
    let normals = tris.iter().flat_map(|t| [area(t).normalize().to_array(); 3]).collect();
    Geoset { positions: tris.iter().flatten().map(|p| p.to_array()).collect(), normals, uvs: vec![[0.0; 2]; 3 * tris.len()], joints: vec![], weights: vec![],
             indices: (0..3 * tris.len() as u32).collect(), material, indoor: false, frames: vec![] }
}

/// A flat face as triangles that face `toward`.
fn plate(points: &[Vec3], toward: Vec3) -> Vec<[Vec3; 3]> {
    let out = area(points).dot(toward) >= 0.0;
    fan(points).map(|t| if out { t } else { [t[0], t[2], t[1]] }).collect()
}

/// Triangles as a collision surface has them: each with its twin facing the other way.
fn twinned(tris: &[[Vec3; 3]]) -> Vec<([Vec3; 3], u8)> {
    tris.iter().flat_map(|&t| [t, [t[0], t[2], t[1]]]).map(|t| (t, HOLLOW_METAL)).collect()
}

/// A ship made up of flat plates, about as wide and as high as the game's where the rooms are (numbers of
/// this test's own): a hull of ten outlines along it whose roof slopes down to the nose, painted where the
/// windscreen is, and a hold with a picture of a door.
fn made_up() -> Parked {
    let outline = |z: f32| {
        let (half, roof) = (5.1 - (-13.0 - z).max(0.0) * 0.16, 12.0 - (-10.5 - z).max(0.0) * 0.5);
        [(3.0, 2.4), (half, 3.4), (half, (roof - 2.6f32).min(9.4)), (2.0, roof)].map(|(x, y)| Vec3::new(x, y, z))
    };
    let left = Vec3::new(-1.0, 1.0, 1.0);
    let along = [-21.0, -19.0, -16.0, -14.4, -12.6, -10.5, -6.0, 0.0, 6.0, 9.0];
    let (mut skin, mut screen, mut belly) = (vec![], vec![], vec![]);
    for z in along.windows(2) {
        let (a, b) = (outline(z[0]), outline(z[1]));
        for i in 0..3 {
            let side = [a[i], b[i], b[i + 1], a[i + 1]];
            skin.extend(plate(&side, Vec3::X + Vec3::Y * 0.01));
            skin.extend(plate(&side.map(|p| p * left), Vec3::NEG_X + Vec3::Y * 0.01));
        }
        let roof = plate(&[a[3], b[3], b[3] * left, a[3] * left], Vec3::Y);
        if z[0] == -14.4 { screen.extend(roof) } else { skin.extend(roof) }
        belly.extend(plate(&[a[0], b[0], b[0] * left, a[0] * left], Vec3::NEG_Y));
    }
    for (z, out) in [(-21.0, Vec3::NEG_Z), (9.0, Vec3::Z)] {
        let ring: Vec<Vec3> = outline(z).into_iter().chain(outline(z).into_iter().rev().map(|p| p * left)).collect();
        skin.extend(plate(&ring, out));
    }
    // the hold: walls, ceiling, landing, slope, its end over the ramp and the picture of the door, all facing into it
    let (x, top, back) = (1.78, 9.42, HOLD_END);
    let floor = [(-13.53, 2.45), (-4.86, 2.45), (-3.19, 3.85), (back, 3.85)];
    let (mut walls, mut landing) = (vec![], vec![]);
    for w in floor.windows(2) {
        let ((z0, y0), (z1, y1)) = (w[0], w[1]);
        for s in [x, -x] {
            walls.extend(plate(&[Vec3::new(s, y0, z0), Vec3::new(s, y1, z1), Vec3::new(s, top, z1), Vec3::new(s, top, z0)], Vec3::X * -s));
        }
        walls.extend(plate(&[Vec3::new(-x, top, z0), Vec3::new(x, top, z0), Vec3::new(x, top, z1), Vec3::new(-x, top, z1)], Vec3::NEG_Y));
        if z0 > -13.0 {
            landing.extend(plate(&[Vec3::new(-x, y0, z0), Vec3::new(x, y0, z0), Vec3::new(x, y1, z1), Vec3::new(-x, y1, z1)], Vec3::Y));
        }
    }
    walls.extend(plate(&[Vec3::new(-x, 2.45, -13.53), Vec3::new(x, 2.45, -13.53), Vec3::new(x, top, -13.53), Vec3::new(-x, top, -13.53)], Vec3::Z));
    let door = plate(&[Vec3::new(-x, 3.85, back), Vec3::new(x, 3.85, back), Vec3::new(x, top, back), Vec3::new(-x, top, back)], Vec3::NEG_Z);
    walls.extend(landing);
    let surface = [&skin, &screen, &walls, &door].map(|t| twinned(t)).concat();
    skin.extend(belly);
    let geosets = [geoset(TRIM_MATERIAL, &skin), geoset(PAINT, &screen), geoset(WALL_MATERIAL, &walls), geoset(DOOR_PICTURE, &door)];
    let ramp = plate(&[Vec3::new(-1.5, GROUND, -12.9), Vec3::new(1.5, GROUND, -12.9), Vec3::new(1.5, 2.45, -4.76), Vec3::new(-1.5, 2.45, -4.76)], Vec3::Y);
    Parked { name: "made up", ship: Ship::build(&geosets, &surface).expect("a hull with a door"), ramp: twinned(&ramp), furniture: Furniture::default() }
}

impl Parked {
    /// The ship on level ground as bf_play's play_troop_ship.rs puts it there: its collision, its ramp's, its furniture's and its
    /// blocker with what is at the ramp's sides.
    fn arena(&self) -> Arena {
        self.landed().0
    }

    /// `arena`, with the ship's number in it.
    fn landed(&self) -> (Arena, u32) {
        self.with(&self.furniture, Quat::IDENTITY)
    }

    /// `arena` without its furniture.
    fn bare(&self) -> Arena {
        self.with(&Furniture::default(), Quat::IDENTITY).0
    }

    /// See `landed`: with `furniture` in it, and leaning so (its frame turned about its origin, the ground level as before).
    fn with(&self, furniture: &Furniture<Room>, lean: Quat) -> (Arena, u32) {
        let at = Mat4::from_quat(lean);
        let (a, object) = Arena::flat(GROUND).with_piece(&[&self.ship.solid[..], &self.ramp, &furniture.solid].concat(), at);
        (a.with_blocker(&[&self.ship.blocker[..], &sides(&self.ramp, GROUND), &furniture.blocker].concat(), at, object, None), object)
    }
}

/// The game's own ship, its ramp down and its furniture in it; None without the game's data.
fn real() -> Option<Parked> {
    let dir = std::env::var_os("BF_DATA_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("../Brute Force/data"));
    if !dir.join(format!("{SHIP_LEVEL}.tgz")).is_file() {
        eprintln!("no game data at {}: only the made-up ship is checked", dir.display());
        return None;
    }
    let mut game = Game::load(&dir).expect("the game's data").scenery_base();
    let stock = Stock::read(&game, &dir, kinds(&props()));
    assert_eq!(stock.missing().collect::<Vec<_>>(), [], "props not found");
    game.load_scenery(&dir, SHIP_LEVEL).expect("the ship's level");
    let files = Files::read(&game).expect("the ship");
    let down = ramp_turn(|turn| files.ramp_foot(turn), |_| GROUND);
    println!("the ramp down by {down:.3} rad, its foot at {:.2}; {} corners to stand on", files.ramp_foot(down), files.feet().len());
    let (ramp, ship) = (files.ramp_solid(down), files.build().expect("the ship's hull"));
    Some(Parked { name: "the game's", ramp, furniture: furnish(&stock, &ship), ship })
}

/// A ship stands with its feet on the ground and leans with it: on a slope its landing pads and nose wheels
/// (five points, about where the game's ship has them) are all within 2 cm of the ground, its middle is over
/// the place asked for and its nose points the way asked for; on level ground it stands upright.
#[test]
fn a_ship_stands_on_its_feet() {
    let feet = [(-6.5, -4.0), (6.5, -4.0), (-6.5, 3.5), (6.5, 3.5), (0.0, -17.0)].map(|(x, z)| Vec3::new(x, GROUND, z));
    let at = Vec2::new(40.0, -25.0);
    for (slope, yaw) in [(Vec2::ZERO, 0.0), (Vec2::new(0.06, -0.03), 0.0), (Vec2::new(-0.05, 0.08), 2.2)] {
        let ground = |p: Vec2| 3.0 + slope.dot(p - at);
        let ship = stand(at, yaw, &feet, GROUND, ground);
        for p in feet.map(|f| ship.transform_point(f)) {
            assert!((p.y - ground(p.xz())).abs() < 0.02, "a foot at {p:.3} is not on the ground, {:.3}", ground(p.xz()));
        }
        assert!(ship.transform_point(Vec3::Y * GROUND).distance(Vec3::new(at.x, 3.0, at.y)) < 1e-3);
        let (nose, up) = (ship.rotation * Vec3::NEG_Z, ship.rotation * Vec3::Y);
        assert!(((-nose.x).atan2(-nose.z) - yaw).abs() < 0.01, "its nose toward {nose:.3}, not {yaw} rad");
        assert!((up.angle_between(Vec3::Y) - slope.length().atan()).abs() < 1e-3, "it leans by {:.4} rad", up.angle_between(Vec3::Y));
    }
}

/// Both ships to check.
fn ships() -> Vec<Parked> {
    std::iter::once(made_up()).chain(real()).collect()
}

/// Every wall, floor, ceiling and rib of the rooms lies inside the hull, and so does all that holds people there: at points a
/// few decimetres apart on each face, the hull's skin is farther from the middle.
#[test]
fn the_rooms_stay_inside_the_hull() {
    for Parked { name, ship, furniture, .. } in ships() {
        let nearest = |tris: &mut dyn Iterator<Item = [Vec3; 3]>| {
            let mut worst = (f32::MAX, Vec3::ZERO);
            for [a, b, c] in tris {
                let n = ((b - a).length().max((c - a).length()) / 0.3).ceil().max(1.0) as usize;
                for (i, j) in (0..=n).flat_map(|i| (0..=n - i).map(move |j| (i, j))) {
                    let p = a + (b - a) * (i as f32 / n as f32) + (c - a) * (j as f32 / n as f32);
                    let room = ship.skin.near(p.y, p.z, 0.0) - p.x.abs();
                    if room < worst.0 {
                        worst = (room, p);
                    }
                }
            }
            worst
        };
        let drawn = nearest(&mut ship.faces.iter().filter(|f| f.look.drawn.is_some()).flat_map(|f| fan(&f.points).collect::<Vec<_>>()));
        let unseen = nearest(&mut ship.blocker.iter().chain(&furniture.blocker).map(|t| t.0));
        for (what, (room, at)) in [("drawn face", drawn), ("wall for people", unseen)] {
            println!("{name}: the nearest {what} is {room:.3} m inside the skin, at {at:.2}");
            assert!(room > 0.0, "{name}: a {what} comes out of the hull by {:.3} m at {at:.2}", -room);
        }
    }
}

/// The furniture stands where there is room for it in the game's hull: every drawn corner of it is 5 cm at least inside the
/// skin, and none is farther out of its room than the lockers' tops are, in the walls that slant over them (the design has
/// them so too).
#[test]
fn the_furniture_stands_in_the_rooms() {
    let Some(Parked { ship, furniture, .. }) = real() else { return };
    let mut cells = Rooms::of(&ship.skin).cells;
    cells.push(Cell::of_box(HOLD.0, HOLD.1));
    let out_of = |p: Vec3| cells.iter().map(|c| c.0.iter().map(|h| h.n.dot(p) - h.d).fold(0.0, f32::max)).fold(f32::MAX, f32::min);
    let corners = furniture.shapes.parts.iter().flat_map(|p| &p.positions).map(|p| Vec3::from(*p));
    let (mut nearest, mut farthest) = ((f32::MAX, Vec3::ZERO), (0.0, Vec3::ZERO));
    for p in corners {
        let (inside, out) = (ship.skin.near(p.y, p.z, 0.0) - p.x.abs(), out_of(p));
        if inside < nearest.0 {
            nearest = (inside, p);
        }
        if out > farthest.0 {
            farthest = (out, p);
        }
    }
    println!("{} props, the nearest {:.3} m inside the skin, at {:.2}; {:.2} m into a wall at most, at {:.2}", furniture.count, nearest.0, nearest.1, farthest.0, farthest.1);
    assert!(nearest.0 > 0.05, "a prop is {:.3} m inside the hull's skin at {:.2}", nearest.0, nearest.1);
    assert!(farthest.0 < 0.3, "a prop goes {:.2} m into a wall at {:.2}", farthest.0, farthest.1);
}

/// How far along the ray from `o` along `d` it meets the triangle (m), and whether from its front.
fn meet(t: &[Vec3; 3], o: Vec3, d: Vec3) -> Option<(f32, bool)> {
    let (e, f) = (t[1] - t[0], t[2] - t[0]);
    let n = e.cross(f);
    let toward = n.dot(d);
    if toward.abs() < 1e-9 {
        return None;
    }
    let at = n.dot(t[0] - o) / toward;
    let p = o + d * at - t[0];
    let (u, v) = (p.cross(f).dot(n) / n.length_squared(), e.cross(p).dot(n) / n.length_squared());
    (at > 1e-4 && u >= -1e-5 && v >= -1e-5 && u + v <= 1.00001).then_some((at, toward < 0.0))
}

/// What a ray meets of the ship as it is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Seen {
    /// the hull from outside, or the skin's lining from inside
    Hull,
    Hold,
    Room,
    Pane,
}

/// Every drawn triangle of a ship, with whether its back is drawn too (every other one's isn't: the levels' meshes' and
/// the rooms' walls' alike).
fn drawn(ship: &Ship) -> Vec<([Vec3; 3], Seen, bool)> {
    let of = |sheets: &[Sheet], seen: Seen| sheets.iter().flat_map(|s| &s.tris).map(|t| (t.map(|c| c.at), seen, false)).collect::<Vec<_>>();
    let mut out = [of(&ship.hull, Seen::Hull), of(&ship.lining, Seen::Hull), of(&ship.hold, Seen::Hold)].concat();
    out.extend(ship.faces.iter().filter(|f| f.look.drawn.is_some()).flat_map(|f| fan(&f.points).map(|t| (t, Seen::Room, f.look.both)).collect::<Vec<_>>()));
    out.extend(ship.pane.iter().map(|t| (t.map(|c| c.at), Seen::Pane, true)));
    out
}

/// `n` directions spread evenly over the sphere (a spiral).
fn ways(n: usize) -> impl Iterator<Item = Vec3> {
    (0..n).map(move |k| {
        let y = 1.0 - (2 * k + 1) as f32 / n as f32;
        let (r, a) = ((1.0 - y * y).sqrt(), k as f32 * 2.399_963);
        Vec3::new(r * a.cos(), y, r * a.sin())
    })
}

/// Places in every room (x, y, z), at the height of people's eyes and of the camera behind them.
const PLACES: [(f32, f32, f32); 15] = [(0.0, 5.6, 0.0), (0.0, 5.6, -2.0), (-2.7, 7.0, 0.0), (-2.7, 5.6, -8.0), (2.8, 5.6, -8.0), (0.0, 5.6, -13.95), (0.0, 5.3, -16.5), (-1.5, 5.6, 5.0), (3.0, 5.5, 6.2),
    (2.8, 9.0, 0.0), (0.0, 10.6, 3.0), (0.0, 10.6, -5.5), (0.0, 10.4, -8.5), (0.0, 10.2, -10.8), (1.2, 10.2, -10.8)];

/// Whether the ray passes the ramp's mouth: where the hold is open below, in front of its slope.
fn through_the_ramp(o: Vec3, d: Vec3, far: f32) -> bool {
    (0..=(far.min(60.0) / 0.1) as usize).map(|k| o + d * (k as f32 * 0.1)).any(|p| p.x.abs() < 1.85 && (2.0..3.9).contains(&p.y) && (-13.7..-3.0).contains(&p.z))
}

/// Nothing of the ship is open: from places in every room, whatever way one looks, the first face met is one drawn
/// from that side, but for the windscreen's plate and the ramp's mouth; and from outside, all round, nothing of the
/// rooms is seen but through those two.
#[test]
fn nothing_is_seen_through_the_ship() {
    for Parked { name, ship, .. } in ships() {
        let tris = drawn(&ship);
        let first = |o: Vec3, d: Vec3| tris.iter().filter_map(|(t, seen, both)| meet(t, o, d).filter(|m| *both || m.1).map(|m| (m.0, *seen))).min_by(|a, b| a.0.total_cmp(&b.0));
        let mut open = vec![];
        for (o, d) in PLACES.iter().flat_map(|&o| ways(700).map(move |d| (Vec3::from(o), d))) {
            let drawn = first(o, d).map_or(f32::MAX, |m| m.0);
            let back = tris.iter().filter(|t| !t.2).filter_map(|(t, ..)| meet(t, o, d).filter(|m| !m.1)).map(|m| m.0).fold(f32::MAX, f32::min);
            if (drawn == f32::MAX || back < drawn - 0.005) && !through_the_ramp(o, d, drawn.min(back)) {
                open.push((o, d, back));
            }
        }
        assert!(open.is_empty(), "{name}: {} of {} looks go out of the ship or meet a face from behind, the first from {:.1} toward {:.2}, at {:.2}", open.len(), PLACES.len() * 700,
                open[0].0, open[0].1, open[0].0 + open[0].1 * open[0].2.min(60.0));
        // (from outside: 40 places on a sphere of 40 m, each looking at the hull's box in a grid)
        let mut shown = vec![];
        for o in ways(40).map(|w| Vec3::new(0.0, 7.0, -6.0) + w * 40.0) {
            for (i, j, k) in (0..8).flat_map(|i| (0..5).flat_map(move |j| (0..14).map(move |k| (i, j, k)))) {
                let at = Vec3::new(-5.0 + i as f32 * 1.43, 3.0 + j as f32 * 2.1, -20.5 + k as f32 * 2.2);
                let d = (at - o).normalize();
                if let Some((far, Seen::Room)) = first(o, d) {
                    if !through_the_ramp(o, d, far) {
                        shown.push((o, o + d * far));
                    }
                }
            }
        }
        assert!(shown.is_empty(), "{name}: {} looks from outside meet a room, the first from {:.1} at {:.2}", shown.len(), shown[0].0, shown[0].1);
    }
}

/// What a shot, a grenade or the camera meets in the rooms is what is seen there: from places in every room, whatever
/// way one looks, what a ray meets of the collision is no farther than 15 cm behind the first solid thing drawn (at the
/// edge of the game's own landing its collision and its mesh differ by 10) and no nearer than 5 cm in front of the
/// first thing drawn at all, unless it is one of the slopes that stand for the treads of the stairs and the steps.
/// Behind a riser that an unseen wall stands in for (`Stops::Behind`) it stops by that wall. The rooms alone: a prop's
/// own collision surface is the game's, coarser than what is drawn of it.
#[test]
fn a_shot_meets_what_is_seen() {
    for parked in ships() {
        let (a, name, ship) = (parked.bare(), parked.name, &parked.ship);
        let faces = |wanted: fn(&Face<Paint>) -> bool| ship.faces.iter().filter(|f| wanted(f)).flat_map(|f| fan(&f.points).collect::<Vec<_>>()).collect::<Vec<_>>();
        let drawn = drawn(ship).into_iter().map(|t| t.0).chain(parked.ramp.iter().map(|t| t.0)).collect::<Vec<_>>();
        let of = |sheets: &[Sheet]| sheets.iter().flat_map(|s| &s.tris).map(|t| t.map(|c| c.at)).collect::<Vec<_>>();
        let pane = ship.pane.iter().map(|t| t.map(|c| c.at)).collect();
        // (the open door's leaves stand 2 cm out into the doorway behind its frame, and nothing solid with them)
        let hold = of(&ship.hold).into_iter().filter(|t| t[0].z < HOLD_END + 0.02).collect();
        let solid = [faces(|f| f.look.drawn.is_some() && f.look.stops == Stops::All), hold, of(&ship.lining), pane].concat();
        let backed = faces(|f| f.look.stops == Stops::Behind);
        let slopes = faces(|f| f.look.drawn.is_none() && f.look.stops == Stops::All);
        let nearest = |tris: &[[Vec3; 3]], o: Vec3, d: Vec3| tris.iter().filter_map(|t| meet(t, o, d)).map(|m| m.0).fold(f32::MAX, f32::min);
        let mut wrong = vec![];
        for (o, d) in PLACES.iter().flat_map(|&o| ways(1500).map(move |d| (Vec3::from(o), d))) {
            // (what stands in for a riser is 10 cm behind its foot: as far along its normal, farther along the look)
            let behind = backed.iter().filter_map(|t| meet(t, o, d).map(|m| m.0 + 0.11 / area(t).normalize().dot(d).abs().max(1e-3))).fold(f32::MAX, f32::min);
            let (first, wall, slope) = (nearest(&drawn, o, d), nearest(&solid, o, d).min(behind), nearest(&slopes, o, d));
            if through_the_ramp(o, d, first) {
                continue;
            }
            let stopped = |on: f32| a.ray_normal(o + d * on, d, 60.0).map_or(f32::MAX, |h| h.0 + on);
            let mut hit = stopped(0.0);
            if hit > wall + 0.15 {
                // (the arena's ray looks into its grid every half cell and now and then steps over the corner of one with
                // the wall in it, on any map: found from another start on the way)
                hit = (1..=20).map(|k| k as f32 * 0.05).filter(|&on| on < wall).map(stopped).fold(hit, f32::min);
            }
            if hit > wall + 0.15 || (hit < first - 0.05 && (hit - slope).abs() > 0.01) {
                wrong.push(format!("from {o:.1}: stopped at {:.2}, a wall drawn at {:.2}, the first thing at {:.2}", o + d * hit.min(60.0), o + d * wall.min(60.0), o + d * first.min(60.0)));
            }
        }
        assert!(wrong.is_empty(), "{name}: {} looks, the first of them:\n{}", wrong.len(), wrong[..wrong.len().min(12)].join("\n"));
    }
}

/// One stride of a body at `at` toward `to`, as bf_play's characters go: swept to the side against the walls
/// (`Arena::move_body`), its feet on the floor within a step, unless that raises it into a wall
/// (`Arena::clear`), or on one down to `drop` m lower. An error says where it fell farther or was in a solid.
fn stride(a: &Arena, at: Vec3, to: Vec2, drop: f32) -> Result<Vec3, String> {
    let here = at.xz();
    let next = a.move_body(here, here + (to - here).clamp_length_max(STRIDE), RADIUS, at.y, at.y + HEIGHT, STEP_UP, None, Mover::Player);
    let Some((y, ..)) = a.floor_at(next.x, next.y, at.y + STEP_UP, Mover::Player) else { return Err(format!("no floor at {next:.2}, from {at:.2}")) };
    if y < at.y - drop {
        return Err(format!("falls {:.2} m at {next:.2}, from {at:.2}", at.y - y));
    }
    let free = y <= at.y + 1e-3 || a.clear(next, RADIUS, y, y + HEIGHT, STEP_UP, Mover::Player);
    let at = if free { Vec3::new(next.x, y, next.y) } else { at };
    if a.inside_span(at.xz(), at.y + STEP_UP, at.y + HEIGHT).is_some() {
        return Err(format!("in a solid at {at:.2}"));
    }
    Ok(at)
}

/// A stride that goes down no farther than a step.
fn step(a: &Arena, at: Vec3, to: Vec2) -> Result<Vec3, String> {
    stride(a, at, to, STEP_UP)
}

/// Walks a body from `at` along `route` (x, z, and the floor it should stand on there), a `step` at a time.
/// An error says where it stuck, fell or stood wrong.
fn walk(a: &Arena, mut at: Vec3, route: &[(f32, f32, f32)]) -> Result<Vec3, String> {
    for &(x, z, floor) in route {
        let to = Vec2::new(x, z);
        let mut left = to.distance(at.xz());
        let mut slow = 0;
        while left > 0.05 {
            at = step(a, at, to)?;
            let now = to.distance(at.xz());
            slow = if now > left - STRIDE * 0.3 { slow + 1 } else { 0 };
            if slow > 12 {
                return Err(format!("stuck at {at:.2} on the way to ({x:.1}, {z:.1})"));
            }
            left = now;
        }
        if (at.y - floor).abs() > 0.06 {
            return Err(format!("stands at {at:.2}, not on {floor:.2}"));
        }
    }
    Ok(at)
}

/// Walks a body from `at` to length `z` by the stairs, leaning toward `x` across all the way between their ends
/// (what's in the way is slid along); past them it goes to the middle, so as not to push at a rail's end.
fn along(a: &Arena, mut at: Vec3, x: f32, z: f32) -> Result<Vec3, String> {
    let way = (z - at.z).signum();
    let mut steps = 0;
    while (z - at.z) * way > 0.05 {
        let x = if (-1.7..5.2).contains(&at.z) { x } else { 2.7 };
        let to = Vec2::new(x, at.z + way * 0.6);
        at = step(a, at, to)?;
        steps += 1;
        if steps > 600 {
            return Err(format!("stuck at {at:.2}"));
        }
    }
    Ok(at)
}

/// The way through every room, from the ground in front of the ramp and back to it, between the furniture.
fn through_the_ship() -> Vec<(f32, f32, f32)> {
    let (main, over, up) = (MAIN_DECK, 5.3, UPPER_DECK);
    let to_the_gunner = [(-1.3, 4.2, main), (-2.5, 5.2, main), (-2.6, 2.0, over), (-2.45, -2.0, over), (-2.45, -6.0, main), (-2.65, -13.0, main), (-1.6, -14.6, main)];
    let to_the_stairs = [(1.4, 4.3, main), (1.45, 6.3, main), (2.6, 6.4, main), (2.6, -2.7, up), (0.8, -3.5, up)];
    let mut route = vec![(0.0, -4.0, 3.18), (0.0, 0.5, 3.85), (0.0, 3.3, main)];
    route.extend(to_the_gunner);
    // the gunner's room, the right gallery as far as the stores before the well, back the way it came
    route.extend([(0.0, -15.8, main), (1.6, -14.6, main), (2.65, -13.0, main), (2.45, -5.2, main), (2.65, -13.0, main), (1.6, -14.6, main)]);
    route.extend(to_the_gunner.iter().rev());
    // the stairs, the crew room, the cockpit, and out
    route.extend(to_the_stairs);
    route.extend([(0.2, 3.0, up), (0.0, -5.5, up), (0.0, -9.6, up), (0.0, -5.5, up)]);
    route.extend(to_the_stairs.iter().rev());
    route.extend([(0.0, 3.3, main), (0.0, 0.5, 3.85), (0.0, -4.0, 3.18), (0.0, -15.0, GROUND)]);
    route
}

/// A body walks up the ramp, through the door, to the gunner's room and the right gallery, up the stairs,
/// through the crew room to the cockpit and all the way back out: it falls, sticks and stands in a solid
/// nowhere.
#[test]
fn a_body_walks_through_the_ship() {
    for parked in ships() {
        let (a, name) = (parked.arena(), parked.name);
        let out = walk(&a, Vec3::new(0.0, GROUND, -15.0), &through_the_ship());
        assert!(out.is_ok(), "{name}: {}", out.unwrap_err());
    }
}

/// Whoever comes at the ramp from the side, anywhere along it, gets on it where it is no higher than a step and is held beside it
/// where it is higher (`ship_rooms::ramp::sides`), up to where he walks under it. Nowhere does he stand in it, with the ramp between
/// his feet and his head. Nor does one who comes down over its edge and turns back.
#[test]
fn nobody_gets_into_the_ramp() {
    for parked in ships() {
        let (a, name) = (parked.arena(), parked.name);
        let (lo, hi) = parked.ramp.iter().flat_map(|(t, _)| *t).fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)));
        // (how high the ramp is over the ground there)
        let up = |z: f32| lo.y + (hi.y - lo.y) * (z - lo.z) / (hi.z - lo.z) - GROUND;
        let right = |at: Vec3, how: String| {
            let inside = at.x > lo.x && at.x < hi.x && at.z > lo.z && at.z < hi.z && (0.05..HEIGHT).contains(&(GROUND + up(at.z) - at.y));
            assert!(!inside, "{name}: {how}: he stands in the ramp at {at:.2}");
        };
        let (mut on, mut beside, mut under) = (0, 0, 0);
        for (side, z) in (0..=60).flat_map(|k| [-1.0, 1.0].map(|side| (side, -12.8 + 0.1 * k as f32))) {
            let how = format!("from the side {side} at {z:.1}");
            let mut at = Vec3::new(side * 4.0, GROUND, z);
            for _ in 0..80 {
                at = stride(&a, at, Vec2::new(0.0, z), HEIGHT).unwrap_or_else(|e| panic!("{name}: {how}: {e}"));
                right(at, how.clone());
            }
            let held = (at.x.abs() - hi.x - RADIUS).abs() < 0.02 && at.y < GROUND + 0.01;
            match up(z) {
                h if h < STEP_UP - 0.05 => { assert!(at.x.abs() < 0.2 && at.y > GROUND + h - 0.05, "{name}: {how} he doesn't get on it: {at:.2}"); on += 1 }
                h if h > STEP_UP + 0.25 && h < HEIGHT - 0.05 => { assert!(held, "{name}: {how} he isn't held beside it: {at:.2}"); beside += 1 }
                h if h > HEIGHT + 0.25 => { assert!(at.x.abs() < 0.2 && at.y < GROUND + 0.01, "{name}: {how} he doesn't get under it: {at:.2}"); under += 1 }
                _ => {}
            }
            // (down over its edge from on top of it, and back)
            if up(z) > 0.0 {
                let mut at = Vec3::new(side, GROUND + up(z), z);
                for k in 0..60 {
                    at = stride(&a, at, Vec2::new(if k < 16 { side * 6.0 } else { 0.0 }, z), 4.0).unwrap_or_else(|e| panic!("{name}: off it at {z:.1}: {e}"));
                    right(at, format!("off it at {z:.1} and back"));
                }
            }
        }
        println!("{name}: {on} ways onto the ramp, {beside} held beside it, {under} under it");
        assert!(on > 10 && beside > 30 && under > 10, "{name}: {on}, {beside}, {under}");
    }
}

/// One of the AI's gets wherever he goes on the ground round the ship by the way its ramp tells him (`ship_rooms::ramp`), from
/// under the hull, from beside it and from in front, and within 2 m of one who is over the ramp or on it, where a squad's follower
/// stands still (bf_play's play_follow.rs CHASE_ARRIVE). Without that way the ramp holds who comes from under the hull.
#[test]
fn the_ai_gets_round_the_ramp() {
    for parked in ships() {
        let (a, name) = (&parked.arena(), parked.name);
        let ramp = &parked.ship.ramp(&parked.ramp, Transform::IDENTITY).expect("a ramp let down");
        // (where he is once he is so near to it, or after 50 m)
        let go = |from: Vec2, to: Vec3, near: f32, told: bool| {
            let mut at = from.extend(GROUND).xzy();
            for _ in 0..(50.0 / STRIDE) as usize {
                if at.xz().distance(to.xz()) <= near {
                    break;
                }
                let next = ramp.way(at, to).filter(|_| told).unwrap_or(to);
                at = step(a, at, next.xz()).unwrap_or_else(|e| panic!("{name}: from {from:.1} to {to:.1}: {e}"));
            }
            at
        };
        // (all round the ramp but where it is too low to stand. The main legs are farther out and the nose's wheels farther in front:
        // those the AI's feelers see)
        let places = |i: i32| (-9..=1).map(move |k| Vec2::new(i as f32 * 1.4, k as f32 * 1.6)).filter(|p| p.x.abs() > 2.3 || !(-11.9..-7.7).contains(&p.y));
        let ways_from = |from: Vec2| {
            let round = [(0.0, -14.5), (3.0, -15.5), (-3.0, -15.5), (4.0, -10.0), (-4.0, -10.0), (0.0, -5.0), (2.0, 1.0)].map(|(x, z)| (Vec3::new(x, GROUND, z), 0.1));
            // (his leader in the cockpit and the crew room, and on the ramp itself)
            let over = (0..=10).flat_map(|k| [-1.5, 0.0, 1.5].map(|x| (x, -4.0 - 0.8 * k as f32))).flat_map(|(x, z)| {
                let on_it = a.floor_at(x, z, UPPER_DECK - 2.0, Mover::Player).map_or(UPPER_DECK, |f| f.0);
                [UPPER_DECK, on_it].map(|y| (Vec3::new(x, y, z), 2.0))
            });
            round.into_iter().chain(over).map(|(to, near)| {
                let end = go(from, to, near, true);
                let far = end.xz().distance(to.xz());
                assert!(far <= near, "{name}: from {from:.1} to {to:.1} he gets to {end:.2}, {far:.2} m from it");
            }).count()
        };
        let ways: usize = std::thread::scope(|threads| {
            let all: Vec<_> = (-3..=3).map(|i| threads.spawn(move || places(i).map(ways_from).sum::<usize>())).collect();
            all.into_iter().map(|t| t.join().expect("he gets everywhere")).sum()
        });
        let held = go(Vec2::new(0.0, -4.0), Vec3::new(0.0, GROUND, -22.0), 0.1, false);
        println!("{name}: {ways} ways gone; straight on he is held at {held:.2}");
        assert!(held.z > -8.5, "{name}: straight on he gets to {held:.2}: what is the way round the ramp for?");
    }
}

/// The stairs take a body up and down wherever between their rails it goes, and pressed to either side.
#[test]
fn the_stairs_hold_nobody() {
    for parked in ships() {
        let (a, name) = (parked.arena(), parked.name);
        for k in 0..=12 {
            let x = 1.9 + 0.15 * k as f32;
            let mut at = Vec3::new(2.7, MAIN_DECK, 6.35);
            for (z, floor) in [(-2.75, UPPER_DECK), (6.35, MAIN_DECK)] {
                at = along(&a, at, x, z).unwrap_or_else(|e| panic!("{name}: at {x:.2} across: {e}"));
                assert!((at.y - floor).abs() < 0.06, "{name}: at {x:.2} across: stands at {at:.2}, not on {floor}");
            }
        }
    }
}

/// A man as tall as Tex, the tallest of the squad (2.23 m from his soles to the top of his head as he stands: his
/// model in his idle clip), stands up on the upper deck where he walks: over the crew room to 2.4 m either side of
/// the middle, and over the cockpit to 1 m either side as far as the pilot's seat, nothing drawn is lower.
#[test]
fn tex_stands_up_on_the_upper_deck() {
    /// How tall he is (m), to the top of his head.
    const TEX: f32 = 2.23;
    for Parked { name, ship, .. } in ships() {
        let tris = drawn(&ship);
        let mut lowest = (f32::MAX, Vec3::ZERO);
        for (x, z) in (-12..=12).flat_map(|i| (0..=172).map(move |k| (i as f32 * 0.2, -10.4 + k as f32 * 0.1))) {
            // (over the stairs he is lower, and the rails stand in the way of the look up)
            if (x > 1.7 && (-2.4..2.0).contains(&z)) || (x.abs() > 1.01 && z < -5.0) {
                continue;
            }
            let from = Vec3::new(x, UPPER_DECK + 1.0, z);
            let over = tris.iter().filter_map(|(t, ..)| meet(t, from, Vec3::Y)).map(|m| m.0 + 1.0).fold(f32::MAX, f32::min);
            if over < lowest.0 {
                lowest = (over, from.with_y(UPPER_DECK + over));
            }
        }
        println!("{name}: the upper deck's lowest place is {:.3} m high, at {:.2}", lowest.0, lowest.1);
        assert!(lowest.0 > TEX, "{name}: {:.2} m high at {:.2}", lowest.0, lowest.1);
    }
}

/// Nobody gets under the stairs or the walkway's steps: a body sent at them from the side, at every quarter metre
/// along them and from both sides where there is room, is stopped or taken up on them, and never stands inside them:
/// on the deck with a tread over his feet and under his head.
#[test]
fn nobody_walks_under_the_steps() {
    for parked in ships() {
        let a = parked.arena();
        let Parked { name, ship, .. } = parked;
        // (the drawn treads and steps: level faces that look up, over the main deck and not a room's floor)
        let treads: Vec<[Vec3; 3]> = ship.faces.iter().filter(|f| f.look.drawn.is_some() && f.normal.y > 0.9 && f.look.stops == Stops::Nothing && f.points[0].y > MAIN_DECK + 0.1).flat_map(|f| fan(&f.points).collect::<Vec<_>>()).collect();
        let mut inside = vec![];
        for (from, to) in [(0.9, -2.7), (-4.0, -2.7), (1.0, 2.7)] {
            for k in 0..=10 {
                let z = 3.2 + 0.25 * k as f32;
                let Some((y, ..)) = a.floor_at(from, z, MAIN_DECK + 0.3, Mover::Player).filter(|f| (f.0 - MAIN_DECK).abs() < 0.06) else { continue };
                let mut at = Vec3::new(from, y, z);
                if !a.clear(at.xz(), RADIUS, y, y + HEIGHT, STEP_UP, Mover::Player) {
                    continue;
                }
                for _ in 0..60 {
                    match step(&a, at, Vec2::new(to, z)) {
                        Ok(now) => at = now,
                        Err(e) => panic!("{name}: sent to {to} at {z}: {e}"),
                    }
                    if treads.iter().any(|t| meet(t, at + Vec3::Y * 0.35, Vec3::Y).is_some_and(|m| m.0 < HEIGHT - 0.35)) {
                        inside.push(at);
                        break;
                    }
                }
            }
        }
        assert!(inside.is_empty(), "{name}: {} places under the steps, the first at {:.2}", inside.len(), inside[0]);
    }
}

/// Triangles by the square metres (x, z) they lie over: what a look straight up or down, or a short one, can meet.
fn by_square(tris: impl Iterator<Item = [Vec3; 3]>) -> HashMap<(i32, i32), Vec<[Vec3; 3]>> {
    let mut out: HashMap<_, Vec<_>> = HashMap::new();
    for t in tris {
        for square in squares(t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2])) {
            out.entry(square).or_default().push(t);
        }
    }
    out
}

/// The square metres (x, z) a box from `lo` to `hi` lies over.
fn squares(lo: Vec3, hi: Vec3) -> impl Iterator<Item = (i32, i32)> {
    let (lo, hi) = (lo.floor().as_ivec3(), hi.floor().as_ivec3());
    (lo.x..=hi.x).flat_map(move |x| (lo.z..=hi.z).map(move |z| (x, z)))
}

/// The speed the squad's four run at when a player has them (m/s): their types' own, 7.8 or 7.9 (viewer/docs/play/ground-speed.md).
/// A body keeps it in the air, but for a hundredth every thirtieth of a second (play.rs AIR_DRAG), left out here.
const RUN: f32 = 7.8;
/// The speed of the fastest dash among them (m/s), Brutus's.
const DASH: f32 = 8.7;
/// A jump still on its way after this long (s) never comes to rest: down from the upper deck to the ground is 1.5.
const LONGEST: f32 = 10.0;

/// A jump: which way and how fast it goes over the ground (x, z, m/s), and in how many steps a second it is flown.
type Jump = (Vec2, f32);

/// Where a body in the air comes down that is at `at`, rising at `up` m/s, the floor it last had under it at height `floor`: moved
/// as play.rs moves one, its rise held under the ship's ceilings (`under_rock`), its drop not swept but ended by that floor, its
/// move swept level with its feet where they are by then, and out of what it overlaps there; the floor taken that is under its
/// middle, or within LEDGE of it, no higher than a step over its feet, and one more than a step lower fallen to. An error says
/// where there is none, or that it never comes to rest, with the last of its way.
fn aloft(a: &Arena, ship: u32, (mut at, mut up, mut floor): (Vec3, f32, f32), (way, rate): Jump) -> Result<Vec3, String> {
    let (dt, mut trail) = (1.0 / rate, vec![]);
    for _ in 0..(LONGEST / dt) as usize {
        let (to, mut feet) = (at.xz() + way * dt, at.y + (up - GRAVITY * dt / 2.0) * dt);
        up -= GRAVITY * dt;
        if feet > at.y {
            let (mid, top) = (at.y + HEIGHT / 2.0, HEIGHT + HEAD_ROOM);
            feet = feet.min(ceiling(a, ship, at.xz(), to, RADIUS, mid, feet + top - mid).unwrap_or(f32::MAX) - top).max(floor);
        }
        let landed = up < 0.0 && feet <= floor;
        if landed {
            (feet, up) = (floor, 0.0);
        }
        let next = a.move_body(at.xz(), to, RADIUS, feet, feet + HEIGHT, STEP_UP, None, Mover::Player);
        let under = a.floor_at(next.x, next.y, feet + STEP_UP, Mover::Player).or_else(|| a.floor_around(next.x, next.y, LEDGE, feet - LEDGE_DROP, feet + STEP_UP, Mover::Player));
        floor = under.ok_or_else(|| format!("no floor under {:.2} in the world", next.extend(feet).xzy()))?.0;
        at = next.extend(feet).xzy();
        if landed && feet - floor <= STEP_UP {
            return Ok(at.with_y(floor));
        }
        trail.push(at);
    }
    let last: Vec<String> = trail.iter().skip(trail.len().saturating_sub(8)).map(|p| format!("{p:.3}")).collect();
    Err(format!("still on its way after {LONGEST} s, in the world at {}", last.join(", ")))
}

/// Where a body that jumps at `from` comes down (`aloft`).
fn leap(a: &Arena, ship: u32, from: Vec3, jump: Jump) -> Result<Vec3, String> {
    aloft(a, ship, (from, TAKE_OFF, from.y), jump)
}

/// The eight ways a body is sent from a place (x, z), each 1 long.
fn eight_ways() -> impl Iterator<Item = Vec2> {
    (0..8).map(|k| Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4))
}

/// The jumps a search makes in the ship (`search`).
#[derive(Clone, Copy)]
struct Jumps {
    /// from every how many rows and lines of the places it reaches
    apart: i32,
    /// how fast over the ground (m/s) and in how many steps a second, each of them all eight ways
    flights: &'static [(f32, f32)],
}

impl Jumps {
    /// Every one made from a place.
    fn each(self) -> impl Iterator<Item = Jump> {
        // (a standing one goes no way)
        self.flights.iter().flat_map(|&(speed, rate)| eight_ways().take(if speed > 0.0 { 8 } else { 1 }).map(move |way| (way * speed, rate)))
    }
}

/// The jumps of the check that always runs: a run's, from every third row and line, in a capture's steps, the longest there are, and
/// in a usual screen's.
const SOME: Jumps = Jumps { apart: 3, flights: &[(RUN, 15.0), (RUN, 60.0)] };
/// The jumps on a slope: as SOME, but at 30 steps a second and not at 15, at which the walkway's steps are too steep there for a
/// run's (viewer/docs/maps/troop-ship.md, "Not done").
const SOME_ON_A_SLOPE: Jumps = Jumps { apart: 3, flights: &[(RUN, 30.0), (RUN, 60.0)] };
/// The jumps of the two long checks: from everywhere, standing, at a walk, at half a run, at a run and at a dash. No dash at 15 steps
/// a second, for the same reason.
const EVERY: Jumps = Jumps { apart: 1, flights: &[
    (0.0, 15.0), (0.0, 30.0), (0.0, 60.0), (2.4, 15.0), (2.4, 30.0), (2.4, 60.0), (4.8, 15.0), (4.8, 30.0), (4.8, 60.0),
    (RUN, 15.0), (RUN, 30.0), (RUN, 60.0), (DASH, 30.0), (DASH, 60.0),
] };

/// One search of a ship (`search`).
#[derive(Clone, Copy)]
struct Search {
    /// how the ship leans: its frame in the world, turned about its origin
    lean: Quat,
    /// over which place it starts, in the ship's frame
    from: Vec3,
    /// how far it is sent each way from a place it has reached (m)
    reach: f32,
    /// the jumps it makes as well; None for one on foot alone
    jumps: Option<Jumps>,
}

/// A search on foot from the ground at (x, z) in front of the ramp, the ship on level ground.
const fn on_foot(x: f32, z: f32, reach: f32) -> Search {
    Search { lean: Quat::IDENTITY, from: Vec3::new(x, GROUND, z), reach, jumps: None }
}

/// The searches `a_body_is_right_wherever_it_gets` makes: a gap in a floor is found only by one whose places fall in it.
const SEARCHES: [Search; 3] = [on_foot(0.0, -15.0, 0.24), on_foot(0.03, -14.99, 0.222), on_foot(-0.07, -15.1, 0.238)];

/// Sends a body eight ways from every place it reaches, a place each 0.2 m, on foot and in the jumps asked for. Gives back the
/// places in the ship where it was right, in the ship's frame, and what was wrong elsewhere (`a_body_is_right_wherever_it_gets`),
/// the first few with the way it got there; from a wrong place it goes no further.
fn search(parked: &Parked, Search { lean, from, reach, jumps }: Search) -> (Vec<Vec3>, Vec<String>) {
    let (a, ship) = parked.with(&parked.furniture, lean);
    // (a place in the ship's frame: what is drawn of it, its hull and its rooms are looked at there)
    let ours = |p: Vec3| lean.inverse() * p;
    // (every look is straight up or down)
    let furniture = parked.furniture.shapes.parts.iter().flat_map(|p| p.indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]].map(|i| Vec3::from(p.positions[i as usize]))));
    let over_ground = by_square(drawn(&parked.ship).into_iter().map(|t| t.0).chain(parked.ramp.iter().map(|t| t.0)).chain(furniture));
    let look = |from: Vec3, d: Vec3| over_ground.get(&(from.x.floor() as i32, from.z.floor() as i32)).into_iter().flatten()
        .filter_map(|t| meet(t, from + Vec3::Y * 0.6, d)).map(|m| m.0).fold(f32::MAX, f32::min);
    // (what is wrong with a body that stands at `p`, in the ship's frame)
    let faults = |p: Vec3| {
        let mut out = vec![];
        // (what is under the middle of its feet, or within their breadth of it)
        let under = [Vec3::ZERO, Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z].map(|d| look(p + d * 0.12, Vec3::NEG_Y) - 0.6);
        if under.iter().all(|u| u.abs() > 0.3) {
            out.push(format!("the first drawn thing under it is {:.2} m under its feet", under[0]));
        }
        let over = look(p, Vec3::Y) + 0.6;
        if over < HEIGHT - 0.05 {
            out.push(format!("something drawn {over:.2} m over its feet"));
        }
        // (past the hull's ends and over its roof the skin is no width at all)
        let beside = parked.ship.skin.near(p.y + 1.0, p.z, 0.0) - p.x.abs();
        if beside < RADIUS * 0.5 {
            out.push(format!("{beside:.2} m from the hull's skin"));
        }
        out
    };
    let place = |p: Vec3| ((p.x / 0.2).round() as i32, (p.z / 0.2).round() as i32, (p.y / 0.4).round() as i32);
    // (the ramp's sides are open to the ground, and what lies out there isn't the ship's)
    let aboard = |p: Vec3| ours(p).y > 2.6;
    // (in the hold or in its doorway, from where a dash gets out over the ramp too, and a run where the ship's nose is down)
    let in_the_hold = |p: Vec3| {
        let (half, back) = if p.z < HOLD_END { (HOLD.1.x, HOLD_END) } else { (DOOR.0 - RADIUS + 0.05, HOLD_END + RADIUS) };
        p.x.abs() < half && (HOLD.0.z..back).contains(&p.z) && p.y < HOLD_CEILING
    };
    let start = lean * from;
    let start = start.with_y(a.floor_at(start.x, start.z, start.y + STEP_UP, Mover::Player).expect("a floor to start on").0);
    // (each place reached, with where it was first reached from and in which jump, and with every place it was reached from)
    let (mut seen, mut before, mut left) = (HashMap::from([(place(start), (start, None))]), HashMap::<_, Vec<_>>::new(), vec![start]);
    let (mut reached, mut wrong) = (vec![], vec![]);
    let say = |wrong: &mut Vec<String>, seen: &HashMap<(i32, i32, i32), (Vec3, Option<Jump>)>, p: Vec3, what: String| {
        let mut what = format!("at {:.2} in the ship: {what}", ours(p));
        // (at once, as a long search may be stopped before its end)
        if wrong.len() < 20 {
            let mut to = p;
            for (from, jump) in (0..12).map_while(|_| { let last = seen.get(&place(to)).copied(); last.inspect(|l| to = l.0) }) {
                what += &jump.map_or(format!(", from {:.2}", ours(from)), |(way, rate)| format!(", in a jump of {way:.1} m/s, {rate} steps a second, from {:.2}", ours(from)));
            }
            println!("{}: {what}", parked.name);
        }
        wrong.push(what);
    };
    while let Some(at) = left.pop() {
        let (here, stood) = (place(at), ours(at));
        // (off the steps' open side beside the door, and off the ledge under the stairs, which only a jump gets on)
        let open = (2.8..5.1).contains(&stood.z) && (-2.4..-1.4).contains(&stood.x) || stood.x > HOLD.1.x && (-3.5..0.0).contains(&stood.z);
        // (over an edge it falls from right beside it, in a capture's steps: the longest there are before a wall under it holds it.
        // How far down it is there says nothing: in a ship that leans, what is straight under it is behind that wall)
        let go = |p: Vec3, to: Vec2| {
            let next = stride(&a, p, to, if open { f32::MAX } else { STEP_UP })?;
            if next.y >= p.y - STEP_UP {
                return Ok(next);
            }
            let down = aloft(&a, ship, (next.with_y(p.y), 0.0, next.y), (Vec2::ZERO, 15.0))?;
            if down.y < p.y - 1.5 { Err(format!("falls {:.2} m, to {:.2}", p.y - down.y, ours(down))) } else { Ok(down) }
        };
        let on_foot = eight_ways().map(|d| ((0..3).try_fold(at, |p, _| go(p, at.xz() + d * reach)), None));
        let jumps = jumps.filter(|j| aboard(at) && here.0 % j.apart == 0 && here.1 % j.apart == 0);
        let in_the_air = jumps.into_iter().flat_map(Jumps::each).map(|jump| (leap(&a, ship, at, jump), Some(jump)));
        for (to, jump) in on_foot.chain(in_the_air) {
            // (a jump that leads to no place is named with what came of it)
            let told = |what: String| jump.map_or(what.clone(), |(way, rate)| format!("{what}, in a jump of {way:.1} m/s, {rate} steps a second; it had come there"));
            let p = match to {
                Ok(p) => p,
                Err(e) => {
                    if aboard(at) {
                        say(&mut wrong, &seen, at, told(e));
                    }
                    continue;
                }
            };
            let stands = ours(p);
            if !aboard(p) {
                // (who comes down there from the hold went out over the ramp; from anywhere else, through a wall or a floor)
                if aboard(at) && !(in_the_hold(stood) && stands.z < -4.0) {
                    say(&mut wrong, &seen, at, told(format!("it gets out of the ship, to {stands:.2}")));
                    continue;
                }
                if stands.x.abs() > 2.0 || !(-15.5..-4.0).contains(&stands.z) {
                    continue;
                }
            }
            before.entry(place(p)).or_default().push(here);
            if seen.contains_key(&place(p)) {
                continue;
            }
            seen.insert(place(p), (at, jump));
            assert!(seen.len() < 20_000, "{}: no end to the places a body gets to, the last {stands:.2}", parked.name);
            if aboard(p) {
                let faults = faults(stands);
                if !faults.is_empty() {
                    faults.into_iter().for_each(|what| say(&mut wrong, &seen, p, what));
                    continue;
                }
                reached.push(p);
            }
            left.push(p);
        }
    }
    // (back from the start along every way it went: where that doesn't lead, nobody gets out again)
    let (mut home, mut left) = (HashSet::from([place(start)]), vec![place(start)]);
    while let Some(p) = left.pop() {
        left.extend(before.get(&p).into_iter().flatten().filter(|q| home.insert(**q)));
    }
    for p in reached.iter().filter(|p| !home.contains(&place(**p))) {
        say(&mut wrong, &seen, *p, "no way back".into());
    }
    (reached.into_iter().map(ours).collect(), wrong)
}

/// Searches a ship: fails where anything was wrong, where a body didn't get into every room, or where it got on the ledge under
/// the stairs but by a jump.
fn right_everywhere(parked: &Parked, how: Search) {
    let (level, jumps) = (how.lean == Quat::IDENTITY, how.jumps.is_some());
    let which = format!("{}, from {:.2}{}{}", parked.name, how.from, if jumps { " with jumps" } else { "" }, if level { "" } else { ", on a slope" });
    let (reached, wrong) = search(parked, how);
    println!("{which}: {} places in the ship, {} wrong", reached.len(), wrong.len());
    assert!(wrong.is_empty(), "{which}: {} wrong, the first {}", wrong.len(), wrong[0]);
    let there = |x: f32, y: f32, z: f32| reached.iter().any(|p| p.distance(Vec3::new(x, y, z)) < 0.3);
    for (room, x, y, z) in [("the hold", 0.0, 3.85, 0.0), ("the back room", 0.0, MAIN_DECK, 4.0), ("the left gallery", -2.7, MAIN_DECK, -8.0), ("the walkway", -2.7, 5.3, 0.0),
                            ("the gunner's room", 1.2, MAIN_DECK, -17.2), ("the right gallery", 2.7, MAIN_DECK, -8.0), ("the crew room", 0.2, UPPER_DECK, 4.0), ("the cockpit", 0.0, UPPER_DECK, -9.6)] {
        assert!(there(x, y, z), "{which}: nobody gets to {room}");
    }
    // (with the ship's right side down it is reached from few places: from every one, but not from every third)
    let few = how.jumps.is_some_and(|j| j.apart > 1) && (how.lean * Vec3::X).y < -0.01;
    assert!(few || there(2.6, 5.3, -2.5) == jumps, "{which}: on the ledge under the stairs, or not");
}

/// Wherever a body can get to in the ship on foot, from the ground in front of the ramp, it is right (`search`): it falls nowhere
/// but off the open side of the steps beside the door (1.4 m at most), stands in no solid, has something drawn
/// under its feet and nothing drawn through its middle, stays inside the hull and can go back; and it gets into every room.
#[test]
fn a_body_is_right_wherever_it_gets() {
    for parked in ships() {
        SEARCHES.into_iter().for_each(|how| right_everywhere(&parked, how));
    }
}

/// And wherever it can get to with running jumps as well: over the rails, on the ledge under the stairs, and behind no wall, on
/// nothing that stands in the rooms; and every jump comes to rest, in the ship but for those out of the hold's mouth.
#[test]
fn a_body_is_right_wherever_it_jumps() {
    for parked in ships() {
        right_everywhere(&parked, Search { jumps: Some(SOME), ..SEARCHES[0] });
    }
}

/// Searches a ship that leans each of so many `degrees`, with its nose, its tail, its left and its right side down
/// (`right_everywhere`), all at once: a body, upright as ever, has less room between two walls there, falls toward the lower side of
/// the ship, and gets higher up a wall where the deck falls or the ceiling comes down toward it. From the hold, as the ramp's foot
/// isn't on level ground then. The game's ship, or without its data the made-up one.
fn right_on_slopes(degrees: &[f32], jumps: Jumps) {
    let parked = &real().unwrap_or_else(made_up);
    std::thread::scope(|threads| {
        for (degrees, down) in degrees.iter().flat_map(|d| [Vec3::NEG_Z, Vec3::Z, Vec3::NEG_X, Vec3::X].map(|down| (d, down))) {
            let lean = Quat::from_rotation_arc(Vec3::Y, (Vec3::Y + down * degrees.to_radians().tan()).normalize());
            let how = Search { lean, from: Vec3::new(0.0, 3.85, 0.0), jumps: Some(jumps), ..SEARCHES[0] };
            threads.spawn(move || right_everywhere(parked, how));
        }
    });
}

/// The same in a ship that leans as far as one may (MOST_LEAN).
#[test]
fn a_body_is_right_on_a_slope() {
    right_on_slopes(&[MOST_LEAN], SOME_ON_A_SLOPE);
}

/// And at less, with a run's jumps from every place: what catches one at one lean may not at another. By hand, as the next two.
#[test]
#[ignore = "takes some minutes"]
fn a_body_is_right_after_every_jump_on_a_slope() {
    right_on_slopes(&[2.0, 4.0, MOST_LEAN], Jumps { apart: 1, ..SOME_ON_A_SLOPE });
}

/// As `a_body_is_right_wherever_it_jumps`, with every jump (EVERY). By hand, when the rooms or the way a body moves have changed
/// (viewer/docs/maps/troop-ship.md, "Verified", has the command).
#[test]
#[ignore = "takes a quarter of an hour"]
fn a_body_is_right_after_every_jump_in_the_made_up_ship() {
    right_everywhere(&made_up(), Search { jumps: Some(EVERY), ..SEARCHES[0] });
}

/// See `a_body_is_right_after_every_jump_in_the_made_up_ship`: the same in the game's.
#[test]
#[ignore = "needs the game's data, and takes a quarter of an hour"]
fn a_body_is_right_after_every_jump_in_the_games_ship() {
    right_everywhere(&real().expect("the game's data"), Search { jumps: Some(EVERY), ..SEARCHES[0] });
}

/// How many steps a second a grenade is flown in: a capture's, the longest there are, and a usual screen's.
const RATES: [f32; 2] = [15.0, 60.0];
/// The ball a thrown grenade is (m), as bf_play's play_grenade.rs flies it (`fly_grenades`): its GRENADE_RADIUS. The library can't
/// reach that file, so this number and those under it are copies, which nothing keeps the same.
const BALL: f32 = 0.06;
/// What pulls it down (m/s2): play_grenade.rs GRENADE_GRAVITY.
const PULL: f32 = 9.81;
/// The share of its speed it keeps along what it meets: play_grenade.rs GROUND_FRICTION.
const KEPT: f32 = 0.3;
/// The share of its speed into what it meets that it bounces back with: play_grenade.rs RESTITUTION.
const BACK: f32 = 0.35;
/// The speed under which it doesn't bounce back any more (m/s): play_grenade.rs REST_SPEED.
const REST: f32 = 0.4;
/// The fastest a player throws anything (m/s): a Frag as hard as he can, 25.6 (23 N s over its 0.9 kg, play_grenade.rs
/// `throw_velocity`), the way he runs, whose 7.8 it gets as well (play.rs, `carry`).
const THROW: f32 = 33.4;
/// How long a Frag flies before it goes off (s).
const FUSE: f32 = 1.5;

/// One step of a thrown grenade in the parked ship, `dt` s long, as `fly_grenades` has it: off the ship's faces
/// (`bounced`) or onto the floor under it, pushed out of the walls round it, and never through one (`short_of`).
fn fly(a: &Arena, ship: u32, at: Vec3, v: &mut Vec3, dt: f32) -> Vec3 {
    v.y -= PULL * dt;
    let mut to = at + *v * dt;
    let floor = a.floor_below(to.x, to.z, at.y, Body::Thing).map_or(f32::MIN, |f| f.0) + BALL;
    let met = bounced(a, ship, at, to, BALL).or_else(|| (to.y < floor).then(|| (to.with_y(floor), Vec3::Y)));
    if let Some((off, n)) = met {
        to = off;
        let into = v.dot(n);
        if into < 0.0 {
            *v = (*v - n * into) * KEPT + if -into * BACK < REST { Vec3::ZERO } else { n * -into * BACK };
        }
    }
    let out = a.push_out(to.xz(), BALL, to.y - BALL, to.y + BALL, 0.0, Body::Thing);
    let n = (out - to.xz()).normalize_or_zero();
    let into = v.xz().dot(n);
    if into < 0.0 {
        *v -= Vec3::new(n.x, 0.0, n.y) * into * 1.5;
    }
    short_of(a, ship, at, Vec3::new(out.x, to.y, out.y), BALL)
}

/// How many ways a grenade is thrown from each place (`a_grenade_goes_through_no_wall`). With 1,187 and 2,003 ways at 15
/// steps a second, and 701 at 30 and at 60, none was wrong either, in both ships.
const THROWS: usize = 60;
/// From how high over a grenade the ground its blast is put on is looked for (m), or from half way to a ceiling closer to
/// it: play_grenade.rs `blast`, play_troop_ship.rs `under_the_deck`.
const LOOK: f32 = 0.5;

/// A grenade thrown in the rooms stays in the ship, but for one that goes out by the ramp's mouth: from places in every
/// room, whatever way it is thrown, it goes through nothing that is drawn solid and lies inside the hull at the end. And
/// wherever on its way it goes off, the ground its blast is put on is under it, not over a ceiling it is close to.
#[test]
fn a_grenade_goes_through_no_wall() {
    for parked in ships() {
        let (a, ship) = parked.landed();
        let Parked { name, ship: Ship { faces, hold, lining, pane, skin, .. }, .. } = &parked;
        // (the hold's walls, but for the open door's leaves, and not its floor: the game's own landing is drawn up to 10 cm off
        // its collision)
        let of = |sheets: &[Sheet]| sheets.iter().flat_map(|s| &s.tris).map(|t| t.map(|c| c.at)).collect::<Vec<_>>();
        let hold = of(hold).into_iter().filter(|t| t[0].z < HOLD_END + 0.02 && area(t).normalize().y.abs() < 0.4);
        let walls = by_square(faces.iter().filter(|f| f.look.drawn.is_some() && f.look.stops == Stops::All).flat_map(|f| fan(&f.points).collect::<Vec<_>>())
            .chain(hold).chain(of(lining)).chain(pane.iter().map(|t| t.map(|c| c.at))));
        let (mut out, mut close, mut wrong) = (0, 0, vec![]);
        let throws = PLACES.iter().flat_map(|&o| ways(THROWS).map(move |d| (Vec3::from(o), d))).flat_map(|(o, d)| RATES.map(|rate| (o, d, rate)));
        for (from, d, rate) in throws {
            let (mut at, mut v, mut by_the_ramp, mut through, mut low, mut above) = (from, d * THROW, false, false, false, None);
            for _ in 0..(FUSE * rate) as usize {
                let to = fly(&a, ship, at, &mut v, 1.0 / rate);
                let (way, far) = ((to - at).normalize_or_zero(), at.distance(to));
                through = squares(at.min(to), at.max(to)).filter_map(|s| walls.get(&s)).flatten().any(|t| meet(t, at, way).is_some_and(|m| m.0 < far));
                by_the_ramp = through_the_ramp(at, way, far);
                if through || by_the_ramp {
                    break;
                }
                at = to;
                let over = ceiling(&a, ship, at.xz(), at.xz(), BALL, at.y, LOOK);
                let top = over.map_or(at.y + LOOK, |c| (at.y + c) * 0.5);
                low |= over.is_some();
                above = above.or_else(|| a.floor_below(at.x, at.z, top, Body::Thing).filter(|f| f.0 > at.y).map(|f| (at, f.0)));
            }
            out += by_the_ramp as usize;
            close += low as usize;
            if let Some((at, y)) = above {
                wrong.push(format!("from {from:.1} toward {d:.2} at {rate} steps a second: at {at:.2} its blast would be put at {y:.2}"));
            }
            if !by_the_ramp && (through || at.x.abs() > skin.near(at.y, at.z, 0.0) + BALL) {
                wrong.push(format!("from {from:.1} toward {d:.2} at {rate} steps a second: {} at {at:.2}", if through { "through a wall" } else { "out of the hull" }));
            }
        }
        println!("{name}: {} grenades thrown, {out} out by the ramp, {close} close under a ceiling, {} wrong", PLACES.len() * THROWS * RATES.len(), wrong.len());
        assert!(wrong.is_empty(), "{name}: {} grenades, the first of them:\n{}", wrong.len(), wrong[..wrong.len().min(12)].join("\n"));
    }
}
