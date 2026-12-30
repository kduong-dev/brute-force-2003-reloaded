//! The engines of the ships with rooms, the Phoenix (#982, `crate::phoenix`) and the troop ship (#983, `crate::troop_ship`): what is seen of
//! them for what the ship is doing. All of it comes from one small state, `Flight` (how hard the engines work, how fast it goes, how high it
//! is), which is 0 for a parked ship: no flame, no glow, no dust. Where a ship's jets are, and how large, is the ship's own (`Jets`).
//! bf_play's play_ship_jets.rs draws it.
//!
//!  - **The lift jets** in a ship's underside carry it while it is slow: full in taking off, hovering and landing, less and less from 8 to
//!    24 m/s, where its wings do (`share`), and out half a second after it is down (`Blow::step`). Each comes out of a small nozzle
//!    of our own (`Nozzle::shape`).
//!  - **The main engines** at the tail glow while they run, burn a little while the ship hovers, and more the harder they push.
//!  - **The flames** are the game's own effect `engines` (h_1c335b92 in common's library), the blue jets of the big round Shrike nozzles
//!    (object h_ea5cee37) on m09_a, m09_b and m09_x, with factors on how large its cards are and how fast they go (`ale_fx::Factors`): there it
//!    is a jet 3 m wide.
//!  - **The glow** in the nozzles' mouths, and at the root of a lift flame, is ours, in the game's plain glow picture (`Card`): the flame's
//!    cards turn about their own way, and are gone for whoever looks along that.
//!  - **The dust** that the lift jets blow over the ground when that is near is ours too, in the game's smoke picture and the colour of its own
//!    dust (`Dust`). It harms nobody, nor do the flames.
//!
//! The numbers are the drafts' that the product owner chose for #982: Reloaded's own, but for what is said to be the game's. How strong the
//! glow, the main engines' light and the dust are is a fit by eye, so that in the game they look as they do in the drafts' pictures.
//!
//! The ship's frame: x to the right, y up, z to the tail (the nose at -z), in metres.

use std::f32::consts::{FRAC_PI_4, TAU};

use bevy::ecs::component::Component;
use bevy::math::{Vec2, Vec3, Vec3Swizzles};
use bevy::transform::components::Transform;

use crate::ale_fx::{xorshift, Factors};

/// The game's effect the flames are, by its name in common's effect library (h_1c335b92).
pub const FLAME: &str = "engines";
/// The picture of the glow (diffuse_big.tga): the plain round one of 127 of the game's effects.
pub const GLOW_PICTURE: u32 = 0x1500_CF27;
/// The picture of the dust (smokecard.tga), of the dust round the landed Shrike ship on m09_c (the effect `shrike-dust`, h_f3ab9848).
pub const DUST_PICTURE: u32 = 0xEA18_1967;
/// The colour of the glow (0-1 a channel, as the game's effects have theirs): the flame picture's own blue.
const HUE: Vec3 = Vec3::new(0.20, 0.55, 1.0);
/// The colour of the light that the jets throw on the ship and the ground.
pub const LIGHT: Vec3 = Vec3::new(0.42, 0.66, 1.0);

/// What a ship is doing, as its engines show it; a component of its entity. All of it 0 is a ship that is parked, its engines off. Nothing
/// flies the ships yet: what does (#975) is to write it each step, and until then bf_play's hook `BF_TEST_SHIP_STATE` sets it for pictures.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Flight {
    /// how hard its engines work: 0 off, up to IDLE they run and push nothing, HOVER while it hovers, CRUISE in steady flight, 1 all they have
    pub thrust: f32,
    /// how fast it goes (m/s)
    pub speed: f32,
    /// how high it is over where it would stand on the ground (m)
    pub height: f32,
}

/// The thrust (`Flight::thrust`) up to which its engines only run, as they do while it stands on its legs with somebody at the controls.
pub const IDLE: f32 = 0.01;
/// The thrust of a ship that hovers: its main engines burn a little.
pub const HOVER: f32 = 0.1;
/// The thrust of steady flight.
pub const CRUISE: f32 = 0.5;

/// The speeds (m/s) up to which the lift jets carry the whole ship and from which on its wings do. (The chopper's top speed is 29.)
const WINGS: (f32, f32) = (8.0, 24.0);
/// How long the lift jets take to come up to full, and how long until they are out again once the legs carry the ship (s).
const LIFT: (f32, f32) = (1.0, 0.5);
/// How long the main engines take from nothing to the flame of steady flight, and that to the full one (s).
const MAIN: f32 = 1.0;
/// How long a mouth goes on glowing when its flame is out (s), and how fast a cold one comes to glow.
const GLOW: (f32, f32) = (2.5, 0.5);

/// `t` from 0 to 1, eased at both ends.
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `from` moved toward `to` by `step` at most.
fn toward(from: f32, to: f32, step: f32) -> f32 {
    from + (to - from).clamp(-step, step)
}

/// How much of a ship its lift jets carry at a speed (m/s): all of it (1) up to the first of WINGS, none from the second on.
pub fn share(speed: f32) -> f32 {
    1.0 - smooth((speed - WINGS.0) / (WINGS.1 - WINGS.0))
}

/// How hard a ship's jets blow now: what `Flight` asks for, as far as they have come to it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Blow {
    /// the lift jets, 0 to 1
    pub lift: f32,
    /// the main engines: 1 in steady flight, 2 at full thrust
    pub main: f32,
    /// how brightly the mouths of the lift jets glow (0-1), and the main engines'
    pub lift_glow: f32,
    pub main_glow: f32,
}

impl Blow {
    /// `dt` seconds on, with the ship doing that.
    pub fn step(&mut self, flight: Flight, dt: f32) {
        self.step_with_lift(flight, share(flight.speed), dt);
    }

    /// A piloted ship supplies the fan demand directly. Keep the same spool and afterglow as staged flight.
    pub fn step_with_lift(&mut self, flight: Flight, demand: f32, dt: f32) {
        let pushes = flight.thrust > IDLE;
        let lift = if pushes { demand.clamp(0., 1.) } else { 0.0 };
        self.lift = toward(self.lift, lift, dt / if lift > self.lift { LIFT.0 } else { LIFT.1 });
        self.main = toward(self.main, if pushes { (flight.thrust / CRUISE).min(2.0) } else { 0.0 }, dt / MAIN);
        self.lift_glow = self.lift.max(toward(self.lift_glow, 0.0, dt / GLOW.0));
        // (running, they glow by 0.3; by 0.85 in steady flight and 1 at full thrust)
        let glow = if flight.thrust > 0.0 { 0.30 + 0.55 * self.main.min(1.0) + 0.15 * (self.main - 1.0).clamp(0.0, 1.0) } else { 0.0 };
        self.main_glow = toward(self.main_glow, glow, dt / if glow > self.main_glow { GLOW.1 } else { GLOW.0 });
    }
}

/// How little a flame may be (`Blow::lift`, `Blow::main`) for there to be none.
const NONE: f32 = 0.02;

/// A lift jet's nozzle, straight down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nozzle {
    /// the middle of its mouth
    pub at: Vec3,
    /// the mouth's radius
    pub radius: f32,
    /// how high its collar goes up into the hull (y)
    pub top: f32,
}

/// What a face of a nozzle is of, for the ship to say what it is drawn with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of {
    /// the collar out of the hull
    Collar,
    /// the lip round the mouth, and the three vanes across it
    Steel,
    /// the throat
    Dark,
}

/// How thick a nozzle's wall is, and how deep one looks into its throat (m).
const WALL: (f32, f32) = (0.10, 0.15);

impl Nozzle {
    /// How strong its flame is: the effect's factors where its jet blows by `q` (0-1), as wide to its mouth as the main engines' jets are to theirs.
    fn factors(&self, q: f32) -> Factors {
        /// How wide a card of the effect is at its widest (m), and how much wider than its mouth a flame's cards are.
        const CARD: (f32, f32) = (3.02, 1.45);
        /// The radius of the mouth whose flame is as long as the numbers here say, and as fast; a wider one's is longer.
        const RADIUS: f32 = 0.45;
        let size = self.radius / RADIUS;
        Factors { wide: CARD.1 * 2.0 * self.radius / CARD.0 * (0.85 + 0.35 * q), long: (0.46 + 0.62 * q) * size, fast: (0.18 + 0.46 * q) * size.sqrt(), strong: 1.25 * (1.6 * q).min(1.0) }
    }

    /// Its faces: an eight-sided collar out of the hull, a dark throat with a bottom, and three vanes across the mouth. Each is flat, and
    /// goes with the way it leans to.
    pub fn shape(&self) -> Vec<(Of, Vec<Vec3>, Vec3)> {
        /// Half as thick as this are the vanes, and from where to where over the mouth they are (m).
        const VANE: (f32, (f32, f32)) = (0.018, (0.012, 0.105));
        let (Vec3 { x, y, z }, r) = (self.at, self.radius);
        let ring = |radius: f32, high: f32| -> [Vec3; 8] { std::array::from_fn(|k| { let a = (k as f32 + 0.5) * FRAC_PI_4; Vec3::new(x + radius * a.cos(), high, z + radius * a.sin()) }) };
        let rings = [ring(r + WALL.0, self.top), ring(r + WALL.0, y + 0.06), ring(r + 0.05, y), ring(r, y), ring(r * 0.74, y + WALL.1)];
        let mut all = vec![];
        for (pair, of) in rings.windows(2).zip([Of::Collar, Of::Collar, Of::Steel, Of::Dark]) {
            for i in 0..8 {
                let next = (i + 1) % 8;
                let strip = vec![pair[0][i], pair[0][next], pair[1][next], pair[1][i]];
                let out = (strip.iter().sum::<Vec3>() / 4.0 - self.at).with_y(0.0);
                all.push((of, strip, if of == Of::Dark { -out } else { out } - Vec3::Y * 0.3));
            }
        }
        all.push((Of::Dark, rings[4].to_vec(), Vec3::NEG_Y));
        for k in [-0.5f32, 0.0, 0.5] {
            // (its two ends are in the throat's wall)
            let (long, (thick, (low, high)), z) = ((1.0 - k * k).sqrt() * r * 0.97, VANE, z + k * r);
            let side = |z: f32, a: f32, b: f32| vec![Vec3::new(x - long, y + a, z), Vec3::new(x + long, y + a, z), Vec3::new(x + long, y + b, z), Vec3::new(x - long, y + b, z)];
            all.extend([(Of::Steel, side(z - thick, low, high), Vec3::NEG_Z), (Of::Steel, side(z + thick, low, high), Vec3::Z)]);
            let flat = |y: f32| vec![Vec3::new(x - long, y, z - thick), Vec3::new(x + long, y, z - thick), Vec3::new(x + long, y, z + thick), Vec3::new(x - long, y, z + thick)];
            all.extend([(Of::Steel, flat(y + low), Vec3::NEG_Y), (Of::Steel, flat(y + high), Vec3::Y)]);
        }
        all
    }
}

/// A place in the mouth of a main engine that glows: a flat card across it, its colour at its brightest.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub at: Vec3,
    /// how wide and how high it is
    pub size: Vec2,
    /// how white it is, 0 the glow's own blue to 1 white, and how strong
    pub white: f32,
    pub strong: f32,
}

/// A ship's jets.
#[derive(Debug)]
pub struct Jets {
    /// the lift jets on its right side; those on the left are their mirror images
    pub lift: &'static [Nozzle],
    /// where the flames of its main engines begin; they go to the tail
    pub main: &'static [Vec3],
    /// the main flames' factors in steady flight, and at full thrust
    pub cruise: Factors,
    pub full: Factors,
    /// what glows in the main engines' mouths
    pub spots: &'static [Spot],
    /// where the main engines' light is, and how far it goes (m)
    pub lamps: &'static [(Vec3, f32)],
}

/// One flame of a ship's: where it begins and which way it goes.
#[derive(Clone, Copy, Debug)]
pub struct Flame {
    pub at: Vec3,
    pub way: Vec3,
    /// the lift jet's nozzle; None for a main engine's flame
    nozzle: Option<Nozzle>,
}

/// A light of a ship's jets: where it is, how far it goes (m), and its strength (0-1).
#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub at: Vec3,
    pub range: f32,
    pub strong: f32,
}

/// A flat card of glow: its middle, half of it one way and half of it the other, and its colour (0-1 a channel), which adds to what is
/// behind it.
#[derive(Clone, Copy, Debug)]
pub struct Card {
    pub at: Vec3,
    pub across: Vec3,
    pub up: Vec3,
    pub colour: Vec3,
}

impl Jets {
    /// The lift jets of both sides.
    pub fn nozzles(&self) -> impl Iterator<Item = Nozzle> + '_ {
        self.lift.iter().flat_map(|n| [1.0, -1.0].map(|side| Nozzle { at: n.at * Vec3::new(side, 1.0, 1.0), ..*n }))
    }

    /// Its flames: the lift jets' and then the main engines'.
    pub fn flames(&self) -> impl Iterator<Item = Flame> + '_ {
        /// How deep in its nozzle a lift flame begins, in radii of the mouth: at its foot the effect's picture is empty.
        const DEEP: f32 = 1.35;
        let lift = self.nozzles().map(|n| Flame { at: n.at + Vec3::Y * DEEP * n.radius, way: Vec3::NEG_Y, nozzle: Some(n) });
        lift.chain(self.main.iter().map(|&at| Flame { at, way: Vec3::Z, nozzle: None }))
    }

    /// The factors on the effect of one of its flames while the jets blow so; None while it is out.
    pub fn burns(&self, flame: &Flame, blow: Blow) -> Option<Factors> {
        match flame.nozzle {
            Some(n) => (blow.lift > NONE).then(|| n.factors(blow.lift)),
            None => (blow.main > NONE).then(|| self.main_factors(blow.main)),
        }
    }

    /// The main flames' factors at `q` (`Blow::main`): shorter, slower and paler under steady flight, and on to the full ones over it.
    fn main_factors(&self, q: f32) -> Factors {
        let (c, f) = (self.cruise, self.full);
        if q <= 1.0 {
            return Factors { wide: c.wide, long: c.long * (0.25 + 0.75 * q), fast: c.fast * (0.35 + 0.65 * q), strong: c.strong * (1.15 * q).min(1.0) };
        }
        let on = |a: f32, b: f32| a + (b - a) * (q - 1.0).min(1.0);
        Factors { wide: on(c.wide, f.wide), long: on(c.long, f.long), fast: on(c.fast, f.fast), strong: on(c.strong, f.strong) }
    }

    /// What glows while the jets blow so, for an eye at `eye` (in the ship's frame): in each lift nozzle's mouth two cards across it, and at the
    /// root of its flame two more along it, turned to the eye; in the main engines' mouths their own (`Spot`).
    pub fn glow(&self, blow: Blow, eye: Vec3) -> Vec<Card> {
        let mut all = vec![];
        let tint = |white: f32| HUE * (1.0 - white) + Vec3::splat(white);
        for n in self.nozzles().filter(|_| blow.lift_glow > 0.01) {
            for (size, under, white, strong) in [(2.9, 0.02, 0.0, 0.45), (1.5, 0.028, 0.5, 0.5)] {
                let half = size * n.radius / 2.0;
                all.push(Card { at: n.at - Vec3::Y * under, across: Vec3::X * half, up: Vec3::Z * half, colour: tint(white) * strong * blow.lift_glow });
            }
            if blow.lift <= NONE {
                continue;
            }
            // (as strong as the flame is fast, and full from 0.6 of the effect's own speed on)
            let strength = (n.factors(blow.lift).fast / 0.6).min(1.0);
            let across = (n.at - eye).cross(Vec3::Y).normalize_or(Vec3::X);
            for (at, size, white, strong) in [(0.55, Vec2::new(2.5, 3.6), 0.2, 0.25), (0.35, Vec2::new(1.5, 2.4), 0.6, 0.25)] {
                let (at, half) = (n.at - Vec3::Y * at * n.radius, size * n.radius / 2.0);
                let seen = seen(across.cross(Vec3::Y), eye - at);
                all.push(Card { at, across: across * half.x, up: Vec3::NEG_Y * half.y, colour: tint(white) * strong * strength * seen });
            }
        }
        for s in self.spots.iter().filter(|_| blow.main_glow > 0.01) {
            all.push(Card { at: s.at, across: Vec3::X * s.size.x / 2.0, up: Vec3::Y * s.size.y / 2.0, colour: tint(s.white) * s.strong * blow.main_glow });
        }
        all.retain(|c| c.colour.max_element() > 0.004);
        all
    }

    /// The lights of its jets while they blow so, always as many: one under each lift nozzle, and those of the main engines.
    pub fn lights(&self, blow: Blow) -> impl Iterator<Item = Light> + '_ {
        let lift = self.nozzles().map(move |n| {
            let strong = if blow.lift > NONE { (n.factors(blow.lift).fast / 0.64).min(1.0) } else { 0.03 * blow.lift_glow };
            Light { at: n.at - Vec3::Y * 1.1, range: 4.2 * (n.radius / 0.45).sqrt(), strong }
        });
        lift.chain(self.lamps.iter().map(move |&(at, range)| Light { at, range, strong: 0.16 * blow.main_glow + 0.72 * blow.main.min(2.0) }))
    }

    /// The middle of its lift jets, from which the dust is blown away.
    fn middle(&self) -> Vec3 {
        Vec3::Z * self.lift.iter().map(|n| n.at.z).sum::<f32>() / self.lift.len().max(1) as f32
    }
}

/// How much of a card that faces `n` is to be seen by whoever is that way from it (`to_eye`): the game's own fade of a card seen from its edge
/// (`ale_fx::ANGLE_FADE_GONE`), as its flames have it.
fn seen(n: Vec3, to_eye: Vec3) -> f32 {
    crate::ale_fx::angle_fade(n.normalize_or_zero().dot(to_eye.normalize_or_zero()))
}

/// How high over its place on the ground a ship may be for its jets to raise all the dust they can, and from where on none (m).
const NEAR: (f32, f32) = (2.0, 13.0);

/// How near the ground is for the dust, 0 to 1, with a ship so high over its place on it (m).
fn near(height: f32) -> f32 {
    1.0 - smooth((height - NEAR.0) / (NEAR.1 - NEAR.0))
}

/// One puff of dust, from where its jet meets the ground: it slides away over that, slower and slower, grows, rises a little and fades.
#[derive(Clone, Copy, Debug)]
struct Puff {
    age: f32,
    life: f32,
    /// where it was raised, on the ground, and which way (x, z) and how fast (m/s) it goes from there
    from: Vec3,
    way: Vec2,
    speed: f32,
    /// how it lies in the picture (rad), and how fast it turns (rad/s)
    turn: f32,
    spin: f32,
    /// how fast it rises (m/s)
    rise: f32,
    /// how strongly the jet blew that raised it (0-1)
    strong: f32,
    /// how high the ground is under it now
    ground: f32,
}

/// A puff as it is drawn: a card turned to the camera.
#[derive(Clone, Copy, Debug)]
pub struct Drawn {
    pub at: Vec3,
    /// how large it is across (m), and how it lies (rad)
    pub size: f32,
    pub turn: f32,
    /// its colour and how thick it is (0-1 a channel, as the game's effects have theirs)
    pub colour: Vec3,
    pub alpha: f32,
}

/// How fast a puff loses its speed (1/s).
const DRAG: f32 = 1.05;

impl Puff {
    /// How far it has come over the ground (m).
    fn gone(&self) -> f32 {
        self.speed / DRAG * (1.0 - (-DRAG * self.age).exp())
    }

    /// Where it is over the ground (x, z).
    fn over(&self) -> Vec2 {
        self.from.xz() + self.way * self.gone()
    }

    /// How it is drawn now.
    fn drawn(&self) -> Drawn {
        /// How large it is as it is raised and at the end (m). The Shrike dust's cards are 5.9 m.
        const SIZE: (f32, f32) = (3.0, 7.6);
        /// The colour of the ground's dust: that of `mtrail-dust` (h_122df5a4), which has the same picture.
        const DUST: Vec3 = Vec3::new(0.552, 0.494, 0.427);
        /// How bright it is, and how thick at its thickest.
        const LOOK: (f32, f32) = (1.23, 0.24);
        let u = self.age / self.life;
        let size = SIZE.0 + (SIZE.1 - SIZE.0) * (1.0 - (1.0 - u) * (1.0 - u));
        // (blue from the jets while it is near its own)
        let blue = 0.6 * self.strong * (-self.gone() / 2.2).exp();
        Drawn {
            at: self.over().extend(self.ground + 0.2 * size + 0.15 + self.age * self.rise).xzy(),
            size,
            turn: self.turn + self.spin * self.age,
            colour: DUST * LOOK.0 * (1.0 - 0.25 * blue) + HUE * 0.55 * blue,
            alpha: LOOK.1 * self.strong.powf(0.7) * (u / 0.10).min(1.0) * (1.0 - smooth((u - 0.35) / 0.65)),
        }
    }
}

/// The dust that a ship's lift jets raise, in the world.
#[derive(Clone, Debug)]
pub struct Dust {
    puffs: Vec<Puff>,
    /// how much of the next round of puffs is due
    due: f32,
    rng: u32,
}

impl Dust {
    /// None yet.
    pub fn new(seed: u32) -> Dust {
        Dust { puffs: vec![], due: 0.0, rng: seed | 1 }
    }

    /// Whether there is none.
    pub fn is_empty(&self) -> bool {
        self.puffs.is_empty()
    }

    /// `dt` seconds on: the puffs there are go on, and under each of the lift jets of the ship at `ship`, which is so high over its place on the
    /// ground (m) and blows by `lift` (0-1), new ones are raised. `ground` is the height of the ground at a place (x, z) under a height, where there
    /// is some.
    pub fn step(&mut self, jets: &Jets, ship: &Transform, height: f32, lift: f32, dt: f32, ground: impl Fn(Vec2, f32) -> Option<f32>) {
        /// How many puffs a jet raises a second, at its strongest.
        const RATE: f32 = 15.0;
        /// How long a puff lives (s), how fast it starts (m/s), and how fast it rises (m/s), each from the least to the most.
        const LIFE: (f32, f32) = (2.4, 3.9);
        const SPEED: (f32, f32) = (7.0, 15.0);
        const RISE: (f32, f32) = (0.25, 0.8);
        /// How far to each side of straight away from the ship's middle it goes (rad).
        const SPREAD: f32 = 1.35;
        /// How high over the ground where it was a puff looks for the ground where it goes (m): it goes up slopes and over low steps.
        const STEP: f32 = 2.0;
        self.puffs.retain_mut(|p| {
            p.age += dt;
            if let Some(under) = ground(p.over(), p.ground + STEP) {
                // (over an edge it sinks, and doesn't fall)
                p.ground += (under - p.ground) * (4.0 * dt).min(1.0);
            }
            p.age < p.life
        });
        let strong = lift * near(height);
        if strong <= NONE {
            self.due = 0.0;
            return;
        }
        self.due += RATE * dt;
        let (rounds, middle) = (self.due as usize, ship.transform_point(jets.middle()));
        self.due = self.due.fract();
        for n in (0..rounds).flat_map(|_| jets.nozzles()) {
            let rng = &mut self.rng;
            let mut of = |(least, most): (f32, f32)| least + (most - least) * xorshift(rng);
            // (the weaker the jet, the fewer)
            if of((0.0, 1.0)) > 0.35 + 0.65 * strong {
                continue;
            }
            let mouth = ship.transform_point(n.at);
            let Some(under) = ground(mouth.xz(), mouth.y) else { continue };
            let out = mouth.xz() - middle.xz();
            let way = Vec2::from_angle(out.y.atan2(out.x) + of((-SPREAD, SPREAD)));
            let puff = Puff {
                age: of((0.0, 1.0 / RATE)), life: of(LIFE), from: (mouth.xz() + way * (n.radius + 0.4)).extend(under).xzy(), way, speed: of(SPEED) * (0.45 + 0.55 * strong) * (n.radius / 0.5).sqrt(),
                turn: of((0.0, TAU)), spin: of((-0.55, 0.55)), rise: of(RISE), strong, ground: under,
            };
            self.puffs.push(puff);
        }
    }

    /// Its puffs as they are drawn.
    pub fn drawn(&self) -> impl Iterator<Item = Drawn> + '_ {
        self.puffs.iter().map(Puff::drawn)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ship with one lift jet a side and one engine, of this test's own.
    const SHIP: Jets = Jets {
        lift: &[Nozzle { at: Vec3::new(4.0, 2.0, 1.0), radius: 0.45, top: 2.5 }],
        main: &[Vec3::new(0.0, 4.0, 10.0)],
        cruise: Factors { wide: 0.5, long: 1.0, fast: 1.0, strong: 1.0 },
        full: Factors { wide: 0.6, long: 1.5, fast: 2.0, strong: 1.25 },
        spots: &[Spot { at: Vec3::new(0.0, 4.0, 10.0), size: Vec2::ONE, white: 0.0, strong: 0.6 }],
        lamps: &[(Vec3::new(0.0, 4.0, 11.0), 5.0)],
    };

    /// `blow` after `seconds` of `flight`, a step at a time.
    fn after(mut blow: Blow, flight: Flight, seconds: f32) -> Blow {
        for _ in 0..(seconds * 60.0).round() as usize {
            blow.step(flight, 1.0 / 60.0);
        }
        blow
    }

    /// How many of its flames burn, how many cards of glow there are, and how strong its lights are together.
    fn shown(blow: Blow) -> (usize, usize, f32) {
        let burning = SHIP.flames().filter(|f| SHIP.burns(f, blow).is_some()).count();
        (burning, SHIP.glow(blow, Vec3::new(0.0, 0.0, 30.0)).len(), SHIP.lights(blow).map(|l| l.strong).sum())
    }

    /// Independent pilot demand dims the lift flame at low speed and restores it
    /// even above the staged wing speed. The mouth keeps glowing after the flame fades.
    #[test]
    fn pilot_fan_spool() {
        let mut blow = Blow::default();
        let mut flight = Flight { thrust: HOVER, ..Flight::default() };
        for _ in 0..60 { blow.step_with_lift(flight, 0.55, 1. / 60.); }
        assert_eq!(blow.lift, 0.55);
        let hover = shown(blow);
        blow.step_with_lift(flight, 0.018, 0.1);
        assert!(blow.lift > 0.018 && blow.lift < 0.55);
        for _ in 0..30 { blow.step_with_lift(flight, 0.018, 1. / 60.); }
        assert!(shown(blow).0 < hover.0 && blow.lift_glow > blow.lift);
        flight.speed = 30.;
        for _ in 0..65 { blow.step_with_lift(flight, 1., 1. / 60.); }
        assert_eq!(blow.lift, 1.);
    }

    /// A parked ship shows nothing at all, however long it stands; with its engines running their mouths glow, and nothing burns.
    #[test]
    fn a_parked_ship_shows_nothing() {
        let parked = after(Blow::default(), Flight::default(), 10.0);
        assert_eq!(parked, Blow::default());
        assert_eq!(shown(parked), (0, 0, 0.0));
        let runs = after(Blow::default(), Flight { thrust: IDLE, ..Flight::default() }, 5.0);
        let (burning, glowing, light) = shown(runs);
        assert_eq!((burning, glowing), (0, 1));
        assert!(light > 0.0 && light < 0.1, "a light of {light}");
    }

    /// The lift jets burn in full while the ship is slow, half at 16 m/s and not at all from 24 m/s on, and come back as it slows down; the main
    /// engines burn a little while it hovers.
    #[test]
    fn the_wings_take_over_from_the_lift_jets() {
        assert_eq!([0.0, 8.0, 16.0, 24.0, 90.0].map(share), [1.0, 1.0, 0.5, 0.0, 0.0]);
        let hover = after(Blow::default(), Flight { thrust: HOVER, speed: 0.0, height: 6.0 }, 3.0);
        assert_eq!((hover.lift, hover.main), (1.0, 0.2));
        assert_eq!(shown(hover).0, 3);
        let cruise = after(hover, Flight { thrust: CRUISE, speed: 30.0, height: 60.0 }, 3.0);
        assert_eq!((cruise.lift, cruise.main, cruise.main_glow), (0.0, 1.0, 0.85));
        assert_eq!(shown(cruise).0, 1);
        assert_eq!(after(cruise, Flight { thrust: HOVER, speed: 4.0, height: 20.0 }, 3.0), hover);
    }

    /// Half a second after it is down the lift jets are out, and their mouths glow a while longer; when its engines die, everything goes out.
    #[test]
    fn the_jets_go_out_when_it_is_down() {
        let hover = after(Blow::default(), Flight { thrust: HOVER, speed: 0.0, height: 0.3 }, 3.0);
        let down = after(hover, Flight { thrust: IDLE, ..Flight::default() }, 0.55);
        assert_eq!(down.lift, 0.0);
        assert!((0.7..0.9).contains(&down.lift_glow), "a glow of {}", down.lift_glow);
        assert_eq!(after(down, Flight { thrust: IDLE, ..Flight::default() }, 2.5).lift_glow, 0.0);
        assert_eq!(after(hover, Flight { thrust: 0.0, speed: 12.0, height: 40.0 }, 3.0), Blow::default());
    }

    /// The harder it pushes the longer, faster and brighter a flame is, without a jump between hovering, cruising and full thrust.
    #[test]
    fn a_flame_grows_with_the_thrust() {
        let main = SHIP.flames().last().expect("the engine's");
        let lift = SHIP.flames().next().expect("a lift jet's");
        for (flame, most, of) in [(main, 2.0, (|q| Blow { main: q, ..Blow::default() }) as fn(f32) -> Blow), (lift, 1.0, |q| Blow { lift: q, ..Blow::default() })] {
            let all: Vec<Factors> = (3..=100).filter_map(|k| SHIP.burns(&flame, of(k as f32 / 100.0 * most))).collect();
            assert_eq!(all.len(), 98);
            for pair in all.windows(2) {
                let [a, b] = [pair[0], pair[1]].map(|f| [f.wide, f.long, f.fast, f.strong]);
                assert!((0..4).all(|i| (0.0..0.06).contains(&(b[i] - a[i]))), "from {a:?} to {b:?}");
            }
        }
    }

    /// The dust is raised where the ground is near and no higher up, on both sides, and nowhere without ground; it stays over that, goes away
    /// from the ship and is gone 4 s after the jets are out.
    #[test]
    fn the_dust_is_near_the_ground() {
        // (a step 1 m high all along the left side)
        let ground = |at: Vec2, under: f32| Some(if at.x < -9.0 { 1.0 } else { 0.0 }).filter(|g| *g <= under);
        let raised = |height: f32| {
            let mut dust = Dust::new(7);
            let at = Transform::from_xyz(0.0, height, 0.0);
            (0..240).for_each(|_| dust.step(&SHIP, &at, height, 1.0, 1.0 / 60.0, ground));
            dust
        };
        assert!(raised(NEAR.1).is_empty());
        let (low, high) = (raised(1.0), raised(8.0));
        assert!((80..130).contains(&low.puffs.len()), "{} puffs", low.puffs.len());
        assert!(!high.is_empty() && high.puffs.len() < low.puffs.len(), "{} puffs from up there", high.puffs.len());
        let sides = low.puffs.iter().filter(|p| p.from.x > 0.0).count();
        assert!(sides.abs_diff(low.puffs.len() / 2) < 20, "{sides} of {} on the right", low.puffs.len());
        for (p, d) in low.puffs.iter().zip(low.drawn()) {
            assert!(p.from.y == 0.0 && d.at.y > p.ground && (-0.01..=1.01).contains(&p.ground) && d.size > 2.9 && (0.0..=0.24).contains(&d.alpha), "{p:?}");
            assert!(d.at.x.abs() > 3.0 || p.gone() > 3.0, "{p:?} is under the ship");
        }
        // (where there is no ground to raise it from, as over water, there is none, and what drifts out there stays as high as it was)
        let mut lake = Dust::new(7);
        (0..240).for_each(|_| lake.step(&SHIP, &Transform::IDENTITY, 1.0, 1.0, 1.0 / 60.0, |_, _| None));
        assert!(lake.is_empty());
        let (mut left, was) = (low.clone(), low);
        left.step(&SHIP, &Transform::IDENTITY, 1.0, 0.0, 1.0 / 60.0, |_, _| None);
        assert!(!left.is_empty() && left.puffs.iter().all(|p| was.puffs.iter().any(|w| (w.from, w.ground) == (p.from, p.ground))));
        (0..240).for_each(|_| left.step(&SHIP, &Transform::IDENTITY, 1.0, 0.0, 1.0 / 60.0, ground));
        assert!(left.is_empty());
    }

    /// A nozzle is closed: whoever looks up into it from anywhere under it, or at its collar, sees one of its faces, and none from behind.
    #[test]
    fn a_nozzle_is_closed() {
        let n = SHIP.lift[0];
        let shape = n.shape();
        assert_eq!(shape.iter().map(|(_, corners, _)| corners.len() - 2).sum::<usize>(), 94);
        for (of, corners, toward) in &shape {
            let normal = crate::ship_rooms::clip::area(corners).normalize_or_zero();
            assert!(corners.iter().all(|c| (*c - corners[0]).dot(normal).abs() < 1e-3), "{of:?} isn't flat: {corners:?}");
            assert!(normal.dot(*toward).abs() > 0.1, "{of:?}: it leans to {toward}, and faces {normal}");
        }
        assert!(shape.iter().flat_map(|(_, corners, _)| corners).all(|c| c.y >= n.at.y - 1e-4 && c.y <= n.top + 1e-4), "nothing of it is under its mouth");
    }
}
