//! What stands in a ship's rooms (#983, `super`): props of the game's put down where the ship's own list has them, what they
//! stop, and what keeps people off them. Nothing of theirs is in the code but their names: the meshes, pictures and collision
//! surfaces are read from the player's files (`Stock`), mostly from other levels' archives than the ship's own, as no level has
//! them all, by the loader made for the hummer's cab (#984, bf/props.rs). What it doesn't do is here: a prop's collision, which is
//! its archetype's own surface, placed, turned and sized with the prop.
//!
//! `R` is the ship's rooms: whatever it tells its spaces apart by, as each is lit by lamps of its own.

use std::path::Path;

use bevy::math::{Mat4, Vec2, Vec3, Vec3Swizzles};

use super::body::{HEIGHT, STEP_UP};
use super::clip::{area, fan, within, Cell};
use super::HOLLOW_METAL;
use crate::arena::FLOOR_NORMAL;
use crate::bf::character::Game;
use crate::bf::props::{Props, Thing, Want};
use crate::level_scene::visible;
use crate::shapes::{bounds_of, Paint, Shapes};

/// A prop of the game's: a mesh, and the archetype whose collision surface it has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kind {
    /// what it is, for the log
    pub name: &'static str,
    /// its drawn mesh (`<mesh name>`)
    pub mesh: u32,
    /// its archetype (`<archetype name>`), which has its collision surface; None for one that has none in the game
    pub archetype: Option<u32>,
    /// the levels' archives that have both, the first choice first
    pub from: &'static [&'static str],
    /// placed by the middle of its height, not by its foot: a panel on a wall
    pub held: bool,
    /// the only part of it that is put down, a box of the mesh's own frame from corner to corner: the mesh's triangles that lie in it,
    /// and what is in it of the surface; None for all of it
    pub part: Option<(Vec3, Vec3)>,
}

impl Kind {
    /// A prop that stands on its foot.
    pub const fn new(name: &'static str, mesh: u32, archetype: u32, from: &'static [&'static str]) -> Kind {
        Kind { name, mesh, archetype: Some(archetype), from, held: false, part: None }
    }

    /// Whether a triangle of its mesh is put down (`part`).
    fn has(&self, t: &[Vec3; 3]) -> bool {
        self.part.is_none_or(|(lo, hi)| t.iter().all(|p| p.cmpge(lo).all() && p.cmple(hi).all()))
    }

    /// What is put down of a triangle of its surface, whose own are larger than the mesh's (`part`).
    fn cut(&self, t: &[Vec3; 3]) -> Vec<[Vec3; 3]> {
        self.part.map_or_else(|| vec![*t], |(lo, hi)| fan(&within(t, &Cell::of_box(lo, hi).0)).collect())
    }

    /// What is read for it: its mesh, and its archetype's surface where it has one.
    fn things(&self) -> impl Iterator<Item = Thing> {
        std::iter::once(Thing::Mesh(self.mesh)).chain(self.archetype.map(Thing::Surface))
    }
}

/// One prop put down.
#[derive(Clone, Copy, Debug)]
pub struct Prop<R> {
    pub kind: Kind,
    /// where the middle of its foot goes: of the box round its drawn mesh, or round the part of that which is put down (its middle for
    /// one that is held)
    pub at: Vec3,
    /// how far it is turned about the upright (degrees, counterclockwise from above)
    pub turn: f32,
    /// how far it is rolled about its own x axis first (degrees): a gun stood muzzle up, a lamp hung
    pub roll: f32,
    /// its size along its own axes, before the roll and the turn
    pub scale: Vec3,
    pub room: R,
}

impl<R> Prop<R> {
    /// The matrix that puts its mesh, whose drawn box is from `lo` to `hi`, where it stands.
    fn place(&self, (lo, hi): (Vec3, Vec3)) -> Mat4 {
        let middle = (lo + hi) / 2.0;
        let foot = if self.kind.held { middle } else { middle.with_y(lo.y) };
        Mat4::from_translation(self.at) * Mat4::from_rotation_y(self.turn.to_radians()) * Mat4::from_rotation_x(-self.roll.to_radians())
            * Mat4::from_scale(self.scale) * Mat4::from_translation(-foot)
    }
}

/// Every kind of prop among `props`, once.
pub fn kinds<R>(props: &[Prop<R>]) -> Vec<Kind> {
    let mut out: Vec<Kind> = vec![];
    for p in props {
        if !out.contains(&p.kind) {
            out.push(p.kind);
        }
    }
    out
}

/// The game's props as they are read (`read`): one of each kind, in its mesh's own frame.
pub struct Stock {
    kinds: Vec<Kind>,
    /// their meshes and materials, what each stops, and what wasn't found
    pub props: Props,
}

impl Stock {
    /// Reads `kinds` from the archives in `dir`, `base` as `Props::read` has it, and with them `also`: whatever else the ship is made of
    /// (it is in `props`; what of it wasn't found is in `props.missing`). Blocks as that does, for about half a second the first time.
    pub fn read(base: &Game, dir: &Path, kinds: Vec<Kind>, also: &[Want]) -> Stock {
        let wants: Vec<Want> = kinds.iter().flat_map(|k| k.things().map(|thing| Want { thing, from: k.from })).chain(also.iter().copied()).collect();
        Stock { props: Props::read(base, dir, &wants), kinds }
    }

    /// What none of the archives gave of the props, by the name of the one the ship goes without, with why. (Of what else was read the ship
    /// itself says what it lacks.)
    pub fn missing(&self) -> impl Iterator<Item = (&'static str, &str)> {
        let name = |thing: Thing| self.kinds.iter().find(|k| k.things().any(|t| t == thing)).map(|k| k.name);
        self.props.missing.iter().filter_map(move |(thing, why)| Some((name(*thing)?, why.as_str())))
    }

    /// Puts `props` down in a ship whose own triangles are `ship`, those that stop everything and those that hold people (what stands
    /// too near one of its walls for a body to pass is closed off up to it, `fences`). `fence` says between which heights (y) walls
    /// keep people off what stands in a room, at each corner (x, z) of it: from its deck to over what a jump and a step reach there
    /// (`super::walls::OUT_OF_REACH`).
    pub fn furnish<R: Copy + PartialEq>(&self, props: &[Prop<R>], ship: impl Iterator<Item = [Vec3; 3]>, fence: impl Fn(R, Vec2) -> (f32, f32)) -> Furniture<R> {
        let (mut out, mut stands) = (Furniture::default(), vec![]);
        for p in props {
            let Some(geosets) = self.props.meshes.get(&p.kind.mesh) else { continue };
            // (one whose surface wasn't found is left out too: people would walk through it)
            let Some(surface) = p.kind.archetype.map_or(Some(&[][..]), |a| self.props.surfaces.get(&a).map(|s| &s[..])) else { continue };
            let Some(bounds) = bounds_of(geosets, |_, t| p.kind.has(t)) else { continue };
            let at = p.place(bounds);
            // (a geoset whose material no level has isn't drawn, as on a level)
            for g in geosets.iter().filter(|g| visible(&self.props.materials, g)) {
                out.shapes.place(Paint::plain((p.room, g.material)), g, |t| p.kind.has(t), at, false);
            }
            let first = out.solid.len();
            out.solid.extend(surface.iter().flat_map(|(t, material)| p.kind.cut(t).into_iter().map(|t| (t.map(|c| at.transform_point3(c)), *material))));
            // (what hangs or is held stands on no deck)
            let corners = || out.solid[first..].iter().flat_map(|(t, _)| *t).map(|c| c.xz());
            if p.roll == 0.0 && !p.kind.held && out.solid.len() > first {
                stands.push((p.room, corners().fold(Vec2::MAX, Vec2::min), corners().fold(Vec2::MIN, Vec2::max)));
            }
            out.count += 1;
        }
        out.blocker = fences(&stands, &ship.collect::<Vec<_>>(), fence).into_iter().map(|t| (t, HOLLOW_METAL)).collect();
        out
    }
}

/// A ship's furniture as it stands, in the ship's frame.
pub struct Furniture<R> {
    /// how many props there are
    pub count: usize,
    /// what is drawn of them: a part for each room and material of the game's
    pub shapes: Shapes<(R, u32)>,
    /// what they stop: the game's own surfaces, with their world materials
    pub solid: Vec<([Vec3; 3], u8)>,
    /// what holds people alone (`fences`)
    pub blocker: Vec<([Vec3; 3], u8)>,
}

impl<R> Default for Furniture<R> {
    fn default() -> Self {
        Furniture { count: 0, shapes: Shapes::default(), solid: vec![], blocker: vec![] }
    }
}

/// How near (m) two props stand to each other, or one to a wall, for people to be kept out from between them (`fences`): a body's
/// breadth (0.8, `super::body::RADIUS` twice) and what one that stands upright takes up more of that in a ship that leans, as walls
/// hold it from a step over its feet to its head (14 cm at 6 degrees). Reloaded's own.
const NO_WAY: f32 = 0.95;
/// What lies nearer to each other than this (m) has nothing between it to be closed off. Reloaded's own.
const TOUCH: f32 = 0.01;
/// How far (m) a wall has to come round a thing's corner to be in front of that side of it: one that comes less is beside the thing, and
/// nothing is closed for it. The troop ship's bunks have a panel at their back that is longer than their beds, and those go 2.5 cm through
/// it: nobody is to be held off its ends. Reloaded's own.
const CORNER: f32 = 0.03;

/// What a prop takes up of a deck: its room, and from where to where (x, z) what it stops reaches.
type Stand<R> = (R, Vec2, Vec2);

/// What is between a stand whose deck is at height `deck` and a wall of its room, on each side of it where nobody gets through
/// (NO_WAY): from that side, as wide as it is, to the nearest of `ship`'s triangles that would hold a body on the deck there.
/// It is as deep all along as at that nearest place. So a gap that widens along a slanting wall stays open behind that, nothing is
/// closed on a side that the wall touches or reaches into anywhere, and past a corner no wall is looked for (CORNER). The troop ship has
/// such gaps, up to 0.57 m wide along a side and 0.81 past a corner; nobody ended in one in the searches of its rooms
/// (viewer/docs/maps/troop-ship.md, "Verified").
fn to_the_walls<R: Copy>((room, lo, hi): Stand<R>, deck: f32, ship: &[[Vec3; 3]]) -> Vec<Stand<R>> {
    let middle = (lo + hi) / 2.0;
    // (as the arena tells them: by the side a body's feet are on, whatever isn't a floor from there, a ceiling that slants down too)
    let wall = |t: &&[Vec3; 3]| {
        let n = area(*t);
        n.y * n.dot(middle.extend(deck).xzy() - t[0]).signum() < FLOOR_NORMAL * n.length()
    };
    [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y].into_iter().filter_map(|way| {
        // (the space from its middle out that way, over the heights a wall holds a body at)
        let (side, plus, minus) = (((hi - lo) / 2.0).dot(way.abs()), way.max(Vec2::ZERO), (-way).max(Vec2::ZERO));
        let (from, to) = (lo + (side * plus) - NO_WAY * minus, hi - (side * minus) + NO_WAY * plus);
        // (how far off the nearest wall in it is; without so much of it at each corner)
        let free = |corner: f32| {
            let corner = (Vec2::ONE - way.abs()) * corner;
            let (low, high) = ((from + corner).extend(deck + STEP_UP).xzy(), (to - corner).extend(deck + HEIGHT).xzy());
            let near = |t: &&[Vec3; 3]| t[0].max(t[1]).max(t[2]).cmpge(low).all() && t[0].min(t[1]).min(t[2]).cmple(high).all();
            let space = Cell::of_box(low, high);
            ship.iter().filter(near).filter(wall).flat_map(|t| within(t, &space.0)).map(|p| way.dot(p.xz() - middle) - side).fold(NO_WAY, f32::min)
        };
        let deep = free(0.0);
        // (one that stands against the wall, or in it, needs nothing)
        ((TOUCH..NO_WAY).contains(&deep) && free(CORNER) < NO_WAY).then(|| (room, from + side * plus + (NO_WAY - deep) * minus, to - side * minus - (NO_WAY - deep) * plus))
    }).collect()
}

/// The walls, for people alone, that keep them off what stands at `stands`, as high as `reach` says (`Stock::furnish`). Whoever
/// got on a chair or a bed of a low room in a jump would have his head through the ceiling, and behind a crate whose side can be
/// walked up there may be no room for a body to come down. Four upright ones round each, met from both sides, and round what is
/// between two of them, or between one and a wall of the ship's (`ship`, its triangles; as far as `to_the_walls` goes), where nobody
/// gets through (NO_WAY): a jump pressed a body into gaps a little narrower than it is, and it didn't get out again.
fn fences<R: Copy + PartialEq>(stands: &[Stand<R>], ship: &[[Vec3; 3]], reach: impl Fn(R, Vec2) -> (f32, f32)) -> Vec<[Vec3; 3]> {
    let between = |a: &Stand<R>, b: &Stand<R>| {
        // (from `hi` to `lo` along the axis they are apart on, and over what they share of the other; or from corner to corner)
        let (lo, hi) = (a.1.max(b.1), a.2.min(b.2));
        let apart = (lo - hi).max(Vec2::ZERO);
        (a.0 == b.0 && apart.max_element() > TOUCH && apart.length() < NO_WAY).then(|| (a.0, lo.min(hi), lo.max(hi)))
    };
    let mut boxes = stands.to_vec();
    boxes.extend(stands.iter().enumerate().flat_map(|(k, a)| stands[..k].iter().filter_map(move |b| between(a, b))));
    boxes.extend(stands.iter().flat_map(|s| to_the_walls(*s, reach(s.0, s.1).0, ship)));
    // (what lies within another, as what stands on a crate does, needs none of its own)
    let mut round: Vec<Stand<R>> = vec![];
    boxes.sort_by(|a, b| (b.2 - b.1).element_product().total_cmp(&(a.2 - a.1).element_product()));
    for b in boxes {
        if !round.iter().any(|r| r.0 == b.0 && r.1.cmple(b.1).all() && r.2.cmpge(b.2).all()) {
            round.push(b);
        }
    }
    round.into_iter().flat_map(|(room, lo, hi)| {
        // (each corner's foot and top)
        let corners = [lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)].map(|p| { let (foot, top) = reach(room, p); [foot, top].map(|y| p.extend(y).xzy()) });
        (0..4).flat_map(move |k| {
            let ([a, c], [b, d]) = (corners[k], corners[(k + 1) % 4]);
            [[a, b, d], [a, d, c], [a, d, b], [a, c, d]]
        })
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The box round a made-up mesh, off its own origin: 0.4 wide, 1 high and 2 long.
    const BOX: (Vec3, Vec3) = (Vec3::new(1.0, 0.5, -3.0), Vec3::new(1.4, 1.5, -1.0));
    /// A made-up room's deck (y).
    const DECK: f32 = 3.0;
    /// How high the fences in it go (y).
    const TOP: f32 = 7.0;

    /// A prop at a place of its own, one that stands or one held by its middle.
    fn prop(held: bool, turn: f32, roll: f32, scale: Vec3) -> Prop<u8> {
        Prop { kind: Kind { held, ..Kind::new("box", 1, 2, &[]) }, at: Vec3::new(3.0, 2.0, -5.0), turn, roll, scale, room: 0 }
    }

    /// The box round `points`, less than a tenth of a millimetre out of `want` (from `at`) or the test fails.
    fn boxed(points: impl Iterator<Item = Vec3>, at: Vec3, want: (Vec3, Vec3), what: &str) {
        let (lo, hi) = points.fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p - at), hi.max(p - at)));
        assert!(lo.abs_diff_eq(want.0, 1e-4) && hi.abs_diff_eq(want.1, 1e-4), "{what}: from {lo:.3} to {hi:.3}, not {:.3} to {:.3}", want.0, want.1);
    }

    /// A prop stands on the middle of its foot, turned and sized; a lamp hangs there; a gun's middle is there and its
    /// muzzle, its mesh's -z end, is up.
    #[test]
    fn a_prop_stands_where_it_is_put() {
        let corners = || [BOX.0, BOX.1].into_iter().flat_map(|x| [BOX.0, BOX.1].into_iter().flat_map(move |y| [BOX.0, BOX.1].map(|z| Vec3::new(x.x, y.y, z.z))));
        let v = Vec3::new;
        for (what, p, lo, hi) in [
            ("standing", prop(false, 0.0, 0.0, Vec3::ONE), v(-0.2, 0.0, -1.0), v(0.2, 1.0, 1.0)),
            ("turned", prop(false, 90.0, 0.0, Vec3::ONE), v(-1.0, 0.0, -0.2), v(1.0, 1.0, 0.2)),
            ("sized and turned", prop(false, 90.0, 0.0, v(0.5, 2.0, 0.25)), v(-0.25, 0.0, -0.1), v(0.25, 2.0, 0.1)),
            ("hung", prop(false, 0.0, 180.0, Vec3::ONE), v(-0.2, -1.0, -1.0), v(0.2, 0.0, 1.0)),
            ("held", prop(true, 0.0, -90.0, Vec3::ONE), v(-0.2, -1.0, -0.5), v(0.2, 1.0, 0.5)),
        ] {
            let at = p.place(BOX);
            boxed(corners().map(|c| at.transform_point3(c)), p.at, (lo, hi), what);
        }
        let (gun, side) = (prop(true, 0.0, -90.0, Vec3::ONE), prop(false, 90.0, 0.0, Vec3::ONE));
        assert!(gun.place(BOX).transform_vector3(Vec3::NEG_Z).y > 0.999);
        // (counterclockwise seen from above: its right side goes to the nose)
        assert!(side.place(BOX).transform_vector3(Vec3::X).z < -0.999);
        assert_eq!(kinds(&[gun, side, gun]).len(), 2);
    }

    /// The walls that keep people off the props stand upright from the deck up, each met from both sides: round one of them;
    /// round two that nobody gets through between, and what is between them; not between two farther apart, nor in
    /// different rooms; and none round what lies within another.
    #[test]
    fn fences_stand_round_the_props() {
        let fences = |stands: &[Stand<u8>]| fences(stands, &[], |_, _| (DECK, TOP));
        let stand = |room: u8, x: f32, z: f32| (room, Vec2::new(x, z), Vec2::new(x + 1.0, z + 2.0));
        let (alone, near, far) = (stand(0, 0.0, 0.0), stand(0, 1.5, 0.5), stand(0, 2.0, 0.5));
        let walls = fences(&[alone]);
        boxed(walls.iter().flatten().copied(), Vec3::ZERO, (Vec3::new(0.0, DECK, 0.0), Vec3::new(1.0, TOP, 2.0)), "its fence");
        let faces: Vec<Vec3> = walls.iter().map(|t| (t[1] - t[0]).cross(t[2] - t[0]) / 2.0).collect();
        assert!(faces.iter().all(|n| n.y.abs() < 1e-4));
        for way in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            // (one side of each of the two walls across it)
            let want = 2.0 * (TOP - DECK) * if way.x == 0.0 { 1.0 } else { 2.0 };
            let area: f32 = faces.iter().map(|n| n.dot(way)).filter(|a| *a > 1e-4).sum();
            assert!((area - want).abs() < 1e-3, "{area:.3} m2 facing {way}, not {want:.3}");
        }
        let count = |stands: &[Stand<u8>]| fences(stands).len() / walls.len();
        assert_eq!([count(&[alone, near]), count(&[near, alone]), count(&[alone, far]), count(&[alone, (1, near.1, near.2)])], [3, 3, 2, 2]);
        // (corner to corner, 0.71 and 1.13 m apart)
        assert_eq!([count(&[alone, stand(0, 1.5, 2.5)]), count(&[alone, stand(0, 1.8, 2.8)])], [3, 2]);
        boxed(fences(&[alone, near])[2 * walls.len()..].iter().flatten().copied(), Vec3::ZERO, (Vec3::new(1.0, DECK, 0.5), Vec3::new(1.5, TOP, 2.0)), "what is between");
        assert_eq!(count(&[alone, (0, Vec2::splat(0.2), Vec2::splat(0.7))]), 1);
        // (each of its corners as high as it is to be there)
        let lower = super::fences(&[alone], &[], |_, corner| (DECK, TOP - corner.x));
        assert!(lower.len() == walls.len() && lower.iter().flatten().all(|p| p.y == DECK || p.y == TOP - p.x), "{lower:?}");
    }

    /// Between a prop and a wall of the ship's too near it to get through, the gap is closed up to where the wall holds a body that
    /// stands on the deck: at his head for one that leans in over him. Not where there is room, nor for what he steps over or walks
    /// up. Beside a wall that slants along the side it is closed as deep as at the wall's nearest place, and not at all where the
    /// wall comes up to the prop, nor for one past its corner.
    #[test]
    fn a_gap_to_a_wall_is_closed() {
        // (a wall along z beside the stand, from one place (x, y) of it up to another)
        let wall = |a: (f32, f32), b: (f32, f32)| super::super::clip::fan(&[(a, -5.0), (a, 5.0), (b, 5.0), (b, -5.0)].map(|((x, y), z)| Vec3::new(x, DECK + y, z))).collect::<Vec<_>>();
        // (an upright one from one place (x, z) on the deck to another)
        let slanting = |a: (f32, f32), b: (f32, f32)| super::super::clip::fan(&[(a, 0.0), (b, 0.0), (b, 4.0), (a, 4.0)].map(|((x, z), y)| Vec3::new(x, DECK + y, z))).collect::<Vec<_>>();
        let (lo, hi) = (Vec2::ZERO, Vec2::new(1.0, 2.0));
        let closed = |ship: &[[Vec3; 3]]| to_the_walls((0u8, lo, hi), DECK, ship);
        for (what, ship, to) in [
            ("an upright wall", wall((1.6, 0.0), (1.6, 4.0)), Some(1.6)),
            ("one that leans in", wall((2.2, 0.0), (1.2, 2.0)), Some(1.25)),
            ("one farther off", wall((2.0, 0.0), (2.0, 4.0)), None),
            ("a sill", wall((1.6, 0.0), (1.6, 0.4)), None),
            ("a slope to walk up", wall((1.2, 0.0), (2.2, 0.9)), None),
            ("one that slants away", slanting((1.3, 0.0), (1.8, 2.0)), Some(1.3)),
            ("one that comes up to it", slanting((1.0, 0.0), (1.5, 2.0)), None),
            ("one past its corner", slanting((1.3, 2.3), (1.3, 5.0)), None),
            ("one that comes 2 cm round it", slanting((1.3, 1.98), (1.3, 5.0)), None),
            ("one that comes farther", slanting((1.3, 1.9), (1.3, 5.0)), Some(1.3)),
        ] {
            let got = closed(&ship);
            assert_eq!(got.len(), to.is_some() as usize, "{what}: {got:?}");
            for ((_, from, end), x) in got.iter().zip(to) {
                assert!(from.abs_diff_eq(Vec2::new(1.0, 0.0), 1e-4) && end.abs_diff_eq(Vec2::new(x, 2.0), 1e-4), "{what}: from {from:.3} to {end:.3}");
            }
        }
        // (on the other three sides too: the same wall turned round the stand)
        for (turn, from, end) in [(1, Vec2::new(0.0, 2.0), Vec2::new(1.0, 2.6)), (2, Vec2::new(-0.6, 0.0), Vec2::new(0.0, 2.0)), (3, Vec2::new(0.0, -0.6), Vec2::new(1.0, 0.0))] {
            let middle = ((lo + hi) / 2.0).extend(0.0).xzy();
            // (0.6 m from the side it comes to)
            let off = if turn == 2 { 0.0 } else { 0.5 };
            let ship: Vec<[Vec3; 3]> = wall((1.6 + off, 0.0), (1.6 + off, 4.0)).iter().map(|t| t.map(|p| {
                let d = p - middle;
                middle + (0..turn).fold(d, |d, _| Vec3::new(-d.z, d.y, d.x))
            })).collect();
            let got = closed(&ship);
            assert!(got.len() == 1 && got[0].1.abs_diff_eq(from, 1e-4) && got[0].2.abs_diff_eq(end, 1e-4), "turned {turn} times: {got:?}, not {from} to {end}");
        }
    }

    /// Of a prop with a surface nothing is put down, drawn or solid, where the surface is missing, and it is said; one that has
    /// none in the game is drawn and stops nothing. What stands is fenced, what hangs isn't.
    #[test]
    fn a_prop_is_as_solid_as_the_game_has_it() {
        let v = |x: f32, y: f32, z: f32| [x, y, z];
        let geoset = crate::bf::character::Geoset { positions: vec![v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0), v(0.0, 1.0, 2.0)], normals: vec![v(0.0, 0.0, 1.0); 3], uvs: vec![[0.0; 2]; 3],
                                                    joints: vec![], weights: vec![], indices: vec![0, 1, 2], material: 7, indoor: false, frames: vec![] };
        let (whole, open, lost) = (Kind::new("whole", 1, 11, &[]), Kind { archetype: None, ..Kind::new("open", 2, 0, &[]) }, Kind::new("lost", 3, 13, &[]));
        let mut props = Props::read(&Game::empty(Default::default()), Path::new("nowhere"), &[]);
        props.meshes = [1, 2, 3].map(|m| (m, vec![geoset.clone()])).into();
        props.surfaces = [(11, vec![(geoset.positions.iter().map(|p| Vec3::from(*p)).collect::<Vec<_>>().try_into().expect("three corners"), 5)])].into();
        props.missing = vec![(Thing::Surface(13), "e01: not found".into())];
        let stock = Stock { kinds: vec![whole, open, lost], props };
        assert_eq!(stock.missing().collect::<Vec<_>>(), [("lost", "e01: not found")]);
        let put = |kind: Kind, roll: f32| { let f = stock.furnish(&[Prop { kind, roll, ..prop(false, 0.0, 0.0, Vec3::ONE) }], std::iter::empty(), |_, _| (DECK, TOP)); (f.count, f.solid.len(), f.blocker.len()) };
        assert_eq!([put(whole, 0.0), put(whole, 180.0), put(open, 0.0), put(lost, 0.0)], [(1, 1, 16), (1, 1, 0), (1, 0, 0), (0, 0, 0)]);
    }
}
