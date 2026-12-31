//! Vehicles (#985, under the vehicles epic #552): what the interiors of Reloaded's vehicles are built of, for the module of each that says what
//! stands where (play_vehicle_cab_design.rs, the hummer's cab, #984; play_cockpit_design.rs, the chopper's cockpit).
//!
//! An interior is put together (`Builder`) of plain shapes of ours (`bf_viewer::shapes`), some of them wearing a picture of the game's, and of
//! the game's own props, in its vehicle's own frame. What its surfaces are drawn with is told apart by `Look`, of which play_interior.rs makes
//! the materials; each part of it also says what room it takes up (`Space`), which the clearance log and the tests hold the bodies in it
//! against (play_vehicle_cab_fit.rs).
//!
//! The props' and the materials' names are here where more than one interior has them. **Nothing of the game's is in the program**: they are
//! read from the player's own files (`mesh`, `material`, bf/props.rs), and what no archive gives is left out: a prop altogether, a panel's
//! picture for plain dark.

use bf_viewer::bf::character::Geoset;
use bf_viewer::bf::props::{Props, Thing, Want};
use bf_viewer::shapes::{bar_axes, bounds_of, standing, Paint, Shapes};

use super::*;

/// The game's props more than one interior is furnished with (a mesh's name): the chair of a cargo hall, the desk with the laptop, the wall
/// lamp, the squad's radio, a rifle's magazine, an ammunition box and case, and two rifles.
pub(super) const CHAIR: u32 = 0xEA6B_B2CC;
pub(super) const DESK: u32 = 0xEEAA_513A;
pub(super) const LAMP: u32 = 0x15CA_3504;
pub(super) const RADIO: u32 = 0xF44F_3BC3;
pub(super) const MAGAZINE: u32 = 0xED4B_DBBD;
pub(super) const AMMO_BOX: u32 = 0x06E7_2A50;
pub(super) const AMMO_CASE: u32 = 0x0251_4828;
pub(super) const RIFLES: [u32; 2] = [0xE239_8762, 0xE4E1_7885];

/// The game's materials more than one interior's own shapes wear, off the levels' walls and consoles: a round hatch, the switches, the push
/// button, the screen's frame, the keys, the circuit board and the gauge.
pub(super) const HATCH: u32 = 0x084F_67F9;
pub(super) const SWITCHES: u32 = 0x1B5F_F571;
pub(super) const PUSH: u32 = 0xF35E_ADB4;
pub(super) const FRAME: u32 = 0x1B54_B05E;
pub(super) const KEYS: u32 = 0xF24A_C62D;
pub(super) const CIRCUIT: u32 = 0xE2ED_E348;
pub(super) const GAUGE: u32 = 0x0D36_5A0C;
/// The screens' material (h_eabb45fa, and the laptop's own, h_f43e3c80): a picture that scrolls and glows in the game (a "liquid" type,
/// `level_scene::LIQUID_LAYERS`). Here its picture, `SCREEN_PICTURE` (texture h_fb196ca1), stands still, lit by itself (`Look::Screen`).
pub(super) const SCREEN: u32 = 0xEABB_45FA;
const LAPTOP_SCREEN: u32 = 0xF43E_3C80;
pub(super) const SCREEN_PICTURE: u32 = 0xFB19_6CA1;
/// The lamp's lit face: the one geoset of it with no texture (h_f30bd4a8), drawn alight (`Look::Lit`).
const LAMP_FACE: u32 = 0xF30B_D4A8;
/// The desk's geosets that are the laptop, by material: its keys, case, screen's frame and screen; the rest is the desk (h_fb371286's
/// legs and its top).
pub(super) const LAPTOP: [u32; 4] = [0x023B_13DD, 0xF110_1E8C, 0xFD17_D83C, LAPTOP_SCREEN];

/// A `Want` for mesh `name`, a constant.
pub(super) const fn mesh(name: u32, from: &'static [&'static str]) -> Want {
    Want { thing: Thing::Mesh(name), from }
}

/// A `Want` for material `name`, a constant.
pub(super) const fn material(name: u32, from: &'static [&'static str]) -> Want {
    Want { thing: Thing::Material(name), from }
}

/// What a surface of an interior is drawn with (play_interior.rs `Fitter::make` makes the materials).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Look {
    /// a material of the game's, by name
    Game(u32),
    /// one without its glow: the gauges' dials, which shine cyan on the game's console and are dark, with a red hand, in the designs
    Dull(u32),
    /// one lit a little by the interior's own lamps, by as much as its design says: a ceiling, which faces down, away from the lights that
    /// shine from above
    Lamplit(u32),
    /// no picture: each shape in its own colour
    Plain,
    /// the screens' picture, lit by itself
    Screen,
    /// alight, in its own colour: the lamp's face
    Lit,
    /// glass, by its place in the interior's list (`interior::Plan::glass`): 0 is its windows'
    Glass(u8),
}

/// The plain shapes' colours (linear): the designs'.
pub(super) const DARK: Paint<Look> = Paint { look: Look::Plain, colour: [0.035, 0.04, 0.045] };
pub(super) const BLACK: Paint<Look> = Paint { look: Look::Plain, colour: [0.008, 0.008, 0.01] };
pub(super) const RUBBER: Paint<Look> = Paint { look: Look::Plain, colour: [0.02, 0.021, 0.022] };
pub(super) const METAL: Paint<Look> = Paint { look: Look::Plain, colour: [0.28, 0.29, 0.3] };
pub(super) const YELLOW: Paint<Look> = Paint { look: Look::Plain, colour: [0.5, 0.33, 0.03] };
pub(super) const RED: Paint<Look> = Paint { look: Look::Plain, colour: [0.5, 0.03, 0.02] };
const LAMP_LIGHT: Paint<Look> = Paint { look: Look::Lit, colour: [1.0, 0.93, 0.8] };
/// The screens' picture as bright as it is, lit by itself; and a gauge's dial (the designs').
pub(super) const ON_SCREEN: Paint<Look> = Paint { look: Look::Screen, colour: [1.0; 3] };
pub(super) const DIAL: Paint<Look> = Paint { look: Look::Dull(GAUGE), colour: [1.2; 3] };

/// A material of the game's, `gain` times as bright as its picture: the game's textures are dark, painted for its bright levels, and the
/// designs' pictures raise them so an interior reads through its glass (their scripts' own gains).
pub(super) const fn game(name: u32, gain: f32) -> Paint<Look> {
    Paint { look: Look::Game(name), colour: [gain; 3] }
}

/// A material of a ceiling's, lit by the interior's lamps too, `gain` times as bright as its picture in the level's own light.
pub(super) const fn ceiling(name: u32, gain: f32) -> Paint<Look> {
    Paint { look: Look::Lamplit(name), colour: [gain; 3] }
}

/// What a part of an interior takes up, for the clearance log and the tests.
#[derive(Clone, Copy, Debug)]
pub(super) enum Space {
    /// a box: its middle, its three axes and half its size along each
    Block { middle: Vec3, axes: [Vec3; 3], half: Vec3 },
    /// everything behind a wall: a point of the wall and the way into the interior
    Wall { at: Vec3, inward: Vec3 },
    /// a disc: its middle, the way it faces, its radius and half its thickness
    Disc { middle: Vec3, faces: Vec3, radius: f32, half: f32 },
    /// everything behind a cushion's face, however far: the face's middle, the way it faces (square to the vehicle's x), and half its size,
    /// across the vehicle and along itself. A cushion is thin, and a body through it is out at the other side.
    Cushion { middle: Vec3, faces: Vec3, half: Vec2 },
}

impl Space {
    /// How deep `p` is in it (m), to its nearest face, or behind a cushion's; under 0 outside it, by how far (at least).
    pub(super) fn depth(&self, p: Vec3) -> f32 {
        match *self {
            Space::Block { middle, axes, half } => {
                let d = p - middle;
                (0..3).map(|i| half[i] - d.dot(axes[i]).abs()).fold(f32::MAX, f32::min)
            }
            Space::Wall { at, inward } => (at - p).dot(inward),
            Space::Disc { middle, faces, radius, half } => {
                let along = (p - middle).dot(faces);
                (half - along.abs()).min(radius - (p - middle - faces * along).length())
            }
            Space::Cushion { middle, faces, half } => {
                let d = p - middle;
                let beside = (d.x.abs() - half.x).max(d.dot(faces.cross(Vec3::X)).abs() - half.y);
                if beside > 0.0 { (-d.dot(faces)).min(-beside) } else { -d.dot(faces) }
            }
        }
    }
}

/// How far along `from` to `to` (0 at the one, 1 at the other) the triangle `t` is met, if it is, past the first.
pub(super) fn met(from: Vec3, to: Vec3, t: &[Vec3; 3]) -> Option<f32> {
    let (d, e1, e2) = (to - from, t[1] - t[0], t[2] - t[0]);
    let h = d.cross(e2);
    let a = e1.dot(h);
    if a.abs() < 1e-9 {
        return None;
    }
    let s = from - t[0];
    let q = s.cross(e1);
    let (u, v, k) = (s.dot(h) / a, d.dot(q) / a, e2.dot(q) / a);
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && k > 1e-4).then_some(k)
}

/// An interior: everything drawn, a mesh a look, and what it takes up, told apart by its own parts' names (`F`).
pub(super) struct Design<F> {
    pub(super) shapes: Shapes<Look>,
    pub(super) spaces: Vec<(F, Space)>,
}

/// An interior being put together: the parts so far, and which of them the next shape belongs to.
pub(super) struct Builder<'a, F> {
    pub(super) props: &'a Props,
    pub(super) design: Design<F>,
    pub(super) fitting: F,
    /// where the flat panels are seen from (`Shapes::quad`): the side of each toward this point is drawn
    pub(super) from: Vec3,
    /// how bright the props' textures are drawn
    pub(super) prop_gain: f32,
}

impl<'a, F: Copy> Builder<'a, F> {
    /// Nothing built yet, with the props and materials `props` has; the first shape belongs to `fitting` (the fields' own words).
    pub(super) fn new(props: &'a Props, fitting: F, from: Vec3, prop_gain: f32) -> Self {
        Builder { props, design: Design { shapes: Shapes::default(), spaces: vec![] }, fitting, from, prop_gain }
    }

    /// `paint`, or plain dark in its place where its material couldn't be read.
    pub(super) fn wall(&self, paint: Paint<Look>) -> Paint<Look> {
        if self.has(paint) { paint } else { DARK }
    }

    /// Whether a picture's material was read: without it the picture is left out.
    pub(super) fn has(&self, paint: Paint<Look>) -> bool {
        match paint.look {
            Look::Game(id) | Look::Dull(id) | Look::Lamplit(id) => self.props.materials.has_material(id),
            Look::Screen => self.props.materials.has_material(SCREEN) || self.props.materials.has_material(LAPTOP_SCREEN),
            Look::Plain | Look::Lit | Look::Glass(_) => true,
        }
    }

    /// A flat convex panel facing into the interior, its corners in order round it, its texture repeating `scale` times a metre.
    pub(super) fn polygon(&mut self, paint: Paint<Look>, corners: &[Vec3], scale: f32) {
        let paint = self.wall(paint);
        self.design.shapes.polygon(paint, corners, self.from, scale);
    }

    /// A `polygon` that is a piece of a curved surface, which has the normal `lit` gives at each corner (`Shapes::curved`).
    pub(super) fn curved(&mut self, paint: Paint<Look>, corners: &[Vec3], scale: f32, lit: impl Fn(Vec3, Vec3) -> Vec3) {
        let paint = self.wall(paint);
        self.design.shapes.curved(paint, corners, self.from, scale, lit);
    }

    /// A `polygon` of four corners.
    pub(super) fn panel(&mut self, paint: Paint<Look>, corners: [Vec3; 4], scale: f32) {
        self.polygon(paint, &corners, scale);
    }

    /// A flat panel facing into the interior with a whole picture on it: bottom left, bottom right, top right, top left.
    pub(super) fn picture(&mut self, paint: Paint<Look>, corners: [Vec3; 4]) {
        if self.has(paint) {
            self.design.shapes.picture(paint, corners, self.from);
        }
    }

    /// A box between two corners, and the space it takes up; its texture repeats `scale` times a metre.
    pub(super) fn textured_block(&mut self, paint: Paint<Look>, a: Vec3, b: Vec3, scale: f32) {
        let paint = self.wall(paint);
        self.design.shapes.block(paint, a, b, scale);
        self.takes_up((a + b) / 2.0, [Vec3::X, Vec3::Y, Vec3::Z], (a - b).abs() / 2.0);
    }

    /// A plain box between two corners, and the space it takes up.
    pub(super) fn block(&mut self, paint: Paint<Look>, a: Vec3, b: Vec3) {
        self.textured_block(paint, a, b, 1.0);
    }

    /// A plain bar from `a` to `b`, and the space it takes up.
    pub(super) fn bar(&mut self, paint: Paint<Look>, a: Vec3, b: Vec3, width: f32, height: f32) {
        self.design.shapes.bar(paint, a, b, width, height);
        let [across, up] = bar_axes(a, b);
        self.takes_up((a + b) / 2.0, [across, up, (b - a).normalize_or_zero()], Vec3::new(width, height, a.distance(b)) / 2.0);
    }

    /// The space a part of the interior takes up, for the clearance log.
    pub(super) fn takes_up(&mut self, middle: Vec3, axes: [Vec3; 3], half: Vec3) {
        self.design.spaces.push((self.fitting, Space::Block { middle, axes, half }));
    }

    /// One of the game's props, stood at `at` (`shapes::standing`: its bottom's middle there, or its own middle where it's `lying`),
    /// turned by `yaw` degrees and `scale` its size, and the space its box takes up; only the triangles `keep` passes, of the geosets with
    /// the materials it's asked about. Nothing for one that couldn't be read.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn prop_part(&mut self, name: u32, at: Vec3, yaw: f32, scale: f32, lying: bool, roll: f32, keep: impl Fn(&Geoset, &[Vec3; 3]) -> bool) {
        let props = self.props;
        let Some(geosets) = props.meshes.get(&name) else { return };
        let Some(bounds) = bounds_of(geosets, &keep) else { return };
        // (rolled about its own middle's x, at the bottom it hangs from: the lamp, upside down under a roof)
        let turned = standing(bounds, at, yaw, scale, lying);
        let foot = turned.inverse().transform_point3(at);
        let to = turned * Mat4::from_translation(foot) * Mat4::from_rotation_x(roll.to_radians()) * Mat4::from_translation(-foot);
        for g in geosets {
            let paint = match g.material {
                LAPTOP_SCREEN => ON_SCREEN,
                LAMP_FACE => LAMP_LIGHT,
                m => game(m, self.prop_gain),
            };
            if self.has(paint) {
                self.design.shapes.place(paint, g, |t| keep(g, t), to, false);
            }
        }
        let (lo, hi) = bounds;
        let axes = [Vec3::X, Vec3::Y, Vec3::Z].map(|a| to.transform_vector3(a).normalize_or_zero());
        self.takes_up(to.transform_point3((lo + hi) / 2.0), axes, (hi - lo) * scale / 2.0);
    }

    /// A whole prop, standing.
    pub(super) fn prop(&mut self, name: u32, at: Vec3, yaw: f32, scale: f32) {
        self.prop_part(name, at, yaw, scale, false, 0.0, |_, _| true);
    }
}

/// What the tests of the interiors share: the player's files, and what of an interior is out through its vehicle's hull.
#[cfg(test)]
pub(super) mod testing {
    use super::*;
    use bf_viewer::bf::archive::Archive;
    use bf_viewer::bf::bxml::SchemaSet;
    use std::path::PathBuf;

    /// Where the player's files are (BF_DATA_DIR, else ../Brute Force/data), and a game with their schemas alone, to read props into. None
    /// without them: a test that needs them is skipped.
    pub fn data() -> Option<(Game, PathBuf)> {
        let dir = std::env::var_os("BF_DATA_DIR").map(PathBuf::from).unwrap_or_else(|| "../Brute Force/data".into());
        let common = Archive::open(&dir.join("common.tgz"), |n| n.ends_with(".xsb")).ok()?;
        let mut schemas = SchemaSet::default();
        for n in common.find("", ".xsb") {
            schemas.add(common.get(&n).expect("a schema")).expect("a schema");
        }
        Some((Game::empty(schemas), dir))
    }

    /// None of the game's props or materials.
    pub fn nothing() -> Props {
        Props { meshes: HashMap::new(), surfaces: HashMap::new(), materials: Game::empty(SchemaSet::default()), missing: vec![], archives: vec![] }
    }

    /// `wants` read from the player's files `dir`: every one of them there, and in the first archive it is looked for in.
    pub fn read(base: &Game, dir: &std::path::Path, wants: &[Want]) -> Props {
        let props = Props::read(base, dir, wants);
        assert!(props.missing.is_empty(), "{:?}", props.missing);
        let first: std::collections::BTreeSet<&str> = wants.iter().map(|w| w.from[0]).collect();
        assert_eq!(props.archives.iter().map(|(a, _)| a.as_str()).collect::<Vec<_>>(), first.into_iter().collect::<Vec<_>>());
        props
    }

    /// The corners of `shapes` that are out through `hull` (its triangles), seen from the interior's middle there (`middle`, of a corner's
    /// place): each with its look and how far past the hull it is, 2 mm and less let go; and how many corners were looked at.
    pub fn through(shapes: &Shapes<Look>, hull: &[[Vec3; 3]], middle: impl Fn(Vec3) -> Vec3) -> (Vec<String>, usize) {
        let mut seen = std::collections::HashSet::new();
        let mut out = vec![];
        for part in &shapes.parts {
            for p in part.positions.iter().map(|p| Vec3::from(*p)).filter(|p| seen.insert((*p * 1.0e3).as_ivec3())) {
                let from = middle(p);
                if let Some(past) = hull.iter().filter_map(|t| met(from, p, t)).reduce(f32::min).map(|k| (1.0 - k) * p.distance(from)).filter(|d| *d > 0.002) {
                    out.push(format!("{:?} at {p:.3}, {past:.3} m past the hull", part.look));
                }
            }
        }
        (out, seen.len())
    }

    /// The triangles of `shapes` that cross `hull` (its triangles), each with its look and where: a flat piece between corners that are all
    /// within the hull (`through`) is out of it where the hull comes in between them.
    pub fn crossing(shapes: &Shapes<Look>, hull: &[[Vec3; 3]]) -> Vec<String> {
        // (where a side of the one goes through the other, past the side's own ends)
        let meets = |a: &[Vec3; 3], b: &[Vec3; 3]| {
            (0..3).map(|i| (a[i], a[(i + 1) % 3])).find_map(|(p, q)| met(p, q, b).filter(|k| *k < 1.0 - 1.0e-4).map(|k| p.lerp(q, k)))
        };
        let mut out = vec![];
        for part in &shapes.parts {
            for t in part.indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]].map(|i| Vec3::from(part.positions[i as usize]))) {
                if let Some(at) = hull.iter().find_map(|h| meets(&t, h).or_else(|| meets(h, &t))) {
                    out.push(format!("{:?} at {at:.3}", part.look));
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How deep a point is in each kind of space (`Space::depth`): over 0 inside, to the nearest face; under 0 outside.
    #[test]
    fn a_space_tells_how_deep_a_point_is() {
        let near = |a: f32, b: f32| (a - b).abs() < 1e-5;
        let block = Space::Block { middle: Vec3::Y, axes: [Vec3::X, Vec3::Y, Vec3::Z], half: Vec3::new(0.5, 0.2, 0.1) };
        assert!(near(block.depth(Vec3::Y), 0.1) && near(block.depth(Vec3::new(0.45, 1.0, 0.0)), 0.05) && near(block.depth(Vec3::new(0.0, 1.0, 0.3)), -0.2));
        let wall = Space::Wall { at: Vec3::Y * 2.0, inward: Vec3::NEG_Y };
        assert!(near(wall.depth(Vec3::new(3.0, 2.1, 0.0)), 0.1) && near(wall.depth(Vec3::Y * 1.5), -0.5));
        let disc = Space::Disc { middle: Vec3::ZERO, faces: Vec3::Z, radius: 0.2, half: 0.02 };
        assert!(near(disc.depth(Vec3::X * 0.1), 0.02) && near(disc.depth(Vec3::X * 0.25), -0.05) && near(disc.depth(Vec3::Z * 0.1), -0.08));
        // (a seat's back, seen from the front: how far behind its face, right through it)
        let back = Space::Cushion { middle: Vec3::Y, faces: Vec3::NEG_Z, half: Vec2::new(0.2, 0.3) };
        assert!(near(back.depth(Vec3::new(0.1, 1.2, 0.4)), 0.4) && near(back.depth(Vec3::new(0.1, 1.2, -0.1)), -0.1));
        assert!(near(back.depth(Vec3::new(0.25, 1.0, 0.4)), -0.05) && near(back.depth(Vec3::new(0.0, 1.4, 0.4)), -0.1));
    }
}
