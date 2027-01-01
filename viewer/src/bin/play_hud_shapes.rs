//! Pieces of the HUD drawn from shapes (#1036): a UI node whose picture is a list of lines, boxes with their corners cut off, letters, and the
//! game's bar frame laid straight or bent round an arc, which a shader (src/hud_shapes.wgsl) draws at the picture's own size. The game's
//! HUD is a set of small textures: its frames stretch along one axis and its bars lie along it, which is all it needs. The pilot's HUD
//! (play_flight_hud.rs) has arcs, scales that slide and lines that tilt with the horizon. Drawn so, they are as sharp at 2160 lines as at
//! 480, and move without steps.
//!
//! **What it looks like is the game's.** The colours (`TINTS`) are read off the game's own HUD textures, which each names, the frame's
//! layers from its edge in are those of its bar frame, and the letters are the game's (`Letters`): made at run time from the player's own
//! files, the 16-point body font's atlas (play_fonts.rs `BODY16`), as distances from each letter's edge, so that they too are sharp at any
//! size. Nothing of the game's is in the repository. **The shapes and their sizes are Reloaded's own.**
//!
//! **A piece** (`Piece`) is a node's material: its shapes (`Drawing`), in units of the HUD's 480-line screen from the picture's middle, x to
//! the right and y down, and the plane they lie on (`Plane`), which may be turned away from the picture's: the glass of a cockpit one looks
//! round in. The node only says which part of the picture is worked out; a shape is where it is whatever the node's place.
//!
//! **Two ways to paint** (`Paint`). **Light** is for a picture on glass: a bright core, a soft glow round it, and what is behind it dimmed a
//! little, so that it reads against a bright sky too. The rest is the HUD's own paint: letters with the dark edge and the shadow the
//! game's texts have (play_text.rs), the weapon panel's glass, the bar frame's.
//!
//! The UI blends in linear light, as all of Reloaded's HUD does (play_hud_fade.rs `BLEND_POWER` has what that means for a fade). A piece takes
//! its strength from whoever draws it: the letterbox's fade reaches the UI's images and texts and not these.

use std::collections::HashMap;
use std::thread::JoinHandle;

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::{ExecutorKind, ScheduleLabel, Schedules};
use bevy::{
    asset::weak_handle,
    reflect::TypePath,
    render::render_resource::{AsBindGroup, BlendState, Extent3d, RenderPipelineDescriptor, ShaderRef, TextureDimension, TextureFormat},
    ui::UiMaterialKey,
};

use super::fonts::{Across, Record};
use super::*;

/// The shader (src/hud_shapes.wgsl).
const SHADER: Handle<Shader> = weak_handle!("4e2c8a61-73d0-4b5f-9a18-c6f05d3e7b92");
/// The most shapes a piece may have (src/hud_shapes.wgsl `Sheet`): the scales' have about 50.
const MOST: usize = 72;
/// How many colours there are (src/hud_shapes.wgsl `Sheet`).
const COLOURS: usize = 24;
/// How many sides a plane may have (`Plane::sides`, src/hud_shapes.wgsl `Sheet`).
pub(super) const SIDES: usize = 8;

/// The colours the shapes are painted in (their places in src/hud_shapes.wgsl's `tints`), sRGB.
///  - The first three are light on glass, **Reloaded's own**: the green of the cockpit's sight (play_cockpit_design.rs `SIGHT`), as that comes out on
///    the screen; the same while the hull's bar flashes (`Drawing::flash`); and the red the game's bar blinks in (play_hud.rs `low_red`), as light.
///  - `PALE` and `ORANGE` are the HUD's texts' (play_hud.rs `PALE`, `AMMO_ORANGE`).
///  - The frame's (4 to 8, 12) are the rows of the tutorial's one-bar frame (`hud::TUTORIAL_BAR`) at its middle, from its edge in: the outer line,
///    the lit one, the dark one, the glass at its left end and its right, and the channel's lip.
///  - The plate's (9, 10) are the weapon panel's (`hud::WEAPON_PANEL`): its glass at the top, and its edge's lit line.
///  - The fill's (13 to 16) are four of the stamina bar's six rows (`hud::ENERGY_FILL`), which is drawn a third brighter over the frame, and
///    its bright end (11) **our own**. The inside of a channel (19) is the picture's own empty bar's (`hud::TB_EMPTY`), as its dark line (6) is.
///  - The last four are the health bar's fill (`hud::HEALTH_FILL`), of its six rows from the top the first two, the darkest and the last.
const TINTS: [(u8, u8, u8); COLOURS] = [
    (63, 244, 149), (63, 244, 149), (255, 86, 74), (199, 217, 255), (22, 74, 153), (34, 132, 188), (0, 20, 107), (20, 90, 185), (24, 73, 123),
    (27, 78, 168), (47, 134, 216), (184, 244, 255), (2, 154, 190), (37, 128, 176), (46, 147, 184), (64, 182, 195), (56, 178, 204), (255, 166, 105),
    (255, 255, 255), (0, 20, 107), (200, 71, 71), (206, 85, 82), (189, 44, 49), (198, 60, 57),
];
/// The colours of `TINTS` the bar frame's glass is painted in: what the low blink turns red.
const FRAME_TINTS: [usize; 6] = [4, 5, 6, 7, 8, 12];

/// A colour of `TINTS`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Tint {
    Green = 0,
    Flash = 1,
    Red = 2,
    Pale = 3,
    Tip = 11,
    /// the first of the four rows of a bar's fill: the stamina bar's, and the health bar's
    Stamina = 13,
    Orange = 17,
    White = 18,
    Health = 20,
}

/// Colour `i` of `TINTS` in linear light: with `red` in the red of the game's low blink, and `white` of the way (0 to 1) to white, as a bar goes at
/// a hit; both on the stored values, as the game's are (play_hud.rs `low_red`, `brightened`).
fn tinted(i: usize, red: bool, white: f32) -> Vec4 {
    let (r, g, b) = TINTS[i];
    let plain = if red { hud::low_red([r, g, b, 255]) } else { [r, g, b, 255] };
    let mut out = plain;
    hud::brightened(&mut out, &plain, white.clamp(0.0, 1.0));
    Color::srgb_u8(out[0], out[1], out[2]).to_linear().to_vec4()
}

/// What a shape is (src/hud_shapes.wgsl's forms).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Form {
    Line = 0,
    Box = 1,
    Letter = 2,
    Arrow = 3,
    /// a bar frame bent round an arc (`Drawing::bent`)
    Bent = 4,
    /// the outline of a bar frame laid straight (`Drawing::framed`)
    Frame = 5,
}

/// How a shape is painted (src/hud_shapes.wgsl's paints): as light on glass; as a frame of light, a box with a dark pane in it and a fine line inside
/// its edge, that has what lies under it cut out; in one plain colour; as a letter of the game's texts; as a plate of the weapon panel's
/// glass; and as the bar frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Paint {
    Light = 0,
    LightFrame = 1,
    Ink = 2,
    Text = 3,
    Plate = 4,
    Bar = 5,
}

/// What the shader reads (in a module of its own: the derive's own checks read as unused, as in play_brightness.rs `pass`).
mod sheet {
    #![allow(dead_code)]
    use bevy::{prelude::*, render::render_resource::ShaderType};

    use super::{COLOURS, MOST, SIDES};

    /// One shape, as the shader has it (src/hud_shapes.wgsl `Shape`): `form` is its `Form`, its `Paint` and its `Tint`; `at` and `size` are its
    /// place and its measures, by its form (the `Drawing`'s methods say which); `look` is how strong it is (0 to 1), the lowest and the highest y
    /// it is drawn between (the same: anywhere), and a number by its paint: how much glow a light has, how wide a letter's dark edge is, how full
    /// a bar is; `round` is the box it is in with its glow, its middle and half its size: a point outside that has nothing of it, and isn't worked out.
    #[derive(Clone, Copy, Default, Debug, PartialEq, ShaderType)]
    pub struct Shape {
        pub at: Vec4,
        pub size: Vec4,
        pub look: Vec4,
        pub round: Vec4,
        pub form: UVec4,
    }

    /// A piece as the shader has it (src/hud_shapes.wgsl `Sheet`).
    #[derive(Clone, ShaderType)]
    pub struct Sheet {
        pub plane: Mat3,
        pub info: Vec4,
        pub within: Vec4,
        pub sides: [Vec4; SIDES],
        pub tints: [Vec4; COLOURS],
        pub shapes: [Shape; MOST],
    }
}
use sheet::{Shape, Sheet};

/// The material of a node drawn from shapes (see the module notes).
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub(super) struct Piece {
    #[uniform(0)]
    sheet: Sheet,
    #[texture(1)]
    #[sampler(2)]
    letters: Handle<Image>,
}

impl UiMaterial for Piece {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    /// The shader's colours have their alpha multiplied in already, so that light can be added to what is behind it.
    fn specialize(descriptor: &mut RenderPipelineDescriptor, _: UiMaterialKey<Self>) {
        for target in descriptor.fragment.iter_mut().flat_map(|f| f.targets.iter_mut().flatten()) {
            target.blend = Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        }
    }
}

/// The plane a piece lies on, and how much of it is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Plane {
    /// from a point of the picture (its units from the middle, x to the right and y down, and 1) to the plane (x and y by z)
    pub from_picture: Mat3,
    /// how the shapes are turned on it (radians, clockwise)
    pub turn: f32,
    /// the part of the plane they are drawn on, and over how much of that they end
    pub within: Rect,
    pub softly: f32,
    /// the lines they end at sharply besides, whichever way they are turned: each a way on the plane (x and y) and how far that way it goes
    pub sides: [Vec3; SIDES],
}

/// A side (`Plane::sides`) that nothing ends at.
pub(super) const NO_SIDE: Vec3 = Vec3::new(0.0, 0.0, 1e5);

impl Default for Plane {
    /// The picture's own plane, all of it.
    fn default() -> Self {
        Plane { from_picture: Mat3::IDENTITY, turn: 0.0, within: Rect::from_center_half_size(Vec2::ZERO, Vec2::splat(1e5)), softly: 1.0, sides: [NO_SIDE; SIDES] }
    }
}

impl Piece {
    /// A piece with nothing on it, its letters from `letters`.
    pub(super) fn new(letters: &Letters) -> Piece {
        let tints = std::array::from_fn(|i| tinted(i, false, 0.0));
        let sheet = Sheet { plane: Mat3::IDENTITY, info: Vec4::ZERO, within: Vec4::ONE, sides: [NO_SIDE.extend(0.0); SIDES], tints, shapes: [default(); MOST] };
        Piece { letters: letters.sheet.clone(), sheet }
    }

    /// Its picture for the frame: `drawing`, on `plane`, `strength` strong (0 to 1).
    pub(super) fn draw(&mut self, drawing: &Drawing, plane: &Plane, strength: f32) {
        let s = &mut self.sheet;
        let n = drawing.shapes.len().min(MOST);
        s.shapes[..n].copy_from_slice(&drawing.shapes[..n]);
        let (min, max) = (plane.within.min, plane.within.max);
        (s.plane, s.info, s.within) = (plane.from_picture, Vec4::new(strength, n as f32, plane.turn, plane.softly), Vec4::new(min.x, min.y, max.x, max.y));
        s.sides = plane.sides.map(|side| side.extend(0.0));
        let green = s.tints[Tint::Green as usize];
        s.tints[Tint::Flash as usize] = green.lerp(Vec4::ONE, drawing.flash.clamp(0.0, 1.0));
        FRAME_TINTS.iter().for_each(|&i| s.tints[i] = tinted(i, drawing.red, 0.0));
        (Tint::Health as usize..COLOURS).for_each(|i| s.tints[i] = tinted(i, false, drawing.flash));
    }
}

/// How a shape is to be painted: its paint, its colour and how strong it is (0 to 1).
#[derive(Clone, Copy, Debug)]
pub(super) struct Pen {
    pub paint: Paint,
    pub tint: Tint,
    pub strength: f32,
}

impl Pen {
    /// Light of colour `tint`.
    pub(super) const fn light(tint: Tint) -> Pen {
        Pen { paint: Paint::Light, tint, strength: 1.0 }
    }

    /// The HUD's texts, in `tint`.
    pub(super) const fn text(tint: Tint) -> Pen {
        Pen { paint: Paint::Text, tint, strength: 1.0 }
    }

    /// The same, `by` as strong.
    pub(super) fn times(self, by: f32) -> Pen {
        Pen { strength: self.strength * by, ..self }
    }

    /// The same with another paint.
    pub(super) fn with(self, paint: Paint) -> Pen {
        Pen { paint, ..self }
    }
}

/// How far a letter's dark edge reaches, of its height (play_text.rs draws the HUD's texts with one of 1 atlas pixel, and capitals are 16).
const TEXT_EDGE: f32 = 1.0 / 16.0;
/// How far apart the figures of a rolling number are, up and down, of their height: **our own**, clear of each other in the window they roll past.
const ROLL_PITCH: f32 = 1.5;
/// The last share of the way to the next whole number in which its figures roll there: **our own**. A number that rolled all the way would never
/// stand still to be read.
const ROLL_SHARE: f32 = 0.35;
/// How far round a shape its light is worked out (units): at that a glow is 0.0003 of the light it is of (src/hud_shapes.wgsl `light`), which adds a
/// fifth of one of a pixel's 255 levels to a black picture. The shade of a bar's frame ends sooner.
const GLOWS: f32 = 12.0;

/// A piece's shapes as they are put down, the later over the earlier, in units of the 480-line screen on the piece's plane, x to the right and y down.
#[derive(Default, Debug, PartialEq)]
pub(super) struct Drawing {
    shapes: Vec<Shape>,
    /// how far toward white `Tint::Flash` and the health bar's fill are (0 to 1)
    pub flash: f32,
    /// whether its bar frames are in the red of the game's low blink
    pub red: bool,
}

impl Drawing {
    /// Puts down a shape, but not one too faint to see. `on`: what it takes up with its glow.
    #[allow(clippy::too_many_arguments)]
    fn put(&mut self, form: Form, pen: Pen, at: Vec4, size: Vec4, band: Option<(f32, f32)>, more: f32, on: Rect) {
        let (lo, hi) = band.unwrap_or((0.0, 0.0));
        let on = if band.is_some() { on.intersect(Rect { min: Vec2::new(on.min.x, lo), max: Vec2::new(on.max.x, hi) }) } else { on };
        if pen.strength <= 0.002 || on.is_empty() {
            return;
        }
        debug_assert!(self.shapes.len() < MOST, "a piece of over {MOST} shapes");
        let round = on.center().extend(on.half_size().x).extend(on.half_size().y);
        self.shapes.push(Shape { at, size, look: Vec4::new(pen.strength, lo, hi, more), round, form: UVec4::new(form as u32, pen.paint as u32, pen.tint as u32, 0) });
    }

    /// A line from `a` to `b`, `half` wide to either side, its ends square.
    pub(super) fn line(&mut self, a: Vec2, b: Vec2, half: f32, pen: Pen) {
        self.dashes(a, b, half, (0.0, 0.0), pen);
    }

    /// The same in dashes `dash` long with `gap` between them.
    pub(super) fn dashes(&mut self, a: Vec2, b: Vec2, half: f32, (dash, gap): (f32, f32), pen: Pen) {
        self.put(Form::Line, pen, Vec4::new(a.x, a.y, b.x, b.y), Vec4::new(half, dash, gap, 0.0), None, 1.0, Rect::from_corners(a, b).inflate(half + GLOWS));
    }

    /// A box round `at`, `half` to either side, its corners cut off by `cut` (top left, top right, bottom right, bottom left).
    pub(super) fn boxed(&mut self, at: Vec2, half: Vec2, cut: [f32; 4], pen: Pen) {
        self.put(Form::Box, pen, Vec4::new(at.x, at.y, half.x, half.y), Vec4::from_array(cut), None, 1.0, round(at, half));
    }

    /// The outline of the game's bar frame round `at`, `half` to either side: its end pieces `block` long and `rise` further out, `cut` of its lower
    /// right corner cut off. For a frame of light, whose fine line a bar this thin has no room for.
    pub(super) fn framed(&mut self, at: Vec2, half: Vec2, (block, rise, cut): (f32, f32, f32), pen: Pen) {
        self.put(Form::Frame, pen, Vec4::new(at.x, at.y, half.x, half.y), Vec4::new(block, rise, cut, 0.0), None, 0.0, round(at, half + rise));
    }

    /// An arrowhead with its point at `at`, pointing along `way`, `long` long and `half` wide to either side at its foot.
    pub(super) fn arrow(&mut self, at: Vec2, way: Vec2, long: f32, half: f32, pen: Pen) {
        self.put(Form::Arrow, pen, Vec4::new(at.x, at.y, way.x, way.y), Vec4::new(long, half, 0.0, 0.0), None, 1.0, round(at, Vec2::splat(long + half)));
    }

    /// `text` with its baseline at `at`, which it stands left of, right of or round by `across`, its capitals `cap` high. Drawn only between
    /// `band`'s heights, if any (it fades out over them).
    pub(super) fn write(&mut self, letters: &Letters, text: &str, at: Vec2, cap: f32, across: Across, pen: Pen, band: Option<(f32, f32)>) {
        let scale = cap / letters.cap;
        let mut x = at.x - letters.measure(text) * scale * match across { Across::Left => 0.0, Across::Centre => 0.5, Across::Right => 1.0 };
        for c in text.chars() {
            let Some(cell) = letters.cells.get(&c) else { continue };
            x += cell.offset * scale;
            self.letter(letters, cell, Vec2::new(x, at.y), scale, pen, band);
            x += cell.advance * scale;
        }
    }

    /// The letter of `cell` with its pen at `at` on its baseline, `scale` units to a texel of the font.
    fn letter(&mut self, letters: &Letters, cell: &Cell, at: Vec2, scale: f32, pen: Pen, band: Option<(f32, f32)>) {
        let corner = at - Vec2::new(PAD as f32, PAD as f32 + letters.base) * scale;
        let (from, size) = (cell.on_sheet.min, cell.on_sheet.size());
        let more = if pen.paint == Paint::Text { TEXT_EDGE * letters.cap * scale } else { 1.0 };
        // (its cell is all of it: its light ends there, and its shadow before)
        let on = Rect { min: corner, max: corner + size * scale / FINER as f32 };
        self.put(Form::Letter, pen, Vec4::new(corner.x, corner.y, scale, 0.0), Vec4::new(from.x, from.y, size.x, size.y), band, more, on);
    }

    /// The whole number `value` is over, `least` figures long at least, its figures rolling to the next one's as the value comes up to it, as a
    /// counter's do (`ROLL_SHARE`); past `last`, if any, it goes on from 0. The figures stand in even places round, left of or right of `at`, on the
    /// baseline there; those that roll come from under it and go out over it, between `band`'s heights.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn roll(&mut self, letters: &Letters, value: f32, least: usize, last: Option<u32>, at: Vec2, cap: f32, across: Across, pen: Pen, band: (f32, f32)) {
        let (now, next, t) = rolling(value, last);
        let (a, b) = (format!("{now:0least$}"), format!("{next:0least$}"));
        let places = a.len().max(b.len());
        let scale = cap / letters.cap;
        let wide = letters.figure * scale;
        let left = at.x - wide * places as f32 * match across { Across::Left => 0.0, Across::Centre => 0.5, Across::Right => 1.0 };
        let figure = |s: &str, i: usize| (i + s.len()).checked_sub(places).and_then(|i| s.as_bytes().get(i)).map(|&b| b as char);
        for i in 0..places {
            let x = left + wide * (i as f32 + 0.5);
            let (a, b) = (figure(&a, i), figure(&b, i));
            let still = a == b || t <= 0.0;
            for (c, off) in [(a, if still { 0.0 } else { -t }), (b.filter(|_| !still), 1.0 - t)] {
                let Some(cell) = c.and_then(|c| letters.cells.get(&c)) else { continue };
                let ink = (cell.on_sheet.width() / FINER as f32 - 2.0 * PAD as f32) * scale;
                self.letter(letters, cell, Vec2::new(x - ink * 0.5, at.y + off * cap * ROLL_PITCH), scale, pen, (!still).then_some(band));
            }
        }
    }

    /// The game's bar frame bent round an arc about `at` of radius `r`, `angle` long (radians) with its middle level with `at`, to the right or
    /// (`left`) to the left; `half`: its half width; `open`: its channel's; filled as the stamina bar is, `share` of the way from its foot.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn bent(&mut self, at: Vec2, r: f32, angle: f32, left: bool, half: f32, open: f32, share: f32) {
        let pen = Pen { paint: Paint::Bar, tint: Tint::Stamina, strength: 1.0 };
        let on = round(at, Vec2::splat(r + half));
        self.put(Form::Bent, pen, Vec4::new(at.x, at.y, r, if left { -1.0 } else { 1.0 }), Vec4::new(angle, half, open, 0.0), None, share.clamp(0.0, 1.0), on);
    }

    /// The same laid straight round `at`, `half` to either side of it, with a pane of dark glass in it to write on: `block`: how long its end pieces
    /// are; `cut`: how much of its lower right corner is cut off; `rim`: how far in from its ends and from its long sides the glass is.
    pub(super) fn pane(&mut self, at: Vec2, half: Vec2, block: f32, cut: f32, rim: Vec2) {
        let pen = Pen { paint: Paint::Bar, tint: Tint::Stamina, strength: 1.0 };
        self.put(Form::Box, pen, Vec4::new(at.x, at.y, half.x, half.y), Vec4::new(block, cut, rim.x, half.y - rim.y), None, -1.0, round(at, half));
    }

    /// The same with a channel in it, `inset` in from its ends and `open` to either side of its middle, filled as the health bar is, `share` of the way
    /// from its left.
    pub(super) fn barred(&mut self, at: Vec2, half: Vec2, (block, cut): (f32, f32), (inset, open): (f32, f32), share: f32) {
        let pen = Pen { paint: Paint::Bar, tint: Tint::Health, strength: 1.0 };
        self.put(Form::Box, pen, Vec4::new(at.x, at.y, half.x, half.y), Vec4::new(block, cut, inset, open), None, share.clamp(0.0, 1.0), round(at, half));
    }
}

/// What a shape `half` to either side of `at` takes up with its glow (`GLOWS`).
fn round(at: Vec2, half: Vec2) -> Rect {
    Rect::from_center_half_size(at, half + GLOWS)
}

#[cfg(test)]
impl Drawing {
    /// How many shapes it has.
    pub(super) fn count(&self) -> usize {
        self.shapes.len()
    }

    /// The corners of what its shapes take up without their glow: a line's ends, a box's and a letter's corners, those of the box an arrow is in.
    pub(super) fn corners(&self) -> Vec<Vec2> {
        self.shapes.iter().flat_map(|s| {
            let (at, more) = (s.at.xy(), s.at.zw());
            let (a, b) = match s.form.x {
                f if f == Form::Line as u32 => (at, more),
                f if f == Form::Letter as u32 => (at + PAD as f32 * s.at.z, at + (s.size.zw() / FINER as f32 - PAD as f32) * s.at.z),
                f if f == Form::Box as u32 || f == Form::Frame as u32 => (at - more, at + more),
                f if f == Form::Arrow as u32 => {
                    let (foot, side) = (at - more * s.size.x, more.perp() * s.size.y);
                    (at.min(foot - side).min(foot + side), at.max(foot - side).max(foot + side))
                }
                _ => (at, at),
            };
            [a, b, Vec2::new(a.x, b.y), Vec2::new(b.x, a.y)]
        }).collect()
    }

    /// Its lines: their two ends, and how strong they are.
    pub(super) fn lines(&self) -> Vec<(Vec2, Vec2, f32)> {
        self.shapes.iter().filter(|s| s.form.x == Form::Line as u32).map(|s| (s.at.xy(), s.at.zw(), s.look.x)).collect()
    }
}

/// `value` as a counter shows it (`Drawing::roll`): the whole number it is over, the next one (0 past `last`), and how far its figures have rolled from
/// the one to the other (0 to 1): still but for the last `ROLL_SHARE` of the way, and eased.
fn rolling(value: f32, last: Option<u32>) -> (u32, u32, f32) {
    let v = value.max(0.0);
    let wrap = |n: u32| last.map_or(n, |last| n % (last + 1));
    let n = v.floor();
    let t = ((v - n - (1.0 - ROLL_SHARE)) / ROLL_SHARE).clamp(0.0, 1.0);
    (wrap(n as u32), wrap(n as u32 + 1), t * t * (3.0 - 2.0 * t))
}

/// The value nearest to `value` whose figures stand still (`rolling`): itself, or, where they would stand half rolled, the end of the way they are nearer to.
pub(super) fn settled(value: f32) -> f32 {
    let n = value.floor();
    let on = value - n - (1.0 - ROLL_SHARE);
    if on <= 0.0 { value } else if on < ROLL_SHARE * 0.5 { n + 1.0 - ROLL_SHARE } else { n + 1.0 }
}

/// The letters the pieces have (`Letters::read`): the figures, and what the pilot's HUD has in words (play_flight_hud.rs).
const LETTERS: &str = "0123456789/ACDEHILMNOPRSTUVWacehikmoprtu ";
/// The texels round a letter's cell on the sheet, of the font's (src/hud_shapes.wgsl `REACH`): how far from its edge its distances go, and its glow with them.
const PAD: usize = 8;
/// How many texels of the sheet there are to one of the font's, each way: at 2160 lines the biggest figures, 14.5 units high, are 65 pixels, and
/// their 16 texels 64.
const FINER: usize = 4;
/// The sheet's width (texels).
const SHEET: usize = 1024;

/// A letter on the sheet: its cell there (texels), and how far the pen goes before and after it (the font's texels).
#[derive(Clone, Copy, Debug)]
struct Cell {
    on_sheet: Rect,
    offset: f32,
    advance: f32,
}

/// The game's letters as distances from their edges (see the module notes), and their measures in the font's texels: how high its capitals are, how
/// far under a cell's top its baseline is, and how wide its widest figure is with its room.
pub(super) struct Letters {
    sheet: Handle<Image>,
    cells: HashMap<char, Cell>,
    cap: f32,
    base: f32,
    figure: f32,
}

/// The letters while they are made (`Letters::begin`).
pub(super) struct Making(JoinHandle<Option<(Letters, Image)>>);

impl Making {
    /// The letters, waited for if they aren't made yet. None if the atlas couldn't be read.
    pub(super) fn done(self, images: &mut Assets<Image>) -> Option<Letters> {
        let (letters, sheet) = self.0.join().ok()??;
        Some(Letters { sheet: images.add(sheet), ..letters })
    }
}

impl Letters {
    /// `font`'s letters made on a thread of their own, from its atlas's picture `atlas`: it takes some 60 ms, a few frames.
    pub(super) fn begin(font: &'static Record, atlas: Image) -> Making {
        Making(std::thread::spawn(move || Letters::read(font, &atlas)))
    }

    /// `font`'s letters (`LETTERS`) and their sheet's picture, from its atlas's picture `atlas`. None if that can't be read.
    fn read(font: &Record, atlas: &Image) -> Option<(Letters, Image)> {
        let (w, px) = (atlas.width() as usize, atlas.data.as_ref()?);
        let ink = |x: usize, y: usize| px.get((y * w + x) * 4 + 3).map_or(0.0, |&a| a as f32 / 255.0);
        let (mut cells, mut sheet, mut at, mut row) = (HashMap::new(), Grid::new(SHEET, 0), (0, 0), 0);
        let (mut top, mut foot, mut figure) = (f32::MAX, 0.0f32, 0.0f32);
        for c in LETTERS.chars() {
            let &(x0, y0, x1, y1, offset, _, advance) = font.glyphs.get((c as u32).checked_sub(font.first)? as usize)?;
            let [x0, y0, x1, y1] = [x0, y0, x1, y1].map(|v| v.round().max(0.0) as usize);
            let (across, down) = (x1.saturating_sub(x0), y1.saturating_sub(y0));
            let mut cell = Grid::new(across + 2 * PAD, down + 2 * PAD);
            for (x, y) in (0..down).flat_map(|y| (0..across).map(move |x| (x, y))) {
                let a = ink(x0 + x, y0 + y);
                cell.v[(y + PAD) * cell.w + x + PAD] = a;
                // (the capitals' height and the baseline are the figure 1's own, which stands on the line and is as high as they are)
                if c == '1' && a > 0.5 {
                    (top, foot) = (top.min(y as f32), foot.max(y as f32 + 1.0));
                }
            }
            if c.is_ascii_digit() {
                figure = figure.max(offset as f32 + advance as f32);
            }
            let far = cell.finer(FINER).distances();
            if at.0 + far.w > SHEET {
                at = (0, at.1 + row);
                row = 0;
            }
            row = row.max(far.h);
            sheet.grow(at.1 + far.h);
            for y in 0..far.h {
                let to = (at.1 + y) * SHEET + at.0;
                sheet.v[to..to + far.w].copy_from_slice(&far.v[y * far.w..(y + 1) * far.w]);
            }
            let min = Vec2::new(at.0 as f32, at.1 as f32);
            cells.insert(c, Cell { on_sheet: Rect { min, max: min + Vec2::new(far.w as f32, far.h as f32) }, offset: offset as f32, advance: advance as f32 });
            at.0 += far.w;
        }
        // (the distances, in samples, as the shader reads them: 0 to 1 for 2 of the font's texels inside the edge to `PAD` outside it)
        let data = sheet.v.iter().map(|d| ((d / FINER as f32 + 2.0) / (PAD as f32 + 2.0) * 255.0).round().clamp(0.0, 255.0) as u8).collect();
        let size = Extent3d { width: SHEET as u32, height: sheet.h as u32, depth_or_array_layers: 1 };
        let mut image = Image::new(size, TextureDimension::D2, data, TextureFormat::R8Unorm, bevy::asset::RenderAssetUsages::default());
        image.sampler = bevy::image::ImageSampler::linear();
        Some((Letters { sheet: Handle::default(), cells, cap: foot - top, base: foot, figure }, image))
    }

    /// Letters with nothing on their sheet, each 8 texels wide and 16 high: for the tests of what is drawn with them.
    #[cfg(test)]
    pub(super) fn blank() -> Letters {
        let (w, h) = (((8 + 2 * PAD) * FINER) as f32, ((16 + 2 * PAD) * FINER) as f32);
        let cell = |i: usize| Cell { on_sheet: Rect::new(w * i as f32, 0.0, w * (i + 1) as f32, h), offset: 0.0, advance: 8.0 };
        Letters { sheet: Handle::default(), cells: LETTERS.chars().enumerate().map(|(i, c)| (c, cell(i))).collect(), cap: 16.0, base: 16.0, figure: 8.0 }
    }

    /// How far `text` moves the pen (the font's texels).
    fn measure(&self, text: &str) -> f32 {
        text.chars().filter_map(|c| self.cells.get(&c)).map(|c| c.offset + c.advance).sum()
    }

    /// How wide `text` is with its capitals `cap` high.
    pub(super) fn wide(&self, text: &str, cap: f32) -> f32 {
        self.measure(text) * cap / self.cap
    }
}

/// A picture of one number a texel, row by row.
struct Grid {
    w: usize,
    h: usize,
    v: Vec<f32>,
}

impl Grid {
    /// An empty one: 0 all over, or, for the sheet's, as far from a letter as its texels say.
    fn new(w: usize, h: usize) -> Grid {
        Grid { w, h, v: vec![0.0; w * h] }
    }

    /// Made as high as `h` rows at least, the new ones far from any letter.
    fn grow(&mut self, h: usize) {
        self.h = self.h.max(h);
        self.v.resize(self.w * self.h, (PAD * FINER) as f32);
    }

    /// The value at a texel, at the nearest one of the grid past its edges.
    fn at(&self, x: isize, y: isize) -> f32 {
        self.v[y.clamp(0, self.h as isize - 1) as usize * self.w + x.clamp(0, self.w as isize - 1) as usize]
    }

    /// `n` times as fine each way, by Catmull-Rom's curve through the texels' middles: smooth, and true to them.
    fn finer(&self, n: usize) -> Grid {
        let curve = |p: [f32; 4], t: f32| 0.5 * (2.0 * p[1] + (p[2] - p[0]) * t + (2.0 * p[0] - 5.0 * p[1] + 4.0 * p[2] - p[3]) * t * t + (3.0 * (p[1] - p[2]) + p[3] - p[0]) * t * t * t);
        let place = |i: usize| {
            let t = (i as f32 + 0.5) / n as f32 - 0.5;
            (t.floor() as isize, t - t.floor())
        };
        let mut wide = Grid::new(self.w * n, self.h);
        for (i, v) in wide.v.iter_mut().enumerate() {
            let ((x, t), y) = (place(i % (self.w * n)), (i / (self.w * n)) as isize);
            *v = curve([-1, 0, 1, 2].map(|k| self.at(x + k, y)), t);
        }
        let mut fine = Grid::new(wide.w, self.h * n);
        for (i, v) in fine.v.iter_mut().enumerate() {
            let (x, (y, t)) = ((i % wide.w) as isize, place(i / wide.w));
            *v = curve([-1, 0, 1, 2].map(|k| wide.at(x, y + k)), t);
        }
        fine
    }

    /// How far each texel is from the line where the values cross a half (texels, under 0 where they are over it). One close to the line knows by the values' own
    /// slope (`OWN` texels: a letter's edge is some four wide here), and with the way of the slope the point of the line it is nearest to; every other one is as
    /// far from the line as from that point of the nearest of those beside it.
    fn distances(&self) -> Grid {
        const OWN: f32 = 1.5;
        let place = |i: usize| ((i % self.w) as isize, (i / self.w) as isize);
        let slope = |x: isize, y: isize| Vec2::new(self.at(x + 1, y) - self.at(x - 1, y), self.at(x, y + 1) - self.at(x, y - 1)) * 0.5;
        let beside: Vec<Option<Vec2>> = (0..self.v.len()).map(|i| {
            let ((x, y), over) = (place(i), self.v[i] > 0.5);
            if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|&(a, b)| (self.at(x + a, y + b) > 0.5) == over) {
                return None;
            }
            let way = slope(x, y);
            Some(Vec2::new(x as f32, y as f32) + (way * (0.5 - self.v[i]) / way.length_squared().max(1e-6)).clamp_length_max(1.0))
        }).collect();
        let nearest = nearest(self.w, self.h, |i| beside[i].is_some());
        let v = (0..self.v.len()).map(|i| {
            let (x, y) = place(i);
            let far = beside[nearest[i]].map_or(1e3, |on| on.distance(Vec2::new(x as f32, y as f32)));
            let own = (0.5 - self.v[i]) / slope(x, y).length().max(1e-3);
            if own.abs() < OWN && far < OWN + 1.0 { own } else if self.v[i] > 0.5 { -far } else { far }
        }).collect();
        Grid { w: self.w, h: self.h, v }
    }
}

/// For each texel of a grid `w` wide and `h` high the nearest of those that `is` picks (any, if it picks none): Felzenszwalb and Huttenlocher's distance
/// transform, along the rows and then down the columns.
fn nearest(w: usize, h: usize, is: impl Fn(usize) -> bool) -> Vec<usize> {
    let (mut far, mut along, mut out) = (vec![0.0; w * h], vec![0; w * h], vec![0; w * h]);
    for y in 0..h {
        let row: Vec<f32> = (y * w..(y + 1) * w).map(|i| if is(i) { 0.0 } else { 1e9 }).collect();
        for (x, (d, at)) in lowest(&row).into_iter().enumerate() {
            (far[y * w + x], along[y * w + x]) = (d, y * w + at);
        }
    }
    for x in 0..w {
        let column: Vec<f32> = (0..h).map(|y| far[y * w + x]).collect();
        for (y, (_, at)) in lowest(&column).into_iter().enumerate() {
            out[y * w + x] = along[at * w + x];
        }
    }
    out
}

/// For each place of the line `f`, the least of its values with the square of the way there added, and which one it is: by the lower edge of the parabolas
/// that stand on them.
fn lowest(f: &[f32]) -> Vec<(f32, usize)> {
    // (the parabolas on the lower edge, and from where on each is)
    let (mut on, mut from): (Vec<usize>, Vec<f32>) = (vec![0], vec![f32::NEG_INFINITY]);
    let meet = |a: usize, b: usize| ((f[b] + (b * b) as f32) - (f[a] + (a * a) as f32)) / (2 * (b - a)) as f32;
    for q in 1..f.len() {
        while on.len() > 1 && meet(on[on.len() - 1], q) <= from[from.len() - 1] {
            on.pop();
            from.pop();
        }
        from.push(meet(on[on.len() - 1], q));
        on.push(q);
    }
    let mut k = 0;
    (0..f.len()).map(|q| {
        while k + 1 < on.len() && from[k + 1] <= q as f32 {
            k += 1;
        }
        let d = q as f32 - on[k] as f32;
        (d * d + f[on[k]], on[k])
    }).collect()
}

/// The pieces' schedule, run after `PostUpdate`, so that a piece is drawn in the frame as whatever ran in that left it (`plugin`).
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct PiecesUpdate;

/// bevy's own two systems for the pieces, each in the schedule bevy's plugin made for it (`plugin`).
#[derive(Resource)]
struct Keepers(Vec<Schedule>);

/// Runs them: the pieces nobody holds any more go, and the renderer hears of the new ones and the changed.
fn keep(world: &mut World) {
    world.resource_scope(|world, mut keepers: Mut<Keepers>| keepers.0.iter_mut().for_each(|schedule| schedule.run(world)));
}

/// The material, and its shader. For every kind of asset bevy puts a system in `PreUpdate` and one in `PostUpdate`, and one more in a schedule
/// moves others in it that have nothing to do with it (play_determinism.rs `SCHEDULE_DUMP`). So those two schedules are out of the way
/// while bevy's plugin adds its systems, which then run in one of their own (`PiecesUpdate`): the others keep their order.
pub fn plugin(app: &mut App) {
    app.world_mut().resource_mut::<Assets<Shader>>().insert(&SHADER, Shader::from_wgsl(include_str!("../hud_shapes.wgsl"), file!()));
    let take = |app: &mut App| -> Vec<Schedule> {
        let mut schedules = app.world_mut().resource_mut::<Schedules>();
        [PreUpdate.intern(), PostUpdate.intern()].into_iter().filter_map(|label| schedules.remove(label)).collect()
    };
    let others = take(app);
    app.add_plugins(UiMaterialPlugin::<Piece>::default());
    let mut own = take(app);
    own.iter_mut().for_each(|schedule| { schedule.set_executor_kind(ExecutorKind::SingleThreaded); });
    for schedule in others {
        app.world_mut().resource_mut::<Schedules>().insert(schedule);
    }
    app.insert_resource(Keepers(own)).init_schedule(PiecesUpdate).add_systems(PiecesUpdate, keep);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(PostUpdate, PiecesUpdate);
}

#[cfg(test)]
mod tests {
    use super::super::interior_build::testing;
    use super::*;

    /// The shader (src/hud_shapes.wgsl) has room for as many colours, shapes and sides as there are here.
    #[test]
    fn the_shader_has_the_same_room() {
        let shader = include_str!("../hud_shapes.wgsl");
        assert!(shader.contains(&format!("tints: array<vec4<f32>, {COLOURS}>")) && shader.contains(&format!("shapes: array<Shape, {MOST}>")));
        assert!(shader.contains(&format!("sides: array<vec4<f32>, {SIDES}>")) && shader.contains(&format!("i < {SIDES}u")));
        for (name, form) in [("LINE", Form::Line), ("BOX", Form::Box), ("LETTER", Form::Letter), ("ARROW", Form::Arrow), ("BENT", Form::Bent), ("FRAME", Form::Frame)] {
            assert!(shader.contains(&format!("const {name}: u32 = {}u;", form as u32)), "{name}");
        }
        for (name, paint) in [("LIGHT", Paint::Light), ("LIGHT_FRAME", Paint::LightFrame), ("INK", Paint::Ink), ("TEXT", Paint::Text), ("PLATE", Paint::Plate), ("BAR", Paint::Bar)] {
            assert!(shader.contains(&format!("const {name}: u32 = {}u;", paint as u32)), "{name}");
        }
        assert!(shader.contains(&format!("const TIP: u32 = {}u;", Tint::Tip as u32)) && shader.contains(&format!("const REACH: f32 = {PAD}.0;")));
        assert!(shader.contains(&format!("const STAMINA: u32 = {}u;", Tint::Stamina as u32)) && Tint::Health as usize + 4 == COLOURS);
        let named = ["EDGE", "EDGE_LIT", "NAVY", "BODY", "LIP", "BODY_FAR"];
        assert!(named.iter().zip(FRAME_TINTS).all(|(name, i)| shader.contains(&format!("const {name}: u32 = {i}u;"))));
    }

    /// The health bar's fill goes to white at a hit and the frame red in the low blink, as the game's bar does; the rest stays as it is.
    #[test]
    fn a_hit_and_the_low_blink_tint_the_bar() {
        let letters = Letters { sheet: default(), cells: default(), cap: 16.0, base: 0.0, figure: 10.0 };
        let (mut piece, plain) = (Piece::new(&letters), Piece::new(&letters).sheet.tints);
        let mut draw = |flash, red| {
            piece.draw(&Drawing { flash, red, ..default() }, &Plane::default(), 1.0);
            piece.sheet.tints
        };
        assert_eq!(draw(0.0, false), plain);
        let hit = draw(1.0, false);
        assert!((0..COLOURS).all(|i| hit[i] == if i >= Tint::Health as usize || i == Tint::Flash as usize { Vec4::ONE } else { plain[i] }));
        let low = draw(0.0, true);
        assert!((0..COLOURS).all(|i| if FRAME_TINTS.contains(&i) { low[i].x > 4.0 * low[i].y && low[i].z == 0.0 } else { low[i] == plain[i] }));
        assert_eq!(draw(0.0, false), plain);
    }

    /// The plugin leaves the other systems' schedules as they are, and the pieces are still looked after: the renderer hears of a new one in the
    /// frame it is made in, and one nobody holds any more is gone in the next.
    #[test]
    fn the_pieces_are_looked_after_in_a_schedule_of_their_own() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<Shader>().init_asset::<Image>();
        let systems = |app: &App| [PreUpdate.intern(), PostUpdate.intern()].map(|label| app.get_schedule(label).map(|s| s.graph().systems().count()));
        let before = systems(&app);
        plugin(&mut app);
        assert_eq!(systems(&app), before);
        let letters = Letters { sheet: default(), cells: default(), cap: 16.0, base: 0.0, figure: 10.0 };
        let piece = app.world_mut().resource_mut::<Assets<Piece>>().add(Piece::new(&letters));
        app.update();
        let told = app.world().resource::<Events<AssetEvent<Piece>>>();
        assert!(told.iter_current_update_events().any(|e| matches!(e, AssetEvent::Added { id } if *id == piece.id())));
        let id = piece.id();
        drop(piece);
        app.update();
        assert!(app.world().resource::<Assets<Piece>>().get(id).is_none());
    }

    /// A number's figures stand still until the last `ROLL_SHARE` of the way to the next one, then roll there, a heading's from 359 to 0; and one
    /// under 0 is 0.
    #[test]
    fn a_number_rolls_over_at_the_end() {
        assert_eq!(rolling(7.0, None), (7, 8, 0.0));
        assert_eq!(rolling(7.6, None), (7, 8, 0.0));
        let (now, next, t) = rolling(8.0 - ROLL_SHARE * 0.5, None);
        assert!((now, next) == (7, 8) && (t - 0.5).abs() < 1e-3, "{t}");
        let (now, next, t) = rolling(359.99, Some(359));
        assert!((now, next) == (359, 0) && t > 0.99, "{t}");
        assert_eq!(rolling(-0.4, None), (0, 1, 0.0));
        // (settled, no value's figures stand between two numbers, and none is a whole one off)
        for v in (0..800).map(|n| 355.0 + n as f32 * 0.01) {
            let (got, (.., t)) = (settled(v), rolling(settled(v), Some(359)));
            assert!((got - v).abs() <= ROLL_SHARE * 0.5 + 1e-3 && !(0.001..0.999).contains(&t), "{v}: {got}, {t}");
        }
        // (two figures of three roll from 19 to 20, each to one of its own)
        let l = Letters::blank();
        let count = |value: f32, least: usize| {
            let mut d = Drawing::default();
            d.roll(&l, value, least, None, Vec2::ZERO, 10.0, Across::Left, Pen::text(Tint::Pale), (-9.0, 2.0));
            d.count()
        };
        assert_eq!([count(19.0, 1), count(19.9, 1), count(19.9, 3), count(9.9, 1), count(18.9, 1)], [2, 4, 5, 3, 3]);
    }

    /// Text stands left of, round or right of its place, its capitals as high as asked, and is drawn letter by letter; one too faint isn't.
    #[test]
    fn text_stands_where_it_is_put() {
        let l = Letters::blank();
        let left = |across: Across, strength: f32| {
            let mut d = Drawing::default();
            d.write(&l, "HULL", Vec2::new(100.0, 50.0), 8.0, across, Pen::light(Tint::Green).times(strength), None);
            d.shapes.iter().map(|s| s.at.x + PAD as f32 * 0.5).collect::<Vec<f32>>()
        };
        assert_eq!(l.wide("HULL", 8.0), 16.0);
        assert_eq!(left(Across::Left, 1.0), [100.0, 104.0, 108.0, 112.0]);
        assert_eq!((left(Across::Centre, 1.0)[0], left(Across::Right, 1.0)[0]), (92.0, 84.0));
        assert!(left(Across::Left, 0.0).is_empty());
    }

    /// Each shape is in the box it is looked for in (`Shape::round`) with room for its glow, a letter in its cell's, a rolling figure in the window it
    /// rolls past; and what a glow still is at the box's edge is a fifth of a level of 255 on black at most.
    #[test]
    fn a_shape_is_looked_for_where_it_is() {
        let (l, pen) = (Letters::blank(), Pen::light(Tint::Green));
        let mut d = Drawing::default();
        d.line(Vec2::new(10.0, 5.0), Vec2::new(-30.0, 8.0), 0.5, pen);
        d.dashes(Vec2::new(0.0, -5.0), Vec2::new(0.0, 80.0), 0.5, (5.0, 3.0), pen);
        d.boxed(Vec2::new(-160.0, 3.0), Vec2::new(18.0, 9.0), [3.0; 4], pen.with(Paint::LightFrame));
        d.framed(Vec2::new(40.0, 118.0), Vec2::new(29.0, 4.0), (6.4, 1.1, 3.4), pen);
        d.pane(Vec2::new(0.0, -197.0), Vec2::new(84.0, 8.5), 14.0, 6.0, Vec2::new(7.0, 3.6));
        d.barred(Vec2::new(-150.0, -197.0), Vec2::new(60.0, 8.5), (14.0, 6.0), (8.0, 2.7), 0.5);
        d.arrow(Vec2::new(7.0, 9.0), Vec2::X, 5.0, 3.6, pen);
        let glows = d.count();
        d.write(&l, "80", Vec2::new(100.0, 50.0), 8.0, Across::Left, pen, None);
        for (n, (s, corners)) in d.shapes.iter().zip(d.corners().chunks(4)).enumerate() {
            let room = if n < glows { GLOWS } else { PAD as f32 * 0.5 };
            let far = corners.iter().map(|p| (*p - s.round.xy()).abs() + room - s.round.zw()).fold(Vec2::MIN, Vec2::max);
            assert!(far.max_element() < 1e-3, "shape {n}, {far} out of its box: {s:?}");
        }
        let mut rolls = Drawing::default();
        rolls.roll(&l, 19.9, 1, None, Vec2::ZERO, 10.0, Across::Left, pen, (-9.0, 2.0));
        assert!(rolls.shapes.iter().all(|s| s.round.y - s.round.w >= -9.0 && s.round.y + s.round.w <= 2.0 && s.round.w > 0.0), "{rolls:?}");
        // (the shader's glow, and sRGB's slope at black)
        assert!(include_str!("../hud_shapes.wgsl").contains("let far = out / 1.5;"));
        assert!((-GLOWS / 1.5).exp() * 0.17 * 12.92 * 255.0 < 0.2);
    }

    /// The distances from a shape's edge (`Grid::distances`) are true to a twentieth of a texel close to it, which is what the letters are cut out by, and to half of
    /// one further off, where only their glow and their dark rim are: a disc's, its edge as soft as a letter's is once it is four times as fine. And
    /// `lowest` is the least of all the parabolas.
    #[test]
    fn distances_are_true() {
        let (at, r) = (Vec2::new(24.3, 23.6), 11.4);
        let mut g = Grid::new(48, 48);
        for i in 0..g.v.len() {
            let p = Vec2::new((i % 48) as f32 + 0.5, (i / 48) as f32 + 0.5);
            g.v[i] = (0.5 + (r - p.distance(at)) / FINER as f32).clamp(0.0, 1.0);
        }
        for (i, d) in g.distances().v.iter().enumerate() {
            let true_one = Vec2::new((i % 48) as f32 + 0.5, (i / 48) as f32 + 0.5).distance(at) - r;
            assert!((d - true_one).abs() < if true_one.abs() < 1.0 { 0.05 } else { 0.6 }, "{d}, not {true_one}");
        }
        let f: Vec<f32> = (0..40).map(|i| ((i * 37 + 11) % 23) as f32 * 3.0).collect();
        for (q, (got, at)) in lowest(&f).into_iter().enumerate() {
            let there = |i: usize| (q as f32 - i as f32).powi(2) + f[i];
            let want = (0..f.len()).map(there).fold(f32::MAX, f32::min);
            assert!((got - want).abs() < 1e-3 && (there(at) - want).abs() < 1e-3, "{q}: {got} at {at}, not {want}");
        }
    }

    /// The picture made finer (`Grid::finer`) keeps a flat one flat and a straight slope straight.
    #[test]
    fn finer_is_true_to_the_picture() {
        let mut g = Grid::new(12, 6);
        for i in 0..g.v.len() {
            g.v[i] = (i % 12) as f32 * 0.25 + (i / 12) as f32 * 0.5;
        }
        let f = g.finer(4);
        assert_eq!((f.w, f.h), (48, 24));
        for (x, y) in (8..40).flat_map(|x| (8..16).map(move |y| (x, y))) {
            let want = ((x as f32 + 0.5) / 4.0 - 0.5) * 0.25 + ((y as f32 + 0.5) / 4.0 - 0.5) * 0.5;
            assert!((f.v[y * f.w + x] - want).abs() < 1e-4, "{x} {y}");
        }
    }

    /// The game's letters (the player's files, else skipped): every one the pieces have is on the sheet, their capitals 16 texels high on a line 21 under
    /// their cells' tops, as wide together as the font's own record has them, and with its middle inside its edge and its corner outside.
    #[test]
    fn the_games_letters_are_read() {
        let Some((mut game, dir)) = testing::data() else { return };
        let font = &super::super::fonts::BODY16;
        game.load_textures_for(&dir, "common", font.atlas);
        let Some((w, h, px)) = game.texture_rgba(font.atlas) else { panic!("no atlas") };
        let size = Extent3d { width: w, height: h, depth_or_array_layers: 1 };
        let atlas = Image::new(size, TextureDimension::D2, px, TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::default());
        let mut images = Assets::<Image>::default();
        let begun = std::time::Instant::now();
        let l = Letters::begin(font, atlas).done(&mut images).expect("the letters");
        println!("{} letters in {:.1} ms", l.cells.len(), begun.elapsed().as_secs_f32() * 1e3);
        assert_eq!((l.cap, l.base, l.cells.len()), (16.0, 21.0, LETTERS.chars().count()));
        for text in ["0123456789", "HOVER ASSIST", "km/h"] {
            assert_eq!(l.measure(text), font.measure(text), "{text}");
        }
        let sheet = images.get(&l.sheet).unwrap();
        let at = |x: f32, y: f32| sheet.data.as_ref().unwrap()[y as usize * SHEET + x as usize] as f32 / 255.0 * (PAD as f32 + 2.0) - 2.0;
        // (an H's left stroke at half its height, and the cell's corner, far off)
        let c = l.cells[&'H'].on_sheet;
        let row = c.min.y + (PAD as f32 + l.base - l.cap * 0.25) * FINER as f32;
        let inside = (c.min.x as usize..c.max.x as usize).map(|x| at(x as f32, row)).fold(f32::MAX, f32::min);
        assert!(inside < -0.5 && at(c.min.x, c.min.y) > 4.0, "{inside} {}", at(c.min.x, c.min.y));
        assert!(sheet.height() <= 2048, "{}", sheet.height());
    }
}
