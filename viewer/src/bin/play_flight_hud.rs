//! The pilot's HUD (#1036, under the vehicles epic #552): how fast he flies, how high over the ground, where to, how his craft stands to the
//! horizon and what is left of its hull, while the player is at a chopper's sticks. There are two of them, one for each view, and P changes them
//! with it. At the controls of a large ship, the Atlas (#983) or the Phoenix (#982), he has the one from the cockpit on her windscreen, and from
//! behind her none.
//!
//! **Reloaded's own**: the game has no flight and no HUD for one. What each shows and where is the product owner's choice of two drafts
//! (2026-12-26, "1A" and "2A"), and that they look like the game's own HUD is his wish too:
//!  - **From the cockpit** (the first-person view, #1002): light on the canopy's glass, in the green of the cockpit's sight: a scale of the speed
//!    at the left and one of the height over the ground at the right, the heading along the top, horizon lines that lie on the world's horizon
//!    (`ladder`), and at the foot the hull and the hover assist. The game has no such thing; its figures are in the game's font, and its frames
//!    have the cut corners, the stepped ends and the fine line inside the edge that the game's frames have.
//!  - **From behind** (the third person's): the game's bar frame (`hud::TUTORIAL_BAR`) bent round the craft as two arcs, the speed's and the
//!    height's, filled as its stamina bar is, each with its number on a plate of the weapon panel's glass, orange as that panel's count is; the
//!    heading in the same frame along the top; and the hull in it in the top left corner, filled as the health bar is, with the craft's name.
//!
//! play_hud_shapes.rs draws both, so that they are sharp at any size of the picture.
//!
//! **On the glass** means that it is fixed to the craft and far ahead, as a real one's is focused: the picture of a plane before the craft's nose
//! (`on_glass`), which goes off to the side as the pilot looks round. A line at the horizon is then on the world's horizon however the craft
//! leans, and whatever share of that the view takes (play_vehicle_eyes.rs `Calm`). And it is no wider than the glass: it ends at the bars round the
//! canopy's front pane (`front_pane`), which come between as he looks round.
//!
//! **On a large ship's windscreen** (`on_a_windscreen`) it is the same light with the same readings, closer together: whatever her pilot's height, the
//! Atlas's shows him 20 degrees from its sill to its top and the Phoenix's 30, and on the canopy the HUD takes up 39 (`Glass`). The heading is along the
//! foot there, and the horizon lines go to the top: both show 11 degrees over straight ahead, and with the heading up there the horizon would be gone as
//! soon as her nose dips. The hover assist's words are over the height's scale, and the hull is left out, as the ships have no hit points yet.
//! **Reloaded's own**, and the product owner's to change.
//!
//! **Every number is the flight's** (play_chopper.rs `Fleet::reading`): its speed across the ground, its lowest foot's height over the ground
//! under it, its heading (north is the world's -z, **our own choice**: the game has no compass), its turn. The hull goes by the rules of the
//! hummer's bar (play_vehicle_hud.rs `RideHud::hull`), a hundred when whole, with the flash at a hit and the red blink when low that the game's
//! health bar has. The hover assist is the flight's own habit of stopping and staying where it is with the sticks let go, said while it does.
//!
//! **What the drafts have and this hasn't**, as nothing is behind it yet: a circle where the guns point, their heat and where to aim at what
//! moves (#820, no guns), brackets round a target (nobody aboard has a target: play_reticle.rs), and warnings of a missile that is after him.
//!
//! **It comes and goes with the ride's HUD** (play_vehicle_hud.rs), whose root its nodes hang under: it fades in with it over a second, is hidden
//! where that is (the Squad Command menu, the map editor, the OPTIONS over the paused game), isn't made with the HUD off, and goes as the ride
//! ends or the pilot dies. (A large ship has no ride's HUD: there it has a root of its own, by the same rules.)
//! The letterbox's fade doesn't reach a node like these, so they take it themselves. While it is up the body's weapon panel is out of the picture
//! (play_hud_fade.rs `HudFade::aside`), as its gun is put away. Its bars stay, as a pilot can be hit in his seat: a large ship's are over all that is on her
//! windscreen, and a chopper's go down under the craft's hull and its heading, which have their corner (`BARS_DOWN`). In the cockpit the radar is out of the
//! picture too, as in the draft. The Squad Command menu has it all back.
//!
//! Test hook: BF_VEHICLE_LOG prints what it shows twice a second.

use super::fonts::{Across, FontImages, BODY16};
use super::hud_fade::{self, Aside, HudFade};
use super::hud_shapes::{settled, Drawing, Letters, Making, Paint, Pen, Piece, Plane, Tint, NO_SIDE, SIDES};
use super::ship_kit::Model;
use super::vehicle_hud::{Hull, VehicleHudRoot};
use super::vehicles::{Craft, VehicleControl};
use super::*;

/// How far ahead of the eyes the plane of the glass is, in units of the 480-line screen: as far as the picture's own is with the view's field
/// (`FOV_Y`), so that a unit on the glass is one of the picture's to him who looks ahead.
fn ahead() -> f32 {
    240.0 / (FOV_Y * 0.5).tan()
}

/// Light on the glass, and the HUD's own text and its fine lines.
const GLOW: Pen = Pen::light(Tint::Green);
const NUMBER: Pen = Pen::text(Tint::Orange);
const WORDS: Pen = Pen::text(Tint::Pale);

/// Where the pieces on the glass are, as a craft's windscreen has room for them (units of the 480-line screen from straight ahead, y down). All the rest of
/// their measures is the same on each.
#[derive(Clone, Copy, Debug)]
struct Glass {
    /// the heading's line
    course: f32,
    /// the middle of the two scales
    scales: f32,
    /// where the hover assist's words end, and how high their line is, which has the hull at its left for a craft that has one
    foot: (f32, f32),
    /// the part that the horizon lines are on, between the scales and clear of the heading
    ladder: Rect,
}

/// The chopper's canopy: **our own**, the draft's places. A craft at its top speed has its nose 15 degrees down, and the horizon 122 units up.
const CANOPY: Glass = Glass { course: -186.8, scales: 0.0, foot: (FOOT_HALF, 118.0), ladder: Rect { min: Vec2::new(-147.0, -170.0), max: Vec2::new(147.0, 104.0) } };
/// The Phoenix's windscreen: what its pilots see out through, whatever their height, goes from 88 units over straight ahead to 157 under it. The scales are
/// level with their eyes, as on the canopy.
const PHOENIX: Glass = windscreen(0.0, 86.0);
/// The Atlas's: from 92 over to 68 under, so that the scales are a little higher.
const ATLAS: Glass = windscreen(-17.0, 90.0);

/// A large ship's windscreen with the middle of the scales `down` units under straight ahead and the horizon lines up to `top` over it: **our own**, a fit to
/// the two there are (`the_windscreens_have_room`). The heading is at its foot, the horizon lines go to its top, and the hover assist's words are over the
/// height's scale: see the module notes.
const fn windscreen(down: f32, top: f32) -> Glass {
    let ladder = Rect { min: Vec2::new(-147.0, -top), max: Vec2::new(147.0, down + 51.0) };
    Glass { course: down + 75.0, scales: down, foot: (SCALE_AT + 50.0, down - 66.5), ladder }
}

/// The scales on the glass: how far from the middle their lines are, how far up and down they go, how far out their long and their short marks
/// go, and their figures' height. **Our own**, the draft's places: inside the front pane at every shape of the picture.
const SCALE_AT: f32 = 160.0;
const SCALE_HALF: f32 = 57.0;
const MARKS: (f32, f32) = (6.2, 3.4);
const SCALE_CAP: f32 = 7.4;
/// The box of a scale's reading: how far off the line it is, its half width and height, how much of its two corners is cut off, and the height of
/// its figures.
const BOX_OFF: f32 = 3.2;
const BOX_HALF: Vec2 = Vec2::new(18.0, 9.4);
const BOX_CUT: f32 = 3.6;
const BOX_CAP: f32 = 11.6;

/// A scale on the glass.
struct Scale {
    /// -1 at the left, 1 at the right
    side: f32,
    /// units to one of what it measures, how many of those to a mark, and to a mark with its number
    per: f32,
    mark: i32,
    number: i32,
    unit: &'static str,
}

/// The speed's: 43 km/h up and down.
const SPEED: Scale = Scale { side: -1.0, per: 1.333, mark: 10, number: 20, unit: "km/h" };
/// The height's: 21 m up and down.
const HEIGHT: Scale = Scale { side: 1.0, per: 2.667, mark: 5, number: 10, unit: "m up" };

/// The heading along the glass (`Glass::course`): how far to either side of its middle it goes and units to a degree (60 degrees to either side, twice the
/// view's own breadth, so that a turn brings the next name in before the craft is there); from its line, how far up its numbers' foot is; and its box's
/// half width and height.
const COURSE_HALF: f32 = 113.0;
const COURSE_PER: f32 = 1.889;
const COURSE_LETTERS: f32 = 8.0;
const COURSE_BOX: Vec2 = Vec2::new(17.5, 8.6);

/// The horizon lines: the horizon's own from this far to this far to either side of the middle, the others', and how far the marks at their ends
/// go toward it.
const HORIZON: (f32, f32) = (53.0, 140.0);
const RUNGS: (f32, f32) = (63.0, 101.0);
const TURNED_IN: f32 = 5.2;
/// A line every so many degrees, up to this many.
const RUNG_EVERY: i32 = 5;
const RUNG_LAST: i32 = 40;
/// How far from the middle of the glass a line but the horizon's own is whole, and over how much more it goes: so there are three or four of them.
const RUNGS_NEAR: (f32, f32) = (62.0, 26.0);
/// Over how much of the part of the glass the lines are on (`Glass::ladder`) they end.
const LADDER_ENDS: f32 = 13.0;
/// The dashes of a line under the horizon, and the gap between them, as a real one's are, to tell the ground from the sky by.
const DASHES: (f32, f32) = (5.4, 3.2);

/// The hull's line on the glass (`Glass::foot`): how far to either side it goes; its bar's half length and half height, and how high its letters are; and
/// what it says while the craft keeps itself where it is.
const FOOT_HALF: f32 = 113.0;
const HULL_HALF: Vec2 = Vec2::new(29.0, 3.9);
const FOOT_CAP: f32 = 7.6;
const HOVERS: &str = "HOVER ASSIST";

/// The arcs round the craft: their middle, how far out they are, how far round they go, how wide their frame is to either side and its channel. The
/// draft has them 137 out round (0, 27) and 70 degrees long; so they were over the tips of a parked chopper's wings, which are 113 to 127 out from 82
/// to 118 under the picture's middle there (sdm_e10, the chase view), and these end short of them. The frame is as broad as shows its edge's lines, its
/// glass and its channel, as the game's bar does (`hud::TUTORIAL_BAR`), and the channel as the fill of the game's stamina bar, 5 units and a bit.
const ARCS_AT: Vec2 = Vec2::new(0.0, 13.0);
const ARCS_OUT: f32 = 147.0;
const ARCS_ROUND: f32 = 61.0 * std::f32::consts::PI / 180.0;
const ARCS_HALF: f32 = 8.0;
const ARCS_OPEN: f32 = 2.7;
/// The height (m) that fills its arc, as the chopper's top speed does the other. **Our own**: a chopper gets to 60 m over the ground, and to 90 to 95 over the
/// pads of the jungle (play_chopper.rs `CEILING`, `LEFT_OUT`).
const HIGHEST: f32 = 100.0;
/// The plates of the arcs' numbers: how far out of the arc they begin, how wide they are, how far they go up and down from the arcs' middle, how much
/// of their outer lower corner is cut off, how far in their figures begin; the figures' height and their unit's.
const PLATE_OFF: f32 = 13.0;
const PLATE_WIDE: f32 = 46.0;
const PLATE_UP: (f32, f32) = (15.0, 13.0);
const PLATE_CUT: f32 = 5.0;
const PLATE_IN: f32 = 5.0;
const PLATE_CAP: f32 = 14.5;
const UNIT_CAP: f32 = 6.6;

/// The heading's frame along the top of the picture: its middle and its half height, how far to either side it goes (clear of the hull in the corner
/// and of the weapon panel's place), its end pieces, the cut corner, its rim's breadth, and units to a degree.
const STRIP_AT: f32 = -197.5;
const STRIP_HALF: Vec2 = Vec2::new(84.0, 8.5);
const STRIP_BLOCK: f32 = 14.0;
const STRIP_CUT: f32 = 6.0;
const STRIP_RIM: Vec2 = Vec2::new(7.0, 3.6);
const STRIP_PER: f32 = 1.47;
/// The plate of its number under it: its half width, its top and its foot; and the number's height.
const COURSE_PLATE: (f32, f32, f32) = (17.0, -186.4, -170.9);
const COURSE_CAP: f32 = 10.5;

/// The hull in the top left corner, where the body's bars are on foot: from how far left (their icons' x 52 on the 640 x 480 screen, play_hud.rs `TB_AT`)
/// to how far right it goes, short of the heading's frame, whose height and measures its own has; the height of the craft's name and the gap to
/// the bar; how far in from the frame's ends its channel is. The channel is as high as the arcs'.
const HULL_FROM: f32 = 52.0 - 320.0;
const HULL_TO: f32 = -STRIP_HALF.x - 9.0;
const HULL_CAP: f32 = 10.5;
const HULL_GAP: f32 = 6.0;
const HULL_INSET: f32 = 8.0;

/// How far down a chopper's pilot has his own bars (units of the 480-line screen): under the hull in the corner that they have on foot and under the heading's
/// plate, from behind, and on the glass under the heading, with nothing but the horizon lines behind them (`the_pieces_keep_clear_of_each_other`). **Our own**:
/// until 2027-01-01 nothing could hit him in there, and they were out of the picture.
const BARS_DOWN: f32 = 36.0;

/// How fast a reading may change (whole numbers a second) and still roll from one to the next; one that changes faster is a whole number each
/// `READ_FOR` seconds; and one slower than `RESTS` stands at a whole number, not on its way to the next. **Our own**: figures that never stand
/// still can't be read.
const ROLLS: f32 = 6.0;
const READ_FOR: f32 = 0.1;
const RESTS: f32 = 0.5;
/// How soon the hover assist's words come and go (s).
const ASSIST_FADE: f32 = 0.2;
/// How often the log says what is shown (s).
const LOG_EVERY: f32 = 0.5;
/// How soon it is there on a large ship's windscreen once the pilot has sat down (s): as soon as with the ride's HUD, a chopper's (play_vehicle_hud.rs
/// `faded`).
const FADE_IN: f32 = 1.0;

/// The pieces, each a node with a material of its own: the speed, the height, the heading, the horizon lines and the foot. The view from behind has the
/// first three, and the hull in the corner.
const PIECES: usize = 5;

/// The pilot's HUD as it is up (none without a ride at a chopper's sticks or somebody at a large ship's controls).
#[derive(Resource, Default)]
pub(super) struct PilotHud {
    /// the root its nodes hang under, the ride's HUD's or a large ship's own (`WindscreenRoot`), and the nodes with their materials and what each has on it: its
    /// shapes, their plane, how strong it is (None before its first picture)
    root: Option<Entity>,
    nodes: Vec<(Entity, Handle<Piece>, Option<(Drawing, Plane, f32)>)>,
    /// it is a large ship's, how far it has faded in there (0 to 1; a chopper's goes by the ride's HUD's), and whether this picture has it
    ship: bool,
    level: f32,
    shown: bool,
    /// the letters, made once and kept, and those being made
    letters: Option<Letters>,
    making: Option<Making>,
    speed: Figures,
    height: Figures,
    heading: Figures,
    /// how strong the hover assist's words are (0 to 1)
    assist: f32,
    log_at: f32,
}

/// A node of the pilot's HUD.
#[derive(Component)]
struct FlightPiece;

/// The root of the HUD on a large ship's windscreen, which has no ride's HUD to hang under.
#[derive(Component)]
struct WindscreenRoot;

/// The nodes of the pilot's HUD as a system has them.
type Nodes<'w, 's> = Query<'w, 's, (&'static mut Node, &'static mut Visibility), With<FlightPiece>>;

/// The nodes of the body's two panels (play_hud.rs).
type Panels<'w, 's> = Query<'w, 's, (&'static hud::DeathFade, &'static mut Node), Without<FlightPiece>>;

/// Puts the body's bars `down` units under where they are on foot (`BARS_DOWN`): a margin over each of their nodes, whose own places stay play_hud.rs's.
fn lower(panels: &mut Panels, down: f32) {
    let margin = if down > 0.0 { Val::Vh(down / 4.8) } else { Val::ZERO };
    for (panel, mut node) in panels.iter_mut() {
        if *panel == hud::DeathFade::Bars && node.margin.top != margin {
            node.margin.top = margin;
        }
    }
}

impl PilotHud {
    /// Whether the picture has it on a large ship's windscreen, with its heading where the HUD's message line is else (play_hud.rs `update_message`).
    pub(super) fn takes_the_message_line(&self) -> bool {
        self.ship && self.shown
    }

    /// Has the letters made, on a thread of their own, if nothing of them is there: begun with a map that has a craft to fly, so that the first to get into one
    /// doesn't wait for them.
    fn begin(&mut self, fonts: Option<&FontImages>, images: &Assets<Image>) {
        if self.letters.is_none() && self.making.is_none() {
            let atlas = fonts.and_then(|f| f.of(&BODY16)).and_then(|h| images.get(&h).cloned());
            self.making = atlas.map(|a| Letters::begin(&BODY16, a));
        }
    }

    /// Made new under `root`, a large ship's or the ride's HUD's: its nodes are there from the next frame on. Not without the letters.
    fn make(&mut self, (root, ship): (Entity, bool), commands: &mut Commands, images: &mut Assets<Image>, pieces: &mut Assets<Piece>) {
        if let Some(making) = self.making.take() {
            self.letters = making.done(images);
        }
        let Some(letters) = &self.letters else {
            warn_once!("the pilot's HUD has no letters: the body font's atlas isn't there, so it isn't drawn");
            return;
        };
        let new: Vec<_> = (0..PIECES).map(|_| {
            let piece = pieces.add(Piece::new(letters));
            let node = commands.spawn((FlightPiece, MaterialNode(piece.clone()), Visibility::Hidden, Node { position_type: PositionType::Absolute, ..default() }, ChildOf(root))).id();
            (node, piece, None)
        }).collect();
        *self = PilotHud { root: Some(root), ship, nodes: new, letters: self.letters.take(), ..default() };
    }

    /// It is gone, all but its letters; and what had given way to it is back.
    fn end(&mut self, fade: &mut HudFade) {
        *self = PilotHud { letters: self.letters.take(), making: self.making.take(), ..default() };
        fade.aside = default();
    }

    /// What it shows `dt` s after the last frame of a craft that is turned `turn`, whose instruments read `flight` and whose hull is `hull`.
    fn read(&mut self, turn: Quat, flight: &chopper::Reading, hull: Option<Hull>, dt: f32) -> Shown {
        let (heading, speed) = (compass(vehicles::heading_yaw(turn * Vec3::NEG_Z)), flight.speed * KMH);
        let to = if flight.hovers { 1.0 } else { 0.0 };
        self.assist += (to - self.assist).clamp(-dt / ASSIST_FADE, dt / ASSIST_FADE);
        Shown {
            speed: (speed, self.speed.step(speed, None, dt)),
            height: flight.height.map(|h| (h, self.height.step(h, None, dt))),
            heading: (heading, self.heading.step(heading, Some(360.0), dt)),
            up: turn.inverse() * Vec3::Y,
            hull,
            assist: self.assist,
        }
    }

    /// Draws the frame's pieces `laid`, `strength` strong, in a picture that goes `half` units to either side of its middle: each on its node, where that
    /// is now; one that isn't there is hidden.
    fn draw(&mut self, laid: [Laid; PIECES], strength: f32, half: Vec2, nodes: &mut Nodes, pieces: &mut Assets<Piece>) {
        for ((node, piece, has), laid) in self.nodes.iter_mut().zip(laid) {
            let Ok((mut node, mut visible)) = nodes.get_mut(*node) else { continue };
            let there = laid.filter(|_| strength > 0.0).and_then(|(drawing, plane, on)| Some((drawing, plane, seen(on, plane.from_picture, half)?)));
            let want = if there.is_some() { Visibility::Inherited } else { Visibility::Hidden };
            if *visible != want {
                *visible = want;
            }
            let Some((drawing, plane, at)) = there else { continue };
            let share = |v: f32, half: f32| Val::Percent(v / (2.0 * half) * 100.0);
            let place = [share(at.min.x + half.x, half.x), share(at.min.y + half.y, half.y), share(at.width(), half.x), share(at.height(), half.y)];
            if [node.left, node.top, node.width, node.height] != place {
                [node.left, node.top, node.width, node.height] = place;
            }
            // (written, and so sent to the renderer, only where it isn't as it was: nothing of it moves in a paused game)
            let drawn = (drawing, plane, strength);
            if has.as_ref() != Some(&drawn) {
                if let Some(piece) = pieces.get_mut(&*piece) {
                    piece.draw(&drawn.0, &drawn.1, drawn.2);
                }
                *has = Some(drawn);
            }
        }
    }

    /// BF_VEHICLE_LOG: what it shows, every LOG_EVERY s: `shown`, read from `flight`, `on` the glass or not.
    fn say(&mut self, now: f32, on: &str, shown: &Shown, flight: &chopper::Reading) {
        if now < self.log_at || std::env::var("BF_VEHICLE_LOG").is_err() {
            return;
        }
        self.log_at = now + LOG_EVERY;
        println!("t {now:.2}: flight HUD {on}: {:.1} km/h, {} over the ground, heading {:.1}, nose {:+.1}, bank {:+.1}, {}{}", shown.speed.0,
                 flight.height.map_or("nothing".into(), |h| format!("{h:.1} m")), shown.heading.0,
                 (-shown.up.z).atan2(shown.up.x.hypot(shown.up.y)).to_degrees(), (-shown.up.x).atan2(shown.up.y).to_degrees(),
                 shown.hull.map_or("no hull".into(), |h| format!("hull {}{}", percent(h.share), if h.red { ", red" } else { "" })), if flight.hovers { ", hover assist" } else { "" });
    }
}

/// A number as its figures show it (`Figures::step`): how fast it changes (whole numbers a second), what it was, what is shown and for how long.
#[derive(Default, Debug)]
struct Figures {
    was: Option<f32>,
    pace: f32,
    shown: f32,
    held: f32,
}

impl Figures {
    /// What the figures of `value` show after a frame of `dt` s: `value` itself while it changes slowly, so that they roll, or the nearest number to stand at once
    /// it hardly does (`RESTS`), either no faster than they may roll; and the whole number it is over each `READ_FOR` s while it changes faster than
    /// `ROLLS`. `round`: it goes on from 0 there (a heading's 360).
    fn step(&mut self, value: f32, round: Option<f32>, dt: f32) -> f32 {
        let Some(was) = self.was else {
            *self = Figures { was: Some(value), pace: 0.0, shown: settled(value), held: 0.0 };
            return self.shown;
        };
        if dt <= 0.0 {
            return self.shown;
        }
        let apart = |to: f32, from: f32| round.map_or(to - from, |r| (to - from + r * 0.5).rem_euclid(r) - r * 0.5);
        self.was = Some(value);
        self.pace += (apart(value, was).abs() / dt - self.pace) * (1.0 - (-dt / READ_FOR).exp());
        self.held += dt;
        if self.pace < ROLLS {
            let to = if self.pace < RESTS { settled(value) } else { value };
            let (left, most) = (apart(to, self.shown), ROLLS * dt);
            let shown = if left.abs() <= most { to } else { self.shown + most.copysign(left) };
            (self.shown, self.held) = (round.map_or(shown, |r| shown.rem_euclid(r)), 0.0);
        } else if self.held >= READ_FOR {
            (self.shown, self.held) = (value.floor(), 0.0);
        }
        self.shown
    }
}

/// What the HUD shows in a frame, with the numbers as their figures have them beside those their scales have.
#[derive(Clone, Copy, Debug)]
struct Shown {
    /// km/h
    speed: (f32, f32),
    /// m over the ground; None over none
    height: Option<(f32, f32)>,
    /// degrees from the north to the right
    heading: (f32, f32),
    /// the world's up in the craft's frame (x right, y up, z to the tail)
    up: Vec3,
    /// None for one with no hit points
    hull: Option<Hull>,
    /// how strong the hover assist's words are
    assist: f32,
}

/// The compass heading (degrees from the north, the world's -z, to the right) of the yaw `yaw` (radians: the heading (-sin, -cos), + to the left).
fn compass(yaw: f32) -> f32 {
    (-yaw).to_degrees().rem_euclid(360.0)
}

/// A name of the compass's at `degrees` (0 to 359): a letter for the four winds, else the degrees.
fn wind(degrees: i32) -> String {
    match degrees {
        0 => "N".into(),
        90 => "E".into(),
        180 => "S".into(),
        270 => "W".into(),
        d => d.to_string(),
    }
}

/// The marks of a heading's strip from `heading` on, every ten degrees within `half` units of its middle at `per` units to a degree: each one's place, and
/// its name every thirty.
fn marks(heading: f32, half: f32, per: f32) -> impl Iterator<Item = (f32, Option<i32>)> {
    let (from, to) = (((heading - half / per) / 10.0).ceil() as i32, ((heading + half / per) / 10.0).floor() as i32);
    (from..=to).map(move |n| ((n as f32 * 10.0 - heading) * per, (n % 3 == 0).then_some((n * 10).rem_euclid(360))))
}

/// A scale on the glass at `value` (None: its line and an empty box), its box's figures those of `figures`, its middle at the height `middle`: its line with
/// its ends turned out, its marks and their numbers, the box over its middle with an arrow at the line, and its unit under it.
fn scale(l: &Letters, s: &Scale, value: Option<(f32, f32)>, middle: f32) -> Drawing {
    let mut d = Drawing::default();
    let (x, out) = (s.side * SCALE_AT, s.side);
    let across = if out > 0.0 { Across::Left } else { Across::Right };
    d.line(Vec2::new(x, middle - SCALE_HALF), Vec2::new(x, middle + SCALE_HALF), 0.55, GLOW.times(0.95));
    for y in [middle - SCALE_HALF, middle + SCALE_HALF] {
        d.line(Vec2::new(x, y), Vec2::new(x + out * 4.6, y), 0.55, GLOW.times(0.95));
    }
    if let Some((value, _)) = value {
        let reach = SCALE_HALF / s.per;
        for n in (((value - reach) / s.mark as f32).ceil() as i32).max(0)..=((value + reach) / s.mark as f32).floor() as i32 {
            let (number, off) = (n * s.mark, (value - (n * s.mark) as f32) * s.per);
            let (y, near) = (middle + off, ((SCALE_HALF - off.abs()) / 7.0).clamp(0.0, 1.0));
            let named = number % s.number == 0;
            let (long, half, strong) = if named { (MARKS.0, 0.5, 0.95) } else { (MARKS.1, 0.4, 0.7) };
            d.line(Vec2::new(x, y), Vec2::new(x + out * long, y), half, GLOW.times(strong * near));
            if named {
                // (gone before it touches the box)
                let clear = ((off.abs() - BOX_HALF.y - SCALE_CAP * 0.5 - 1.0) / 4.0).clamp(0.0, 1.0);
                d.write(l, &number.to_string(), Vec2::new(x + out * 9.0, y + SCALE_CAP * 0.39), SCALE_CAP, across, GLOW.times(0.85 * near * clear), None);
            }
        }
    }
    let at = Vec2::new(x + out * (BOX_OFF + BOX_HALF.x), middle);
    let cut = if out > 0.0 { [0.0, BOX_CUT, 0.0, BOX_CUT] } else { [BOX_CUT, 0.0, BOX_CUT, 0.0] };
    d.boxed(at, BOX_HALF, cut, GLOW.with(Paint::LightFrame));
    match value {
        Some((_, figures)) => d.roll(l, figures, 1, None, at + Vec2::Y * BOX_CAP * 0.42, BOX_CAP, Across::Centre, GLOW, (at.y - BOX_HALF.y + 1.6, at.y + BOX_HALF.y - 1.6)),
        None => d.line(at - Vec2::X * 5.0, at + Vec2::X * 5.0, 0.8, GLOW),
    }
    d.arrow(Vec2::new(x - out * 4.8, middle), Vec2::X * -out, 4.8, 3.6, GLOW);
    // (under the line's own foot: further out it would be over the canopy's frame, as those whose eyes are furthest back have that)
    d.write(l, s.unit, Vec2::new(x, middle + SCALE_HALF + 9.6), 6.8, Across::Centre, GLOW.times(0.9), None);
    d
}

/// The heading along the glass, its line at the height `y`: its marks and names over that, thinning out to its ends, the heading in a box in its middle and
/// an arrow at the line.
fn course(l: &Letters, (heading, figures): (f32, f32), y: f32) -> Drawing {
    let mut d = Drawing::default();
    // (its line in three, thinner at the ends, as nothing else of it is there)
    for (a, b, strong) in [(-COURSE_HALF, -COURSE_HALF + 14.0, 0.45), (-COURSE_HALF + 14.0, COURSE_HALF - 14.0, 0.95), (COURSE_HALF - 14.0, COURSE_HALF, 0.45)] {
        d.line(Vec2::new(a, y), Vec2::new(b, y), 0.5, GLOW.times(strong));
    }
    for (x, name) in marks(heading, COURSE_HALF, COURSE_PER) {
        let near = ((COURSE_HALF - x.abs()) / 16.0).clamp(0.0, 1.0);
        let Some(name) = name else {
            d.line(Vec2::new(x, y - 3.3), Vec2::new(x, y), 0.42, GLOW.times(0.7 * near));
            continue;
        };
        d.line(Vec2::new(x, y - 5.6), Vec2::new(x, y), 0.5, GLOW.times(0.95 * near));
        let (word, cap) = (wind(name), if name % 90 == 0 { 8.8 } else { 7.6 });
        let clear = ((x.abs() - COURSE_BOX.x - l.wide(&word, cap) * 0.5 - 1.0) / 6.0).clamp(0.0, 1.0);
        d.write(l, &word, Vec2::new(x, y - COURSE_LETTERS), cap, Across::Centre, GLOW.times(0.9 * near * clear), None);
    }
    let at = Vec2::new(0.0, y - 13.0);
    d.boxed(at, COURSE_BOX, [BOX_CUT, BOX_CUT, 0.0, 0.0], GLOW.with(Paint::LightFrame));
    d.roll(l, figures, 3, Some(359), at + Vec2::Y * 4.7, 11.0, Across::Centre, GLOW, (at.y - 7.0, at.y + 7.0));
    d.arrow(Vec2::new(0.0, y + 1.4), Vec2::NEG_Y, 5.4, 4.05, GLOW);
    d
}

/// The horizon lines for a craft whose frame has the world's up at `up`, and how far they are turned (radians, clockwise): the horizon's, on the
/// world's own, and one every `RUNG_EVERY` degrees over it and, in dashes, under it, each with its number and its ends turned toward the horizon. A line at
/// `e` degrees is where the glass has what is `e` degrees over the horizon straight over the middle of it. None that can't be on the part `on` of the glass.
fn ladder(l: &Letters, up: Vec3, on: Rect) -> (Drawing, f32) {
    let mut d = Drawing::default();
    let far = on.min.length().max(on.max.length());
    let level = up.x.hypot(up.y);
    let nose = (-up.z).atan2(level);
    for e in (-RUNG_LAST / RUNG_EVERY..=RUNG_LAST / RUNG_EVERY).map(|n| n * RUNG_EVERY) {
        let over = (e as f32).to_radians() - nose;
        if over.abs() > 1.2 {
            continue;
        }
        let y = -over.tan() * ahead();
        if y.abs() > far {
            continue;
        }
        let (inner, outer) = if e == 0 { HORIZON } else { RUNGS };
        let pen = if e == 0 { GLOW } else { GLOW.times(0.85 * (1.0 - ((y.abs() - RUNGS_NEAR.0) / RUNGS_NEAR.1).clamp(0.0, 1.0))) };
        let toward = if e == 0 { 1.0 } else { e.signum() as f32 };
        for side in [-1.0, 1.0] {
            let (a, b) = (Vec2::new(side * inner, y), Vec2::new(side * outer, y));
            if e < 0 {
                d.dashes(a, b, 0.5, DASHES, pen);
            } else {
                d.line(a, b, if e == 0 { 0.6 } else { 0.5 }, pen);
            }
            // (the horizon's at its inner ends, as a real one's, the others' at the outer)
            let end = Vec2::new(side * if e == 0 { inner + 0.5 } else { outer - 0.5 }, y);
            d.line(end, end + Vec2::Y * toward * TURNED_IN, 0.5, pen);
            if e != 0 {
                let across = if side > 0.0 { Across::Left } else { Across::Right };
                d.write(l, &e.abs().to_string(), Vec2::new(side * (outer + 4.6), y + 2.8), 7.2, across, pen, None);
            }
        }
    }
    (d, up.x.atan2(up.y))
}

/// The hull's line on the glass, `at` (`Glass::foot`): the hull (if it has one), its word, its bar in the game's bar frame and its number, all red while the
/// ride's HUD's bar would be, and the fill white for a moment at a hit; and the hover assist's words, `assist` strong.
fn foot(l: &Letters, hull: Option<&Hull>, assist: f32, (right, y): (f32, f32)) -> Drawing {
    let mut d = Drawing::default();
    d.write(l, HOVERS, Vec2::new(right, y + 2.9), FOOT_CAP, Across::Right, GLOW.times(assist), None);
    let Some(hull) = hull else { return d };
    d.flash = hull.flash;
    let pen = if hull.red { Pen::light(Tint::Red) } else { GLOW };
    let fill = if hull.red { pen } else { Pen::light(Tint::Flash) };
    let word = "HULL";
    d.write(l, word, Vec2::new(-FOOT_HALF, y + 2.9), FOOT_CAP, Across::Left, pen, None);
    let at = Vec2::new(-FOOT_HALF + l.wide(word, FOOT_CAP) + 5.0 + HULL_HALF.x, y);
    d.framed(at, HULL_HALF, (6.4, 1.1, 3.4), pen.with(Paint::LightFrame).times(0.95));
    let open = HULL_HALF - Vec2::new(2.6, 2.0);
    let full = open.x * hull.share.clamp(0.0, 1.0);
    if full > 0.0 {
        d.boxed(at - Vec2::X * (open.x - full), Vec2::new(full, open.y), [0.0; 4], fill.times(0.92));
    }
    d.write(l, &percent(hull.share).to_string(), Vec2::new(at.x + HULL_HALF.x + 5.5, y + 3.5), 8.8, Across::Left, pen, None);
    d
}

/// A share of the hull as its number: a hundred when whole, and 1 at least while anything is left.
fn percent(share: f32) -> i32 {
    (share.clamp(0.0, 1.0) * 100.0).ceil() as i32
}

/// An arc beside the craft at `side` (-1 left, 1 right), filled to `share`, and its number, `figures` (None: a stroke) with its unit, on a plate outside it.
fn arc(l: &Letters, side: f32, share: f32, figures: Option<f32>, unit: &str) -> Drawing {
    let mut d = Drawing::default();
    d.bent(ARCS_AT, ARCS_OUT, ARCS_ROUND, side < 0.0, ARCS_HALF, ARCS_OPEN, share);
    let x = side * (ARCS_OUT + PLATE_OFF);
    let across = if side > 0.0 { Across::Left } else { Across::Right };
    let (top, foot) = (ARCS_AT.y - PLATE_UP.0, ARCS_AT.y + PLATE_UP.1);
    let cut = if side > 0.0 { [0.0, 0.0, PLATE_CUT, 0.0] } else { [0.0, 0.0, 0.0, PLATE_CUT] };
    d.boxed(Vec2::new(x + side * PLATE_WIDE * 0.5, (top + foot) * 0.5), Vec2::new(PLATE_WIDE, foot - top) * 0.5, cut, WORDS.with(Paint::Plate));
    let at = Vec2::new(x + side * PLATE_IN, ARCS_AT.y + 2.5);
    match figures {
        Some(f) => d.roll(l, f, 1, None, at, PLATE_CAP, across, NUMBER, (top + 0.8, at.y + 2.6)),
        None => d.line(at - Vec2::Y * 5.0, at + Vec2::new(side * 9.0, -5.0), 0.9, NUMBER.with(Paint::Ink)),
    }
    d.write(l, unit, Vec2::new(at.x, ARCS_AT.y + 11.0), UNIT_CAP, across, WORDS, None);
    d
}

/// The heading in the game's bar frame along the top of the picture: its marks and names, thinning out to its ends, an arrow in its middle, and the heading
/// on a plate under it.
fn strip(l: &Letters, (heading, figures): (f32, f32)) -> Drawing {
    let mut d = Drawing::default();
    d.pane(Vec2::new(0.0, STRIP_AT), STRIP_HALF, STRIP_BLOCK, STRIP_CUT, STRIP_RIM);
    let (foot, half) = (STRIP_AT + STRIP_HALF.y, STRIP_HALF.x);
    for (x, name) in marks(heading, half - STRIP_RIM.x, STRIP_PER) {
        let near = ((half - STRIP_RIM.x - 2.0 - x.abs()) / 14.0).clamp(0.0, 1.0);
        match name {
            Some(name) => {
                let (cap, tint) = if name % 90 == 0 { (8.4, Tint::White) } else { (7.4, Tint::Pale) };
                d.write(l, &wind(name), Vec2::new(x, foot - 5.4), cap, Across::Centre, Pen::text(tint).times(near), None);
            }
            None => d.line(Vec2::new(x, foot - 8.2), Vec2::new(x, foot - 3.8), 0.45, WORDS.with(Paint::Ink).times(0.8 * near)),
        }
    }
    let (wide, top, under) = COURSE_PLATE;
    d.boxed(Vec2::new(0.0, (top + under) * 0.5), Vec2::new(wide, (under - top) * 0.5), [0.0, 0.0, 4.0, 4.0], WORDS.with(Paint::Plate));
    d.roll(l, figures, 3, Some(359), Vec2::new(0.0, under - 2.9), COURSE_CAP, Across::Centre, NUMBER, (top + 0.8, under - 0.8));
    d.arrow(Vec2::new(0.0, foot - 4.2), Vec2::NEG_Y, 5.0, 3.75, Pen { paint: Paint::Ink, tint: Tint::Tip, strength: 1.0 });
    d
}

/// The hull in the corner: the craft's name and its bar in the game's frame, by the game's bar's rules: never shorter than `hud::BAR_MIN` while there is
/// anything left, its fill white for a moment at a hit, its frame red while the low blink has it so.
fn corner(l: &Letters, hull: &Hull) -> Drawing {
    let (mut d, name) = (Drawing::default(), chopper::HUD_LABEL);
    (d.flash, d.red) = (hull.flash, hull.red);
    d.write(l, name, Vec2::new(HULL_FROM, STRIP_AT + HULL_CAP * 0.39), HULL_CAP, Across::Left, WORDS, None);
    let from = HULL_FROM + l.wide(name, HULL_CAP) + HULL_GAP;
    let half = Vec2::new((HULL_TO - from) * 0.5, STRIP_HALF.y);
    let least = hud::BAR_MIN / (2.0 * (half.x - HULL_INSET));
    let share = if hull.share > 0.0 { hull.share.max(least) } else { 0.0 };
    d.barred(Vec2::new((from + HULL_TO) * 0.5, STRIP_AT), half, (STRIP_BLOCK, STRIP_CUT), (HULL_INSET, ARCS_OPEN), share);
    d
}

/// The pieces of a frame's HUD, on the glass or round the craft: each one's drawing, how it is turned on its plane and how much of that it has
/// (`Plane::turn`, `within`, `softly`), and the part of the plane it is on. None for one the view hasn't.
type Laid = Option<(Drawing, Plane, Rect)>;

/// The HUD on the glass `g`, which is `plane` (`on_glass`, `front_pane`).
fn on_the_glass(l: &Letters, s: &Shown, plane: Plane, g: &Glass) -> [Laid; PIECES] {
    let beside = |side: f32| Rect::from_corners(Vec2::new(side * (SCALE_AT - 14.0), g.scales - SCALE_HALF - 8.0),
                                                Vec2::new(side * (SCALE_AT + 50.0), g.scales + SCALE_HALF + 20.0));
    let (lines, turn) = ladder(l, s.up, g.ladder);
    let (right, foot_at) = g.foot;
    let left = if s.hull.is_some() { -FOOT_HALF } else { right - l.wide(HOVERS, FOOT_CAP) };
    [Some((scale(l, &SPEED, Some(s.speed), g.scales), plane, beside(-1.0))),
     Some((scale(l, &HEIGHT, s.height, g.scales), plane, beside(1.0))),
     Some((course(l, s.heading, g.course), plane, Rect::new(-COURSE_HALF - 8.0, g.course - 30.0, COURSE_HALF + 8.0, g.course + 15.0))),
     Some((lines, Plane { turn, within: g.ladder, softly: LADDER_ENDS, ..plane }, g.ladder)),
     Some((foot(l, s.hull.as_ref(), s.assist, g.foot), plane, Rect::new(left - 8.0, foot_at - 14.0, right + 8.0, foot_at + 14.0)))]
}

/// The HUD round the craft, on the picture's own plane.
fn round_the_craft(l: &Letters, s: &Shown) -> [Laid; PIECES] {
    let plane = Plane::default();
    let high = ARCS_OUT * (ARCS_ROUND * 0.5).sin() + 14.0;
    let beside = |side: f32| Rect::from_corners(Vec2::new(side * (ARCS_OUT * (ARCS_ROUND * 0.5).cos() - 16.0), ARCS_AT.y - high),
                                                Vec2::new(side * (ARCS_OUT + PLATE_OFF + PLATE_WIDE + 4.0), ARCS_AT.y + high));
    let top = Rect::new(-STRIP_HALF.x - 5.0, STRIP_AT - STRIP_HALF.y - 6.0, STRIP_HALF.x + 5.0, COURSE_PLATE.2 + 5.0);
    let speed = arc(l, -1.0, s.speed.0 / (chopper::TOP_SPEED * KMH), Some(s.speed.1), SPEED.unit);
    let height = arc(l, 1.0, s.height.map_or(0.0, |h| h.0 / HIGHEST), s.height.map(|h| h.1), HEIGHT.unit);
    let hull = s.hull.as_ref().map(|h| (corner(l, h), plane, Rect::new(HULL_FROM - 3.0, top.min.y, HULL_TO + 4.0, STRIP_AT + STRIP_HALF.y + 6.0)));
    [Some((speed, plane, beside(-1.0))), Some((height, plane, beside(1.0))), Some((strip(l, s.heading), plane, top)), hull, None]
}

/// Kilometres an hour to a metre a second.
const KMH: f32 = 3.6;

/// From a point of the picture (units of its 480 lines from its middle, x to the right and y down, and 1) to the glass before the nose of a craft turned
/// `craft`, seen from its pilot's eyes by a view turned `view` with a field of `fov` radians up and down: a plane `ahead` units off (x and y by z, which
/// is 1 straight before him who looks ahead).
fn on_glass(view: Quat, craft: Quat, fov: f32) -> Mat3 {
    let ray = Mat3::from_cols(Vec3::X, Vec3::NEG_Y, Vec3::Z * -240.0 / (fov * 0.5).tan());
    let glass = Mat3::from_diagonal(Vec3::new(1.0, -1.0, -1.0 / ahead()));
    glass * Mat3::from_quat(craft.inverse() * view) * ray
}

/// The sides of the canopy's front pane on the plane of the glass (`Plane::sides`), as eyes at `eye` (m, the craft's frame) have them: of all the long edges
/// of the canopy's `bars` (play_cockpit.rs) those that are the first one met on some way out from the middle of the glass. No sides where no bars are, in
/// a chopper without its cockpit.
fn front_pane(bars: impl Iterator<Item = (Vec3, [Vec3; 3], Vec3)>, eye: Vec3) -> [Vec3; SIDES] {
    /// how many ways out are looked along, evenly all round
    const WAYS: usize = 64;
    // (each from the eyes, and on past its ends by the bar's own half width, so that a way out through a corner of the glass meets one)
    let mut edges: Vec<(Vec3, Vec3)> = vec![];
    for (middle, axes, half) in bars {
        let along = axes[2] * (half.z + half.x);
        let (a, b) = (middle - along - eye, middle + along - eye);
        if a.z.min(b.z) < 0.0 {
            edges.extend([(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)].map(|(i, j)| axes[0] * half.x * i + axes[1] * half.y * j).map(|off| (a + off, b + off)));
        }
    }
    let mut met = vec![0; edges.len()];
    for n in 0..WAYS {
        let way = Vec2::from_angle(n as f32 / WAYS as f32 * std::f32::consts::TAU);
        let far = |&(a, b): &(Vec3, Vec3)| {
            let (one, other) = (way.perp_dot(a.xy()), way.perp_dot(b.xy()));
            let p = ((one > 0.0) != (other > 0.0)).then(|| a.lerp(b, one / (one - other)))?;
            (p.z < 0.0 && way.dot(p.xy()) > 0.0).then(|| way.dot(p.xy()) / -p.z)
        };
        let first = edges.iter().enumerate().filter_map(|(i, e)| Some((i, far(e)?))).min_by(|a, b| a.1.total_cmp(&b.1));
        first.into_iter().for_each(|(i, _)| met[i] += 1);
    }
    let mut most: Vec<usize> = (0..edges.len()).filter(|&i| met[i] > 0).collect();
    most.sort_by_key(|&i| std::cmp::Reverse(met[i]));
    let mut sides = [NO_SIDE; SIDES];
    for (side, i) in sides.iter_mut().zip(most) {
        // (an edge and the eyes are on one plane, and that is a line on the glass)
        let across = edges[i].0.cross(edges[i].1);
        let line = Vec3::new(across.x, -across.y, across.z * ahead()) / across.xy().length().max(1e-6);
        *side = if line.z < 0.0 { -line } else { line };
    }
    sides
}

/// The bars beside the windscreen of a large ship that the light comes before as her pilot looks round, as `cockpit::bars` has a canopy's: in the Phoenix the
/// two posts beside the front pane, each by its edge that is nearest to that and furthest in the room. The Atlas's windscreen goes on for twice as far as
/// the HUD does (`the_windscreens_have_room`).
fn posts(model: Model) -> Vec<(Vec3, [Vec3; 3], Vec3)> {
    use bf_viewer::phoenix::cockpit::{post, GLASS, POST};
    let (low, high) = GLASS.high;
    match model {
        Model::Atlas => vec![],
        Model::Phoenix => {
            let [edge, ..] = post(1, POST.1[2], (low + high) * 0.5);
            [edge, edge.with_x(-edge.x)].map(|at| (at, [Vec3::X, Vec3::Z, Vec3::Y], Vec3::Z * (high - low) * 0.5)).to_vec()
        }
    }
}

/// The part of the picture, `half` units to either side of its middle, that shows the part `on` of a plane (`from_picture`): None where none of it does.
fn seen(on: Rect, from_picture: Mat3, half: Vec2) -> Option<Rect> {
    let back = from_picture.inverse();
    let corners = [on.min, Vec2::new(on.max.x, on.min.y), on.max, Vec2::new(on.min.x, on.max.y)].map(|p| back * p.extend(1.0));
    // (what is behind the view cut off, a little before it)
    const NEAR: f32 = 0.05;
    let mut got: Option<Rect> = None;
    let mut take = |p: Vec3| {
        let p = Rect::from_corners(p.xy() / p.z, p.xy() / p.z);
        got = Some(got.map_or(p, |g| g.union(p)));
    };
    for (i, &a) in corners.iter().enumerate() {
        let b = corners[(i + 1) % 4];
        if a.z >= NEAR {
            take(a);
        }
        if (a.z >= NEAR) != (b.z >= NEAR) {
            take(a.lerp(b, (NEAR - a.z) / (b.z - a.z)));
        }
    }
    got.map(|r| r.intersect(Rect::from_center_half_size(Vec2::ZERO, half))).filter(|r| !r.is_empty())
}

/// The HUD's systems: a chopper's in the ride's schedule, after the ride's own HUD (play_vehicle_hud.rs), whose root and whose bar it takes, and a large ship's
/// in the ships', once the picture is from her pilot's eyes where they are now.
pub fn plugin(app: &mut App) {
    app.init_resource::<PilotHud>()
        .add_systems(vehicles::VehicleUpdate, update.after(super::vehicle_hud::update).run_if(in_state(AppState::Playing)))
        .add_systems(ships::ShipsUpdate, on_a_windscreen.after(ship_seats::view).run_if(in_state(AppState::Playing)));
}

/// The pilot's HUD each frame (see the module notes): its nodes made under the ride's HUD's root in the first frame there is one, and its pieces drawn for
/// what the flight reads and the view there is; and what of the body's HUD gives way to it.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update(mut commands: Commands, mut own: ResMut<PilotHud>, (ctl, fleet, player, time): (Res<VehicleControl>, Res<chopper::Fleet>, Res<Player>, Res<Time>),
          (off, menu, cutscenes): (Res<hud::HudOff>, Res<squad_menu::SquadMenu>, Res<script::Cutscenes>), (fonts, cockpits): (Option<Res<FontImages>>, Res<cockpit::Cockpits>),
          mut images: ResMut<Assets<Image>>, mut pieces: ResMut<Assets<Piece>>, mut fade: ResMut<HudFade>, roots: Query<Entity, With<VehicleHudRoot>>,
          windows: Query<&Window, With<PrimaryWindow>>, cam: Query<(&Transform, &Projection), With<MainCamera>>, mut nodes: Nodes, mut panels: Panels) {
    let own = &mut *own;
    let flown = ctl.session.as_ref().filter(|s| !s.ending && !player.dead && s.craft == Craft::Chopper && !off.0);
    let up = flown.and_then(|s| Some((s, fleet.reading(s.vehicle.object as u32)?, roots.single().ok()?)));
    if up.is_some() || fleet.on_map() {
        own.begin(fonts.as_deref(), &images);
    }
    let Some((s, flight, root)) = up else {
        if own.root.is_some() && !own.ship {
            own.end(&mut fade);
        }
        // (a dead pilot's bars fade out where he had them, play_hud_fade.rs)
        if !player.dead {
            lower(&mut panels, 0.0);
        }
        return;
    };
    if own.root != Some(root) {
        // (the nodes are there from the next frame on, the ride's HUD's first with any strength)
        own.make((root, false), &mut commands, &mut images, &mut pieces);
        return;
    }
    let turn = s.vehicle.place().to_scale_rotation_translation().1;
    let shown = own.read(turn, &flight, s.hud.hull(), frame_dt(&time));
    // the view: from the pilot's eyes, or the chase's
    let glass = s.chase.eyes.seeing();
    let (Some(letters), Ok((view, Projection::Perspective(lens))), Ok(window)) = (&own.letters, cam.single(), windows.single()) else { return };
    let laid = if glass {
        let eye = s.vehicle.place().inverse().transform_point3(view.translation);
        let plane = Plane { from_picture: on_glass(view.rotation, turn, lens.fov), sides: front_pane(cockpit::bars(cockpits.spaces()), eye), ..default() };
        on_the_glass(letters, &shown, plane, &CANOPY)
    } else {
        round_the_craft(letters, &shown)
    };
    let level = s.hud.level();
    let strength = hud_fade::drawn_level(level) * hud_fade::drawn_level(hud_fade::alpha_for(cutscenes.bars()));
    own.draw(laid, strength, half_of(window), &mut nodes, &mut pieces);
    // (the Squad Command menu hides the ride's HUD and wants the body's own)
    let gone = if menu.up() { 0.0 } else { level };
    let aside = Aside { guns: gone, radar: if glass { gone } else { 0.0 } };
    if fade.aside != aside {
        fade.aside = aside;
    }
    lower(&mut panels, BARS_DOWN * gone);
    own.say(player.sim_time, if glass { "on the glass" } else { "round the craft" }, &shown, &flight);
}

/// How far the picture goes to either side of its middle (units of its 480 lines).
fn half_of(window: &Window) -> Vec2 {
    Vec2::new(240.0 * window.width() / window.height().max(1.0), 240.0)
}

/// The HUD on the windscreen of the large ship that the player flies, each frame: there while the picture is from his own eyes, so that P brings it with the
/// view; from behind her he has none yet. It has faded in a second after he sat down, and the body's weapon panel and the radar give way to it as they do in a
/// chopper's cockpit; its bars stay, as he can be hit there (play_ship_seats.rs). Hidden where the chopper's is: under the Squad Command menu, in the map
/// editor and under the OPTIONS of a paused game.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn on_a_windscreen(mut commands: Commands, mut own: ResMut<PilotHud>, (pilot, first, player, time): (Res<ship_flight::Pilot>, Res<first_person::FirstPerson>, Res<Player>, Res<Time>),
                   (off, menu, hidden, cutscenes): (Res<hud::HudOff>, Res<squad_menu::SquadMenu>, Res<hud::HudHidden>, Res<script::Cutscenes>), fonts: Option<Res<FontImages>>,
                   ships: Query<(), With<ship_flight::Station>>, mut images: ResMut<Assets<Image>>, mut pieces: ResMut<Assets<Piece>>, mut fade: ResMut<HudFade>,
                   mut roots: Query<(Entity, &mut Visibility), (With<WindscreenRoot>, Without<FlightPiece>)>, windows: Query<&Window, With<PrimaryWindow>>,
                   cam: Query<(&Transform, &Projection), With<MainCamera>>, mut nodes: Nodes) {
    let own = &mut *own;
    if !ships.is_empty() {
        own.begin(fonts.as_deref(), &images);
    }
    let Some(((model, frame), flight)) = ship_seats::flown(&player).filter(|_| !off.0).zip(pilot.reading()) else {
        if own.ship {
            own.end(&mut fade);
        }
        for (root, _) in &roots {
            commands.entity(root).despawn();
        }
        return;
    };
    let Ok((root, mut visible)) = roots.single_mut() else {
        commands.spawn((hud::HudRoot, WindscreenRoot, Name::new("pilot's HUD"), GlobalZIndex(super::turret_hud::HUD_Z),
                        Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }));
        return;
    };
    if own.root != Some(root) {
        own.make((root, true), &mut commands, &mut images, &mut pieces);
        return;
    }
    let want = if menu.up() || hidden.off_screen() { Visibility::Hidden } else { Visibility::Inherited };
    if *visible != want {
        *visible = want;
    }
    let dt = frame_dt(&time);
    own.level = (own.level + dt / FADE_IN).min(1.0);
    let shown = own.read(frame.rotation, &flight, None, dt);
    let seen = first.in_seat().is_some();
    let (Some(letters), Ok((view, Projection::Perspective(lens))), Ok(window)) = (&own.letters, cam.single(), windows.single()) else { return };
    let laid = if seen {
        let eye = frame.compute_affine().inverse().transform_point3(view.translation);
        let plane = Plane { from_picture: on_glass(view.rotation, frame.rotation, lens.fov), sides: front_pane(posts(model).into_iter(), eye), ..default() };
        on_the_glass(letters, &shown, plane, match model { Model::Atlas => &ATLAS, Model::Phoenix => &PHOENIX })
    } else {
        [const { None }; PIECES]
    };
    let strength = hud_fade::drawn_level(own.level) * hud_fade::drawn_level(hud_fade::alpha_for(cutscenes.bars()));
    own.draw(laid, strength, half_of(window), &mut nodes, &mut pieces);
    own.shown = seen && !menu.up();
    let gone = if own.shown { own.level } else { 0.0 };
    let aside = Aside { guns: gone, radar: gone };
    if fade.aside != aside {
        fade.aside = aside;
    }
    if seen {
        own.say(player.sim_time, "on the glass", &shown, &flight);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a flight shows, with a craft turned `turn`.
    fn shown(speed: f32, height: f32, turn: Quat) -> Shown {
        let heading = compass(vehicles::heading_yaw(turn * Vec3::NEG_Z));
        Shown { speed: (speed, speed), height: Some((height, height)), heading: (heading, heading), up: turn.inverse() * Vec3::Y,
                hull: Some(Hull { share: 0.62, flash: 0.0, red: false }), assist: 1.0 }
    }

    /// The craft's turn at a heading (yaw), its nose up and its left side down by so much (degrees).
    fn turned(yaw: f32, nose: f32, left: f32) -> Quat {
        Quat::from_euler(EulerRot::YXZ, yaw.to_radians(), nose.to_radians(), left.to_radians())
    }

    /// The headings: north is the world's -z, east its x.
    #[test]
    fn the_compass_has_its_winds() {
        for (way, want) in [(Vec3::NEG_Z, 0.0), (Vec3::X, 90.0), (Vec3::Z, 180.0), (Vec3::NEG_X, 270.0)] {
            let got = compass(vehicles::heading_yaw(way));
            assert!((got - want).abs() < 1e-3 || (got - 360.0).abs() < 1e-3 && want == 0.0, "{way}: {got}");
        }
        assert_eq!([0, 30, 90, 180, 270, 330].map(wind), ["N", "30", "E", "S", "W", "330"]);
        // (from 355: north is 5 degrees to the right, 330 is 25 to the left, and those between have no name)
        let all: Vec<_> = marks(355.0, 40.0, 1.0).collect();
        assert_eq!(all.len(), 8);
        assert!(all.contains(&(5.0, Some(0))) && all.contains(&(-25.0, Some(330))) && all.contains(&(35.0, Some(30))) && all.contains(&(-5.0, None)), "{all:?}");
    }

    /// The horizon's line lies on the world's horizon: whatever way the craft is turned and wherever the pilot looks, a point as far as can be at the height of
    /// his eyes is on the line where the picture has it; and the other lines are as many degrees over it as they say.
    #[test]
    fn the_horizon_lies_on_the_horizon() {
        let l = Letters::blank();
        let fov = FOV_Y;
        let mut met = 0;
        for (yaw, nose, left) in [(0.0, 0.0, 0.0), (40.0, -14.0, 0.0), (200.0, -6.0, 25.0), (-75.0, 11.0, -18.0), (130.0, 3.0, 8.0)] {
            let craft = turned(yaw, nose, left);
            for (round, over) in [(0.0, 0.0), (35.0, -20.0), (-50.0, 10.0), (12.0, 30.0)] {
                let view = craft * turned(round, over, 0.0);
                let glass = on_glass(view, craft, fov);
                let (lines, turn) = ladder(&l, craft.inverse() * Vec3::Y, CANOPY.ladder);
                let find = |p: Vec3| {
                    // (where the picture has it: units from its middle, y down)
                    let seen = view.inverse() * p;
                    let at = Vec2::new(seen.x, -seen.y) / -seen.z * (240.0 / (fov * 0.5).tan());
                    let on = glass * at.extend(1.0);
                    let q = on.xy() / on.z;
                    (seen.z < -0.05 && on.z > 0.0).then(|| Vec2::from_angle(-turn).rotate(q))
                };
                let horizon = lines.lines()[..].iter().find(|(a, _, s)| *s == 1.0 && a.x.abs() == HORIZON.0).expect("the horizon's line").0.y;
                for way in 0..36 {
                    let Some(q) = find(turned(way as f32 * 10.0, 0.0, 0.0) * Vec3::NEG_Z) else { continue };
                    if q.length() < 400.0 {
                        assert!((q.y - horizon).abs() < 0.02, "craft {yaw} {nose} {left}, look {round} {over}: {q}, not {horizon}");
                        met += 1;
                    }
                }
            }
            // (and straight over the middle of the glass each line is a whole number of `RUNG_EVERY` degrees over it, or under it)
            let (lines, turn) = ladder(&l, craft.inverse() * Vec3::Y, CANOPY.ladder);
            for (a, _, _) in lines.lines().iter().filter(|(a, b, _)| a.y == b.y) {
                let q = Vec2::from_angle(turn).rotate(Vec2::new(0.0, a.y));
                let over = (craft * Vec3::new(q.x, -q.y, -ahead())).normalize().y.asin().to_degrees() / RUNG_EVERY as f32;
                assert!((over - over.round()).abs() < 1e-3, "craft {yaw} {nose} {left}: a line at {over} times {RUNG_EVERY} degrees");
            }
        }
        assert!(met > 60, "{met}");
        // (the nose 5 degrees down has the horizon where the nose 5 up has the line under it: 40 units over the middle)
        let y = |nose: f32| ladder(&l, turned(0.0, nose, 0.0).inverse() * Vec3::Y, CANOPY.ladder).0.lines().iter().find(|(a, _, _)| a.x.abs() == HORIZON.0).unwrap().0.y;
        assert!((y(-5.0) + 5f32.to_radians().tan() * ahead()).abs() < 1e-2 && (y(-5.0) + y(5.0)).abs() < 1e-2, "{} {}", y(-5.0), y(5.0));
    }

    /// **The front pane has room for the HUD** (`front_pane`), with the player's files: seen by a pilot who looks ahead, from wherever his eyes are, every piece of it
    /// is inside the pane's sides, the horizon lines as far as they are whole; and as he looks round, his eyes going round his neck, the sides are those of the same
    /// bars still. No bars, no sides.
    #[test]
    fn the_front_pane_has_room() {
        use super::super::{cockpit_design, cockpit_hull, interior_build::testing};
        assert_eq!(front_pane(std::iter::empty(), Vec3::ZERO), [NO_SIDE; SIDES]);
        let Some((base, dir)) = testing::data() else { return };
        let mut level = base.scenery_base();
        level.load_scenery(&dir, "e10").expect("a level with a chopper");
        let hull = cockpit_hull::Hull::new(&bf_viewer::bf::weapon::mesh_geosets(&level, cockpit::HULL).expect("the chopper's mesh"), cockpit::CANOPY);
        let spaces = cockpit_design::build(&testing::nothing(), &hull).inside.spaces;
        let l = Letters::blank();
        // (from the lowest eyes to the highest, and from the furthest ahead to the furthest back of all who sit there, Hawk's: play_vehicle_cab_fit.rs)
        for (up, along) in [(0.0, -1.0), (0.0, -0.101), (2.0, -1.0), (2.0, -0.101)] {
            let sides = |turn: f32| {
                let eye = vehicle_eyes::placed((cockpit_design::HIPS, Vec3::new(0.0, up, along)), vehicle_riders::Seat::Pilot, None, 0.0, turn);
                (eye, front_pane(cockpit::bars(&spaces), eye))
            };
            let (eye, ahead) = sides(0.0);
            let there: Vec<Vec3> = ahead.into_iter().filter(|s| *s != NO_SIDE).collect();
            let left = |p: Vec2| there.iter().map(|s| s.z - s.xy().dot(p)).fold(f32::MAX, f32::min);
            let mut rooms = [f32::MAX; PIECES];
            for (speed, height) in (0..=110).map(|n| (n as f32, n as f32 * 0.9)) {
                for (room, (d, plane, _)) in rooms.iter_mut().zip(on_the_glass(&l, &shown(speed, height, Quat::IDENTITY), Plane::default(), &CANOPY).iter().flatten()) {
                    *room = d.corners().into_iter().filter(|p| plane.within.contains(*p)).map(left).fold(*room, f32::min);
                }
            }
            println!("eyes at {eye:.3}: {there:.2?}, the pieces {rooms:.1?} inside");
            assert!((3..SIDES).contains(&there.len()) && rooms.iter().all(|r| *r > 0.0), "{there:?}: {rooms:?}");
            for turn in [-1.5, -0.7, 0.7, 1.5] {
                let (_, round) = sides(turn);
                assert!(there.iter().all(|s| round.iter().any(|r| r.xy().dot(s.xy()) > 0.9)), "{turn}: {round:?}, not {ahead:?}");
            }
        }
    }

    /// **The ships' windscreens have room for theirs**: seen from wherever a pilot's eyes are there as he looks ahead (`seats::EYES`), every piece is where he
    /// looks out (what that is the library's tests check on the ships as they are drawn), whatever it shows, and between the Phoenix's posts. What is drawn
    /// of one is clear of all the others'; their glow is not, as they are closer than in the canopy.
    #[test]
    fn the_windscreens_have_room() {
        let l = Letters::blank();
        for (model, glass) in [(Model::Phoenix, PHOENIX), (Model::Atlas, ATLAS)] {
            let out = match model {
                Model::Phoenix => bf_viewer::phoenix::cockpit::window(),
                Model::Atlas => bf_viewer::troop_ship::WINDOW,
            };
            let mut room = [f32::MAX; 5];
            for eye in model.seats()[0].eyes() {
                // (what he sees out through, as the glass has it)
                let [low, high] = out.seen(eye).map(|p| Vec2::new(p.x, -p.y) * ahead());
                let clear = Rect::from_corners(low, high);
                let sides = front_pane(posts(model).into_iter(), eye);
                assert_eq!(sides.iter().filter(|s| **s != NO_SIDE).count(), posts(model).len());
                for (speed, height) in (0..=110).map(|n| (n as f32, n as f32 * 0.9)) {
                    let said = Shown { hull: None, ..shown(speed, height, Quat::IDENTITY) };
                    let laid = on_the_glass(&l, &said, Plane::default(), &glass);
                    let mut boxes: Vec<Rect> = vec![];
                    for (d, plane, rect) in laid.iter().flatten() {
                        let mut drawn = if *rect == glass.ladder { *rect } else { Rect::EMPTY };
                        for p in d.corners().into_iter().filter(|p| plane.within.contains(*p)) {
                            assert!(rect.inflate(0.01).contains(p), "{model:?}: {p} outside its node's {rect:?}");
                            let beside = sides.iter().map(|s| s.z - s.xy().dot(p)).fold(f32::MAX, f32::min);
                            room = [room[0].min(p.x - clear.min.x), room[1].min(clear.max.x - p.x), room[2].min(p.y - clear.min.y), room[3].min(clear.max.y - p.y), room[4].min(beside)];
                            drawn = drawn.union_point(p);
                        }
                        assert!(boxes.iter().all(|b| b.inflate(1.0).intersect(drawn).is_empty()), "{model:?} at {speed}: {drawn:?} is over one of {boxes:?}");
                        boxes.push(drawn);
                    }
                }
                println!("{model:?}: eyes at {eye:.3} see out through {clear:.1?}");
            }
            println!("{model:?}: the pieces are {room:.1?} inside that: left, right, over, under, and from the posts");
            assert!(room.iter().all(|r| *r > 0.0), "{model:?}: {room:?}");
        }
    }

    /// The same flight seen the same way is the same picture, in both views, which is what a paused game's pieces are left alone by (`update`); another speed is
    /// another picture of the speed's piece, the first, and of no other.
    #[test]
    fn the_same_flight_is_the_same_picture() {
        let l = Letters::blank();
        let craft = turned(40.0, -8.0, 6.0);
        let plane = Plane { from_picture: on_glass(craft * turned(5.0, 5.0, 0.0), craft, FOV_Y), ..default() };
        let both = |speed: f32| [on_the_glass(&l, &shown(speed, 19.0, craft), plane, &CANOPY), round_the_craft(&l, &shown(speed, 19.0, craft))];
        for ((one, same), faster) in both(43.6).iter().zip(&both(43.6)).zip(&both(61.2)) {
            assert_eq!(one, same);
            let others: Vec<usize> = (0..PIECES).filter(|&i| one[i] != faster[i]).collect();
            assert_eq!(others, [0]);
        }
    }

    /// The horizon lines lean with the horizon: banked with the right side down, its right end is the higher one.
    #[test]
    fn the_horizon_leans_the_other_way() {
        let l = Letters::blank();
        let (_, turn) = ladder(&l, turned(0.0, 0.0, -20.0).inverse() * Vec3::Y, CANOPY.ladder);
        assert!((turn.to_degrees() + 20.0).abs() < 1e-3, "{}", turn.to_degrees());
    }

    /// A reading that changes slowly is shown as it is, so that it rolls; one that changes fast is a whole number, a new one each `READ_FOR`; one that stands
    /// still stands at a number, soon after it has come to rest; and a heading goes over the north without a rush through all the others.
    #[test]
    fn a_fast_reading_stands_still_to_be_read() {
        for fps in [15.0, 60.0, 144.0] {
            let dt = 1.0 / fps;
            let mut slow = Figures::default();
            for n in 0..200 {
                let v = 20.0 + n as f32 * dt * 2.0;
                let got = slow.step(v, None, dt);
                assert!(got == v || n as f32 * dt < 0.3, "{fps}: {got}, not {v}");
            }
            let (mut fast, mut changes, mut last) = (Figures::default(), 0, 0.0);
            for n in 0..(3.0 * fps) as usize {
                let got = fast.step(n as f32 * dt * 25.0, None, dt);
                if n as f32 * dt > 1.0 {
                    assert_eq!(got.fract(), 0.0);
                    changes += (got != last) as u32;
                    assert!((got - n as f32 * dt * 25.0).abs() < 25.0 * (READ_FOR + 2.0 * dt) + 1.0);
                }
                last = got;
            }
            assert!((12..=21).contains(&changes), "{fps}: {changes} numbers in two seconds");
            let mut round = Figures::default();
            for n in 0..100 {
                let v = (358.0 + n as f32 * dt * 2.0).rem_euclid(360.0);
                let got = round.step(v, Some(360.0), dt);
                assert!((got - v).abs() < 1e-3 || n as f32 * dt < 0.3, "past the north: {got}, not {v}");
            }
            // (turned fast to 145.8 and held there)
            let mut rest = Figures::default();
            let all: Vec<f32> = (0..(2.0 * fps) as usize).map(|n| rest.step((n as f32 * dt * 200.0).min(145.8), Some(360.0), dt)).collect();
            assert!(all[(1.6 * fps) as usize..].iter().all(|v| *v == settled(145.8)), "{fps}: {all:?}");
        }
        let mut held = Figures::default();
        held.step(5.0, None, 0.1);
        assert_eq!(held.step(50.0, None, 0.0), 5.0, "a stopped clock changes nothing");
    }

    /// No two pieces lie over each other, and each is inside the picture, at 4:3, 16:9, 16:10 and 21:9, in both views; those round the craft keep clear of the radar
    /// with its portraits and of the bottom row, which are in the 4:3 screen in the middle of the picture; the pilot's own bars are `BARS_DOWN` from where the craft's
    /// hull would be over them, and over nothing but the horizon lines there; none has more shapes than there is room for, whatever it shows.
    #[test]
    fn the_pieces_keep_clear_of_each_other() {
        let l = Letters::blank();
        // (from the picture's middle: the radar's portraits and their tabs, and the bottom row, from y 414)
        let mut taken = hud::radar_boxes();
        taken.push(Rect::new(150.0, 412.0, 490.0, 444.0));
        let taken: Vec<Rect> = taken.into_iter().map(|r| Rect::from_corners(r.min - Vec2::new(320.0, 240.0), r.max - Vec2::new(320.0, 240.0))).collect();
        let on_foot = hud::bars_box(150.0);
        let bars = |down: f32| Rect::from_corners(on_foot.min - Vec2::new(320.0, 240.0 - down), on_foot.max - Vec2::new(320.0, 240.0 - down));
        for aspect in [4.0 / 3.0, 16.0 / 10.0, 16.0 / 9.0, 21.0 / 9.0] {
            let half = Vec2::new(240.0 * aspect, 240.0);
            let turn = turned(-217.0, -4.0, 3.0);
            let plane = Plane { from_picture: on_glass(turn, turn, FOV_Y), ..default() };
            let (glass, round) = (on_the_glass(&l, &shown(64.0, 21.0, turn), plane, &CANOPY), round_the_craft(&l, &shown(64.0, 21.0, turn)));
            for (laid, view) in [(glass, "the glass"), (round, "the craft")] {
                let on: Vec<Rect> = laid.iter().flatten().map(|(_, plane, on)| {
                    let got = seen(*on, plane.from_picture, half).unwrap();
                    assert!(got.min.distance(on.min) < 0.1 && got.max.distance(on.max) < 0.1, "{view} at {aspect}: {on:?} is cut off to {got:?}");
                    got
                }).collect();
                // (the fourth is the horizon lines on the glass and the hull round the craft)
                assert!(view == "the glass" || !on[3].intersect(bars(0.0)).is_empty(), "{:?}", on[3]);
                for (i, a) in on.iter().enumerate() {
                    assert!(a.intersect(bars(BARS_DOWN)).is_empty() || (view, i) == ("the glass", 3), "{view} at {aspect}: {a:?} over the bars");
                    for b in &on[i + 1..] {
                        let both = a.intersect(*b);
                        assert!(both.is_empty() || both.width() < 2.0 || both.height() < 2.0, "{view} at {aspect}: {a:?} and {b:?}");
                    }
                    for t in taken.iter().filter(|_| view == "the craft") {
                        assert!(a.intersect(*t).is_empty() || arc_clear(*t), "{view} at {aspect}: {a:?} over {t:?}");
                    }
                }
            }
        }
        for (speed, height, yaw) in (0..60).flat_map(|n| [0.0, 7.0, 99.95].map(|h| (n as f32 * 1.99 + 0.95, h, n as f32 * 6.1 + 0.3))) {
            let turn = turned(yaw, yaw * 0.1 - 18.0, 20.0 - yaw * 0.1);
            let s = shown(speed, height, turn);
            for (drawing, _, _) in on_the_glass(&l, &s, Plane::default(), &CANOPY).into_iter().chain(round_the_craft(&l, &s)).flatten() {
                assert!(drawing.count() < 72, "{} shapes at {speed} {height} {yaw}", drawing.count());
            }
        }
    }

    /// Whether the left arc itself and its plate, not their node's corner, are clear of `t`, which is under the plate: 2 units at least from the frame's
    /// outer edge, its end pieces' too.
    fn arc_clear(t: Rect) -> bool {
        let from = (t.max.x - ARCS_AT.x).abs().hypot(t.min.y - ARCS_AT.y);
        t.max.x < 0.0 && t.min.y > ARCS_AT.y + PLATE_UP.1 && from > ARCS_OUT + ARCS_HALF + 1.8 + 2.0
    }

    /// Where a piece is in the picture (`seen`): its own place on the picture's plane, cut off at its edge; off to the side as the pilot looks round, and nowhere once
    /// it is behind him.
    #[test]
    fn a_piece_goes_out_of_the_picture() {
        let half = Vec2::new(426.0, 240.0);
        let on = Rect::new(-10.0, -300.0, 30.0, 20.0);
        assert_eq!(seen(on, Mat3::IDENTITY, half), Some(Rect::new(-10.0, -240.0, 30.0, 20.0)));
        let look = |deg: f32| seen(Rect::from_center_half_size(Vec2::ZERO, Vec2::splat(50.0)), on_glass(turned(deg, 0.0, 0.0), Quat::IDENTITY, FOV_Y), half);
        let (ahead, left) = (look(0.0).unwrap(), look(30.0).unwrap());
        assert!(ahead.min.distance(Vec2::splat(-50.0)) < 1e-2 && ahead.max.distance(Vec2::splat(50.0)) < 1e-2, "{ahead:?}");
        // (he looks 30 degrees to the left: it is that far to the right)
        assert!((left.center().x - 264.0).abs() < 12.0 && left.center().y.abs() < 1.0, "{left:?}");
        assert!(look(80.0).is_none() && look(100.0).is_none() && look(180.0).is_none());
    }

    /// The hull's number is a hundred only while it is whole and none only once nothing is left; and its bar in the corner begins where the body's bars do and
    /// ends short of the heading's frame.
    #[test]
    fn a_whole_hull_is_a_hundred() {
        assert_eq!([1.0, 0.995, 0.5, 0.001, 0.0].map(percent), [100, 100, 50, 1, 0]);
        let at = corner(&Letters::blank(), &Hull { share: 0.5, flash: 0.0, red: false }).corners();
        let (left, right) = (at.iter().map(|p| p.x).fold(f32::MAX, f32::min), at.iter().map(|p| p.x).fold(f32::MIN, f32::max));
        assert!((HULL_FROM - 2.0..HULL_FROM + 3.0).contains(&left) && right == HULL_TO && right + 6.0 < -STRIP_HALF.x, "{left} to {right}");
    }
}
