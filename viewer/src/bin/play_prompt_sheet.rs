//! The key and mouse prompt sheet (#459, part of #455): a PNG that lays the demo's candidate
//! styles for a key or a mouse button beside the game's pad glyphs, for the product owner to
//! choose from. The original has no key or mouse prompt (Xbox only), so the demo needs a style of
//! its own; the choice is made here, before the prompts are built on it (#455's prompt tickets #460-#463).
//! Demo tooling, not the game: nothing on the sheet is the game's own but the pad glyphs, the
//! fonts and the colours it is set beside.
//!
//! `BF_PROMPT_SHEET=<file.png>` (a hook of `bf_play`, read before the window opens: no window, no
//! map) reads the game's data, draws the sheet and exits. `BF_PROMPT_SHEET_SCALE=<n>` is the
//! pixels a screen unit is drawn with (2 by default: the sheet is 3000-odd pixels tall at 2).
//!
//! What it draws, on a dark and on a bright background (the HUD sits over the world, so a
//! prompt has to read over both):
//!  * the three whole lines of the ticket, "Press [Esc] for game options.", "Hold [E] to activate
//!    panel." (hint lines: the body font at 14 points) and "[Enter] Accept" (a legend: the body
//!    font at 12), in each candidate and with the game's pad glyph in the same place;
//!  * every key the demo binds, in each candidate, at the hint lines' size and at the legends';
//!  * the game's pad glyphs at both sizes, and decision 4 of the note (White and Black on a
//!    modern pad's LB and RB, START and BACK as Menu and View) drawn in each candidate beside
//!    the game's art.
//!
//! The candidates (the note's 3.4):
//!  * **outlined**: a rounded box drawn in code, its outline and its name in the line's own
//!    colour, over the game's shadow (one unit down and right);
//!  * **filled**: the same box filled in the line's colour, the name in the shadow's dark;
//!  * **bracketed**: the name in square brackets in the line's own words, no box.
//!
//! The pad glyphs and the words are the game's own cells, placed as the hint lines
//! (`triggers::hints::layout`) and the legends (`mission::endmenu::legend`) place them; the
//! sheet blends on the stored sRGB values as the console does (the demo's UI blends in linear
//! light and corrects for it: play_panels.rs `gamma_blend`). A cap is drawn in pixels from a
//! rounded box's distance, so at any scale it has clean edges; in the game it would be an image
//! made at start-up and nine-sliced (the note), whose edges the scale decides.

use std::collections::HashMap;
use std::path::PathBuf;

use bf_viewer::bf::character::Game;

use super::fonts::{self, Record};
use super::triggers::hints;
use super::triggers::panels;

/// A colour's red, green and blue, 0 to 1 (as stored: sRGB).
type Rgb = [f32; 3];

/// A colour from its bytes.
fn rgb(c: [u8; 3]) -> Rgb {
    [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
}

/// The file `BF_PROMPT_SHEET` names, if the hook is set.
pub fn requested() -> Option<PathBuf> {
    std::env::var("BF_PROMPT_SHEET").ok().filter(|s| !s.is_empty()).map(PathBuf::from)
}

/// The legends' words' colour, 153 209 251 (the menus' tip style h_e35bb628's second font; play_panels.rs,
/// `play_briefing.rs` TEXT_COLOUR).
const LEGEND_COLOUR: [u8; 3] = [153, 209, 251];
/// The legends' shadow: black, opaque, one unit down and right (the style's h_ed70ff4f,
/// 0 0 0 255: `mission::endmenu::legend` hands it to the record text).
const LEGEND_SHADOW: [u8; 3] = [0, 0, 0];
/// The hint lines' shadow share: half (FUN_000c99d0: alpha x 128; `hints::SHADOW_SHARE`).
const HINT_SHADOW_SHARE: f32 = 0.5;
/// A legend's icon pen from the item's corner (`panels::ICON_PEN`, a fit to take04: a half unit
/// left, one down).
const LEGEND_ICON_PEN: (f32, f32) = (-0.5, 1.0);
/// A legend's words start this far from its corner after a pad glyph: the 12-point icon's offset and
/// advance (1 + 17), as `mission::endmenu::legend` does (`LEGEND_WORD_IN`, 18). A cap gets the hint
/// lines' glyph gap (`hints::GLYPH_GAP`, 4) instead, in legends too: the game's disc carries its own
/// margin, so a drawn box needs one.
const LEGEND_WORD_IN: f32 = 18.0;
/// A cap's outline, in units: a unit and a quarter, as thick as the body font's strokes are at
/// 14 points (a guess, judged on the sheet).
const OUTLINE: f32 = 1.25;
/// The dark background: a night street's, and the bright: sand or snow in daylight (guesses:
/// the demo's maps run from one to the other, and the HUD has no panel behind its text).
const DARK_BG: [u8; 3] = [22, 26, 34];
const BRIGHT_BG: [u8; 3] = [208, 214, 204];
/// The sheet's own labels' colours on each background.
const LABEL_ON_DARK: [u8; 3] = [226, 230, 236];
const LABEL_ON_BRIGHT: [u8; 3] = [28, 32, 40];
/// A table row's pitch (units): the hint line's cell is 24 tall, a hint cap 20.
const ROW: f32 = 24.0;
/// The label column's width, and the margin round a panel.
const LABEL_W: f32 = 152.0;
const MARGIN: f32 = 12.0;

/// The icon font's arrows at 16 points, K left, M down, O right, Q up: the record 0x3c6920's
/// cells (read from default.xbe), in atlas pixels as `hints::ICON_GLYPHS` has them (x = u x 256,
/// y = v x 256 + 349), then the offset, width and advance.
const ARROWS16: [(char, f32, f32, f32, f32, i8, u8, u8); 4] = [
    ('K', 65.25, 393.17, 87.34, 415.26, 1, 21, 23),
    ('M', 108.42, 393.17, 127.50, 415.26, 3, 18, 21),
    ('O', 147.58, 393.17, 169.66, 415.26, 1, 21, 23),
    ('Q', 190.75, 393.17, 209.82, 415.26, 3, 18, 21),
];
/// The same at 12 points, the record 0x3c5fe8 (x = u x 128 - 1, y = v x 256 - 1, as
/// `panels::ICON12_GLYPHS`).
const ARROWS12: [(char, f32, f32, f32, f32, i8, u8, u8); 4] = [
    ('K', -1.0, 67.27, 16.13, 84.33, 1, 16, 17),
    ('M', 33.27, 67.27, 48.38, 84.33, 2, 14, 16),
    ('O', 65.52, 67.27, 82.66, 84.33, 1, 16, 17),
    ('Q', -1.0, 84.33, 14.12, 101.40, 2, 14, 16),
];

/// One texture of the game as texels (straight alpha, as `Game::texture_rgba` has them).
struct Atlas {
    w: i32,
    h: i32,
    px: Vec<u8>,
}

impl Atlas {
    /// A texel, the edge repeated outside the texture (the UI's sampler clamps).
    fn texel(&self, x: i32, y: i32) -> [f32; 4] {
        let (x, y) = (x.clamp(0, self.w - 1), y.clamp(0, self.h - 1));
        let i = (y * self.w + x) as usize * 4;
        [self.px[i] as f32 / 255.0, self.px[i + 1] as f32 / 255.0, self.px[i + 2] as f32 / 255.0, self.px[i + 3] as f32 / 255.0]
    }

    /// The texture sampled bilinearly at (u, v) in texel units (the UI's linear filter).
    fn sample(&self, u: f32, v: f32) -> [f32; 4] {
        let (fx, fy) = (u - 0.5, v - 0.5);
        let (x0, y0) = (fx.floor(), fy.floor());
        let (tx, ty) = (fx - x0, fy - y0);
        let (x0, y0) = (x0 as i32, y0 as i32);
        let (a, b, c, d) = (self.texel(x0, y0), self.texel(x0 + 1, y0), self.texel(x0, y0 + 1), self.texel(x0 + 1, y0 + 1));
        let mut out = [0.0; 4];
        for k in 0..4 {
            out[k] = (a[k] * (1.0 - tx) + b[k] * tx) * (1.0 - ty) + (c[k] * (1.0 - tx) + d[k] * tx) * ty;
        }
        out
    }
}

/// The picture being drawn: opaque pixels, `s` pixels to a screen unit, everything placed in
/// units from its top left.
struct Canvas {
    w: usize,
    h: usize,
    s: f32,
    px: Vec<Rgb>,
}

/// A shape's coverage at a point (units from its own origin): how much of the pixel the first
/// colour covers, how much the second (drawn over it).
type Cover<'a> = &'a dyn Fn(f32, f32) -> (f32, f32);

/// How much of a pixel a shape covers, from the signed distance (units, negative inside) of its
/// edge from the pixel's centre.
fn cov(d: f32, s: f32) -> f32 {
    (0.5 - d * s).clamp(0.0, 1.0)
}

/// The signed distance of (x, y) from a rounded box centred on the origin, half sizes (hw, hh),
/// corner radius r.
fn sd_rrect(x: f32, y: f32, hw: f32, hh: f32, r: f32) -> f32 {
    let (qx, qy) = (x.abs() - hw + r, y.abs() - hh + r);
    (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - r
}

/// The signed distance of (x, y) from the box x0..x1, y0..y1.
fn sd_box(x: f32, y: f32, x0: f32, y0: f32, x1: f32, y1: f32) -> f32 {
    let (cx, cy, hw, hh) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5, (x1 - x0) * 0.5, (y1 - y0) * 0.5);
    sd_rrect(x - cx, y - cy, hw, hh, 0.0)
}

impl Canvas {
    /// A blank canvas `w_units` x `h_units` of the screen's units, `s` pixels to a unit.
    fn new(w_units: f32, h_units: f32, s: f32) -> Self {
        let (w, h) = ((w_units * s).ceil() as usize, (h_units * s).ceil() as usize);
        Canvas { w, h, s, px: vec![[0.0; 3]; w * h] }
    }

    /// Blend `c` at `a` over the pixel (ix, iy) on the stored values, as the console does.
    fn put(&mut self, ix: i32, iy: i32, c: Rgb, a: f32) {
        if ix < 0 || iy < 0 || ix as usize >= self.w || iy as usize >= self.h || a <= 0.0 {
            return;
        }
        let p = &mut self.px[iy as usize * self.w + ix as usize];
        for k in 0..3 {
            p[k] = p[k] * (1.0 - a) + c[k] * a;
        }
    }

    /// A box of one colour, its edges on the pixel grid.
    fn fill(&mut self, x: f32, y: f32, w: f32, h: f32, c: Rgb, a: f32) {
        let (x0, y0, x1, y1) = ((x * self.s).round() as i32, (y * self.s).round() as i32, ((x + w) * self.s).round() as i32, ((y + h) * self.s).round() as i32);
        for iy in y0..y1 {
            for ix in x0..x1 {
                self.put(ix, iy, c, a);
            }
        }
    }

    /// A cell of an atlas (its corners `src` in atlas texels) stretched over the box (x, y, w,
    /// h) in units, tinted, as an `ImageNode` with a `rect` draws it.
    #[allow(clippy::too_many_arguments)]
    fn blit(&mut self, atlas: &Atlas, src: (f32, f32, f32, f32), x: f32, y: f32, w: f32, h: f32, tint: Rgb, alpha: f32) {
        let s = self.s;
        let (x0, y0, x1, y1) = ((x * s).floor() as i32, (y * s).floor() as i32, ((x + w) * s).ceil() as i32, ((y + h) * s).ceil() as i32);
        for iy in y0..y1 {
            for ix in x0..x1 {
                let (fx, fy) = ((ix as f32 + 0.5) / s - x, (iy as f32 + 0.5) / s - y);
                if fx < 0.0 || fy < 0.0 || fx >= w || fy >= h {
                    continue;
                }
                let t = atlas.sample(src.0 + fx / w * (src.2 - src.0), src.1 + fy / h * (src.3 - src.1));
                self.put(ix, iy, [t[0] * tint[0], t[1] * tint[1], t[2] * tint[2]], t[3] * alpha);
            }
        }
    }

    /// A shape of `cover`'s, in the box (x, y, w, h) round its origin at (x, y): the first
    /// colour where it covers by the first part, the second by the second.
    #[allow(clippy::too_many_arguments)]
    fn shape(&mut self, x: f32, y: f32, w: f32, h: f32, cover: Cover, c0: Rgb, c1: Rgb, alpha: f32) {
        let s = self.s;
        let (x0, y0, x1, y1) = (((x - 1.0) * s).floor() as i32, ((y - 1.0) * s).floor() as i32, ((x + w + 1.0) * s).ceil() as i32, ((y + h + 1.0) * s).ceil() as i32);
        for iy in y0..y1 {
            for ix in x0..x1 {
                let (u, v) = ((ix as f32 + 0.5) / s - x, (iy as f32 + 0.5) / s - y);
                let (a, b) = cover(u, v);
                self.put(ix, iy, c0, a * alpha);
                self.put(ix, iy, c1, b * alpha);
            }
        }
    }
}

/// A texture's pixels and a font record's cell metrics, gathered from the game data.
struct Fonts {
    atlases: HashMap<u32, Atlas>,
}

impl Fonts {
    /// The four atlases the sheet draws from (the body font's two, the icon font's two), read
    /// from the game data; an error if one isn't in it.
    fn new(game: &mut Game) -> Result<Self, String> {
        let mut atlases = HashMap::new();
        for id in [fonts::BODY12.atlas, fonts::BODY16.atlas, hints::ICON_ATLAS, panels::ICON12_ATLAS] {
            match game.texture_rgba(id) {
                Some((w, h, px)) => {
                    atlases.insert(id, Atlas { w: w as i32, h: h as i32, px });
                }
                None => return Err(format!("texture h_{id:08x} isn't in the game data")),
            }
        }
        Ok(Fonts { atlases })
    }

    /// An atlas by its texture name: `new` has checked every one the records and icon tables name
    /// (the body records are on h_e4e4d2f4 and h_f09bc36b, the icons on h_0b630034 and h_0e233fad).
    fn atlas(&self, id: u32) -> &Atlas {
        &self.atlases[&id]
    }

    /// A character's cell in a record (None out of its range).
    fn entry(rec: &Record, c: char) -> Option<&'static (f32, f32, f32, f32, i8, u8, u8)> {
        let code = (c as u32).checked_sub(rec.first)?;
        rec.glyphs.get(code as usize)
    }

    /// A line's ink, in units from its pen's start: the left edge of its first glyph and the
    /// right edge of its last (cells as `spawn_glyphs` draws them).
    fn ink(rec: &Record, text: &str) -> (f32, f32) {
        let (mut pen, mut left, mut right) = (0.0f32, f32::MAX, 0.0f32);
        for c in text.chars() {
            let Some(g) = Self::entry(rec, c) else { continue };
            if c != ' ' {
                left = left.min(pen + g.4 as f32);
                right = right.max(pen + g.4 as f32 + g.5 as f32);
            }
            pen += g.4 as f32 + g.6 as f32;
        }
        if left == f32::MAX { (0.0, 0.0) } else { (left, right) }
    }

    /// The vertical middle of a record's capitals' ink, in units below its text's `y` (measured
    /// on the atlas: the rows of 'H' with any real alpha).
    fn cap_mid(&self, rec: &Record) -> f32 {
        let g = Self::entry(rec, 'H').expect("H is in the body font");
        let a = self.atlas(rec.atlas);
        let (mut top, mut bottom) = (i32::MAX, i32::MIN);
        for row in g.1.floor() as i32..g.3.ceil() as i32 {
            if (g.0.floor() as i32..g.2.ceil() as i32).any(|x| a.texel(x, row)[3] > 0.5) {
                top = top.min(row);
                bottom = bottom.max(row);
            }
        }
        -0.5 + ((top as f32 - g.1) + (bottom as f32 + 1.0 - g.1)) * 0.5
    }

    /// A line of text in a record (the pen from `x`, the cell's top at `y`: cells (width + 1) x
    /// (line + 1) from the pen + offset less half a unit, FUN_000ccd20 as `spawn_glyphs`),
    /// over its shadow if it has one (colour and share; one unit down and right). Returns the
    /// pen's advance.
    #[allow(clippy::too_many_arguments)]
    fn text(&self, c: &mut Canvas, rec: &Record, text: &str, x: f32, y: f32, tint: Rgb, shadow: Option<(Rgb, f32)>) -> f32 {
        let a = self.atlas(rec.atlas);
        let mut width = 0.0;
        for pass in 0..2 {
            let (dx, colour, alpha) = match (pass, shadow) {
                (0, Some((sc, share))) => (1.0, sc, share),
                (0, None) => continue,
                _ => (0.0, tint, 1.0),
            };
            let mut pen = x + dx;
            for ch in text.chars() {
                let Some(&(u0, v0, u1, v1, offset, w, adv)) = Self::entry(rec, ch) else { continue };
                pen += offset as f32;
                if ch != ' ' {
                    c.blit(a, (u0.max(0.0), v0.max(0.0), u1, v1), pen - 0.5, y + dx - 0.5, w as f32 + 1.0, rec.line + 1.0, colour, alpha);
                }
                pen += adv as f32;
            }
            width = pen - (x + dx);
        }
        width
    }
}

/// A direction (the arrow keys).
#[derive(Clone, Copy)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    /// The icon font's letter of its arrow (K left, M down, O right, Q up).
    fn letter(self) -> char {
        match self {
            Dir::Left => 'K',
            Dir::Down => 'M',
            Dir::Right => 'O',
            Dir::Up => 'Q',
        }
    }

    /// A point of the pixel's frame in the frame of an up-pointing arrow, for an arrow pointing this way
    /// (a turn or a mirror: the arrow is symmetric).
    fn rotate(self, x: f32, y: f32) -> (f32, f32) {
        match self {
            Dir::Up => (x, y),
            Dir::Down => (-x, -y),
            Dir::Left => (y, x),
            Dir::Right => (-y, -x),
        }
    }
}

/// A mouse button of a drawn mouse.
#[derive(Clone, Copy, PartialEq)]
enum Button {
    Left,
    Right,
    Wheel,
}

/// What a key or button is drawn as inside a candidate's cap.
#[derive(Clone, Copy)]
enum Face {
    /// the key's name in the body font
    Label(&'static str),
    /// a triangle drawn in code
    Arrow(Dir),
    /// the icon font's own arrow, tinted
    FontArrow(Dir),
    /// a small mouse with one button marked (no cap, no brackets)
    Mouse(Button),
    /// the game's pad glyph, a letter of the icon font
    Pad(char),
}

/// A row of the key table: the sheet's name for it, how a cap draws it, and what the bracketed
/// text says (None: it has no bracketed form).
struct Key {
    name: &'static str,
    face: Face,
    bracket: Option<&'static str>,
}

const fn key(name: &'static str, face: Face, bracket: &'static str) -> Key {
    Key { name, face, bracket: Some(bracket) }
}

/// Every key and mouse button the demo binds (viewer/docs/play/README.md: E Q R G V Z B I C M H,
/// Tab, Space, Esc, Enter, Backspace, Shift, Ctrl, 1-4, the arrows, the two mouse buttons and the
/// wheel), then the arrows from the icon font and the mouse drawn, the two other ways the note's
/// 3.4 lists.
fn keys() -> Vec<Key> {
    let mut k = vec![];
    for l in ["E", "Q", "R", "G", "V", "Z", "B", "I", "C", "M", "H"] {
        k.push(key(l, Face::Label(l), match l {
            "E" => "[E]", "Q" => "[Q]", "R" => "[R]", "G" => "[G]", "V" => "[V]", "Z" => "[Z]", "B" => "[B]",
            "I" => "[I]", "C" => "[C]", "M" => "[M]", _ => "[H]",
        }));
    }
    k.extend([
        key("Tab", Face::Label("Tab"), "[Tab]"),
        key("Space", Face::Label("Space"), "[Space]"),
        key("Esc", Face::Label("Esc"), "[Esc]"),
        key("Enter", Face::Label("Enter"), "[Enter]"),
        key("Backspace", Face::Label("Backspace"), "[Backspace]"),
        key("Shift", Face::Label("Shift"), "[Shift]"),
        key("Ctrl", Face::Label("Ctrl"), "[Ctrl]"),
        key("1", Face::Label("1"), "[1]"),
        key("2", Face::Label("2"), "[2]"),
        key("3", Face::Label("3"), "[3]"),
        key("4", Face::Label("4"), "[4]"),
        key("Up (drawn)", Face::Arrow(Dir::Up), "[Up]"),
        key("Down (drawn)", Face::Arrow(Dir::Down), "[Down]"),
        key("Left (drawn)", Face::Arrow(Dir::Left), "[Left]"),
        key("Right (drawn)", Face::Arrow(Dir::Right), "[Right]"),
        key("Up (icon font)", Face::FontArrow(Dir::Up), "[Up]"),
        key("Down (icon font)", Face::FontArrow(Dir::Down), "[Down]"),
        key("Left (icon font)", Face::FontArrow(Dir::Left), "[Left]"),
        key("Right (icon font)", Face::FontArrow(Dir::Right), "[Right]"),
        key("Left mouse (name)", Face::Label("LMB"), "[LMB]"),
        key("Right mouse (name)", Face::Label("RMB"), "[RMB]"),
        key("Wheel (name)", Face::Label("Wheel"), "[Wheel]"),
    ]);
    k.extend([
        Key { name: "Left mouse (drawn)", face: Face::Mouse(Button::Left), bracket: None },
        Key { name: "Right mouse (drawn)", face: Face::Mouse(Button::Right), bracket: None },
        Key { name: "Wheel (drawn)", face: Face::Mouse(Button::Wheel), bracket: None },
    ]);
    k
}

/// The candidates (the note's 3.4).
#[derive(Clone, Copy, PartialEq)]
enum Style {
    Outlined,
    Filled,
    Bracketed,
}

/// The candidates in the sheet's column order, with their names on it.
const STYLES: [(Style, &str); 3] = [(Style::Outlined, "outlined cap"), (Style::Filled, "filled cap"), (Style::Bracketed, "bracketed")];

/// The two sizes a prompt has: a hint line's and a legend's.
#[derive(Clone, Copy, PartialEq)]
enum Size {
    Hint,
    Legend,
}

/// A size's numbers (their sources are in each field's note).
struct Look {
    size: Size,
    /// the body font: 14 points (hint lines, record 0x3c35a8) or 12 (legends, 0x3c2088)
    rec: &'static Record,
    /// the words' colour: c0 d7 ff, or 153 209 251
    text: Rgb,
    /// what a filled cap's name is in: the shadow's dark
    dark: Rgb,
    /// the shadow's colour and share
    shadow: (Rgb, f32),
    /// a cap's height: 20 for a hint line (the pitch; the 16-point disc is 22), 17 for a
    /// legend (the 12-point disc's cell is 17 tall in a 20-unit box: the ticket's limits)
    cap_h: f32,
    /// the cap's top below the line's text cell's top: so its middle is the pad glyph's middle
    /// (the hint disc: cell 3 down, 22 tall; the legend disc: 1 down, 17 tall)
    cap_top: f32,
    /// the room left and right of a name inside a cap (the demo's own, a guess judged on the sheet)
    pad_x: f32,
    /// the corner radius (the demo's own, a guess judged on the sheet)
    radius: f32,
}

impl Look {
    /// A hint line's numbers: the body font at 14 points, c0 d7 ff over 0a 0a 0a at half alpha
    /// (`hints::TEXT_COLOUR`, `SHADOW_COLOUR`), a cap 20 tall (the line pitch), 4 down. `pad_x` and
    /// `radius` are the demo's own choices (the game has no cap), judged on the sheet.
    fn hint() -> Self {
        Look { size: Size::Hint, rec: &fonts::BODY14, text: rgb(hints::TEXT_COLOUR), dark: rgb(hints::SHADOW_COLOUR),
               shadow: (rgb(hints::SHADOW_COLOUR), HINT_SHADOW_SHARE), cap_h: 20.0, cap_top: 4.0, pad_x: 6.0, radius: 4.5 }
    }

    /// A legend's numbers: the body font at 12 points, 153 209 251 over opaque black, a cap 17 tall
    /// (the 12-point disc's cell), 1 down. `pad_x` and `radius` are the demo's own choices.
    fn legend() -> Self {
        Look { size: Size::Legend, rec: &fonts::BODY12, text: rgb(LEGEND_COLOUR), dark: rgb(LEGEND_SHADOW), shadow: (rgb(LEGEND_SHADOW), 1.0),
               cap_h: 17.0, cap_top: 1.0, pad_x: 5.0, radius: 4.0 }
    }

    /// The icon font's cell for a letter at this size: its corners on the atlas, offset, width
    /// and advance.
    fn icon(&self, c: char) -> Option<(f32, f32, f32, f32, i8, u8, u8)> {
        let (table, arrows) = match self.size {
            Size::Hint => (&hints::ICON_GLYPHS[..], &ARROWS16),
            Size::Legend => (&panels::ICON12_GLYPHS[..], &ARROWS12),
        };
        table.iter().chain(arrows.iter()).find(|g| g.0 == c).map(|&(_, a, b, c, d, e, f, g)| (a, b, c, d, e, f, g))
    }

    /// The icon font's atlas at this size: h_0b630034 (16 points) or h_0e233fad (12).
    fn icon_atlas(&self) -> u32 {
        if self.size == Size::Hint { hints::ICON_ATLAS } else { panels::ICON12_ATLAS }
    }
}

/// What a prompt's pieces are (to lay a whole line).
enum Part {
    Words(&'static str),
    Key(Face, Option<&'static str>),
}

impl Fonts {
    /// The width an item takes at a size in a style: a cap's width, a bracketed name's, a mouse,
    /// the game's glyph's advance.
    fn item_w(&self, look: &Look, style: Style, face: Face, bracket: Option<&str>) -> f32 {
        match face {
            Face::Pad(c) => look.icon(c).map_or(0.0, |g| g.4 as f32 + g.6 as f32),
            Face::Mouse(_) => look.cap_h * 0.72,
            Face::Arrow(_) | Face::FontArrow(_) if style != Style::Bracketed => look.cap_h,
            _ if style == Style::Bracketed => bracket.map_or(0.0, |b| fonts_measure(look.rec, b)),
            Face::Label(s) => {
                let (l, r) = Self::ink(look.rec, s);
                (r - l + 2.0 * look.pad_x).max(look.cap_h).ceil()
            }
            _ => look.cap_h,
        }
    }

    /// An item at `x`, its line's text cell's top at `y`. Returns its width (`item_w`).
    #[allow(clippy::too_many_arguments)]
    fn item(&self, c: &mut Canvas, look: &Look, style: Style, face: Face, bracket: Option<&str>, x: f32, y: f32) -> f32 {
        let w = self.item_w(look, style, face, bracket);
        let (cap_y, cap_cy) = (y + look.cap_top, y + look.cap_top + look.cap_h * 0.5);
        // a pad glyph: the game's own cell (hint lines: FUN_000ca000 puts it 3 units down, a
        // 22-unit cell; legends: `panels::legend_icon`)
        if let Face::Pad(ch) = face {
            let Some((u0, v0, u1, v1, offset, gw, _)) = look.icon(ch) else { return w };
            let a = self.atlas(look.icon_atlas());
            match look.size {
                Size::Hint => c.blit(a, (u0, v0, u1, v1), x + offset as f32, y + hints::GLYPH_DROP, u1 - u0, hints::ICON_LINE + 1.0, [1.0; 3], 1.0),
                Size::Legend => c.blit(a, (u0.max(0.0), v0, u1, v1), x + LEGEND_ICON_PEN.0 + offset as f32, y + LEGEND_ICON_PEN.1, gw as f32 + 1.0,
                                       panels::ICON12_LINE + 1.0, [1.0; 3], 1.0),
            }
            return w;
        }
        if style == Style::Bracketed {
            if let Some(b) = bracket {
                self.text(c, look.rec, b, x, y, look.text, Some(look.shadow));
            }
            return w;
        }
        let filled = style == Style::Filled;
        let ink = if filled { look.dark } else { look.text };
        let (s, hw, hh, r) = (c.s, w * 0.5, look.cap_h * 0.5, look.radius);
        // the cap, a mouse or the arrow: the shadow's pass first (one unit down and right), then it
        let mouse = match face {
            Face::Mouse(b) => Some(b),
            _ => None,
        };
        // the shape of the box or of the mouse (a mouse has its body for a box, narrower)
        let (bw, bh) = (w, look.cap_h);
        let body = move |u: f32, v: f32| sd_rrect(u - bw * 0.5, v - bh * 0.5, hw, hh, if mouse.is_some() { bw * 0.45 } else { r });
        let cover = move |u: f32, v: f32| -> (f32, f32) {
            let d = body(u, v);
            let outer = cov(d, s);
            let inner = cov(d + OUTLINE, s);
            if let Some(b) = mouse {
                // the seam between the buttons and the palm, the split between the two buttons,
                // and the pressed button (or the wheel's slot)
                let seam_y = bh * 0.42;
                let seam = cov(sd_box(u, v, 0.0, seam_y - 0.5, bw, seam_y + 0.5), s).max(cov(sd_box(u, v, bw * 0.5 - 0.5, 0.0, bw * 0.5 + 0.5, seam_y), s));
                let pressed = match b {
                    Button::Left => cov(sd_box(u, v, 0.0, 0.0, bw * 0.5, seam_y), s),
                    Button::Right => cov(sd_box(u, v, bw * 0.5, 0.0, bw, seam_y), s),
                    Button::Wheel => cov(sd_rrect(u - bw * 0.5, v - bh * 0.2, 1.3, bh * 0.14, 1.3), s),
                };
                let marks = (seam.max(pressed)) * outer;
                if filled { (outer, marks) } else { ((outer - inner).max(0.0).max(marks), 0.0) }
            } else if filled {
                (outer, 0.0)
            } else {
                ((outer - inner).max(0.0), 0.0)
            }
        };
        let arrow = |dir: Dir| {
            let k = look.cap_h / 20.0;
            move |u: f32, v: f32| -> f32 {
                let n = 4;
                let mut hit = 0.0;
                for i in 0..n {
                    for j in 0..n {
                        let (px, py) = (u - bw * 0.5 + (i as f32 + 0.5) / (n as f32 * s) - 0.5 / s, v - bh * 0.5 + (j as f32 + 0.5) / (n as f32 * s) - 0.5 / s);
                        // an up arrow: apex (0, -5.5), base corners (+-5.5, 4.5), a notch at (0, 1.5)
                        let (qx, qy) = dir.rotate(px / k, py / k);
                        let (a, b) = ((0.0, -5.5), (5.5, 4.5));
                        let in_tri = {
                            let sign = |p: (f32, f32), q: (f32, f32)| (qx - q.0) * (p.1 - q.1) - (p.0 - q.0) * (qy - q.1);
                            let pts = [a, b, (0.0, 1.5), (-b.0, b.1)];
                            // two triangles of the arrowhead: apex, right base, notch / apex, notch, left base
                            let tri = |p0: (f32, f32), p1: (f32, f32), p2: (f32, f32)| {
                                let (d1, d2, d3) = (sign(p0, p1), sign(p1, p2), sign(p2, p0));
                                !((d1 < 0.0 || d2 < 0.0 || d3 < 0.0) && (d1 > 0.0 || d2 > 0.0 || d3 > 0.0))
                            };
                            tri(pts[0], pts[1], pts[2]) || tri(pts[0], pts[2], pts[3])
                        };
                        if in_tri {
                            hit += 1.0;
                        }
                    }
                }
                hit / (n * n) as f32
            }
        };
        let blank = Rgb::default();
        // shadow, then the shape
        let (sc, share) = look.shadow;
        c.shape(x + 1.0, cap_y + 1.0, bw, bh, &|u, v| (cover(u, v).0, 0.0), sc, blank, share);
        c.shape(x, cap_y, bw, bh, &cover, look.text, look.dark, 1.0);
        match face {
            Face::Label(s) => {
                let (l, r) = Self::ink(look.rec, s);
                let tx = x + (w - (r - l)) * 0.5 - l;
                let ty = cap_cy - self.cap_mid(look.rec);
                let shadow = if filled { None } else { Some(look.shadow) };
                self.text(c, look.rec, s, tx.round(), ty.round(), ink, shadow);
            }
            Face::Arrow(d) => {
                let f = arrow(d);
                if !filled {
                    c.shape(x + 1.0, cap_y + 1.0, bw, bh, &|u, v| (f(u, v), 0.0), sc, blank, share);
                }
                c.shape(x, cap_y, bw, bh, &|u, v| (f(u, v), 0.0), ink, blank, 1.0);
            }
            Face::FontArrow(d) => {
                if let Some((u0, v0, u1, v1, ..)) = look.icon(d.letter()) {
                    // the arrow at its own size (the game's glyph), its ink centred in the cap
                    let a = self.atlas(look.icon_atlas());
                    // (scaled to sit inside the cap: its own cell is as tall as the cap)
                    let k = (look.cap_h - 6.0) / (v1 - v0);
                    let (aw, ah) = ((u1 - u0) * k, (v1 - v0) * k);
                    let (ax, ay) = (x + (w - aw) * 0.5, cap_cy - ah * 0.5);
                    // (a texel off each edge: the cells' corners take in a stray texel of the next glyph)
                    let src = (u0.max(0.0) + 1.0, v0 + 1.0, u1 - 1.0, v1 - 1.0);
                    if !filled {
                        c.blit(a, src, ax + 1.0, ay + 1.0, aw, ah, look.shadow.0, look.shadow.1);
                    }
                    c.blit(a, src, ax, ay, aw, ah, ink, 1.0);
                }
            }
            _ => {}
        }
        w
    }

    /// A whole line: `parts` from `x`, its text cell's top at `y`, in a style. The game's own
    /// layout (`hints::layout`): the words, the item, the gap (`hints::GLYPH_GAP`), the words; after a pad glyph in a legend the words start `LEGEND_WORD_IN` from the line's start. Bracketed names
    /// are part of the words. Returns the line's width.
    #[allow(clippy::too_many_arguments)]
    fn line(&self, c: &mut Canvas, look: &Look, style: Style, parts: &[Part], x: f32, y: f32) -> f32 {
        let mut pen = x;
        let mut gap = false;
        let mut after_legend_glyph = None;
        for p in parts {
            match p {
                Part::Words(w) => {
                    if let Some(start) = after_legend_glyph.take() {
                        pen = start + LEGEND_WORD_IN;
                    } else if gap && !matches!(style, Style::Bracketed) {
                        pen += hints::GLYPH_GAP;
                    }
                    gap = false;
                    let text = w.trim_start();
                    // (the game starts the words after a glyph 4 units on, with no space)
                    let text = if matches!(style, Style::Bracketed) || pen == x { w } else { text };
                    pen += self.text(c, look.rec, text, pen, y, look.text, Some(look.shadow));
                }
                Part::Key(face, bracket) => {
                    if matches!(face, Face::Pad(_)) && look.size == Size::Legend {
                        after_legend_glyph = Some(pen);
                    }
                    pen += self.item(c, look, style, *face, *bracket, pen, y);
                    gap = true;
                }
            }
        }
        pen - x
    }
}

/// A line's width in a record (FUN_000ccae0; `Record::measure`).
fn fonts_measure(rec: &Record, text: &str) -> f32 {
    rec.measure(text)
}

/// One panel's content: its background, the label colour on it, and where it starts.
struct Panel {
    x: f32,
    bg: Rgb,
    label: Rgb,
    title: &'static str,
}

/// The three whole lines of the ticket: two hint lines and a legend, with the game's glyph
/// letters for the pad version ("Press [START] for game options.", "Hold [X] to activate
/// panel.", "[A] Accept") and the demo's keys for the others.
fn lines(pad: bool) -> [(Size, Vec<Part>); 3] {
    let key = |face: Face, bracket: &'static str, pad_letter: char| {
        if pad { Part::Key(Face::Pad(pad_letter), None) } else { Part::Key(face, Some(bracket)) }
    };
    [
        (Size::Hint, vec![Part::Words("Press "), key(Face::Label("Esc"), "[Esc]", 'G'), Part::Words(" for game options.")]),
        (Size::Hint, vec![Part::Words("Hold "), key(Face::Label("E"), "[E]", 'C'), Part::Words(" to activate panel.")]),
        (Size::Legend, vec![key(Face::Label("Enter"), "[Enter]", 'A'), Part::Words(" Accept")]),
    ]
}

/// Draw the whole sheet and save it. Returns the picture's size in pixels.
pub fn run(game: &mut Game, out: &std::path::Path) -> Result<(usize, usize), String> {
    // (a scale that isn't a number from 1 to 8 is an error, not a quiet default: a huge one would ask
    // for a canvas of gigabytes)
    let scale = match std::env::var("BF_PROMPT_SHEET_SCALE") {
        Ok(v) => v.parse::<f32>().ok().filter(|s| s.is_finite() && (1.0..=8.0).contains(s))
            .ok_or_else(|| format!("BF_PROMPT_SHEET_SCALE={v} isn't a number from 1 to 8"))?,
        Err(_) => 2.0,
    };
    let f = Fonts::new(game)?;
    let (hint, legend) = (Look::hint(), Look::legend());
    let keys = keys();

    // the key table's columns: a candidate at a size, as wide as its widest item (+ room)
    let mut cols: Vec<(Style, Size, f32)> = vec![];
    for (st, _) in STYLES {
        for sz in [Size::Hint, Size::Legend] {
            let look = if sz == Size::Hint { &hint } else { &legend };
            let widest = keys.iter().filter(|k| st != Style::Bracketed || k.bracket.is_some())
                .map(|k| f.item_w(look, st, k.face, k.bracket)).fold(0.0f32, f32::max);
            cols.push((st, sz, widest + 14.0));
        }
    }
    let table_w = LABEL_W + cols.iter().map(|c| c.2).sum::<f32>();
    let panel_w = table_w + 2.0 * MARGIN;

    // the pad table's rows: the game's glyph, and for the buttons a modern pad names otherwise
    // (decision 4: LB / RB for White and Black, Menu and View for START and BACK; the triggers'
    // names are the same kind of choice), the same names as caps
    let pad_rows: [(&str, char, Option<(&'static str, &'static str)>); 10] = [
        ("A", 'A', None), ("B", 'B', None), ("X", 'C', None), ("Y", 'D', None),
        ("Left trigger", 'E', Some(("LT", "[LT]"))), ("Right trigger", 'F', Some(("RT", "[RT]"))),
        ("START", 'G', Some(("Menu", "[Menu]"))), ("BACK", 'H', Some(("View", "[View]"))),
        ("White", 'I', Some(("LB", "[LB]"))), ("Black", 'J', Some(("RB", "[RB]"))),
    ];
    let pad_n = pad_rows.iter().map(|r| if r.2.is_some() { 2 } else { 1 }).sum::<usize>();

    let lines_h = 4.0 * (22.0 + 3.0 * ROW + 10.0) + 14.0 + 8.0;
    let key_h = 36.0 + keys.len() as f32 * ROW;
    let pad_h = 36.0 + 22.0 + 8.0 + pad_n as f32 * ROW;
    let title_h = 30.0;
    let panel_h = MARGIN + title_h + lines_h + key_h + 16.0 + pad_h + MARGIN;
    let mut c = Canvas::new(panel_w * 2.0, panel_h, scale);

    for panel in [Panel { x: 0.0, bg: rgb(DARK_BG), label: rgb(LABEL_ON_DARK), title: "on a dark background" },
                       Panel { x: panel_w, bg: rgb(BRIGHT_BG), label: rgb(LABEL_ON_BRIGHT), title: "on a bright background" }].iter() {
        c.fill(panel.x, 0.0, panel_w, panel_h, panel.bg, 1.0);
        let label = |c: &mut Canvas, rec: &'static Record, t: &str, x: f32, y: f32| f.text(c, rec, t, x, y, panel.label, None);
        let x0 = panel.x + MARGIN;
        let mut y = MARGIN;
        label(&mut c, &fonts::BODY16, &format!("Key and mouse prompts {}", panel.title), x0, y);
        y += title_h;

        // the whole lines, one group a candidate, then the game's own beside them
        label(&mut c, &fonts::BODY12, "The ticket's three lines (hint lines 14 points, the legend 12)", x0, y - 8.0);
        y += 14.0;
        for (gi, name) in ["outlined cap", "filled cap", "bracketed", "the game's pad glyphs"].iter().enumerate() {
            let (style, pad) = match gi {
                0 => (Style::Outlined, false),
                1 => (Style::Filled, false),
                2 => (Style::Bracketed, false),
                _ => (Style::Outlined, true),
            };
            let gy = y + gi as f32 * (22.0 + 3.0 * ROW + 10.0);
            label(&mut c, &fonts::BODY12, name, x0, gy);
            let mut ly = gy + 22.0;
            for (size, parts) in lines(pad) {
                let look = if size == Size::Hint { &hint } else { &legend };
                f.line(&mut c, look, style, &parts, x0 + 8.0, ly + if size == Size::Legend { 2.0 } else { 0.0 });
                ly += ROW;
            }
        }
        y += lines_h - 14.0;

        // the key table
        let header = |c: &mut Canvas, y: f32| {
            let mut cx = x0 + LABEL_W;
            for (st, sz, w) in &cols {
                let nm = STYLES.iter().find(|s| s.0 == *st).unwrap().1;
                label(c, &fonts::BODY12, nm, cx, y);
                label(c, &fonts::BODY12, if *sz == Size::Hint { "hint line, 14 pt" } else { "legend, 12 pt" }, cx, y + 15.0);
                cx += w;
            }
        };
        header(&mut c, y);
        y += 36.0;
        for (ri, k) in keys.iter().enumerate() {
            let ry = y + ri as f32 * ROW;
            if ri % 2 == 1 {
                c.fill(panel.x, ry, panel_w, ROW, panel.label, 0.05);
            }
            f.text(&mut c, &fonts::BODY12, k.name, x0, ry + 3.0, panel.label, None);
            let mut cx = x0 + LABEL_W;
            for (st, sz, w) in &cols {
                if *st != Style::Bracketed || k.bracket.is_some() {
                    let look = if *sz == Size::Hint { &hint } else { &legend };
                    f.item(&mut c, look, *st, k.face, k.bracket, cx, ry + if *sz == Size::Legend { 3.0 } else { 0.0 });
                }
                cx += w;
            }
        }
        y += key_h - 36.0 + 16.0;

        // the pad table
        label(&mut c, &fonts::BODY12, "The game's pad glyphs, and decision 4 (a modern pad's names) in each candidate", x0, y);
        header(&mut c, y + 22.0);
        y += 36.0 + 22.0;
        let mut ri = 0;
        for (name, letter, alt) in pad_rows {
            let ry = y + ri as f32 * ROW;
            if ri % 2 == 1 {
                c.fill(panel.x, ry, panel_w, ROW, panel.label, 0.05);
            }
            f.text(&mut c, &fonts::BODY12, name, x0, ry + 3.0, panel.label, None);
            let mut cx = x0 + LABEL_W;
            for (st, sz, w) in &cols {
                // the game's glyph under the outlined columns, at each size
                if *st == Style::Outlined {
                    let look = if *sz == Size::Hint { &hint } else { &legend };
                    f.item(&mut c, look, *st, Face::Pad(letter), None, cx, ry + if *sz == Size::Legend { 3.0 } else { 0.0 });
                }
                cx += w;
            }
            ri += 1;
            if let Some((alt, bracket)) = alt {
                let ry = y + ri as f32 * ROW;
                if ri % 2 == 1 {
                    c.fill(panel.x, ry, panel_w, ROW, panel.label, 0.05);
                }
                f.text(&mut c, &fonts::BODY12, &format!("   as {alt}"), x0, ry + 3.0, panel.label, None);
                let mut cx = x0 + LABEL_W;
                for (st, sz, w) in &cols {
                    let look = if *sz == Size::Hint { &hint } else { &legend };
                    f.item(&mut c, look, *st, Face::Label(alt), Some(bracket), cx, ry + if *sz == Size::Legend { 3.0 } else { 0.0 });
                    cx += w;
                }
                ri += 1;
            }
        }
    }

    // the picture, through Bevy's image type, which writes PNGs
    let mut bytes = Vec::with_capacity(c.w * c.h * 4);
    for p in &c.px {
        bytes.extend([(p[0] * 255.0).round() as u8, (p[1] * 255.0).round() as u8, (p[2] * 255.0).round() as u8, 255]);
    }
    let image = bevy::image::Image::new(
        bevy::render::render_resource::Extent3d { width: c.w as u32, height: c.h as u32, depth_or_array_layers: 1 },
        bevy::render::render_resource::TextureDimension::D2, bytes, bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::default());
    if let Some(dir) = out.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    image.try_into_dynamic().map_err(|e| format!("{e:?}"))?.save(out).map_err(|e| e.to_string())?;
    println!("prompt sheet: {} x {} px, {} units to a pixel scale of {scale}", c.w, c.h, panel_w * 2.0);
    println!("prompt sheet: hint capitals' ink middle {:.1} units below the text's top, legend {:.1}", f.cap_mid(&fonts::BODY14), f.cap_mid(&fonts::BODY12));
    Ok((c.w, c.h))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A rounded box's distance is 0 on its edge, negative in it, positive out of it, and a corner
    /// is cut by the radius.
    #[test]
    fn rounded_box_distance() {
        assert!(sd_rrect(10.0, 0.0, 10.0, 8.0, 4.0).abs() < 1e-5);
        assert!(sd_rrect(0.0, 0.0, 10.0, 8.0, 4.0) < 0.0);
        assert!(sd_rrect(12.0, 0.0, 10.0, 8.0, 4.0) > 0.0);
        // (the square corner is outside a rounded one)
        assert!(sd_rrect(10.0, 8.0, 10.0, 8.0, 4.0) > 1.0);
    }

    /// The sheet shows every key the demo binds (the ticket's list: E Q R G V Z B I C M H, Tab,
    /// Space, Esc, Enter, Backspace, Shift, Ctrl, 1-4, the arrows, the two mouse buttons, the
    /// wheel), each with a bracketed form.
    #[test]
    fn every_bound_key_is_on_the_sheet() {
        let k = keys();
        for name in ["E", "Q", "R", "G", "V", "Z", "B", "I", "C", "M", "H", "Tab", "Space", "Esc", "Enter", "Backspace", "Shift", "Ctrl", "1", "2", "3", "4",
                     "Up (drawn)", "Down (drawn)", "Left (drawn)", "Right (drawn)", "Left mouse (name)", "Right mouse (name)", "Wheel (name)",
                     "Left mouse (drawn)", "Right mouse (drawn)", "Wheel (drawn)"] {
            assert!(k.iter().any(|k| k.name == name), "{name}");
        }
        assert!(k.iter().all(|k| k.bracket.is_some() || matches!(k.face, Face::Mouse(_))));
    }

    /// Each arrow's letter has a cell at both sizes, and a direction's mapping puts an up arrow's
    /// apex where it points.
    #[test]
    fn arrows_have_cells_and_point_their_way() {
        for d in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
            assert!(ARROWS16.iter().any(|a| a.0 == d.letter()) && ARROWS12.iter().any(|a| a.0 == d.letter()));
        }
        // (a point a unit from the apex of an arrow pointing left is to the left of the middle)
        let (lx, _) = Dir::Left.rotate(-5.0, 0.0);
        let (_, ly) = Dir::Left.rotate(-5.0, 0.0);
        assert_eq!((lx, ly), (0.0, -5.0));
        assert_eq!(Dir::Right.rotate(5.0, 0.0), (0.0, -5.0));
        assert_eq!(Dir::Down.rotate(0.0, 5.0), (0.0, -5.0));
    }
}
