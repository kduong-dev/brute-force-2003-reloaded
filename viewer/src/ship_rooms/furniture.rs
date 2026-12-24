//! What stands in a ship's rooms (#983, `super`): props of the game's put down where the ship's own list has them, what they
//! stop, and what keeps people off them. Nothing of theirs is in the code but their names: the meshes, pictures and collision
//! surfaces are read from the player's files (`Stock`), mostly from other levels' archives than the ship's own, as no level has
//! them all, by the loader made for the hummer's cab (#984, bf/props.rs). What it doesn't do is here: a prop's collision, which is
//! its archetype's own surface, placed, turned and sized with the prop.
//!
//! `R` is the ship's rooms: whatever it tells its spaces apart by, as each is lit by lamps of its own.

use std::path::Path;

use bevy::math::{Mat4, Vec2, Vec3, Vec3Swizzles};

use super::HOLLOW_METAL;
use crate::bf::character::Game;
use crate::bf::props::{Props, Thing, Want};
use crate::level_scene::visible;
use crate::shapes::{bounds_of, Paint, Shapes};

/// A prop of the game's: a mesh, and the archetype whose collision surface it has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kind {
    /// what it is, for the log
    pub name: &'static str,
    /// its drawn mesh (`<mesh name>`)
    pub mesh: u32,
    /// its archetype (`<archetype name>`), which has its collision surface; None for one that has none in the game
    pub archetype: Option<u32>,
    /// the levels' archives that have both, the first choice first
    pub from: &'static [&'static str],
    /// placed by the middle of its height, not by its foot: a gun on a rack
    pub held: bool,
}

impl Kind {
    /// A prop that stands on its foot.
    pub const fn new(name: &'static str, mesh: u32, archetype: u32, from: &'static [&'static str]) -> Kind {
        Kind { name, mesh, archetype: Some(archetype), from, held: false }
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
    /// where the middle of its foot goes: of the box round its drawn mesh (its middle for one that is held)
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
    /// Reads `kinds` from the archives in `dir`, `base` as `Props::read` has it. Blocks as that does, for about half a second the
    /// first time.
    pub fn read(base: &Game, dir: &Path, kinds: Vec<Kind>) -> Stock {
        let wants: Vec<Want> = kinds.iter().flat_map(|k| k.things().map(|thing| Want { thing, from: k.from })).collect();
        Stock { props: Props::read(base, dir, &wants), kinds }
    }

    /// What none of the archives gave, by the name of the prop the ship goes without, with why.
    pub fn missing(&self) -> impl Iterator<Item = (&'static str, &str)> {
        let name = |thing: Thing| self.kinds.iter().find(|k| k.things().any(|t| t == thing)).map_or("prop", |k| k.name);
        self.props.missing.iter().map(move |(thing, why)| (name(*thing), why.as_str()))
    }

    /// Puts `props` down. `fence` says between which heights (y) walls keep people off what stands in a room, at each corner (x, z)
    /// of it: from its deck to over what a jump and a step reach there (`super::walls::OUT_OF_REACH`).
    pub fn furnish<R: Copy + PartialEq>(&self, props: &[Prop<R>], fence: impl Fn(R, Vec2) -> (f32, f32)) -> Furniture<R> {
        let (mut out, mut stands) = (Furniture::default(), vec![]);
        for p in props {
            let Some(geosets) = self.props.meshes.get(&p.kind.mesh) else { continue };
            // (one whose surface wasn't found is left out too: people would walk through it)
            let Some(surface) = p.kind.archetype.map_or(Some(&[][..]), |a| self.props.surfaces.get(&a).map(|s| &s[..])) else { continue };
            let Some(bounds) = bounds_of(geosets, |_, _| true) else { continue };
            let at = p.place(bounds);
            // (a geoset whose material no level has isn't drawn, as on a level)
            for g in geosets.iter().filter(|g| visible(&self.props.materials, g)) {
                out.shapes.place(Paint::plain((p.room, g.material)), g, |_| true, at, false);
            }
            let first = out.solid.len();
            out.solid.extend(surface.iter().map(|(t, material)| (t.map(|c| at.transform_point3(c)), *material)));
            // (what hangs or is held stands on no deck)
            let corners = || out.solid[first..].iter().flat_map(|(t, _)| *t).map(|c| c.xz());
            if p.roll == 0.0 && !p.kind.held && out.solid.len() > first {
                stands.push((p.room, corners().fold(Vec2::MAX, Vec2::min), corners().fold(Vec2::MIN, Vec2::max)));
            }
            out.count += 1;
        }
        out.blocker = fences(&stands, fence).into_iter().map(|t| (t, HOLLOW_METAL)).collect();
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

/// How near (m) two props stand to each other for people to be kept out from between them (`fences`): a body's breadth
/// (0.8, bf_play's BODY_RADIUS twice) and a little. Reloaded's own.
const NO_WAY: f32 = 0.9;

/// What a prop takes up of a deck: its room, and from where to where (x, z) what it stops reaches.
type Stand<R> = (R, Vec2, Vec2);

/// The walls, for people alone, that keep them off what stands at `stands`, as high as `reach` says (`Stock::furnish`). Whoever
/// got on a chair or a bed of a low room in a jump would have his head through the ceiling, and behind a crate whose side can be
/// walked up there may be no room for a body to come down. Four upright ones round each, and round what is between two of
/// them where nobody gets through (NO_WAY), each met from both sides.
fn fences<R: Copy + PartialEq>(stands: &[Stand<R>], reach: impl Fn(R, Vec2) -> (f32, f32)) -> Vec<[Vec3; 3]> {
    let between = |a: &Stand<R>, b: &Stand<R>| {
        // (from `hi` to `lo` along the axis they are apart on, and over what they share of the other)
        let (lo, hi) = (a.1.max(b.1), a.2.min(b.2));
        let (apart, shared) = (lo - hi, hi - lo);
        let near = |x: f32, y: f32| (0.0..NO_WAY).contains(&x) && y > 0.0;
        (a.0 == b.0 && (near(apart.x, shared.y) || near(apart.y, shared.x))).then(|| (a.0, lo.min(hi), lo.max(hi)))
    };
    let mut boxes = stands.to_vec();
    boxes.extend(stands.iter().enumerate().flat_map(|(k, a)| stands[..k].iter().filter_map(move |b| between(a, b))));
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
        let fences = |stands: &[Stand<u8>]| fences(stands, |_, _| (DECK, TOP));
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
        boxed(fences(&[alone, near])[2 * walls.len()..].iter().flatten().copied(), Vec3::ZERO, (Vec3::new(1.0, DECK, 0.5), Vec3::new(1.5, TOP, 2.0)), "what is between");
        assert_eq!(count(&[alone, (0, Vec2::splat(0.2), Vec2::splat(0.7))]), 1);
        // (each of its corners as high as it is to be there)
        let lower = super::fences(&[alone], |_, corner| (DECK, TOP - corner.x));
        assert!(lower.len() == walls.len() && lower.iter().flatten().all(|p| p.y == DECK || p.y == TOP - p.x), "{lower:?}");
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
        let put = |kind: Kind, roll: f32| { let f = stock.furnish(&[Prop { kind, roll, ..prop(false, 0.0, 0.0, Vec3::ONE) }], |_, _| (DECK, TOP)); (f.count, f.solid.len(), f.blocker.len()) };
        assert_eq!([put(whole, 0.0), put(whole, 180.0), put(open, 0.0), put(lost, 0.0)], [(1, 1, 16), (1, 1, 0), (1, 0, 0), (0, 0, 0)]);
    }
}
