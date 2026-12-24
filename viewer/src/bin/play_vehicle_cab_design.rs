//! Vehicles (#984, under the vehicles epic #552): what stands where in the hummer's cab, for play_vehicle_cab.rs, which draws it.
//!
//! **Reloaded's own design.** The game's hummer is an empty shell with a floor and a roof, and nobody rides in it. The product owner
//! approved this interior on 2026-12-24 (version 2, made of the game's props; the ticket's pictures): the driver's wheel, gauges,
//! screen and pedals; the front passenger's laptop, switch panel, grab bar and the closed roof hatch over the seat (#560's gunner is to
//! stand in it); levers, handbrake, radio and a drink can between the seats; lockers, fuel cans, a shelf of ammunition and grenades and
//! two rifles behind them; panels with full pockets on the doors, pillars, a roof lining and a lamp.
//!
//! **What is whose.** The numbers here are ours: the design's places, in metres in the hummer's own frame (x to its right, the driver at
//! -x; y up from the ground between the wheels; z toward its tail). The seats, the wheel's rim, the laptop, the radio, the lamp, the
//! lockers, the cans, the ammunition and the rifles are the game's meshes, and the surfaces' pictures its textures, by name: all read
//! from the player's own files (`WANTS`, bf/props.rs). None of them is in the program. The dashboard's body, the console, the shelf,
//! the levers, the pillars and the handles are plain shapes (bf_viewer::shapes).
//!
//! **What isn't as in the pictures**, each for a rider's sake (measured by play_vehicle_cab_fit.rs, its test and BF_CAB_LOG; the numbers are
//! with the constants and the parts): the seats stand lower (`SEAT_BASE`), so the hips the AI aims at (play_vehicle_ai.rs `SEAT_HIPS`) are
//! on the cushion and the tallest head is under the roof, and 11 cm further back (`CHAIR_BACK`), for the riders' own backs; the hatch's
//! handle is at its front edge and flatter (`HATCH_HANDLE`); the gear lever leans 2 cm to the middle, and the lamp hangs 9 cm further
//! back. The pictures' own lights in the cab aren't drawn: the ceiling, which faces down and so away from lights that shine from above,
//! glows a little instead (`lamplight`). And strips that aren't in the pictures close the slits one saw out by from inside (`Builder::seals`).
//!
//! A prop or a material no archive gives is left out: a flat panel of ours goes without its picture, plain dark.

use bf_viewer::bf::character::Geoset;
use bf_viewer::bf::props::{Props, Thing, Want};
use bf_viewer::shapes::{bar_axes, bounds_of, standing, Paint, Shapes};

use super::*;

/// The game's props the cab is furnished with (a mesh's name): the two seats (a cargo hall's chair), the oil valve whose hand wheel is the
/// steering wheel, the desk with the laptop, the wall lamp, the locker wall, the fuel can, the squad's radio, a rifle's magazine, a drink
/// can, two grenades, two ammunition boxes, a case, and two rifles.
const SEAT: u32 = 0xEA6B_B2CC;
const VALVE: u32 = 0x1C67_C0FB;
const DESK: u32 = 0xEEAA_513A;
const LAMP: u32 = 0x15CA_3504;
const LOCKERS: u32 = 0xE403_4004;
const FUEL_CAN: u32 = 0xEBD7_6686;
const RADIO: u32 = 0xF44F_3BC3;
const MAGAZINE: u32 = 0xED4B_DBBD;
const DRINK: u32 = 0x1105_3124;
const GRENADES: u32 = 0xF022_6029;
const GRENADE: u32 = 0x0CA6_3F27;
const AMMO_BOX: u32 = 0x06E7_2A50;
const AMMO_CASE: u32 = 0x0251_4828;
const CASE: u32 = 0xE9BD_DF08;
const RIFLE_LEFT: u32 = 0xE239_8762;
const RIFLE_RIGHT: u32 = 0xE4E1_7885;

/// The game's materials our own shapes wear: the hummer's own tread plate, grey steel, green steel and hatch (its mesh h_fbcd676a's), and
/// off the levels' walls and consoles the door panel, the switches, the push button, the screen's frame, the keys, the circuit board, the
/// vent and the gauge.
const TREAD: u32 = 0x0E40_A851;
const GREY: u32 = 0xE2A2_9334;
const GREEN: u32 = 0xE892_31AB;
const HATCH: u32 = 0x084F_67F9;
const PANEL: u32 = 0xFAD8_55CA;
const SWITCHES: u32 = 0x1B5F_F571;
const PUSH: u32 = 0xF35E_ADB4;
const FRAME: u32 = 0x1B54_B05E;
const KEYS: u32 = 0xF24A_C62D;
const CIRCUIT: u32 = 0xE2ED_E348;
const VENT: u32 = 0x12E8_5A2D;
const GAUGE: u32 = 0x0D36_5A0C;
/// The screens' material (h_eabb45fa, and the laptop's own, h_f43e3c80): a picture that scrolls and glows in the game (a "liquid" type,
/// `level_scene::LIQUID_LAYERS`). Here its picture, `SCREEN_PICTURE` (texture h_fb196ca1), stands still, lit by itself (`Look::Screen`).
const SCREEN: u32 = 0xEABB_45FA;
const LAPTOP_SCREEN: u32 = 0xF43E_3C80;
pub(super) const SCREEN_PICTURE: u32 = 0xFB19_6CA1;
/// The lamp's lit face: the one geoset of it with no texture (h_f30bd4a8), drawn alight (`Look::Lit`).
const LAMP_FACE: u32 = 0xF30B_D4A8;

/// Where the hummer itself is, for its own four materials: four of the eight levels that place one (docs/play/vehicles.md has them all).
const HUMMER: &[&str] = &["m08_b", "mp8", "e16", "m08_a"];

/// Everything read for the cab, each with the archives that have it. The first choices are the four archives that have all of it between
/// them, the smallest such set (31 MB packed; counted over the levels' object, material and texture lists, #984), so a cab is read from
/// four files; the second choices stand in for a file that is missing.
pub(super) const WANTS: [Want; 29] = [
    mesh(SEAT, &["mp8", "e34", "m03_c"]), mesh(VALVE, &["e16", "e01", "e23"]), mesh(DESK, &["m08_b", "e05", "e23"]), mesh(LAMP, &["mp8", "e05"]),
    mesh(LOCKERS, &["m08_b", "e34", "m01_a"]), mesh(FUEL_CAN, &["mp8", "e16", "e01"]), mesh(RADIO, &["e16", "m14_d", "e13"]),
    mesh(MAGAZINE, &["m14_d", "e34", "e40"]), mesh(DRINK, &["mp8", "e34", "m08_a"]), mesh(GRENADES, &["e16", "e01", "e34"]),
    mesh(GRENADE, &["e16", "e13", "e34"]), mesh(AMMO_BOX, &["mp8", "e01", "e40"]), mesh(AMMO_CASE, &["mp8", "e16", "e01"]),
    mesh(CASE, &["m08_b", "e01", "m03_c"]), mesh(RIFLE_LEFT, &["m08_b", "e16", "e01"]), mesh(RIFLE_RIGHT, &["m08_b", "m14_d", "e01"]),
    material(TREAD, HUMMER), material(GREY, HUMMER), material(GREEN, HUMMER), material(HATCH, HUMMER), material(PANEL, &["e16", "m08_b", "mp8"]),
    material(SWITCHES, &["e16", "m08_b"]), material(PUSH, &["e16"]), material(FRAME, &["e16", "m08_b"]), material(KEYS, &["e16", "m08_b"]),
    material(CIRCUIT, &["m08_b"]), material(VENT, &["e16", "m08_b", "mp8"]), material(GAUGE, &["m14_d"]), material(SCREEN, &["e16", "m08_b"]),
];

/// A `Want` for mesh `name`, a constant.
const fn mesh(name: u32, from: &'static [&'static str]) -> Want {
    Want { thing: Thing::Mesh(name), from }
}

/// A `Want` for material `name`, a constant.
const fn material(name: u32, from: &'static [&'static str]) -> Want {
    Want { thing: Thing::Material(name), from }
}

/// What a surface of the cab is drawn with (play_vehicle_cab.rs makes the material).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Look {
    /// a material of the game's, by name
    Game(u32),
    /// one without its glow: the gauges' dials, which shine cyan on the game's console and are dark, with a red hand, in the design
    Dull(u32),
    /// one lit a little by the cab's lamp (`lamplight`): the ceiling, which faces down, away from the lights that shine from above
    Lamplit(u32),
    /// no picture: each shape in its own colour
    Plain,
    /// the screens' picture, lit by itself
    Screen,
    /// alight, in its own colour: the lamp's face
    Lit,
}

/// The plain shapes' colours (linear): the design's.
const DARK: Paint<Look> = Paint { look: Look::Plain, colour: [0.035, 0.04, 0.045] };
const BLACK: Paint<Look> = Paint { look: Look::Plain, colour: [0.008, 0.008, 0.01] };
const RUBBER: Paint<Look> = Paint { look: Look::Plain, colour: [0.02, 0.021, 0.022] };
const METAL: Paint<Look> = Paint { look: Look::Plain, colour: [0.28, 0.29, 0.3] };
const YELLOW: Paint<Look> = Paint { look: Look::Plain, colour: [0.5, 0.33, 0.03] };
const RED: Paint<Look> = Paint { look: Look::Plain, colour: [0.5, 0.03, 0.02] };
const LAMP_LIGHT: Paint<Look> = Paint { look: Look::Lit, colour: [1.0, 0.93, 0.8] };

/// A material of the game's, `gain` times as bright as its picture: the game's textures are dark, painted for its bright levels, and the
/// design's pictures raise them so the cab reads through the glass (its script's own gains).
const fn game(name: u32, gain: f32) -> Paint<Look> {
    Paint { look: Look::Game(name), colour: [gain; 3] }
}

/// A material of the ceiling's, lit by the lamp too, `gain` times as bright as its picture in the level's own light.
const fn ceiling(name: u32, gain: f32) -> Paint<Look> {
    Paint { look: Look::Lamplit(name), colour: [gain; 3] }
}

/// How much of its picture's brightness the lamp gives a part of the ceiling, whatever the level's light (`Look::Lamplit`): the grey steel
/// of the lining, the darkest of its pictures, more than the hatch and the switches. **Fits** to the design's picture of the ceiling (its
/// steel 55 to 80 in sRGB round the hatch and over the rear window; 0.5 gave 40).
pub(super) fn lamplight(name: u32) -> f32 {
    if name == GREY { 1.2 } else { 0.5 }
}
/// How bright the props' textures are drawn, and the steering wheel's rim (the design's).
const PROP_GAIN: f32 = 1.9;
const RIM_GAIN: f32 = 1.0;
/// How bright a screen's picture is, lit by itself.
const SCREEN_GAIN: f32 = 1.0;

/// A part of the cab as the clearance log names it (BF_CAB_LOG, play_vehicle_cab.rs): what a rider's body may meet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) enum Fitting {
    Floor,
    LeftDoor,
    RightDoor,
    Frame,
    Roof,
    Dashboard,
    Steering,
    DriverSeat,
    FrontSeat,
    DriverBack,
    FrontBack,
    Console,
    Stores,
}

impl Fitting {
    /// Its name in the log.
    pub(super) fn name(self) -> &'static str {
        match self {
            Fitting::Floor => "the floor",
            Fitting::LeftDoor => "the driver's door",
            Fitting::RightDoor => "the passenger's door",
            Fitting::Frame => "the window frames",
            Fitting::Roof => "the roof",
            Fitting::Dashboard => "the dashboard",
            Fitting::Steering => "the steering wheel",
            Fitting::DriverSeat => "the driver's seat",
            Fitting::FrontSeat => "the front passenger's seat",
            Fitting::DriverBack => "the back of the driver's seat",
            Fitting::FrontBack => "the back of the front passenger's seat",
            Fitting::Console => "the console",
            Fitting::Stores => "the stores",
        }
    }
}

/// What a part of the cab takes up, for the clearance log and the tests.
#[derive(Clone, Copy, Debug)]
pub(super) enum Space {
    /// a box: its middle, its three axes and half its size along each
    Block { middle: Vec3, axes: [Vec3; 3], half: Vec3 },
    /// everything behind a wall: a point of the wall and the way into the cab
    Wall { at: Vec3, inward: Vec3 },
    /// a disc: its middle, the way it faces, its radius and half its thickness
    Disc { middle: Vec3, faces: Vec3, radius: f32, half: f32 },
    /// everything behind a cushion's face, however far: the face's middle, the way it faces (square to the hummer's x), and half its size,
    /// across the hummer and along itself. A cushion is thin, and a body through it is out at the other side.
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

/// The cab: everything drawn, a mesh a look, and what it takes up.
#[derive(Default)]
pub(super) struct Design {
    pub(super) shapes: Shapes<Look>,
    pub(super) spaces: Vec<(Fitting, Space)>,
}

/// The cab's middle, at a sitter's chest: what the flat panels are seen from (`Shapes::quad`), all but those of the dashboard's body, which
/// face out of its own section (`Builder::dashboard`), and where the fit's rays start (the design's own check: from here to the corners of the
/// interior's triangles nothing of the hull is crossed).
pub(super) const MIDDLE: Vec3 = Vec3::new(0.0, 1.3, -0.4);

/// The cab floor's height, and the seats' middles: to each side of the middle line, and along the hummer. Where a rider's hips go is
/// play_vehicle_ai.rs `seat_local`'s (`SEAT_SIDE`, `SEAT_BACK` behind the doors' middle), over the same spots.
const FLOOR: f32 = 0.71;
pub(super) const SEAT_X: f32 = 0.5;
pub(super) const SEAT_Z: f32 = -0.12;
/// Where the floor turns up into the toe board, along the hummer, and how far the console's sides are from the middle line: what a rider's
/// feet stay short of (play_vehicle_cab_pose.rs).
pub(super) const TOE_BOARD: f32 = -0.88;
pub(super) const CONSOLE_SIDE: f32 = 0.17;
/// How thick the rubber mats under the riders' feet are: play_vehicle_ai.rs `SEAT_FLOOR` is their top.
const MAT: f32 = 0.015;
/// How high the seat's base is, the box under the chair. **Not the design's 0.3**: a man's hips are 1.15 up (play_vehicle_ai.rs
/// `SEAT_HIPS`, 0.09 lower than the design's figures sat, so the tallest head, Tex's 1.02 m over his hips, is under the lining), and the
/// cushion comes down with them.
const SEAT_BASE: f32 = 0.2;
/// How big the chair is drawn (the design's: the cargo hall's is wide for a cab).
const SEAT_SCALE: f32 = 0.88;
/// How far (m) behind its rider's hips (`SEAT_Z`) a chair's foot stands. **Not the design's 0**: its two figures were plain ones, and with
/// them the backs of the heavier bodies, Tex's gun rack and the Seer Priest's robe are 7 to 16 cm behind the front of the seat's back, which
/// is 4 cm thick at the waist and 10 at the shoulders. Here none is further than 5 cm behind it (play_vehicle_cab_fit.rs).
const CHAIR_BACK: f32 = 0.11;
/// The front of a seat's back: its middle over the chair's foot, and the way it faces, leaning back 16 degrees (measured off the mesh at
/// `SEAT_SCALE`: from 0.106 behind the foot at 0.24 up to 0.266 at 0.78 up).
const BACK_REST: Vec3 = Vec3::new(0.0, 0.52, 0.1885);
pub(super) const BACK_FACES: Vec3 = Vec3::new(0.0, 0.282_9, -0.959_1);
/// The same, in the hummer's frame but for its x: what a rider's cape stays before (play_vehicle_cab_pose.rs).
pub(super) const BACK_AT: Vec3 = Vec3::new(0.0, FLOOR + SEAT_BASE + BACK_REST.y, SEAT_Z + CHAIR_BACK + BACK_REST.z);
/// How far from the hatch's middle its handle is, along the hummer: toward its front edge. **Not the design's 0**: a handle over the middle
/// of the front passenger's seat is 1.5 cm over Tex's head and in the Seers' (play_vehicle_cab_pose.rs `HEAD_UP`).
const HATCH_HANDLE: f32 = -0.25;

/// The steering wheel: its middle, the way it faces (up at the driver), its up along the rim, and half the rim's width (the design's).
/// The driver's hands go to the rim (play_vehicle_cab_pose.rs).
pub(super) const WHEEL_AT: Vec3 = Vec3::new(-SEAT_X, 1.5, -0.55);
pub(super) const WHEEL_FACES: Vec3 = Vec3::new(0.0, 0.5, 0.866_025_4);
pub(super) const WHEEL_UP: Vec3 = Vec3::new(0.0, 0.866_025_4, -0.5);
pub(super) const WHEEL_RADIUS: f32 = 0.2;

/// How far up the chair's foot goes in its own mesh (m): what stands higher is the seat, without the pedestal the cab has a box for.
const SEAT_FOOT: f32 = 0.36;
/// The valve's hand wheel is what lies past this along the valve's own z (m): the rim, its hub and its two spokes, 172 triangles; the
/// shaft and the pipe behind them reach back past it.
const RIM_FROM: f32 = 0.25;
/// The way the valve's hand wheel faces in the valve's mesh, tipped 25 degrees up from its z (measured: the rim's points lie in a plane
/// square to it), and the rim's up there.
const RIM_FACES: Vec3 = Vec3::new(0.0, -0.4226, 0.9063);
const RIM_UP: Vec3 = Vec3::new(0.0, 0.9063, 0.4226);
/// The desk's geosets that are the laptop, by material: its keys, case, screen's frame and screen; the rest is the desk (h_fb371286's
/// legs and its top).
const LAPTOP: [u32; 4] = [0x023B_13DD, 0xF110_1E8C, 0xFD17_D83C, LAPTOP_SCREEN];

/// Whether triangle `t` of the chair is the seat, not its foot (`SEAT_FOOT`).
fn is_seat(t: &[Vec3; 3]) -> bool {
    t.iter().all(|p| p.y > SEAT_FOOT)
}

/// Whether triangle `t` of the valve is its hand wheel (`RIM_FROM`).
fn is_rim(t: &[Vec3; 3]) -> bool {
    t.iter().all(|p| p.z > RIM_FROM)
}

/// The cab being put together: the parts so far, and which of them the next shape belongs to.
struct Builder<'a> {
    props: &'a Props,
    design: Design,
    fitting: Fitting,
}

impl Builder<'_> {
    /// `paint`, or plain dark in its place where its material couldn't be read.
    fn wall(&self, paint: Paint<Look>) -> Paint<Look> {
        match paint.look {
            Look::Game(id) | Look::Dull(id) | Look::Lamplit(id) if !self.props.materials.has_material(id) => DARK,
            _ => paint,
        }
    }

    /// Whether a picture's material was read: without it the picture is left out.
    fn has(&self, paint: Paint<Look>) -> bool {
        match paint.look {
            Look::Game(id) | Look::Dull(id) | Look::Lamplit(id) => self.props.materials.has_material(id),
            Look::Screen => self.props.materials.has_material(SCREEN) || self.props.materials.has_material(LAPTOP_SCREEN),
            Look::Plain | Look::Lit => true,
        }
    }

    /// A flat panel facing into the cab, its texture repeating `scale` times a metre.
    fn panel(&mut self, paint: Paint<Look>, corners: [Vec3; 4], scale: f32) {
        let paint = self.wall(paint);
        self.design.shapes.quad(paint, corners, MIDDLE, scale);
    }

    /// A flat panel facing into the cab with a whole picture on it: bottom left, bottom right, top right, top left.
    fn picture(&mut self, paint: Paint<Look>, corners: [Vec3; 4]) {
        if self.has(paint) {
            self.design.shapes.picture(paint, corners, MIDDLE);
        }
    }

    /// A box between two corners, and the space it takes up; its texture repeats `scale` times a metre.
    fn textured_block(&mut self, paint: Paint<Look>, a: Vec3, b: Vec3, scale: f32) {
        let paint = self.wall(paint);
        self.design.shapes.block(paint, a, b, scale);
        self.takes_up((a + b) / 2.0, [Vec3::X, Vec3::Y, Vec3::Z], (a - b).abs() / 2.0);
    }

    /// A plain box between two corners, and the space it takes up.
    fn block(&mut self, paint: Paint<Look>, a: Vec3, b: Vec3) {
        self.textured_block(paint, a, b, 1.0);
    }

    /// A plain bar from `a` to `b`, and the space it takes up.
    fn bar(&mut self, paint: Paint<Look>, a: Vec3, b: Vec3, width: f32, height: f32) {
        self.design.shapes.bar(paint, a, b, width, height);
        let [across, up] = bar_axes(a, b);
        self.takes_up((a + b) / 2.0, [across, up, (b - a).normalize_or_zero()], Vec3::new(width, height, a.distance(b)) / 2.0);
    }

    /// The space a part of the cab takes up, for the clearance log.
    fn takes_up(&mut self, middle: Vec3, axes: [Vec3; 3], half: Vec3) {
        self.design.spaces.push((self.fitting, Space::Block { middle, axes, half }));
    }

    /// One of the game's props, stood at `at` (`shapes::standing`: its bottom's middle there, or its own middle where it's `lying`),
    /// turned by `yaw` degrees and `scale` its size, and the space its box takes up; only the triangles `keep` passes, of the geosets with
    /// the materials it's asked about. Nothing for one that couldn't be read.
    #[allow(clippy::too_many_arguments)]
    fn prop_part(&mut self, name: u32, at: Vec3, yaw: f32, scale: f32, lying: bool, roll: f32, keep: impl Fn(&Geoset, &[Vec3; 3]) -> bool) {
        let props = self.props;
        let Some(geosets) = props.meshes.get(&name) else { return };
        let Some(bounds) = bounds_of(geosets, &keep) else { return };
        // (rolled about its own middle's x, at the bottom it hangs from: the lamp, upside down under the roof)
        let turned = standing(bounds, at, yaw, scale, lying);
        let foot = turned.inverse().transform_point3(at);
        let to = turned * Mat4::from_translation(foot) * Mat4::from_rotation_x(roll.to_radians()) * Mat4::from_translation(-foot);
        for g in geosets {
            let paint = match g.material {
                LAPTOP_SCREEN => Paint { look: Look::Screen, colour: [SCREEN_GAIN; 3] },
                LAMP_FACE => LAMP_LIGHT,
                m => game(m, PROP_GAIN),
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
    fn prop(&mut self, name: u32, at: Vec3, yaw: f32, scale: f32) {
        self.prop_part(name, at, yaw, scale, false, 0.0, |_, _| true);
    }

    /// The floor: the tread plate from the pedals to the seats' backs, a step up to the stores' floor, the toe board, and a rubber mat
    /// before each seat.
    fn floor(&mut self) {
        self.fitting = Fitting::Floor;
        let tread = game(TREAD, 2.2);
        let across = |y: f32, z: f32| [Vec3::new(-1.3, y, z), Vec3::new(1.3, y, z)];
        let mut strip = |paint, (ya, za): (f32, f32), (yb, zb): (f32, f32), scale| {
            let ([a, b], [d, c]) = (across(ya, za), across(yb, zb));
            self.panel(paint, [a, b, c, d], scale);
        };
        strip(tread, (FLOOR, TOE_BOARD), (FLOOR, 0.3), 4.0);
        strip(game(GREY, 2.6), (FLOOR, 0.3), (0.82, 0.3), 0.5);
        strip(tread, (0.82, 0.3), (0.82, 0.72), 4.0);
        strip(tread, (FLOOR, TOE_BOARD), (0.9, -1.2), 4.0);
        strip(DARK, (0.9, -1.2), (1.32, -1.2), 0.5);
        for x in [-SEAT_X, SEAT_X] {
            self.block(RUBBER, Vec3::new(x - 0.27, FLOOR, -0.86), Vec3::new(x + 0.27, FLOOR + MAT, -0.3));
        }
        // (the toe board leans back over the pedals: 0.32 along for 0.19 up)
        let toe = Vec3::new(0.0, 0.32, 0.19).normalize();
        self.design.spaces.extend([(Fitting::Floor, Space::Wall { at: Vec3::Y * FLOOR, inward: Vec3::Y }),
                                   (Fitting::Floor, Space::Wall { at: Vec3::new(0.0, FLOOR, TOE_BOARD), inward: toe })]);
    }

    /// The two doors: the inner skin, a panel, an arm rest, a pocket with two magazines and a can or a grenade, the handle, and the rail
    /// under the window; and round the windows the pillars and rails, with a grab handle over each door.
    fn doors(&mut self) {
        for s in [-1.0f32, 1.0] {
            self.fitting = if s < 0.0 { Fitting::LeftDoor } else { Fitting::RightDoor };
            let p = |x: f32, y: f32, z: f32| Vec3::new(s * x, y, z);
            let green = game(GREEN, 4.0);
            // (down to the floor, before the step in it and behind; the design's lower edge went straight from the toe board to the rear
            // wall's foot, up to 8 cm over the floor)
            self.panel(green, [p(1.3, FLOOR, -0.88), p(1.3, FLOOR, 0.3), p(1.3, 1.78, 0.3), p(1.3, 1.78, -1.0)], 0.7);
            self.panel(green, [p(1.3, 0.82, 0.3), p(1.3, 0.82, 0.72), p(1.3, 1.78, 0.72), p(1.3, 1.78, 0.3)], 0.7);
            self.panel(green, [p(1.3, FLOOR, -0.88), p(1.3, 1.78, -1.0), p(1.3, 1.32, -1.2), p(1.3, 0.9, -1.2)], 0.7);
            self.block(DARK, p(1.23, 1.0, -0.78), p(1.3, 1.62, 0.04));
            self.picture(game(PANEL, 1.6), [p(1.228, 1.02, -0.76), p(1.228, 1.02, 0.02), p(1.228, 1.6, 0.02), p(1.228, 1.6, -0.76)]);
            self.block(RUBBER, p(1.15, 1.2, -0.5), p(1.24, 1.27, 0.0));
            self.block(DARK, p(1.17, 0.8, -0.7), p(1.3, 1.0, -0.05));
            self.bar(METAL, p(1.19, 1.42, -0.68), p(1.19, 1.42, -0.5), 0.025, 0.025);
            self.bar(METAL, p(1.19, 1.42, -0.68), p(1.24, 1.42, -0.68), 0.025, 0.025);
            for z in [-0.62, -0.52] {
                self.prop(MAGAZINE, p(1.2, 1.0, z), 90.0, 0.9);
            }
            if s < 0.0 {
                self.prop(DRINK, p(1.215, 1.0, -0.2), 0.0, 0.75);
            } else {
                self.prop(GRENADE, p(1.215, 1.0, -0.2), 0.0, 1.0);
            }
            self.block(RUBBER, p(1.25, 1.74, -0.92), p(1.31, 1.785, 0.66));
            self.design.spaces.push((self.fitting, Space::Wall { at: p(1.3, 0.0, 0.0), inward: Vec3::X * -s }));

            self.fitting = Fitting::Frame;
            self.bar(DARK, p(1.2, 1.87, -0.95), p(1.2, 2.21, -0.71), 0.06, 0.06);
            self.block(DARK, p(1.23, FLOOR + 0.02, 0.1), p(1.29, 2.22, 0.2));
            self.bar(DARK, p(1.24, 2.2, -0.68), p(1.24, 2.2, 0.14), 0.05, 0.05);
            self.bar(DARK, p(1.25, 2.2, 0.14), p(1.25, 1.86, 0.6), 0.06, 0.06);
            self.bar(YELLOW, p(1.2, 2.12, -0.5), p(1.2, 2.12, -0.2), 0.03, 0.03);
            for z in [-0.5, -0.2] {
                self.bar(YELLOW, p(1.2, 2.12, z), p(1.25, 2.22, z), 0.025, 0.025);
            }
        }
        self.fitting = Fitting::Frame;
        self.bar(DARK, Vec3::new(0.0, 1.86, -0.96), Vec3::new(0.0, 2.22, -0.71), 0.07, 0.04);
        self.bar(DARK, Vec3::new(-1.2, 2.22, -0.7), Vec3::new(1.2, 2.22, -0.7), 0.05, 0.05);
    }

    /// The roof's lining, the closed hatch over the front passenger with its handle, the lamp behind the driver, and the channel between
    /// them with its switches.
    fn roof(&mut self) {
        self.fitting = Fitting::Roof;
        let y = 2.25;
        self.panel(ceiling(GREY, 2.6), [Vec3::new(-1.25, y, -0.72), Vec3::new(1.25, y, -0.72), Vec3::new(1.25, y, 0.36), Vec3::new(-1.25, y, 0.36)], 0.8);
        self.design.spaces.push((Fitting::Roof, Space::Wall { at: Vec3::Y * y, inward: Vec3::NEG_Y }));
        let hatch = Vec3::new(SEAT_X, 0.0, -0.17);
        let at = |x: f32, y: f32| hatch + Vec3::new(x, y, 0.0);
        self.design.shapes.ring(YELLOW, at(0.0, 2.235), 0.36, 20, 0.045, Vec3::X, Vec3::Z);
        if self.has(game(HATCH, 1.0)) {
            self.design.shapes.disc(ceiling(HATCH, 1.6), at(0.0, 2.24), 0.34, 20, Vec3::X, Vec3::Z, MIDDLE);
        }
        // (its handle, flat under its front edge, where no head comes up to it: Brutus's brow, looking round, comes to 2.193)
        let handle = |x: f32, y: f32| at(x, y) + Vec3::Z * HATCH_HANDLE;
        self.bar(METAL, handle(-0.12, 2.219), handle(0.12, 2.219), 0.03, 0.014);
        for x in [-0.12, 0.12] {
            self.bar(METAL, handle(x, 2.212), handle(x, 2.24), 0.03, 0.03);
        }
        // (9 cm further back than the design's, behind the two Seer priests' cowls)
        self.prop_part(LAMP, Vec3::new(-SEAT_X, 2.247, 0.21), 0.0, 0.32, false, 180.0, |_, _| true);
        self.block(DARK, Vec3::new(-0.08, 2.19, -0.68), Vec3::new(0.08, 2.25, 0.3));
        let y = 2.187;
        self.picture(ceiling(SWITCHES, 1.6), [Vec3::new(-0.07, y, -0.66), Vec3::new(0.07, y, -0.66), Vec3::new(0.07, y, -0.3), Vec3::new(-0.07, y, -0.3)]);
    }

    /// The dashboard: its body, from the windscreen's foot over the top and down the face to the footwell; the hood over the three gauges;
    /// the screen in the middle with its keys; switches, push buttons and vents; the passenger's laptop on top and grab bar below.
    fn dashboard(&mut self) {
        self.fitting = Fitting::Dashboard;
        // (its section, z and y, from the front of its top round to the back of its underside, at the top of the firewall, `floor`; the
        // design's ended 2 cm before it, and 1 cm before the doors, and one saw out there over the pedals: `seals`)
        const SECTION: [(f32, f32); 6] = [(-1.02, 1.8), (-0.84, 1.82), (-0.76, 1.76), (-0.8, 1.42), (-0.95, 1.32), (-1.2, 1.32)];
        const HALF: f32 = 1.3;
        for (i, w) in SECTION.windows(2).enumerate() {
            let [(za, ya), (zb, yb)] = [w[0], w[1]];
            // (the top is rubber, what faces the riders grey steel)
            let paint = if i < 2 { RUBBER } else { game(GREY, 2.6) };
            let paint = self.wall(paint);
            let corners = [Vec3::new(-HALF, ya, za), Vec3::new(HALF, ya, za), Vec3::new(HALF, yb, zb), Vec3::new(-HALF, yb, zb)];
            // (seen from outside its body: the way out of the section's middle)
            let out = (corners[0] + corners[2]) / 2.0 - Vec3::new(0.0, 1.57, -0.97);
            self.design.shapes.quad(paint, corners, Vec3::new(0.0, 1.57, -0.97) + Vec3::new(0.0, out.y, out.z) * 1.0e3, 0.9);
        }
        // (what it takes up: the face's slab, the top's and the shelf under it, boxes that fill the section)
        let lean = Vec3::new(0.0, 0.34, 0.04).normalize();
        let slab = Vec3::new(0.0, 1.59, -0.78);
        self.takes_up(slab - Vec3::new(0.0, -lean.z, lean.y) * 0.1, [Vec3::X, lean, Vec3::new(0.0, -lean.z, lean.y)], Vec3::new(HALF, 0.17, 0.1));
        self.takes_up(Vec3::new(0.0, 1.565, -1.06), [Vec3::X, Vec3::Y, Vec3::Z], Vec3::new(HALF, 0.245, 0.12));
        self.block(DARK, Vec3::new(-0.82, 1.76, -0.86), Vec3::new(-0.18, 1.84, -0.7));

        // (the face leans: its z at a height, a little proud of the body)
        let face = |x: f32, y: f32, off: f32| Vec3::new(x, y, -0.76 - (1.76 - y) * 0.118 + 0.012 + off);
        let up = Vec3::new(0.0, 1.0, 0.118);
        for (x, r) in [(-0.66f32, 0.075f32), (-0.5, 0.09), (-0.34, 0.075)] {
            // (the middle one, whose rim is over the other two's, 3 mm before them)
            let face = |x: f32, y: f32, off: f32| face(x, y, if r > 0.08 { off + 0.003 } else { off });
            self.design.shapes.disc(BLACK, face(x, 1.665, 0.012), r + 0.01, 18, Vec3::X, up, MIDDLE);
            let dial = Paint { look: Look::Dull(GAUGE), colour: [1.2; 3] };
            if self.has(dial) {
                self.design.shapes.disc(dial, face(x, 1.665, 0.018), r + 0.006, 18, Vec3::X, up, MIDDLE);
            }
            let tip = Vec3::new(x - r * 0.5, 1.665 + r * 0.4, face(x, 1.7, 0.024).z);
            self.design.shapes.bar(RED, face(x, 1.665, 0.024), tip, 0.009, 0.004);
        }
        let on_face = |x0: f32, x1: f32, y0: f32, y1: f32, off: f32| [face(x0, y0, off), face(x1, y0, off), face(x1, y1, off), face(x0, y1, off)];
        self.picture(game(FRAME, 1.6), on_face(-0.17, 0.21, 1.47, 1.75, 0.008));
        self.picture(Paint { look: Look::Screen, colour: [SCREEN_GAIN; 3] }, on_face(-0.125, 0.165, 1.505, 1.715, 0.012));
        self.picture(game(SWITCHES, 1.6), on_face(0.3, 0.62, 1.5, 1.74, 0.008));
        for (x0, x1, y0, y1) in [(0.68, 0.84, 1.53, 1.71), (-0.86, -0.77, 1.56, 1.7)] {
            // (the button's picture is stored head down)
            let [bl, br, tr, tl] = on_face(x0, x1, y0, y1, 0.008);
            self.picture(game(PUSH, 1.6), [tl, tr, br, bl]);
        }
        for x in [-1.08, 1.04] {
            self.picture(game(VENT, 1.4), on_face(x - 0.13, x + 0.15, 1.5, 1.73, 0.008));
        }
        self.picture(game(KEYS, 1.6), on_face(-0.16, 0.2, 1.425, 1.468, 0.008));
        self.prop_part(DESK, Vec3::new(0.72, 1.79, -0.88), 90.0, 0.29, false, 0.0, |g, _| LAPTOP.contains(&g.material));
        self.bar(YELLOW, Vec3::new(0.3, 1.44, -0.72), Vec3::new(0.78, 1.44, -0.72), 0.03, 0.03);
        for x in [0.3, 0.78] {
            self.bar(YELLOW, Vec3::new(x, 1.44, -0.72), Vec3::new(x, 1.44, -0.82), 0.03, 0.03);
        }
    }

    /// The strips that close what the parts above leave open between them and the hull. **Not in the design.** The hull is a single skin, and
    /// of it only what is round the cab is drawn from inside (play_vehicle_cab.rs `CAB`), so a camera in the cab saw the ground through slits
    /// 1 to 6 cm wide: under the bonnet, by the windscreen's foot and over the pedals, and through the sides of the load bed, over the rear
    /// wall and at its ends. (For the same reason the dashboard, the rear wall and the panels under the roof are wider than the design's.) Each
    /// strip ends at an edge of the hull's own, a millimetre or two inside it or a little way behind it, measured on the mesh. The test
    /// `nothing_is_seen_out_of_the_cab_but_through_its_windows` looks for what is left; without all this 1 in 285 of its lines got out.
    fn seals(&mut self) {
        self.fitting = Fitting::Dashboard;
        let v = Vec3::new;
        // (the windscreen's foot to the dashboard's top; over the rear wall to the foot of the panels under the roof, out to the hull's
        // skin past the doors' panels; and from there to the rear window's sill)
        self.panel(RUBBER, [v(-1.3, 1.8, -1.02), v(1.3, 1.8, -1.02), v(1.287, 1.857, -1.066), v(-1.287, 1.857, -1.066)], 1.0);
        self.panel(RUBBER, [v(-1.355, 1.76, 0.72), v(1.355, 1.76, 0.72), v(1.355, 1.8, 0.74), v(-1.355, 1.8, 0.74)], 1.0);
        self.panel(RUBBER, [v(-0.36, 1.8, 0.74), v(0.36, 1.8, 0.74), v(0.341, 1.8385, 0.782), v(-0.341, 1.8385, 0.782)], 1.0);
        for s in [-1.0f32, 1.0] {
            // (a ledge over the hull's two air intakes, whose mouths stand 4 cm out of the dashboard's top behind the windscreen's foot, and
            // on to the pillar; a plate behind the dashboard's end, from the door's panel up to that pillar's foot; and the side of the rear
            // window's recess, from the panel beside it to the window's frame)
            self.block(RUBBER, v(s * 0.89, 1.79, -1.06), v(s * 1.287, 1.856, -0.95));
            self.panel(DARK, [v(s * 1.287, 1.6, -1.066), v(s * 1.36, 1.6, -1.066), v(s * 1.36, 1.797, -1.066), v(s * 1.287, 1.857, -1.066)], 1.0);
            self.panel(DARK, [v(s * 0.36, 1.8, 0.74), v(s * 0.36, 2.2, 0.38), v(s * 0.341, 2.155, 0.4825), v(s * 0.341, 1.8385, 0.782)], 1.0);
        }
    }

    /// The steering wheel (the valve's rim, its middle at `WHEEL_AT`), its column, and three pedals on their arms.
    fn steering(&mut self) {
        self.fitting = Fitting::Steering;
        let props = self.props;
        if let Some((geosets, (lo, hi))) = props.meshes.get(&VALVE).and_then(|g| Some((g, bounds_of(g, |_, t| is_rim(t))?))) {
            // (the rim's own right, up and facing onto the wheel's, about its middle)
            let from = Mat4::from_cols(Vec4::X, RIM_UP.extend(0.0), RIM_FACES.extend(0.0), ((lo + hi) / 2.0).extend(1.0));
            let k = 2.0 * WHEEL_RADIUS / (hi.x - lo.x);
            let to = Mat4::from_cols(Vec4::X * k, (WHEEL_UP * k).extend(0.0), (WHEEL_FACES * k).extend(0.0), WHEEL_AT.extend(1.0)) * from.inverse();
            for g in geosets {
                let paint = game(g.material, RIM_GAIN);
                if self.has(paint) {
                    self.design.shapes.place(paint, g, is_rim, to, false);
                }
            }
        }
        self.design.spaces.push((Fitting::Steering, Space::Disc { middle: WHEEL_AT, faces: WHEEL_FACES, radius: WHEEL_RADIUS, half: 0.02 }));
        self.bar(DARK, WHEEL_AT - WHEEL_FACES * 0.03, WHEEL_AT - WHEEL_FACES * 0.36, 0.07, 0.07);
        self.bar(DARK, WHEEL_AT - WHEEL_FACES * 0.03, WHEEL_AT + WHEEL_FACES * 0.012, 0.1, 0.1);
        for x in [-0.68f32, -0.5, -0.34] {
            self.bar(METAL, Vec3::new(x, 0.92, -0.98), Vec3::new(x, 1.06, -1.04), if x > -0.6 { 0.1 } else { 0.11 }, 0.02);
            self.bar(DARK, Vec3::new(x, 1.0, -1.02), Vec3::new(x, 1.25, -1.16), 0.02, 0.02);
        }
    }

    /// The two seats: a box on the floor with the chair on it, facing the front.
    fn seats(&mut self) {
        for x in [-SEAT_X, SEAT_X] {
            self.fitting = if x < 0.0 { Fitting::DriverSeat } else { Fitting::FrontSeat };
            let props = self.props;
            let foot = Vec3::new(x, FLOOR + SEAT_BASE, SEAT_Z + CHAIR_BACK);
            self.block(DARK, foot + Vec3::new(-0.2, -SEAT_BASE, -0.28), foot + Vec3::new(0.2, 0.0, 0.14));
            if let Some((geosets, bounds)) = props.meshes.get(&SEAT).and_then(|g| Some((g, bounds_of(g, |_, t| is_seat(t))?))) {
                // (the chair looks along its mesh's +x)
                let to = standing(bounds, foot, 90.0, SEAT_SCALE, false);
                for g in geosets {
                    let paint = game(g.material, PROP_GAIN);
                    if self.has(paint) {
                        self.design.shapes.place(paint, g, is_seat, to, false);
                    }
                }
            }
            // (what it takes up: its two arms, its cushion and its back as drawn, measured off the mesh at `SEAT_SCALE` from the seat's foot:
            // the arms' tops are 0.29 up, 0.26 to 0.32 out; the cushion's falls from 0.192 at 0.28 ahead to 0.104 at 0.04 behind)
            for side in [-1.0f32, 1.0] {
                self.takes_up(foot + Vec3::new(side * 0.29, 0.25, -0.05), [Vec3::X, Vec3::Y, Vec3::Z], Vec3::new(0.03, 0.04, 0.26));
            }
            let cushion = Space::Cushion { middle: foot + Vec3::new(0.0, 0.148, -0.12), faces: Vec3::new(0.0, 0.964_2, 0.265_2), half: Vec2::new(0.22, 0.18) };
            let back = Space::Cushion { middle: foot + BACK_REST, faces: BACK_FACES, half: Vec2::new(0.22, 0.31) };
            let of_back = if x < 0.0 { Fitting::DriverBack } else { Fitting::FrontBack };
            self.design.spaces.extend([(self.fitting, cushion), (of_back, back)]);
        }
    }

    /// Between the seats: the tunnel, two levers, the handbrake, a radio on its box, a circuit board under the dashboard, and a drink.
    fn console(&mut self) {
        self.fitting = Fitting::Console;
        let v = Vec3::new;
        let w = CONSOLE_SIDE;
        self.textured_block(game(GREY, 2.6), v(-w, 0.9, -1.18), v(w, 1.02, 0.22), 0.9);
        self.textured_block(game(GREY, 2.6), v(-w, FLOOR + 0.01, -0.86), v(w, 1.02, 0.22), 0.9);
        self.block(RUBBER, v(-0.15, 1.02, -0.78), v(0.15, 1.05, 0.22));
        // (the gear lever, leaning a little to the middle, off Tex's knee)
        self.bar(METAL, v(-0.05, 1.04, -0.5), v(-0.03, 1.3, -0.44), 0.022, 0.022);
        self.block(BLACK, v(-0.06, 1.29, -0.47), v(0.0, 1.36, -0.41));
        self.bar(METAL, v(0.07, 1.04, -0.5), v(0.07, 1.2, -0.46), 0.02, 0.02);
        self.block(RED, v(0.045, 1.19, -0.485), v(0.095, 1.24, -0.435));
        self.bar(YELLOW, v(-0.1, 1.06, -0.04), v(-0.1, 1.2, -0.26), 0.03, 0.03);
        self.block(DARK, v(-0.14, 1.05, -1.0), v(0.14, 1.31, -0.74));
        self.picture(game(CIRCUIT, 1.6), [v(-0.135, 1.055, -0.735), v(0.135, 1.055, -0.735), v(0.135, 1.305, -0.735), v(-0.135, 1.305, -0.735)]);
        self.prop(RADIO, v(0.0, 1.2, 0.08), 90.0, 0.9);
        self.prop(DRINK, v(0.06, 1.05, -0.36), 30.0, 0.8);
        self.block(RUBBER, v(-0.13, 1.05, -0.03), v(0.13, 1.2, 0.22));
        self.bar(BLACK, v(0.1, 1.07, -0.26), v(0.1, 1.07, -0.08), 0.05, 0.05);
    }

    /// The back wall and what's kept before it, under the rear window: lockers, fuel cans, an ammunition case, two rifles on hooks, and a
    /// shelf with boxes and two grenades.
    fn stores(&mut self) {
        self.fitting = Fitting::Stores;
        let v = Vec3::new;
        // (from door to door; the design's wall ended 2 cm before them and its panels under the roof 6 cm: `seals`)
        self.panel(game(GREEN, 4.0), [v(-1.3, 0.82, 0.72), v(1.3, 0.82, 0.72), v(1.3, 1.76, 0.72), v(-1.3, 1.76, 0.72)], 0.7);
        for s in [-1.0f32, 1.0] {
            // (either side of the rear window, leaning in under the roof's edge: they face down, as the ceiling does)
            self.panel(ceiling(GREY, 2.6), [v(s * 0.36, 1.8, 0.74), v(s * 1.3, 1.8, 0.74), v(s * 1.3, 2.2, 0.38), v(s * 0.36, 2.2, 0.38)], 0.9);
        }
        self.design.spaces.push((Fitting::Stores, Space::Wall { at: Vec3::Z * 0.72, inward: Vec3::NEG_Z }));
        self.block(METAL, v(-1.24, 1.42, 0.46), v(1.24, 1.46, 0.71));
        self.prop(LOCKERS, v(0.7, 0.82, 0.575), 0.0, 0.215);
        for x in [-1.0, -0.62] {
            self.prop(FUEL_CAN, v(x, 0.82, 0.58), 0.0, 0.68);
        }
        self.prop(AMMO_CASE, v(-0.27, 0.82, 0.57), 5.0, 0.7);
        for (x, rifle) in [(-0.68, RIFLE_LEFT), (0.68, RIFLE_RIGHT)] {
            self.prop_part(rifle, v(x, 1.66, 0.635), 90.0, 0.98, true, 0.0, |_, _| true);
            for d in [-0.3, 0.28] {
                self.bar(METAL, v(x + d, 1.58, 0.7), v(x + d, 1.6, 0.6), 0.03, 0.03);
            }
        }
        for (x, prop, yaw, scale) in [(-1.0, AMMO_BOX, 0.0, 0.8), (-0.6, AMMO_CASE, 0.0, 0.7), (0.5, CASE, 90.0, 0.62), (1.02, AMMO_BOX, 0.0, 0.8)] {
            self.prop(prop, v(x, 1.46, 0.585), yaw, scale);
        }
        for x in [-0.08, 0.04] {
            self.prop(GRENADES, v(x, 1.46, 0.6), 0.0, 1.0);
        }
    }
}

/// The cab's interior, with the props and materials `props` has.
pub(super) fn build(props: &Props) -> Design {
    let mut b = Builder { props, design: Design::default(), fitting: Fitting::Floor };
    b.floor();
    b.doors();
    b.roof();
    b.dashboard();
    b.steering();
    b.seats();
    b.console();
    b.stores();
    b.seals();
    b.design
}

#[cfg(test)]
mod tests {
    use super::super::vehicle_ai;
    use super::super::vehicle_cab::{round_the_cab, HULL, WINDOWS};
    use super::super::vehicle_riders::Seat;
    use super::*;
    use bf_viewer::bf::archive::Archive;
    use bf_viewer::bf::bxml::SchemaSet;
    use bf_viewer::bf::weapon::mesh_geosets;
    use std::sync::LazyLock;

    /// A triangle of the game's hull: its corners and its geoset's material.
    type HullTriangle = ([Vec3; 3], u32);

    /// What the player's files give the two tests that need them, read once: the props of `WANTS`, and the game's hull as the scenery of a level
    /// with a hummer has it. None without the game's data (BF_DATA_DIR, else ../Brute Force/data): the tests are skipped.
    static FILES: LazyLock<Option<(Props, Vec<HullTriangle>)>> = LazyLock::new(|| {
        let dir = std::env::var_os("BF_DATA_DIR").map(std::path::PathBuf::from).unwrap_or_else(|| "../Brute Force/data".into());
        let common = Archive::open(&dir.join("common.tgz"), |n| n.ends_with(".xsb")).ok()?;
        let mut schemas = SchemaSet::default();
        for n in common.find("", ".xsb") {
            schemas.add(common.get(&n).expect("a schema")).expect("a schema");
        }
        let base = Game::empty(schemas);
        let props = Props::read(&base, &dir, &WANTS);
        let mut level = base.scenery_base();
        level.load_scenery(&dir, HUMMER[1]).expect("a level with a hummer");
        let hull: Vec<HullTriangle> = mesh_geosets(&level, HULL).expect("the hummer's mesh").iter()
            .flat_map(|g| g.indices.chunks_exact(3).map(|t| ([t[0], t[1], t[2]].map(|i| Vec3::from(g.positions[i as usize])), g.material)).collect::<Vec<_>>())
            .collect();
        assert!(hull.len() > 500, "{}", hull.len());
        Some((props, hull))
    });

    /// The pickers: a triangle is the chair's seat once all of it is over the foot (`is_seat`), the valve's hand wheel once all of it is past
    /// the pipe (`is_rim`).
    #[test]
    fn the_chair_loses_its_foot_and_the_valve_its_pipe() {
        let t = |a: Vec3, d: Vec3| [a, a + d, a + d + Vec3::X * 0.1];
        assert!(is_seat(&t(Vec3::Y * 0.4, Vec3::Y * 0.1)) && !is_seat(&t(Vec3::Y * 0.3, Vec3::Y * 0.1)) && !is_seat(&t(Vec3::ZERO, Vec3::Y * 0.1)));
        assert!(is_rim(&t(Vec3::Z * 0.3, Vec3::Z * 0.1)) && !is_rim(&t(Vec3::Z * 0.2, Vec3::Z * 0.1)) && !is_rim(&t(Vec3::ZERO, Vec3::Z * 0.1)));
    }

    /// The two seats stand where play_vehicle_ai.rs `seat_local` sits their riders (the hull's box and its doors' middle as the levels' hummers
    /// have them, that module's tests'), within a centimetre: the hull's middle line is 5 mm off its model's. The feet are on the mats.
    #[test]
    fn the_seats_stand_where_the_riders_sit() {
        let (lo, hi, door_z) = (Vec3::new(-1.72, 0.01, -2.88), Vec3::new(1.73, 2.27, 2.97), -0.42);
        for (seat, x) in [(Seat::Driver, -SEAT_X), (Seat::Front, SEAT_X)] {
            let p = vehicle_ai::seat_local(seat, lo, hi, door_z);
            assert!((p.hips.x - x).abs() < 0.01 && (p.hips.z - SEAT_Z).abs() < 0.01, "{}", p.hips);
            assert!((p.feet.y - FLOOR - MAT).abs() < 1e-5, "{}", p.feet);
        }
    }

    /// With nothing of the game's read the cab is our own shapes, plain, with no picture and no prop, and all of it between the floor, the
    /// roof and the hull's sides (1.362 m from the middle line), which the `seals` go out to.
    #[test]
    fn a_cab_without_its_props_is_plain() {
        let d = build(&Props { meshes: HashMap::new(), materials: Game::empty(SchemaSet::default()), missing: vec![], archives: vec![] });
        assert!(d.shapes.parts.iter().all(|p| p.look == Look::Plain) && !d.shapes.parts.is_empty());
        let (lo, hi) = d.shapes.bounds().expect("some shapes");
        assert!(lo.cmpge(Vec3::new(-1.361, 0.709, -1.201)).all() && hi.cmple(Vec3::new(1.361, 2.26, 0.783)).all(), "{lo} {hi}");
    }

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

    /// How far along `from` to `to` (0 to 1) the triangle `t` is met, if it is.
    fn meets(from: Vec3, to: Vec3, t: &[Vec3; 3]) -> Option<f32> {
        let (d, e1, e2) = (to - from, t[1] - t[0], t[2] - t[0]);
        let h = d.cross(e2);
        let a = e1.dot(h);
        if a.abs() < 1e-9 {
            return None;
        }
        let s = from - t[0];
        let q = s.cross(e1);
        let (u, v, k) = (s.dot(h) / a, d.dot(q) / a, e2.dot(q) / a);
        (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && k > 1e-4 && k < 1.0).then_some(k)
    }

    /// With the player's files: every prop and material of `WANTS` is in the first archive it is looked for in, the cab is made with all its
    /// looks, and **nothing of it is through the hull**, the design's own check: from the cab's `MIDDLE` to every corner of the interior
    /// no triangle of the game's hull is crossed more than 2 mm short of it. Skipped without the files (`FILES`).
    #[test]
    fn nothing_of_the_cab_pokes_through_the_hull() {
        let Some((props, hull)) = &*FILES else { return };
        assert!(props.missing.is_empty(), "{:?}", props.missing);
        let first: std::collections::BTreeSet<&str> = WANTS.iter().map(|w| w.from[0]).collect();
        assert_eq!(props.archives.iter().map(|(a, _)| a.as_str()).collect::<Vec<_>>(), first.into_iter().collect::<Vec<_>>());
        let design = build(props);
        for look in [Look::Screen, Look::Lit, Look::Plain, Look::Dull(GAUGE), Look::Lamplit(GREY), Look::Lamplit(HATCH), Look::Game(TREAD), Look::Game(PANEL)] {
            assert!(design.shapes.parts.iter().any(|p| p.look == look), "{look:?}");
        }
        let mut seen = std::collections::HashSet::new();
        let mut out = vec![];
        for part in &design.shapes.parts {
            for p in part.positions.iter().map(|p| Vec3::from(*p)).filter(|p| seen.insert((*p * 1.0e3).as_ivec3())) {
                if let Some(k) = hull.iter().filter_map(|(t, _)| meets(MIDDLE, p, t)).reduce(f32::min).filter(|k| (1.0 - k) * p.distance(MIDDLE) > 0.002) {
                    out.push(format!("{:?} at {p:.3}, {:.3} m past the hull", part.look, (1.0 - k) * p.distance(MIDDLE)));
                }
            }
        }
        println!("{} corners of the cab, {} through the hull", seen.len(), out.len());
        assert!(out.is_empty(), "{} of {}: {:#?}", out.len(), seen.len(), &out[..out.len().min(20)]);
    }

    /// With the player's files: **nothing is seen out of the cab but through its windows** (`Builder::seals`). From eyes about the cab, each
    /// looking `WAYS` ways round it, every line meets a side that is drawn: the interior's, the lining's (the hull's triangles `round_the_cab`
    /// from behind), a pane's either, or the hull's own outer one. One that comes to the rest of the hull from behind is a slit one sees the
    /// ground by. (One that meets nothing at all leaves by a crack of the game's own hull, up to 5 mm high between the side windows' panes and
    /// the sill under them.) Skipped without the files (`FILES`).
    #[test]
    fn nothing_is_seen_out_of_the_cab_but_through_its_windows() {
        const WAYS: usize = 10_000;
        // (over the two seats, before the windscreen, before the rear window, at the doors, in the footwells and behind the seats)
        const EYES: [Vec3; 12] = [
            Vec3::new(-0.5, 1.9, -0.1), Vec3::new(0.5, 1.9, -0.1), Vec3::new(0.0, 2.0, -0.75), Vec3::new(0.0, 2.05, 0.45),
            Vec3::new(-0.95, 1.65, -0.45), Vec3::new(0.95, 1.65, -0.45), Vec3::new(-1.1, 1.9, 0.3), Vec3::new(1.1, 1.9, 0.3),
            Vec3::new(-0.8, 1.05, -0.8), Vec3::new(0.8, 1.05, -0.8), Vec3::new(-0.9, 1.3, 0.3), Vec3::new(0.9, 1.3, 0.3),
        ];
        let Some((props, hull)) = &*FILES else { return };
        let out = |t: &[Vec3; 3]| (t[1] - t[0]).cross(t[2] - t[0]);
        // (each side that is drawn, with the way it faces; the biggest first, which stop most lines)
        let mut drawn: Vec<([Vec3; 3], Vec3)> = vec![];
        for part in &build(props).shapes.parts {
            drawn.extend(part.indices.chunks_exact(3).map(|t| [t[0], t[1], t[2]].map(|i| Vec3::from(part.positions[i as usize]))).map(|t| (t, out(&t))));
        }
        for (t, material) in hull {
            if WINDOWS.contains(material) {
                drawn.extend([(*t, out(t)), (*t, -out(t))]);
            } else if round_the_cab(t) {
                drawn.push((*t, -out(t)));
            }
        }
        drawn.sort_by(|a, b| b.1.length_squared().total_cmp(&a.1.length_squared()));
        let (mut slits, mut cracks) = (vec![], 0);
        for eye in EYES {
            for i in 0..WAYS {
                // (evenly round the eye: a spiral of the golden angle)
                let (up, turn) = (1.0 - (2 * i + 1) as f32 / WAYS as f32, i as f32 * std::f32::consts::PI * (3.0 - 5.0f32.sqrt()));
                let way = Vec3::new(turn.cos(), 0.0, turn.sin()) * (1.0 - up * up).sqrt() + Vec3::Y * up;
                let to = eye + way * 8.0;
                if drawn.iter().any(|(t, faces)| faces.dot(way) < 0.0 && meets(eye, to, t).is_some()) {
                    continue;
                }
                match hull.iter().filter_map(|(t, _)| Some((meets(eye, to, t)?, out(t)))).min_by(|a, b| a.0.total_cmp(&b.0)) {
                    Some((k, faces)) if faces.dot(way) > 0.0 => slits.push(format!("from {eye:.2} by {:.2}", eye + way * 8.0 * k)),
                    Some(_) => {}
                    None => cracks += 1,
                }
            }
        }
        println!("{} lines from {} eyes: {} out by a slit, {cracks} by the hull's own cracks", WAYS * EYES.len(), EYES.len(), slits.len());
        assert!(slits.is_empty(), "{} of {}: {:#?}", slits.len(), WAYS * EYES.len(), &slits[..slits.len().min(20)]);
    }
}
