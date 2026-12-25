//! Vehicles (#985, under the vehicles epic #552): what stands where in the chopper's cockpit, for play_cockpit.rs, which draws it.
//!
//! **Reloaded's own design.** The game's chopper is an empty shell nobody flies. The product owner approved this interior (the ticket's
//! pictures), for one pilot and nobody else: under the canopy his seat, a stick at each hand on an arm from its side console, pedals, and a
//! dashboard with two screens, three dials, switches and a gun sight; behind an arch the equipment bay, a drum of ammunition and its feed for
//! each of the two guns, a generator, a locker, gas cylinders, ammunition, two rifles, and a hatch in the floor; and in the bay's left side
//! the door, shut.
//!
//! **What is whose.** The numbers here are ours: the design's places, in metres in the chopper's own frame (x to its right, y up from the
//! ground between its skids, z toward its tail, the nose at -z). The seat, the laptop, the radio, the drums, the generator, the locker, the
//! cylinders, the lamps, the ammunition and the rifles are the game's meshes, and the surfaces' pictures its textures, by name: all read
//! from the player's own files (`WANTS`, bf/props.rs). The walls, the roof, the arch, the windows' frames and the door follow the game's
//! hull, measured on the player's own mesh as it is read (play_cockpit_hull.rs). None of the game's is in the program. The dashboard's body,
//! the consoles, the sticks, the pedals, the sight and the frames are plain shapes (bf_viewer::shapes), put together by
//! play_interior_build.rs.
//!
//! **In three pieces** (`Cockpit`): the interior; the side door's inner side, which goes with what is cut out of the hull there; and the
//! seat. The last two are to move as the pilot gets in and out, and stand here as they are in flight.
//!
//! **What isn't as in the pictures:** the seat stands 6 cm further back and 7 cm lower (`SEAT`), for the pilots' own backs and legs, he sits
//! 2 cm higher over it (`HIPS`), and the pedals are 0.2 m nearer him (`PEDALS`); the consoles have an outer side and the dashboard a front,
//! where the pictures' are open (a panel is drawn from one side only, so one would see through them); the door's sill and the cowl end at
//! the hull all along it (`SHORT`), and a frame closes what is under the floor's front edge (`lining`); the walls, the roof and the back
//! wall are laid so that none of them goes out through the hull, which has a notch on each side of the canopy (`lining`, `back_wall`), and
//! the door's frame goes round its opening alone (`doorway`); the canopy's frames run 7 cm in from the glass's edges, not 11 (`FRAME_IN`);
//! the steps, which are to come out of the sill as the door opens, aren't drawn. The pictures' own lamps in the cabin throw no light here:
//! what they lit has a little light of its own instead, the roof the most, so that the cabin is a lit one at night, as theirs is
//! (`lamplight`), and the lining's flat pieces are lit as one round wall (`lining`).
//!
//! A prop or a material no archive gives is left out: a flat panel of ours goes without its picture, plain dark.

use bf_viewer::bf::props::{Props, Want};
use bf_viewer::shapes::{Paint, Shapes};

use super::cockpit_hull::{cut_panel, framed, middle, way, Hull, Section};
use super::interior_build::*;
use super::*;

/// The game's props the cockpit alone is furnished with (a mesh's name; the rest are play_interior_build.rs's): a drum with a warning band,
/// a generator, a locker and a gas cylinder.
const DRUM: u32 = 0x0AAE_DFFB;
const GENERATOR: u32 = 0x1EBA_EB37;
const LOCKER: u32 = 0x190A_6926;
const CYLINDER: u32 = 0xE319_E181;

/// The game's materials the cockpit's own shapes alone wear (the rest are play_interior_build.rs's): the chopper's own hull plates, the ribs
/// along its skids, its grey steel and its guns' belts (its mesh h_ed95837f's), and off the levels' floors a dark grating.
pub(super) const WALL: u32 = 0xE507_55E3;
const TRIM: u32 = 0xFD00_94AF;
const STEEL: u32 = 0x0C42_7A8C;
const BELT: u32 = 0xE121_DFB9;
const GRATE: u32 = 0x0BA7_15B9;

/// Where the chopper itself is, for its own four materials: three of the six levels that have one (docs/play/vehicles.md has them all).
const CHOPPER: &[&str] = &["e16", "e10", "e05"];

/// Everything read for the cockpit, each with the archives that have it. The first choices are the hummer's four archives
/// (play_vehicle_cab_design.rs `WANTS`), so that a map with both unpacks them once (play.rs `load_map` has both read at the same time), and
/// the two that alone have the generator (e34) and, with e10, the floor's grating (sdm_e10); the second choices stand in for a file that is
/// missing.
pub(super) const WANTS: [Want; 26] = [
    mesh(CHAIR, &["mp8", "e34", "m03_c"]), mesh(DESK, &["m08_b", "e05", "e23"]), mesh(LAMP, &["mp8", "e05"]), mesh(RADIO, &["e16", "m14_d", "e13"]),
    mesh(MAGAZINE, &["m14_d", "e34", "e40"]), mesh(AMMO_BOX, &["mp8", "e01", "e40"]), mesh(AMMO_CASE, &["mp8", "e16", "e01"]),
    mesh(RIFLES[0], &["m08_b", "e16", "e01"]), mesh(RIFLES[1], &["m08_b", "m14_d", "e01"]), mesh(DRUM, &["e16", "e01", "e34"]),
    mesh(GENERATOR, &["e34"]), mesh(LOCKER, &["m08_b", "e34", "m08_a"]), mesh(CYLINDER, &["e16", "m08_b", "e01"]),
    material(WALL, CHOPPER), material(TRIM, CHOPPER), material(STEEL, CHOPPER), material(BELT, CHOPPER), material(GRATE, &["sdm_e10", "e10"]),
    material(HATCH, &["m08_b", "mp8", "e16"]), material(SWITCHES, &["e16", "m08_b"]), material(PUSH, &["e16"]), material(FRAME, &["e16", "m08_b"]),
    material(KEYS, &["e16", "m08_b"]), material(CIRCUIT, &["m08_b", "e05", "e10"]), material(GAUGE, &["m14_d", "m14_a"]),
    material(SCREEN, &["e16", "m08_b"]),
];

/// The cockpit's glass (`interior::Plan::glass`): the canopy's, and the gun sight's pane; the design's.
pub(super) const GLASS: [[f32; 4]; 2] = [[0.12, 0.2, 0.25, 0.2], [0.1, 0.3, 0.2, 0.18]];
/// The gun sight's ring and ticks, alight (the design's).
const SIGHT: Paint<Look> = Paint { look: Look::Lit, colour: [0.05, 0.9, 0.3] };

/// How bright the walls', the trim's, the floor's, the steel's and the belts' pictures are drawn, and the props' (the design's).
const WALL_GAIN: f32 = 2.6;
const TRIM_GAIN: f32 = 2.2;
const GRATE_GAIN: f32 = 2.0;
const STEEL_GAIN: f32 = 0.55;
const BELT_GAIN: f32 = 0.7;
const PROP_GAIN: f32 = 2.0;

/// How much of its picture's brightness the cabin's lamps give the roof (`Look::Lamplit`), and everything else that wears a picture of the
/// game's, whatever the level's light: **fits**, by eye, to the design's pictures, which have five lamps in the cabin. And how bright a grey
/// they give the plain shapes, whose sides away from the level's lights were black: **a guess**.
const ROOF_LIGHT: f32 = 0.5;
const CABIN_LIGHT: f32 = 0.2;
const PLAIN_LIGHT: f32 = 0.012;

/// What the cabin's lamps give each look (`interior::Plan::lamplight`).
pub(super) fn lamplight(look: Look) -> f32 {
    match look {
        Look::Lamplit(_) => ROOF_LIGHT,
        Look::Game(_) | Look::Dull(_) => CABIN_LIGHT,
        Look::Plain => PLAIN_LIGHT,
        _ => 0.0,
    }
}

/// A part of the cockpit as the clearance log names it (BF_CAB_LOG, play_vehicle_cab_fit.rs): what the pilot's body may meet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) enum Fitting {
    Floor,
    Walls,
    Canopy,
    Frames,
    Dashboard,
    Sight,
    Sticks,
    Pedals,
    LeftConsole,
    RightConsole,
    Seat,
    SeatBack,
    Bay,
    Door,
}

impl Fitting {
    /// Its name in the log.
    pub(super) fn name(self) -> &'static str {
        match self {
            Fitting::Floor => "the floor",
            Fitting::Walls => "the walls",
            Fitting::Canopy => "the canopy",
            Fitting::Frames => "the canopy's frames",
            Fitting::Dashboard => "the dashboard",
            Fitting::Sight => "the gun sight",
            Fitting::Sticks => "the sticks",
            Fitting::Pedals => "the pedals",
            Fitting::LeftConsole => "the left console",
            Fitting::RightConsole => "the right console",
            Fitting::Seat => "the seat",
            Fitting::SeatBack => "the seat's back",
            Fitting::Bay => "the bay",
            Fitting::Door => "the door",
        }
    }
}

/// The cabin's floor; where it begins, under the dashboard, and ends, at the bay's back wall; and the arch between the cockpit and the bay
/// (m: a height, then places along the chopper).
pub(super) const FLOOR: f32 = 2.5;
const FRONT: f32 = -6.3;
pub(super) const BACK: f32 = -1.2;
const ARCH: f32 = -4.0;
/// The lining is laid between sections of the hull: this many, evenly from `FRONT` to `BACK`, and one at each of the hull's own creases among
/// them (the design's); and one of ours just behind the glass, this far from its last corner (m). Down each it has this many points, from the
/// glass's edge to the floor (the design's).
const SECTIONS: usize = 44;
const CREASES: [f32; 5] = [-5.78, -4.12, -3.28, -2.66, -2.64];
const BEHIND: f32 = 0.01;
const POINTS: usize = 17;
/// Behind the glass this many points more, from the roof's middle to where the glass's edge was. **Not as in the design**, which has its 17
/// from the roof's middle there: its panels from the last row beside the glass to the first one behind it went across the notch, out through
/// the hull.
const ROOF: usize = 6;
/// Which of the `POINTS`, counted from the glass's edge, is in the notch beside the canopy (play_cockpit_hull.rs `Section::notch`): ours. The
/// design's go down evenly, and where one row's point was before the notch and the next one's past it, the panel between the two cut across it,
/// through the hull; so did a row's own, all along the roof.
const NOTCH: usize = 2;
/// The intake in the front of each side pod ends inside the hull, aslant, between these places along it (measured on the mesh: at z -4.245
/// beside the notch, at -4.120 0.5 m further out). Till it has ended all across the lining stays as far down as under its beginning.
const INTAKE: (f32, f32) = (-4.25, -4.11);
/// How far in from the glass's edges the canopy's frames run, and round the nose. **Not the design's 0.11**: the product owner's (2026-12-25),
/// as against a light sky the strip of glass outside them showed as a light line along the hull.
const FRAME_IN: f32 = 0.07;
const NOSE_FRAME_IN: f32 = 0.15;

/// The side door, on the left: what is cut out of the hull, everything further out than 1 m between these heights and places along it. It is
/// to be hung by its top, along (-1.62, 4.24), and to go 0.4 m out before it turns up: straight up it would go into the hull over it.
pub(super) const DOOR: (Vec3, Vec3) = (Vec3::new(f32::NEG_INFINITY, 2.52, -2.86), Vec3::new(-1.0, 4.2, -1.7));
/// How far out the lining goes with the door: not the roof's edge over it.
const DOOR_LINING: f32 = -1.58;
/// How far short of the hull the sill in the door's opening ends, and the cowl under the canopy. **Not as in the design**: its sill goes 2.04
/// out all along the door, which is 2 cm short of the hull at its front end, but the hull draws in toward the tail, and there it came 0.3 m
/// out through it; and its cowl ends `GAP` short of the hull and 0.25 m short of the glass's tip, past which one saw the ground.
const SHORT: f32 = 0.02;

/// Where the seat's foot stands. **Not the design's z -4.95 on the floor**: its figure was Flint's. With her hips 5 cm behind the seat's
/// middle the backs of the heavier bodies were 6 cm further through the seat's than in the hummer's (whose seat is this same chair,
/// `BACK_REST` there: 0.216 behind the hips at their height, as here). And on the floor the chair is higher than the hummer's, a lower leg
/// shorter than its seat is high, so that thighs sloped down through the cushion's front and out under it (it is 0.075 thick): its foot is
/// let into the floor, all but the last of its plate, which is as thick.
pub(super) const SEAT: Vec3 = Vec3::new(0.0, FLOOR - 0.07, -4.89);
/// Where the pilot's hips go: 0.64 m over the seat's foot, **not the design's 0.62**: as far over the cushion as the hummer's riders' (0.096 m).
pub(super) const HIPS: Vec3 = Vec3::new(0.0, SEAT.y + 0.64, -5.0);
/// The front of the seat's back: its middle and the way it faces, leaning back 16 degrees (measured off the game's chair: from 0.122 behind
/// its foot at 0.66 up to 0.311 at 1.30 up). What a pilot's cape stays before.
pub(super) const BACK_AT: Vec3 = Vec3::new(0.0, SEAT.y + 0.98, SEAT.z + 0.2165);
pub(super) const BACK_FACES: Vec3 = Vec3::new(0.0, 0.283, -0.959_1);

/// The two sticks' grips, which the pilot's hands hold (play_vehicle_cab_pose.rs): the right one's bottom and top (the left is its mirror),
/// and how thick it is across and along the chopper (the design's).
pub(super) const GRIP: (Vec3, Vec3) = (Vec3::new(0.35, 3.14, -5.325), Vec3::new(0.345, 3.36, -5.3));
pub(super) const GRIP_SIZE: Vec2 = Vec2::new(0.045, 0.055);
/// The pedals' near side along the chopper: what the pilot's toes stay short of. **Not the design's -6.06**, which no pilot's feet come near
/// from his seat.
pub(super) const PEDALS: f32 = -5.86;
/// The consoles' inner sides, how far from the middle line: what his feet and knees stay between.
pub(super) const CONSOLES: f32 = 0.6;

/// The three pieces of the cockpit (the module notes), each in the chopper's frame but the seat, which is about its own foot (`SEAT`).
pub(super) struct Cockpit {
    pub(super) inside: Design<Fitting>,
    pub(super) door: Shapes<Look>,
    pub(super) seat: Shapes<Look>,
}

/// `n` numbers evenly from `a` to `b`, both of them included.
fn spread(a: f32, b: f32, n: usize) -> impl Iterator<Item = f32> {
    (0..n).map(move |i| a + (b - a) * i as f32 / (n - 1) as f32)
}

impl Builder<'_, Fitting> {
    /// A panel of a closed body, drawn on its outer side: the one away from the body's `middle`.
    fn skin(&mut self, paint: Paint<Look>, corners: [Vec3; 4], scale: f32, middle: Vec3) {
        let out = corners.iter().sum::<Vec3>() / 4.0 - middle;
        let paint = self.wall(paint);
        self.design.shapes.quad(paint, corners, middle + out * 1.0e3, scale);
    }

    /// The floor, the walls and the roof, laid `GAP` in from the hull between its sections: down from the glass's edge, or from the roof's
    /// middle behind it, to the floor. What of the left side is in the door's box is the `door`'s. Gives its last points down the right side,
    /// at `BACK`. It is laid in flat pieces over the hull's creases, and lit as they lie each showed as a shard of its own: so all of it is
    /// lit as a round wall, which faces the cabin's middle everywhere.
    ///
    /// The panels join two rows' points in order, up from the floor, as far as both rows go. So each point must be at the same part of the hull
    /// in every row, or a panel goes out through what comes in between: one is in the notch beside the canopy all along (`NOTCH`), and the
    /// roof begins behind the glass, a row of its own (`ROOF`).
    fn lining(&mut self, hull: &Hull, door: &mut Builder<Fitting>) -> Vec<Vec3> {
        self.fitting = Fitting::Floor;
        self.design.spaces.push((Fitting::Floor, Space::Wall { at: Vec3::Y * FLOOR, inward: Vec3::Y }));
        let behind = hull.ends().map_or(FRONT, |e| e.1) + BEHIND;
        let mut places: Vec<f32> = spread(FRONT, BACK, SECTIONS).chain(CREASES).chain([behind]).collect();
        places.sort_by(f32::total_cmp);
        let (intake, mut edge) = (hull.section(INTAKE.0), 0.0);
        let mut rows: Vec<(Section, Vec<Vec3>)> = places.into_iter().map(|z| {
            let s = hull.section(z);
            let foot = Vec3::new(s.half_width(FLOOR), FLOOR, z);
            let to = 90.0 + (s.middle().y - FLOOR).atan2(foot.x).to_degrees();
            // (behind the glass the walls go on from where its edge was at its end, the roof's points before them)
            let roof = if z < behind { edge = s.glass_to(); 0 } else { ROOF };
            let notch = s.notch(edge).unwrap_or(edge + (to - edge) * NOTCH as f32 / (POINTS - 1) as f32);
            let lined = |a: f32| {
                let (own, under) = (s.lined(a), intake.lined(a).with_z(z));
                let held = (INTAKE.0..INTAKE.1).contains(&z) && under.distance(s.middle()) < own.distance(s.middle());
                if held { under } else { own }
            };
            // (from the glass's edge to the notch the lining follows the hull itself, else it cuts its creases off)
            let mut down: Vec<Vec3> = spread(0.0, edge, ROOF + 1).take(roof).map(|a| s.lined(a))
                .chain(spread(edge, notch, NOTCH + 1).take(NOTCH).map(|a| s.at(a))).chain(spread(notch, to, POINTS - NOTCH).map(lined)).collect();
            down[roof + POINTS - 1] = foot;
            (s, down)
        }).collect();
        let lit = |c: Vec3, own: Vec3| (middle(c.z) - c).normalize_or(own);
        for pair in rows.windows(2) {
            let [(sa, a), (sb, b)] = pair else { continue };
            let n = a.len().min(b.len());
            let (a, b) = (&a[a.len() - n..], &b[b.len() - n..]);
            self.from = (sa.middle() + sb.middle()) / 2.0;
            door.from = self.from;
            for side in [-1.0, 1.0] {
                for i in 0..n - 1 {
                    let corners = [a[i], b[i], b[i + 1], a[i + 1]].map(|p| p * Vec3::new(side, 1.0, 1.0));
                    let roof = a[i].y > 4.0 && b[i].z > -3.9;
                    let paint = if i == n - 2 { game(TRIM, TRIM_GAIN) } else if roof { ceiling(WALL, WALL_GAIN) } else { game(WALL, WALL_GAIN) };
                    let (of_door, rest) = if side < 0.0 { cut_panel(&corners, (DOOR.0, DOOR.1.with_x(DOOR_LINING))) } else { (None, vec![corners.to_vec()]) };
                    rest.iter().for_each(|p| self.curved(paint, p, 0.4, lit));
                    of_door.iter().for_each(|p| door.curved(paint, p, 0.4, lit));
                }
            }
            let ([fa, fb], out) = ([a, b].map(|r| r[n - 1]), Vec3::new(-1.0, 1.0, 1.0));
            self.panel(game(GRATE, GRATE_GAIN), [fa * out, fa, fb, fb * out], 0.5);
        }
        // (the roof's front edge, closed up to the hull behind the glass's last frame)
        self.from = middle(FRONT);
        if let Some((s, down)) = rows.iter().find(|r| r.1.len() > POINTS) {
            let up: Vec<[Vec3; 2]> = down.iter().zip(spread(0.0, edge, ROOF + 1)).map(|(&p, a)| [p, s.short_of(a, SHORT)]).collect();
            for (p, side) in up.windows(2).flat_map(|p| [(p, -1.0), (p, 1.0)]) {
                self.panel(DARK, [p[0][0], p[0][1], p[1][1], p[1][0]].map(|p| p * Vec3::new(side, 1.0, 1.0)), 0.5);
            }
        }
        // (the walls beside the pilot, at their narrowest from his knees to his shoulders)
        let near = spread(-5.5, -4.7, 5).flat_map(|z| { let s = hull.section(z); [2.9, 3.2, 3.5].map(|y| s.half_width(y)) }).fold(f32::MAX, f32::min);
        self.design.spaces.extend([-1.0, 1.0].map(|s| (Fitting::Walls, Space::Wall { at: Vec3::X * near * s, inward: Vec3::X * -s })));
        // (under the floor's front edge a frame down to the hull: from the nose, past the cowl's edge, one saw in under the cabin. Two degrees a
        // step: at three it cut across the crease low in the hull's side)
        self.from = Vec3::new(0.0, 2.0, -8.0);
        let s = hull.section(FRONT);
        let down: Vec<Vec3> = std::iter::once(Vec3::new(s.skin(FLOOR) - SHORT, FLOOR, FRONT))
            .chain(spread(90.0, 180.0, 46).map(|a| s.short_of(a, SHORT)).filter(|p| p.y < FLOOR)).collect();
        let out = Vec3::new(-1.0, 1.0, 1.0);
        down.windows(2).for_each(|p| self.panel(DARK, [p[0] * out, p[0], p[1], p[1] * out], 0.5));
        rows.pop().map_or(vec![], |r| r.1)
    }

    /// The bay's back wall, within the lining's last points, those `down` its right side and their mirror, with a circuit board on it. In
    /// pieces round the cabin's middle, all of which are within the hull: the design's, from side to side, go out over the notches.
    fn back_wall(&mut self, down: &[Vec3]) {
        self.from = middle(ARCH);
        let out = Vec3::new(-1.0, 1.0, 1.0);
        let round: Vec<Vec3> = down.iter().copied().chain(down.iter().rev().map(|&p| p * out)).collect();
        round.windows(2).for_each(|p| self.polygon(game(WALL, WALL_GAIN), &[middle(BACK), p[0], p[1]], 0.4));
        let v = |x: f32, y: f32| Vec3::new(x, y, BACK - 0.01);
        self.picture(game(CIRCUIT, 1.6), [v(0.35, 3.1), v(0.95, 3.1), v(0.95, 3.7), v(0.35, 3.7)]);
    }

    /// The canopy's frames, on the glass's own edges and set in from them; the dark cowl under it, from the dashboard to the nose; and the
    /// arch behind the pilot, along the lining.
    fn canopy(&mut self, hull: &Hull) {
        self.fitting = Fitting::Frames;
        let glass = hull.glass();
        for edge in framed(&glass) {
            let [a, b] = edge.map(|p| {
                let to = hull.section(p.z).middle() - Vec3::Y * 0.3 - p;
                p + to.normalize_or_zero() * if p.z > -7.5 { FRAME_IN } else { NOSE_FRAME_IN }
            });
            self.bar(DARK, a, b, 0.06, 0.045);
        }
        // (the canopy bulges out everywhere, so behind any of its panes is out of it)
        for t in &glass {
            let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
            let inward = if n.dot(hull.section(t[0].z).middle() - t[0]) < 0.0 { -n } else { n };
            self.design.spaces.push((Fitting::Canopy, Space::Wall { at: t[0], inward }));
        }
        // (from just behind the glass's tip)
        let tip = hull.ends().map(|e| e.0 + 0.01);
        let edge: Vec<Vec3> = tip.into_iter().chain(spread(-8.1, FRONT, 8)).map(|z| hull.section(z).under_glass(SHORT) - Vec3::Y * 0.03).collect();
        let out = Vec3::new(-1.0, 1.0, 1.0);
        self.from = Vec3::new(0.0, 100.0, FRONT);
        edge.windows(2).for_each(|p| self.panel(RUBBER, [p[0] * out, p[0], p[1], p[1] * out], 0.5));

        let sections = [-0.08, 0.0, 0.08].map(|by| hull.section(ARCH + by));
        let middle = sections[1].middle();
        let point = |angle: f32| {
            let out = sections.iter().flat_map(|s| [-6.0, -3.0, 0.0, 3.0, 6.0].map(|by| (s.at(angle + by) - middle).truncate().length())).fold(f32::MAX, f32::min);
            middle + (way(angle) * out).extend(0.0)
        };
        let arch: Vec<Vec3> = spread(0.0, 122.0, 14).map(point).collect();
        for p in arch.windows(2).filter(|p| p[0].y.min(p[1].y) >= FLOOR) {
            for side in [-1.0, 1.0] {
                let [a, b] = [p[0], p[1]].map(|p| Vec3::new(side * p.x * 0.95, if p.y > 3.0 { p.y - 0.08 } else { p.y }, p.z));
                self.bar(DARK, a, b, 0.14, 0.08);
            }
        }
    }

    /// The side door's opening: a yellow frame round it, the sill and a handle beside it; and on the `door`, just inside the frame, its own
    /// rim.
    fn doorway(&mut self, hull: &Hull, door: &mut Builder<Fitting>) {
        self.fitting = Fitting::Bay;
        // (the lining's edge down the front and the back of the opening, top to bottom: found from the bottom up, as at its top it is only
        // begun, and over the notch beside the roof the lining comes down as far again)
        let sides = [DOOR.0.z, DOOR.1.z].map(|z| {
            let s = hull.section(z);
            let up = spread(125.0, 20.0, 40).map(|a| s.lined(a) * Vec3::new(-1.0, 1.0, 1.0));
            let mut side: Vec<Vec3> = up.skip_while(|p| p.y < DOOR.0.y).take_while(|p| p.y <= DOOR.1.y).collect();
            side.reverse();
            side
        });
        // (every third point of one, and its last)
        let steps = |p: &[Vec3]| p.iter().step_by(3).chain(p.last()).copied().collect::<Vec<_>>();
        let by = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        for side in &sides {
            steps(side).windows(2).filter(|p| p[0] != p[1]).for_each(|p| self.bar(YELLOW, p[0] + by(0.03, 0.0), p[1] + by(0.03, 0.0), 0.09, 0.09));
        }
        let [front, back] = &sides;
        if let (Some(&a), Some(&b)) = (front.first(), back.first()) {
            self.bar(YELLOW, a + by(0.03, 0.0), b + by(0.03, 0.0), 0.09, 0.09);
        }
        let rims = [(front, 0.09), (back, -0.09)].map(|(side, z)| (side.iter().copied().filter(|p| p.x < -1.6).collect::<Vec<_>>(), z));
        for (rim, z) in &rims {
            steps(rim).windows(2).filter(|p| p[0] != p[1]).for_each(|p| door.bar(YELLOW, p[0] + by(-0.01, *z), p[1] + by(-0.01, *z), 0.07, 0.1));
        }
        for end in [|p: &Vec<Vec3>| p.first().copied(), |p: &Vec<Vec3>| p.last().copied()] {
            if let (Some(a), Some(b)) = (end(&rims[0].0), end(&rims[1].0)) {
                door.bar(YELLOW, a + by(-0.01, 0.05), b + by(-0.01, -0.05), 0.1, 0.07);
            }
        }
        // (the sill, over the floor's edge out to the hull)
        let edge = |z: f32| { let s = hull.section(z); [SHORT - s.skin(FLOOR), 0.1 - s.half_width(FLOOR)].map(|x| Vec3::new(x, FLOOR + 0.004, z)) };
        self.from = Vec3::new(0.0, 100.0, DOOR.0.z);
        let along: Vec<[Vec3; 2]> = spread(DOOR.0.z, DOOR.1.z, 6).map(edge).collect();
        along.windows(2).for_each(|p| self.panel(game(GRATE, GRATE_GAIN), [p[0][0], p[0][1], p[1][1], p[1][0]], 0.5));
        self.bar(YELLOW, Vec3::new(-1.62, 3.3, DOOR.1.z + 0.12), Vec3::new(-1.62, 3.85, DOOR.1.z + 0.12), 0.035, 0.035);
    }

    /// The dashboard: its body over a dark foot, under a rubber top and hood; two screens, three dials between them, and switches, keys and
    /// push buttons under them.
    fn dashboard(&mut self, hull: &Hull) {
        self.fitting = Fitting::Dashboard;
        let v = Vec3::new;
        // (the face leans: its place along the chopper at a height, `off` proud of the body)
        let face = |x: f32, y: f32, off: f32| v(x, y, FRONT + 0.12 - (y - 2.6) * 0.12 + off);
        let foot = (hull.section(FRONT).half_width(2.75) - 0.03).min(0.8);
        self.block(DARK, v(-foot, FLOOR, FRONT - 0.02), v(foot, 2.72, FRONT + 0.02));
        let middle = v(0.0, 2.95, -6.4);
        self.skin(game(STEEL, STEEL_GAIN), [face(-0.72, 2.66, 0.0), face(0.72, 2.66, 0.0), face(0.6, 3.2, 0.0), face(-0.6, 3.2, 0.0)], 0.9, middle);
        self.skin(DARK, [face(-0.72, 2.66, 0.0), face(0.72, 2.66, 0.0), v(0.72, 2.66, FRONT), v(-0.72, 2.66, FRONT)], 0.5, middle);
        self.skin(RUBBER, [face(-0.6, 3.2, 0.0), face(0.6, 3.2, 0.0), v(0.52, 3.24, -6.62), v(-0.52, 3.24, -6.62)], 0.5, middle);
        self.skin(DARK, [v(-0.6, 2.8, -6.5), v(0.6, 2.8, -6.5), v(0.52, 3.24, -6.62), v(-0.52, 3.24, -6.62)], 0.5, middle);
        for s in [-1.0, 1.0] {
            self.skin(DARK, [face(s * 0.72, 2.66, 0.0), face(s * 0.6, 3.2, 0.0), v(s * 0.52, 3.24, -6.62), v(s * 0.6, 2.8, -6.5)], 0.5, middle);
        }
        self.takes_up(v(0.0, 2.95, -6.4), [Vec3::X, Vec3::Y, Vec3::Z], v(0.72, 0.29, 0.21));
        self.block(RUBBER, face(-0.6, 3.19, 0.0).with_z(face(0.0, 3.2, -0.02).z), face(0.6, 3.25, 0.0).with_z(face(0.0, 3.2, 0.09).z));

        self.from = v(0.0, 3.3, -5.0);
        let on_face = |x0: f32, x1: f32, y0: f32, y1: f32, off: f32| [face(x0, y0, off), face(x1, y0, off), face(x1, y1, off), face(x0, y1, off)];
        for x in [-0.36, 0.36] {
            self.picture(game(FRAME, 1.6), on_face(x - 0.2, x + 0.2, 2.86, 3.14, 0.008));
            self.picture(ON_SCREEN, on_face(x - 0.155, x + 0.155, 2.9, 3.1, 0.014));
        }
        let up = v(0.0, 1.0, -0.12);
        for (y, r) in [(3.08, 0.075), (2.91, 0.075), (2.755, 0.055)] {
            self.design.shapes.disc(BLACK, face(0.0, y, 0.012), r + 0.01, 18, Vec3::X, up, self.from);
            if self.has(DIAL) {
                self.design.shapes.disc(DIAL, face(0.0, y, 0.018), r + 0.006, 18, Vec3::X, up, self.from);
            }
            let hand = face(0.0, y, 0.024);
            self.design.shapes.bar(RED, hand, hand + v(-r * 0.5, r * 0.4, 0.0), 0.009, 0.004);
        }
        self.picture(game(SWITCHES, 1.6), on_face(-0.62, -0.12, 2.69, 2.83, 0.008));
        self.picture(game(KEYS, 1.6), on_face(0.12, 0.44, 2.69, 2.83, 0.008));
        // (the button's picture is stored head down)
        let [bl, br, tr, tl] = on_face(0.48, 0.61, 2.69, 2.83, 0.008);
        self.picture(game(PUSH, 1.6), [tl, tr, br, bl]);
    }

    /// The gun sight: a slanted pane between two posts on the hood, with a ring and four ticks alight on it.
    fn sight(&mut self) {
        self.fitting = Fitting::Sight;
        let v = Vec3::new;
        for x in [-0.15, 0.15] {
            self.bar(DARK, v(x, 3.25, -6.28), v(x, 3.56, -6.4), 0.018, 0.018);
        }
        let pane = [v(-0.15, 3.29, -6.295), v(0.15, 3.29, -6.295), v(0.15, 3.56, -6.4), v(-0.15, 3.56, -6.4)];
        self.design.shapes.quad(Paint::plain(Look::Glass(1)), pane, self.from, 1.0);
        let (at, up) = (v(0.0, 3.425, -6.34), v(0.0, 0.93, -0.36));
        self.design.shapes.ring(SIGHT, at, 0.07, 20, 0.005, Vec3::X, up);
        for way in [Vec3::X, up, Vec3::NEG_X, -up] {
            self.design.shapes.bar(SIGHT, at + way * 0.035, at + way * 0.1, 0.005, 0.005);
        }
    }

    /// The two sticks, the flight stick at the right hand and the throttle at the left, each on its arm from the console on that side; and
    /// the pedals.
    fn controls(&mut self) {
        for s in [-1.0f32, 1.0] {
            let p = |x: f32, y: f32, z: f32| Vec3::new(s * x, y, z);
            self.fitting = Fitting::Sticks;
            self.bar(DARK, p(0.64, 2.9, -5.47), p(0.62, 3.04, -5.46), 0.06, 0.06);
            self.bar(METAL, p(0.63, 3.04, -5.46), p(0.36, 3.17, -5.33), 0.045, 0.045);
            let [foot, top] = [GRIP.0, GRIP.1].map(|g| g * Vec3::new(s, 1.0, 1.0));
            self.bar(BLACK, foot, top, GRIP_SIZE.x, GRIP_SIZE.y);
            self.block(if s > 0.0 { RED } else { YELLOW }, top - Vec3::new(0.018, 0.0, 0.025), top + Vec3::new(0.018, 0.018, 0.02));
            self.fitting = Fitting::Pedals;
            self.bar(METAL, p(0.2, FLOOR + 0.1, PEDALS - 0.02), p(0.2, FLOOR + 0.3, PEDALS - 0.1), 0.14, 0.02);
            self.bar(DARK, p(0.2, FLOOR + 0.2, PEDALS - 0.04), p(0.2, FLOOR + 0.04, PEDALS - 0.18), 0.02, 0.02);
        }
    }

    /// The side consoles, rising toward the back: switches, keys and a radio on the left one's top; a circuit board, the laptop and push
    /// buttons on the right one's.
    fn consoles(&mut self) {
        let (inner, outer, front, back) = (CONSOLES, 0.98, -5.95, -4.55);
        let top = |z: f32| 2.86 + 0.1 * (z - front);
        for s in [-1.0f32, 1.0] {
            self.fitting = if s < 0.0 { Fitting::LeftConsole } else { Fitting::RightConsole };
            let p = |x: f32, y: f32, z: f32| Vec3::new(s * x, y, z);
            let middle = p((inner + outer) / 2.0, 2.7, (front + back) / 2.0);
            let steel = game(STEEL, STEEL_GAIN);
            for (paint, x) in [(steel, inner), (DARK, outer)] {
                self.skin(paint, [p(x, FLOOR, front), p(x, FLOOR, back), p(x, top(back), back), p(x, top(front), front)], 0.8, middle);
            }
            for (paint, z) in [(DARK, front), (steel, back)] {
                self.skin(paint, [p(inner, FLOOR, z), p(outer, FLOOR, z), p(outer, top(z), z), p(inner, top(z), z)], 0.8, middle);
            }
            self.skin(DARK, [p(inner, top(front), front), p(inner, top(back), back), p(outer, top(back), back), p(outer, top(front), front)], 0.5, middle);
            // (what it takes up: two boxes under its top's slope)
            for (a, b) in [(front, -5.25), (-5.25, back)] {
                let (lo, hi) = (p(inner, FLOOR, a), p(outer, top(b), b));
                self.takes_up((lo + hi) / 2.0, [Vec3::X, Vec3::Y, Vec3::Z], (hi - lo).abs() / 2.0);
            }
        }
        // (a picture on a top, its own top toward the nose)
        self.from = Vec3::new(0.0, 100.0, front);
        let on_top = |s: f32, a: f32, b: f32| {
            let (l, r) = if s < 0.0 { (-0.94, -0.64) } else { (0.64, 0.94) };
            [Vec3::new(l, top(b) + 0.006, b), Vec3::new(r, top(b) + 0.006, b), Vec3::new(r, top(a) + 0.006, a), Vec3::new(l, top(a) + 0.006, a)]
        };
        self.picture(game(SWITCHES, 1.6), on_top(-1.0, -5.2, -4.65));
        self.picture(game(KEYS, 1.6), on_top(-1.0, -5.9, -5.6));
        self.picture(game(CIRCUIT, 1.6), on_top(1.0, -5.9, -5.55));
        let [bl, br, tr, tl] = on_top(1.0, -4.88, -4.62);
        self.picture(game(PUSH, 1.6), [tl, tr, br, bl]);
        self.fitting = Fitting::RightConsole;
        self.prop_part(DESK, Vec3::new(0.8, top(-5.2) + 0.006, -5.2), 152.0, 0.34, false, 0.0, |g, _| LAPTOP.contains(&g.material));
        self.fitting = Fitting::LeftConsole;
        self.prop(RADIO, Vec3::new(-0.8, 3.0, -4.62), -60.0, 0.9);
    }

    /// The bay: before each side a drum of ammunition with its feed over to the gun outside; boxes of ammunition and two rifles on the
    /// right wall; the generator, the locker and the gas cylinders at the back; the hatch in the floor, shut; and two lamps under the roof.
    fn bay(&mut self, hull: &Hull) {
        self.fitting = Fitting::Bay;
        let v = Vec3::new;
        for s in [-1.0f32, 1.0] {
            let p = |x: f32, y: f32, z: f32| v(s * x, FLOOR + y, z);
            self.prop(DRUM, p(1.55, 0.0, -3.45), 0.0, 1.0);
            self.bar(DARK, p(1.55, 0.98, -3.45), p(1.55, 1.14, -3.45), 0.3, 0.3);
            let belt = self.wall(game(BELT, BELT_GAIN));
            self.bar(belt, p(1.55, 1.08, -3.45), p(1.9, 0.95, -3.62), 0.2, 0.12);
            self.bar(belt, p(1.9, 0.95, -3.62), p(1.98, 0.1, -3.78), 0.2, 0.12);
            self.block(YELLOW, p(1.7, 0.0, -3.95), p(2.0, 0.2, -3.6));
        }
        for (z, turn) in [(-2.25, -7.0), (-2.72, 7.0)] {
            self.prop(AMMO_BOX, v(1.45, FLOOR, z), 90.0, 1.0);
            self.prop(AMMO_BOX, v(1.45, FLOOR + 0.19, z), 90.0 + turn, 1.0);
        }
        self.prop(AMMO_CASE, v(1.45, FLOOR + 0.38, -2.72), 93.0, 1.0);
        self.prop(MAGAZINE, v(1.45, FLOOR + 0.38, -2.25), 20.0, 1.0);
        for (rifle, y) in [(RIFLES[0], 3.62), (RIFLES[1], 3.3)] {
            self.prop_part(rifle, v(1.7, y, -2.45), 0.0, 1.0, true, 0.0, |_, _| true);
            for z in [-2.75, -2.15] {
                self.bar(METAL, v(1.7, y - 0.07, z), v(1.86, y - 0.07, z), 0.03, 0.03);
            }
        }
        self.prop(GENERATOR, v(-0.08, FLOOR, -1.72), 0.0, 0.56);
        self.prop(LOCKER, v(0.95, FLOOR, -1.6), 90.0, 0.5);
        self.prop(CYLINDER, v(-0.68, FLOOR, -1.4), 0.0, 0.8);
        self.prop(CYLINDER, v(-0.95, FLOOR, -1.42), 40.0, 0.8);
        let hatch = v(0.0, FLOOR, -2.95);
        self.design.shapes.ring(YELLOW, hatch + Vec3::Y * 0.02, 0.42, 20, 0.05, Vec3::X, Vec3::Z);
        if self.has(game(HATCH, 1.3)) {
            self.design.shapes.disc(game(HATCH, 1.3), hatch + Vec3::Y * 0.018, 0.41, 20, Vec3::X, Vec3::Z, Vec3::Y * 100.0);
        }
        self.bar(METAL, hatch + v(-0.13, 0.05, 0.0), hatch + v(0.13, 0.05, 0.0), 0.03, 0.03);
        for z in [-3.35, -2.2] {
            self.prop_part(LAMP, hull.section(z).at(0.0), 0.0, 0.55, false, 180.0, |_, _| true);
        }
    }

    /// What the pilot's seat takes up in the chopper, measured off the game's chair as it stands (`Cockpit::seat`): its two arms, whose tops
    /// are 0.706 up, 0.30 to 0.37 out; its cushion's top, which falls from 0.594 up at 0.28 before its foot to 0.507 behind it; its back's
    /// front (`BACK_AT`); and its foot.
    fn seat_room(&mut self) {
        self.fitting = Fitting::Seat;
        for side in [-1.0f32, 1.0] {
            self.takes_up(SEAT + Vec3::new(side * 0.335, 0.66, -0.06), [Vec3::X, Vec3::Y, Vec3::Z], Vec3::new(0.035, 0.046, 0.3));
        }
        self.takes_up(SEAT + Vec3::Y * 0.2, [Vec3::X, Vec3::Y, Vec3::Z], Vec3::new(0.1, 0.2, 0.1));
        let cushion = Space::Cushion { middle: SEAT + Vec3::new(0.0, 0.5505, -0.13), faces: Vec3::new(0.0, 0.960_4, 0.278_5), half: Vec2::new(0.25, 0.2) };
        let back = Space::Cushion { middle: BACK_AT, faces: BACK_FACES, half: Vec2::new(0.25, 0.35) };
        self.design.spaces.extend([(Fitting::Seat, cushion), (Fitting::SeatBack, back)]);
    }
}

/// The cockpit in `hull`, with the props and materials `props` has.
pub(super) fn build(props: &Props, hull: &Hull) -> Cockpit {
    let new = |fitting| Builder::new(props, fitting, Vec3::ZERO, PROP_GAIN);
    let (mut b, mut door, mut seat) = (new(Fitting::Floor), new(Fitting::Door), new(Fitting::Seat));
    let last = b.lining(hull, &mut door);
    b.back_wall(&last);
    b.canopy(hull);
    b.doorway(hull, &mut door);
    b.dashboard(hull);
    b.sight();
    b.controls();
    b.consoles();
    b.bay(hull);
    b.seat_room();
    // (the chair looks along its mesh's +x)
    seat.prop(CHAIR, Vec3::ZERO, 90.0, 1.0);
    Cockpit { inside: b.design, door: door.design.shapes, seat: seat.design.shapes }
}
