//! Turrets 4 (#478): the HUD the player has while a turret is run (play_turret_control.rs): the
//! controls widget, three concentric rings round the middle of the view and a row of two glyph
//! lines at its bottom, which fade in together. From the turret HUD's root FUN_0022aec0 makes at
//! the take-over (vtable 0x39f18c, held by the turret controller at +0x44; FUN_000ca410 gives it
//! its two children), the controls widget's constructor FUN_000ca4e0 and update 0xca980 (class
//! 0x029b8e6d, vtable 0x39f15c), the stick chase FUN_000cade0, the rings' draw FUN_000caec0, the
//! glyph lines (FUN_000c9d70, FUN_000c9f40, FUN_000ca000: the hint lines', play_hints.rs) and the
//! gunner update FUN_0022a7c0, which writes the widget's stick targets and sets its fade-out.
//! Sources: todo/233-campaign-turrets/leads2.md §5, spec2.md §3 (**#145's take01**,
//! todo/145-hawk-actions/take01-E2-hawk-bypass-herself.mp4: e05, Hawk bypassing herself, then the turret's
//! first view, whose text and ring give the place, the colours, the 1.0 s fade and the rings' radii; not
//! #233's own take01-m14, which is m14's turret; "take01" below is #145's), spec479.md (take38's row and
//! its fade-out) and the takes 25-37 (the rings at full stick); docs/play/turrets.md has the checks.
//!
//!  - **The HUD is the only HUD** (`HudHidden::turret`, play_turret_control.rs): the character's is
//!    away while the session runs, and this one has no `HudRoot` (it would be hidden with it). It is
//!    made at the take-over's first frame and goes with the session (the controller's HUD root is
//!    deleted with it). **With the HUD off** for the level (`hud::HudOff`: `BF_NO_HUD` or the HUD
//!    setting; the game has no switch for its HUD) the rings aren't made, as the crosshair isn't
//!    drawn, and the controls line stays, as the hint lines and the use prompt do: the PO's choice
//!    at #478's review. The map editor's edit mode hides all of it.
//!  - **The fade** (0xca980): the widget's alpha is -1 at its creation; its first update sets it to
//!    0, and every one after adds dt up to 1.0, so the HUD is whole 1.0 s after (take01: alpha 0.00
//!    at the third video frame after the cut, then 1/60 a frame, 1.000 at frame 716, 1.07 s). The
//!    fade-out flag (+0x88 bit 1: a dead turret, 0x22a86a; Y accepted, 0x22ac26 for a turret kept on
//!    another team, where the banner starts too, 0x22ac0b-0x22ac18, and 0x22ac50 for one already the
//!    squad's, with no banner: #479) takes 2 dt instead, 0.5 s out (take38: the row gone 0.5 s after
//!    the press). The alpha's byte (its truncated
//!    x 255) is the widget's own, which every draw of its children takes as a multiplier of theirs. The
//!    demo's first update is the frame after the take-over, as the take's ~0.05 s says (the game's
//!    30 Hz frames put it 1.4 of them after the cut, the demo's 15 Hz ones 1 or 2). Under a pause dt
//!    is 0 and the fade stands.
//!  - **The rings** (n = the type's `ui-data` ring count, at most 3: 3 on the human turret, 1 on
//!    the Shrike's): ring i is a sprite of (1.5 - 0.5 i) x the base, 128 on a view of 600 x 400 or
//!    more (the demo's 640 x 480; 96 and 64 for smaller and split-screen views, not drawn here), 192,
//!    128 and 64 units, at alpha 1.0, 0.7, 0.4 (1.0 less 0.3 a ring, [0x3a50b0], as bytes), white
//!    over its texture: the turret weapon's `reticule-prefix` h_f82305d6, 64 x 64 DXT3, a quarter circle
//!    about its corner of radius 48 texels with alpha at most 51/255 in a light grey-blue (146, 160,
//!    181). The draw (FUN_000caec0) lays it four times mirrored as the quadrants of the sprite's box,
//!    so the circles drawn peak at 70, 47 and 23 units out (the alpha peak is at about 46.6 of the
//!    texture's 64 texels; the texture's outer edge, 48 texels, is 72, 48 and 24 units out), at 20 %,
//!    14 % and 8 % of that colour (take01's mean over its 72 frames: peaks at 70.3, 46.7 and 23.0
//!    units, centre the view's). The sprite stands at x = (640 - size) / 2, y = (480 - size) / 2,
//!    whole units, plus the motion below.
//!  - **The motion** (`enable-reticule-motion`, the human turret's): ring i is moved by 8 i x the
//!    smoothed stick, in whole units (truncated): the first ring stands, the second goes 8 units and
//!    the third 16 toward a full push. The smoothed values (+0x78, +0x7c) chase the targets (+0x80,
//!    +0x84) at 2.0 a second without overshoot (FUN_000cade0); the targets are the gunner update's
//!    own x^3 and y^3 x the aim-invert sign (the values it turns the wanted angles with, so a stick
//!    pushed up moves the rings up), and 0 while the turret is dead or being reprogrammed (0x22a8ac:
//!    the targets start 0 and only the control case sets them). **The mouse is the demo's own input**
//!    (the game has none): a mouse turn moves the rings as a stick push of the same turn rate would,
//!    the gunner adding the mouse's rate in the cubed units of x^3 (its pixels a second, averaged over
//!    the last 50 ms of frames so that a screen faster than the mouse's reports doesn't stall the
//!    chase) to the pad's target (play_turret_gun.rs `MouseRate`, `hud_target`); with the mouse still
//!    the target is the pad's, as the game's, to the bit.
//!  - **The lines**: line 1 is the glyph of VB 36 (A) and h_0454cb4d "to disconnect"; line 2 the
//!    glyph of VB 10 (Y) and h_ec88179e "to reprogram" when the body's type has System Bypass
//!    (type +0x295: Hawk's, `special_use::has_action`), else h_f56469f6 "to self-destruct" (the
//!    build's 0xca830 default, 0xca894 and 0xca8ac; the update sets the text every frame, 0xcaac3
//!    and 0xcaad1, on the bypass byte tested at 0xca85f and 0xcaab2). Line 2 is hidden when the body
//!    has bypass and the squad's team is already the turret's kept team (the build, 0xca83a-0xca89e:
//!    the bypass test 0xca85f, the team compare 0xca869-0xca872, the bit set at 0xca87c and cleared
//!    at 0xca884 and 0xca89e: nothing to reprogram), as the take-over saw it. Both are glyph lines of
//!    the hint lines' make (play_hints.rs
//!    `glyph_line`): the body font at 14 points, pale blue over a shadow, the glyph in the icon font,
//!    each as wide as its cells reach (the A line 133 units, the Y line 131 "to reprogram", 146
//!    "to self-destruct"). The pair is centred with 25 units between ([0x3a5030]): line 1's x =
//!    (640 - (w1 + w2 + 25)) / 2 truncated, line 2's x1 + w1 + 25 (175 and 333; 168 and 326 with the
//!    self-destruct); a hidden line 2 counts as 0 wide but the 25 stay (241). Both stand with their
//!    top at the HUD safe area's bottom less line 2's height (FUN_000b2770: 480 - (max(0, 480 + the
//!    safe margin 36 - 478) + 3) = 439 on a full screen), the height of a container of a 24 unit
//!    line of text and a glyph 3 units lower and 22 tall (25), so the top is 414; the take's
//!    baseline is at 432 and the x-height top at 422.7 (spec2 §3). The line's alpha is the widget's,
//!    the shadow's half of it (FUN_000c99d0). The icon cells are drawn 0.67 texel short of the
//!    record's rects at the bottom (`icon_trimmed`: the demo's, for the bilinear filter's dash under
//!    the glyphs). The widget's update runs fade, alpha byte, line 2's text, the chase, then the
//!    lines' places (0xcabc9-0xcac7d) and the rings' loop (0xcac81-0xcad83: the motion test 0xcad67,
//!    the step 0xcad73).
//!  - **The blend.** The console blends the stored values and Bevy's UI blends in linear light, so
//!    an alpha is drawn on a fit: the text and glyphs take the HUD fade's power (`hud_fade::drawn_level`:
//!    1.4), the shadow's the dark layers' (2.2: `play_hints.rs` `words`), and the rings a power of
//!    their own (`RING_TINT`, a scale of the tint alpha fitted to take01's three peaks; see its comment).
//!
//! The banner "REPROGRAMMING TURRET" (class 0xfcd4cbce, built by FUN_000cb020 and updated at 0xcb100) is
//! #479's, play_turret_reprogram.rs: it hangs from the same HUD root as the controls (root +0x3c), so
//! `Nodes` keeps the 640 x 480 unit screen it goes into (`State::screen`). Y sets
//! `Session::reprogramming`, which `update` reads to start the fade-out (`State::fade_out`).
//!
//! Not here: the HUD of a view smaller than 600 x 400 (the demo has one size and no split screen); the
//! HUD's fade with a cutscene's letterbox (a turret run during a cutscene is not a case the game makes).
//!
//! Test hooks: BF_TURRET_LOG=1 logs the HUD made and its fade-out starting, =2 its alpha and the
//! rings' smoothed sticks every frame; BF_TEST_TURRET_TEAM=<team> puts the turret on that team as the
//! player takes it over, so the squad's team (0) shows line 2 hidden for Hawk (the game's turrets are
//! on another team at the take-over, and Y's plain disconnect needs the kept team to be the body's; a
//! value that isn't a number is said, and a
//! turret's team at a sim time is play_turret_contacts.rs's BF_TEST_TURRET_SIDE);
//! BF_TEST_TURRET_HUD=<rings>[,<motion>[,<bypass>]] makes the HUD with that many rings, with or
//! without their motion, for a body with or without System Bypass (the Shrike turrets' HUD, 1 ring
//! and none, and "to self-destruct": a real Tex at m09's consoles has them since #481, `BF_TEST_GOTO`
//! to the console and `BF_TEST_USE`, and e05's only user is Hawk). The bypass value is Y's too
//! (`has_bypass`): with `<rings>,<motion>,0` Y on e05 is a
//! non-bypass body's self-destruct (#479); the existing hooks
//! (BF_TEST_RSTICK, BF_TEST_LSTICK, BF_TEST_MOUSE, BF_TEST_MOUSE_EVERY and BF_TEST_MOUSE_WINDOW
//! (play_turret_gun.rs: the mouse's move, for the rings' follow, as a slower mouse, and over another
//! window), BF_TEST_VB, BF_TEST_HIT, BF_NO_HUD: turrets.md) drive the rest.

use bf_viewer::bf::turret::MAX_RINGS;

use super::briefing::FontAtlas;
use super::hud::{self, HudHidden, HudImages, HudOff};
use super::triggers::hints::{self, Cell};
use super::turret_control::TurretControl;
use super::turrets::{Turret, TurretUpdate};
use super::*;

/// The HUD's screen in units, the game's views being 640 x 480 here (the width +0x20 and height
/// +0x22 of the view FUN_000ca4e0 and 0xca980 read).
const SCREEN: Vec2 = Vec2::new(640.0, 480.0);
/// The rings' base size on a view of at least 600 x 400 (0xcab04-0xcab0e picks [0x3a53dc] 14 /
/// [0x3a5020] 12 / [0x3a4fdc] 10 for the font, and 128 / 96 / 64 here for the rings): ring i's
/// box is (RING_FIRST - RING_STEP i) x this, in whole units.
const RING_BASE: f32 = 128.0;
/// The first ring's size over the base (1.5: 0xca4e0's `local_34`, 0xcaaf8 for the update).
const RING_FIRST: f32 = 1.5;
/// How much less of the base each ring is than the one before ([0x3a4f74], 0.5).
const RING_STEP: f32 = 0.5;
/// How much less alpha each ring has than the one before ([0x3a50b0], 0.3): 1.0, 0.7, 0.4,
/// stored as bytes (the constructor's 0xca62c-0xca647).
const RING_FADE: f32 = 0.3;
/// How far a full push moves each ring further than the one before ([0x3a51b0], 8.0: the update's
/// multiplier steps by this per ring, 0xcad73), when the type has reticule motion.
const RING_MOTION: f32 = 8.0;
/// How fast the smoothed sticks chase their targets, a second ([0x40d678], 2.0: FUN_000cade0).
const CHASE_RATE: f32 = 2.0;
/// The room between the two lines ([0x3a5030], 25.0: 0xcac2a and 0xcac67).
const LINE_GAP: f32 = 25.0;
/// The fade-out's rate over the fade-in's: it takes 2 dt a frame (0xcaa2d, `fadd st(0), st(0)`).
const FADE_OUT_RATE: f32 = 2.0;
/// The safe area's bottom reference (FUN_000b2770: the 0x1de, 478, it takes the margin from).
const SAFE_REF: f32 = 478.0;
/// The safe area's edge inside the margin (FUN_000b2770: [0x39a848], 3.0).
const SAFE_EDGE: f32 = 3.0;
/// The A button's virtual button, VB_JUMP (FUN_000ca4e0 pushes 0x24 for line 1's glyph at 0xca74f).
const VB_A: i64 = 36;
/// The Y button's virtual button (FUN_000ca4e0 pushes 10 for line 2's glyph at 0xca804).
const VB_Y: i64 = 10;
/// "to disconnect" (line 1: 0x0454cb4d).
const S_DISCONNECT: u32 = 0x0454_CB4D;
/// "to reprogram" (line 2 for a body with System Bypass: 0xec88179e, set at 0xca894 and each update at
/// 0xcaac3).
const S_REPROGRAM: u32 = 0xEC88_179E;
/// "to self-destruct" (line 2 for any other body: 0xf56469f6, set at 0xca830 and 0xca8ac and each update at
/// 0xcaad1).
const S_SELF_DESTRUCT: u32 = 0xF564_69F6;
/// The shadow's share of a line's alpha (FUN_000c99d0: alpha x 128), as the hint lines' (play_hints.rs).
const SHADOW_SHARE: f32 = 0.5;
/// The power a dark layer's alpha is raised for Bevy's linear blend (play_stealth.rs `SRGB_POWER`,
/// play_hints.rs `words`: 2.2, exact for a dark layer over a lighter picture).
const SHADOW_POWER: f32 = 2.2;
/// What a ring's tint alpha is scaled by for Bevy's linear blend: a FIT, not a game value. The console
/// blends the stored sRGB values (a ring is a light grey-blue at 20 %, 14 % and 8 % at most over the
/// picture), Bevy's UI blends in linear light, which lifts a light layer over a darker picture by
/// 1.4 to 1.7 times as much (about 1.66 over a stored 80, 1.41 over a stored 100: first order in the
/// alpha, so a scale, the same at every point of the fade). Measured on the radial profile of take01's
/// HUD frames (12.00 to 13.70 s) less its frame before the fade (10.90 s) against the demo's on the
/// same view (e05, `BF_TEST_USE`'s take-over, the frame after the fade less the take-over's): the
/// three rings' peaks (105, 70 and 35 px out) were 12.9, 7.1 and 2.8 levels in the take and 19.2,
/// 10.0 and 5.3 in the demo unscaled (0.67, 0.71 and 0.53 of them): 2/3 gave 13.8, 6.8 and 3.6.
/// The take's backdrop is a stored 74 to 89 and the demo's 80 to 101 at those radii; a darker picture
/// than e05's wants less.
const RING_TINT: f32 = 2.0 / 3.0;
/// The HUD over the 3D view and the rest of the UI, under the menus (20): the hint lines' level.
const HUD_Z: i32 = 1;

/// The line's height, units: line 2's container (0xca260 starts it at 0 and its children's
/// updates grow it), a line of the 14 point body font (`briefing::LINE`, 24) and the glyph 3 units
/// lower (`GLYPH_DROP`) and one more than the icon font's 16 point line tall (`ICON_LINE`, 22): 25.
/// What a hidden line 2 leaves in place (its height is the text widget's own).
const LINE_HEIGHT: f32 = if super::briefing::LINE > hints::GLYPH_DROP + hints::ICON_LINE + 1.0 {
    super::briefing::LINE
} else {
    hints::GLYPH_DROP + hints::ICON_LINE + 1.0
};

/// A quadrant of a ring (FUN_000caec0): whether the quarter circle is mirrored across and down, and
/// which half of the ring's box it covers (0 the left or top half, 1 the right or bottom). The stored
/// texture has its circle's centre at its bottom-left corner, so each quadrant is turned to have
/// that corner at the ring's middle: the top-right as stored, the top-left mirrored across, the
/// bottom-right mirrored down, the bottom-left both.
const QUADRANTS: [(bool, bool, f32, f32); 4] = [
    (true, false, 0.0, 0.0),
    (false, false, 1.0, 0.0),
    (true, true, 0.0, 1.0),
    (false, true, 1.0, 1.0),
];

/// The controls widget's fields (class 0x029b8e6d, FUN_000ca4e0 / 0xca980), kept in the
/// session (play_turret_control.rs `Session::hud`): the fade, the sticks' targets and their smoothed
/// values, and what the take-over decided about line 2. The nodes are `Nodes`.
pub(super) struct State {
    /// +0x8c: the fade, -1 at the widget's creation, 0 after its first update, 0 to 1 then
    alpha: f32,
    /// +0x88 bit 1: the fade-out flag: a dead turret (0x22a86a), or Y accepted: 0x22ac26 for a turret
    /// kept on another team (with the 2.8 s countdown 0x22abf2 and the banner started, 0x22ac0b) and
    /// 0x22ac50 for one already the squad's (0.5 s, no banner). The reprogramming bit those set beside
    /// it is the controller's own (0x22abea: `Session::reprogramming`), which `update` reads as this
    /// flag too (#479)
    pub fade_out: bool,
    /// +0x78 and +0x7c: the sticks as the rings follow them, chasing `target`
    smooth: Vec2,
    /// +0x80 and +0x84: the sticks the gunner update last gave (x^3, y^3 x the aim-invert sign, or
    /// 0 while the turret is dead or being reprogrammed: play_turret_gun.rs)
    pub target: Vec2,
    /// line 2's hidden bit at the take-over (the build's 0xca83a-0xca89e): the body has System Bypass and the
    /// squad's team is the turret's kept team already
    second_hidden: bool,
    /// the demo's: the take-over's frame has been run (the first update, which sets the alpha to 0,
    /// is the next frame's)
    built: bool,
    /// what the widget is drawn with, once made
    nodes: Option<Nodes>,
}

impl State {
    /// The widget as the take-over makes it: faded to -1, its sticks at rest. `second_hidden` is
    /// line 2's rule (see the field).
    pub fn new(second_hidden: bool) -> State {
        State { alpha: -1.0, fade_out: false, smooth: Vec2::ZERO, target: Vec2::ZERO, second_hidden, built: false, nodes: None }
    }

    /// The fade after a frame of `dt` s (0xca9a5-0xcaa78): from -1 the first update sets 0 (a
    /// fading-out one too); from 0 up to 1 it adds dt, with the fade-out flag it takes 2 dt, held at 0;
    /// at 1 it stays, or goes down with the flag.
    fn fade(&mut self, dt: f32) {
        let a = self.alpha;
        self.alpha = if self.fade_out {
            (a - FADE_OUT_RATE * dt).max(0.0)
        } else if a < 0.0 {
            0.0
        } else {
            (a + dt).min(1.0)
        };
    }

    /// The smoothed sticks after a frame of `dt` s (FUN_000cade0): each moves toward its target by
    /// CHASE_RATE x dt and stops on it, from either side.
    fn chase(&mut self, dt: f32) {
        let step = CHASE_RATE * dt;
        for (s, t) in [(&mut self.smooth.x, self.target.x), (&mut self.smooth.y, self.target.y)] {
            if *s < t {
                *s = (*s + step).min(t);
            } else if *s > t {
                *s = (*s - step).max(t);
            }
        }
    }

    /// The widget's alpha as its draws take it: the byte (0xcaa7e-0xcaa92: the alpha x 255
    /// truncated), as a share of 255.
    fn level(&self) -> f32 {
        (self.alpha.max(0.0) * 255.0) as u8 as f32 / 255.0
    }

    /// The 640 x 480 unit screen the HUD's nodes hang under, once they are made (the first update
    /// makes them): where the banner, the HUD root's second child (+0x3c), goes (play_turret_reprogram.rs).
    pub fn screen(&self) -> Option<Entity> {
        self.nodes.as_ref().map(|n| n.screen)
    }
}

/// What the widget is drawn with: the root node (own marker, no `HudRoot`), the 640 x 480 unit
/// screen in it, and the rings' quadrants.
struct Nodes {
    /// the root: over the window, the screen centred in it
    root: Entity,
    /// the 4:3 screen at the window's height, in which every place is in units (`hud::at`): where
    /// the banner of #479 goes, the widget's sibling (root +0x3c; play_turret_reprogram.rs, `State::screen`)
    screen: Entity,
    /// each ring's four quadrants (`QUADRANTS`) and its size in units
    rings: Vec<([Entity; 4], f32)>,
    /// whether the rings follow the sticks (the type's `enable-reticule-motion`)
    motion: bool,
}

/// The HUD's root node: what the session's end removes, and what the map editor's edit mode hides.
#[derive(Component)]
struct TurretHudRoot;

/// A node of a ring's quadrant: the ring's number and which of the four.
#[derive(Component)]
struct RingQuad {
    ring: usize,
    quad: usize,
}

/// A cell of a glyph line (`Cell`): its colour at full alpha, and whether it is the shadow's.
#[derive(Component)]
struct LineCell {
    colour: Color,
    shadow: bool,
}

/// Where ring `i`'s box has its top left (0xcacd1-0xcad4e), in whole units: centred in the view,
/// plus 8 i of the smoothed stick when the type moves its rings, the sum truncated.
fn ring_place(i: usize, size: f32, smooth: Vec2, motion: bool) -> Vec2 {
    let mult = if motion { RING_MOTION * i as f32 } else { 0.0 };
    let half = |view: f32| ((view - size) as i32 / 2) as f32;
    Vec2::new((half(SCREEN.x) + mult * smooth.x).trunc(), (half(SCREEN.y) + mult * smooth.y).trunc())
}

/// How many of the type's `rings` the HUD makes: all of them, or none with the HUD off for the level
/// (the crosshair isn't drawn then either; the lines stay: the PO's choice at #478's review).
fn rings_made(rings: usize, hud_off: bool) -> usize {
    if hud_off { 0 } else { rings }
}

/// Ring `i`'s size in units (0xcacb2-0xcacdb): (1.5 - 0.5 i) x 128, truncated.
fn ring_size(i: usize) -> f32 {
    ((RING_FIRST - RING_STEP * i as f32) * RING_BASE).trunc()
}

/// Ring `i`'s own alpha (the constructor's 0xca62c-0xca647): 1.0 less 0.3 a ring, held to 0..1 and
/// as a byte (255, 178, 101), over 255.
fn ring_alpha(i: usize) -> f32 {
    let mut a = 1.0f32;
    for _ in 0..i {
        a -= RING_FADE;
    }
    (a.clamp(0.0, 1.0) * 255.0) as u8 as f32 / 255.0
}

/// The HUD safe area's bottom (FUN_000b2770), in units: the view's height less 3 and less what the
/// 478 leaves of the height and the safe margin (`hud_safe`'s y, 36), if anything.
fn safe_bottom(margin: f32) -> f32 {
    SCREEN.y - ((SCREEN.y + margin - SAFE_REF).max(0.0) + SAFE_EDGE)
}

/// Where the two lines stand (0xcabc9-0xcac7d): their x (the pair centred, a hidden second counting
/// as 0 wide, 25 between, each truncated) and the top they share (the safe area's bottom less line
/// 2's height, truncated).
fn lines_place(w1: f32, w2: f32, second_hidden: bool, bottom: f32) -> (f32, f32, f32) {
    let counted = if second_hidden { 0.0 } else { w2 };
    let x1 = ((SCREEN.x - (w1 + counted + LINE_GAP)) * 0.5).trunc();
    let x2 = (x1 + w1 + LINE_GAP).trunc();
    (x1, x2, (bottom - LINE_HEIGHT).trunc())
}

/// The shadow's alpha for a line at `level` (the widget's alpha): half of it as a dark layer,
/// `SHADOW_POWER`'s blend (as play_hints.rs `words`), 0 at 0.
fn shadow_alpha(level: f32) -> f32 {
    1.0 - (1.0 - SHADOW_SHARE * level.clamp(0.0, 1.0)).powf(SHADOW_POWER)
}

/// The session HUD's update (`update`) as a set, for the systems that must run after it: the turret's own
/// AI (play_turret_ai.rs `drive`) writes the game's data, the images and the player as it does, so their
/// order is pinned (#480).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct HudUpdate;

/// The turret HUD's systems, in the turrets' schedule right after the gunner update, which writes their
/// sticks (the game's gunner calls the HUD's update at its end, 0x22acd7), and before the slew: the
/// state stepped and the nodes made and placed.
pub fn plugin(app: &mut App) {
    app.add_systems(TurretUpdate, update.in_set(HudUpdate).after(super::turret_gun::gunner).before(super::turrets::slew_turrets)
        .run_if(in_state(AppState::Playing)));
}

/// BF_TEST_TURRET_TEAM (see the module notes): the team the turret is put on as the player takes it
/// over, read with each take-over. None when it's not set or isn't a number, which it says (#540's
/// BF_TEST_TURRET_SIDE=<s>,<turret>,<team> is the hook that gives a turret a team at a time).
pub fn test_team() -> Option<i64> {
    let v = std::env::var("BF_TEST_TURRET_TEAM").ok()?;
    let team = v.trim().parse().ok();
    if team.is_none() {
        println!("BF_TEST_TURRET_TEAM={v} isn't a team number: left out (a turret's team at a sim time is BF_TEST_TURRET_SIDE=<s>,<turret>,<team>)");
    }
    team
}

/// BF_TEST_TURRET_HUD=<rings>[,<motion 0|1>[,<bypass 0|1>]] (see the module notes): the ring count, the
/// reticule motion and the System Bypass the HUD is made with, in place of the turret type's and the
/// body's, so the Shrike turrets' HUD (1 ring, no motion: m09's, reached through their consoles since
/// #481) and the "to self-destruct" line a body without bypass gets can be drawn on e05. The ring count is
/// held to `MAX_RINGS`; an entry left out keeps the real value. None when it isn't set.
fn test_hud() -> Option<(usize, Option<bool>, Option<bool>)> {
    parse_test_hud(&std::env::var("BF_TEST_TURRET_HUD").ok()?)
}

/// `test_hud`'s reading of the hook's value: the ring count (held to `MAX_RINGS`), then the two
/// optional switches, a 0 for off and anything else on; None when the ring count isn't a number.
fn parse_test_hud(v: &str) -> Option<(usize, Option<bool>, Option<bool>)> {
    let mut it = v.split(',').map(|f| f.trim().parse::<i64>().ok());
    let rings = it.next().flatten()?.clamp(0, MAX_RINGS as i64) as usize;
    Some((rings, it.next().flatten().map(|m| m != 0), it.next().flatten().map(|b| b != 0)))
}

/// Whether the body has System Bypass (type +0x295: `special_use::has_action`), which line 2 and its
/// text hang on (the bypass byte, type +0x295, tested at 0xca85f in the build and 0xcaab2 in the update)
/// and which Y's case hangs on (0x22aba2: play_turret_reprogram.rs); BF_TEST_TURRET_HUD's third value in
/// its place, for both.
pub(super) fn has_bypass(player: &Player) -> bool {
    test_hud().and_then(|t| t.2).unwrap_or_else(|| super::special_use::has_action(player, super::special_use::SA_SYSTEM_BYPASS))
}

/// Whether line 2 is hidden for a take-over (the build's 0xca83a-0xca89e): the body has System Bypass and the
/// squad's team already is the turret's kept team.
pub fn second_hidden(player: &Player, kept_team: i64) -> bool {
    has_bypass(player) && kept_team == player.team as i64
}

/// The HUD of the session that runs: its fade stepped by the frame's time (0 under a pause), the
/// nodes made at the first frame and placed and tinted by the state, and cleared when no session
/// runs. The widget's update (0xca980) goes fade, alpha byte, line 2's text, the chase, then the lines'
/// places (0xcabc9-0xcac7d) and the rings' loop (0xcac81-0xcad83); the nodes here are placed in the
/// other order, which shows nowhere. The dead turret's fade-out is set first (the controller's update,
/// 0x22a86a), and the reprogramming's (Y sets the flag with its own bit, 0x22ac26 and 0x22ac50).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update(mut commands: Commands, time: Res<Time>, mut ctl: ResMut<TurretControl>, mut game: ResMut<GameData>, mut images: ResMut<Assets<Image>>,
          mut cache: ResMut<HudImages>, font: Option<Res<FontAtlas>>, off: Option<Res<HudOff>>, hidden: Res<HudHidden>, player: Res<Player>,
          turrets: Query<&Turret>, roots: Query<Entity, With<TurretHudRoot>>, mut shown: Query<&mut Visibility, With<TurretHudRoot>>,
          mut places: Query<(&mut Node, &RingQuad)>, mut rings: Query<(&mut ImageNode, &RingQuad), Without<LineCell>>,
          mut cells: Query<(&mut ImageNode, &LineCell), Without<RingQuad>>) {
    let Some(s) = ctl.session.as_mut() else {
        // (the session is over: its HUD goes with it)
        for e in &roots {
            commands.entity(e).despawn();
        }
        return;
    };
    let log = std::env::var("BF_TURRET_LOG").ok();
    let dt = frame_dt(&time);
    let (alive, kind) = turrets.get(s.turret).map_or((false, 0), |t| (t.alive, t.kind));
    let hud = &mut s.hud;
    // the controller's own: a dead turret takes the controls widget out (0x22a86a), and so does a
    // reprogramming one (0x22ac26, 0x22ac50: Y sets the flag with the reprogramming bit)
    if !hud.fade_out && (!alive || s.reprogramming) {
        hud.fade_out = true;
        if log.is_some() {
            println!("t {:.2}: turret h_{:08x} HUD fades out ({})", player.sim_time, s.name, if alive { "reprogramming" } else { "the turret is dead" });
        }
    }
    // (with the HUD off for the level the rings aren't made, the lines are: the PO's choice, the module notes)
    let hud_off = off.is_some_and(|o| o.0);
    if hud.nodes.is_none() {
        let ty = game.0.turret_types.get(&kind).cloned().map(|mut ty| {
            if let Some((rings, motion, _)) = test_hud() {
                ty.rings = rings;
                ty.reticle_motion = motion.unwrap_or(ty.reticle_motion);
            }
            ty
        });
        hud.nodes = ty.and_then(|ty| build(&mut commands, &mut game.0, &mut images, &mut cache, font.as_deref(), &player, hud, s.name, kind, &ty,
                                           rings_made(ty.rings, hud_off), log.is_some()));
    }
    // (the take-over's own frame makes the widget; the first update is the next one's)
    if std::mem::replace(&mut hud.built, true) {
        hud.fade(dt);
        hud.chase(dt);
    }
    if log.as_deref() == Some("2") {
        println!("t {:.2}: turret h_{:08x} HUD alpha {:.3} (byte {}), sticks {:.3} {:.3} chasing {:.3} {:.3}", player.sim_time, s.name, hud.alpha,
                 (hud.alpha.max(0.0) * 255.0) as u8, hud.smooth.x, hud.smooth.y, hud.target.x, hud.target.y);
    }
    let Some(nodes) = hud.nodes.as_ref() else { return };
    if let Ok(mut v) = shown.get_mut(nodes.root) {
        let want = if hidden.editor { Visibility::Hidden } else { Visibility::Inherited };
        if *v != want {
            *v = want;
        }
    }
    let level = hud.level();
    // the rings: placed by the smoothed sticks, each at its own alpha under the widget's
    for (mut node, q) in &mut places {
        let Some((_, size)) = nodes.rings.get(q.ring) else { continue };
        let at = ring_place(q.ring, *size, hud.smooth, nodes.motion);
        let (_, _, dx, dy) = QUADRANTS[q.quad];
        let want = hud::at(at.x + dx * size * 0.5, at.y + dy * size * 0.5, size * 0.5, size * 0.5);
        if node.left != want.left || node.top != want.top {
            node.left = want.left;
            node.top = want.top;
        }
    }
    for (mut img, q) in &mut rings {
        let want = Color::srgba(1.0, 1.0, 1.0, ring_alpha(q.ring) * level * RING_TINT);
        if img.color != want {
            img.color = want;
        }
    }
    for (mut img, c) in &mut cells {
        let want = if c.shadow { c.colour.with_alpha(shadow_alpha(level)) } else { c.colour.with_alpha(c.colour.alpha() * hud_fade::drawn_level(level)) };
        if img.color != want {
            img.color = want;
        }
    }
}

/// The widget's nodes for the session's turret (`kind`, its type `ty`; FUN_000ca4e0): `rings` rings
/// (the type's, `rings_made`), then line 1 and line 2 (not a hidden one) in the places `lines_place`
/// gives, all at alpha 0 until `update` tints them. None when the font isn't there yet.
#[allow(clippy::too_many_arguments)]
fn build(commands: &mut Commands, game: &mut Game, images: &mut Assets<Image>, cache: &mut HudImages, font: Option<&FontAtlas>, player: &Player,
         state: &State, name: u32, kind: u32, ty: &bf_viewer::bf::turret::TurretType, rings: usize, log: bool) -> Option<Nodes> {
    let font = font?.0.clone();
    let reticle = game.weapons.get(&kind).map_or(0, |w| w.reticle);
    let ring = hud::texture(game, images, cache, reticle);
    let icons = hud::texture(game, images, cache, hints::ICON_ATLAS);
    let bypass = has_bypass(player);
    let text = |id: u32| game.strings.get(&id).cloned().unwrap_or_default();
    let second = text(if bypass { S_REPROGRAM } else { S_SELF_DESTRUCT });
    let (first_cells, w1) = hints::glyph_line(VB_A, &text(S_DISCONNECT), &game.strings);
    let (second_cells, w2) = hints::glyph_line(VB_Y, &second, &game.strings);
    let bottom = safe_bottom(game.hud_safe[1]);
    let (x1, x2, top) = lines_place(w1, w2, state.second_hidden, bottom);
    let root = commands.spawn((TurretHudRoot, Name::new("turret HUD"), GlobalZIndex(HUD_Z), Visibility::Inherited,
                               Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0),
                                      justify_content: JustifyContent::Center, ..default() })).id();
    let screen = commands.spawn((Node { height: Val::Percent(100.0), aspect_ratio: Some(4.0 / 3.0), ..default() }, ChildOf(root))).id();
    let mut made = vec![];
    if let Some(tex) = ring {
        for i in 0..rings {
            let size = ring_size(i);
            let at = ring_place(i, size, Vec2::ZERO, false);
            let quads: [Entity; 4] = std::array::from_fn(|quad| {
                let (flip_x, flip_y, dx, dy) = QUADRANTS[quad];
                commands.spawn((ImageNode { flip_x, flip_y, color: Color::srgba(1.0, 1.0, 1.0, 0.0), ..ImageNode::new(tex.clone()) },
                                hud::at(at.x + dx * size * 0.5, at.y + dy * size * 0.5, size * 0.5, size * 0.5), RingQuad { ring: i, quad },
                                ChildOf(screen))).id()
            });
            made.push((quads, size));
        }
    }
    for (cells, x) in [(first_cells, x1), (second_cells, x2)].into_iter().take(if state.second_hidden { 1 } else { 2 }) {
        spawn_cells(commands, screen, cells, Vec2::new(x, top), icons.as_ref(), &font);
    }
    if log {
        println!("turret h_{:08x} HUD: {} ring(s){}{}, lines {w1:.0} and {w2:.0} wide{}, at x {x1} and {x2}, top {top} (bottom {bottom:.0})", name, made.len(),
                 if ty.reticle_motion && !made.is_empty() { " that move" } else { "" }, if rings < ty.rings { " (the HUD is off: no rings)" } else { "" },
                 if state.second_hidden { " (the second hidden)" } else { "" });
    }
    Some(Nodes { root, screen, rings: made, motion: ty.reticle_motion })
}

/// An icon cell's atlas rect and node size with the bottom taken back to the centre of its last whole
/// texel row, the node's height cut by the same share so the glyph keeps its scale. **The demo's
/// fix, no part of the game**, for a dash the tester found under the Y glyph of the turret's row: the
/// record's icon cells end at fractional rows (the A to G ones at 393.17, `ICON_GLYPHS` in
/// play_hints.rs) and the game point-samples them 1:1, so it never draws a texel past the cell. Bevy
/// filters the 1.5 px a unit magnification bilinearly, which takes about a third of row 393 into the
/// node's last pixel row, and that row holds other art under the first row of cells: a white block under
/// Y (a 12 px wide dash 12 to 20 levels lighter than the backdrop at 1280 x 720), the Black button's
/// dark top edge under A (4 to 10 darker). Rows 391 and 392 under both are empty (the ink ends at row
/// 390; read from the atlas, h_0b630034 through tools/tex_tool.py), so the cut loses nothing: the
/// last sample lies between them. A rect already ending on a centre, or too short to cut, stays.
/// The node's height is a hair over the share (`TRIM_HAIR`). The hint lines (`play_hints.rs`) draw the
/// same cells without this and show the same dash; that is the lines' own and left as main has it
/// (found, reported with #478).
fn icon_trimmed(rect: Rect, size: Vec2) -> (Rect, Vec2) {
    let bottom = (rect.max.y - 0.5).floor() + 0.5;
    if bottom <= rect.min.y || bottom >= rect.max.y {
        return (rect, size);
    }
    let share = (bottom - rect.min.y) / (rect.max.y - rect.min.y);
    (Rect::new(rect.min.x, rect.min.y, rect.max.x, bottom), Vec2::new(size.x, size.y * share + TRIM_HAIR))
}

/// What `icon_trimmed` adds to a trimmed node's height, in units. **The demo's own**, measured at
/// 1280 x 720: Y's cut height is 21.3326 units, 31.9989 px at 1.5 px a unit, and a node whose top is
/// on half a pixel (the turret row's is 625.5 px) has its edges rounded to whole pixels, so its bottom,
/// 657.4989, went to 657 and the cell drew 31 rows over its 21.41 texels where the cut means 32 (the
/// glyph 3% short, its lower edge a pixel up, up to 76 levels off the old render along it). A hundredth
/// of a unit, 0.015 px, puts the bottom on the right side of the half pixel and changes nothing else.
const TRIM_HAIR: f32 = 0.01;

/// A glyph line's cells as nodes under `parent` from `corner` (units on the 640 x 480 screen): the
/// icon font's from `icons` (their bottoms trimmed, `icon_trimmed`), the body font's from `font`, each
/// at alpha 0 until `update` tints it.
fn spawn_cells(commands: &mut Commands, parent: Entity, cells: Vec<Cell>, corner: Vec2, icons: Option<&Handle<Image>>, font: &Handle<Image>) {
    for c in cells {
        let image = if c.icon { icons.cloned() } else { Some(font.clone()) };
        let Some(image) = image else { continue };
        let at = corner + c.at;
        let (rect, size) = if c.icon { icon_trimmed(c.rect, c.size) } else { (c.rect, c.size) };
        commands.spawn((ImageNode { rect: Some(rect), color: c.colour.with_alpha(0.0), ..ImageNode::new(image) },
                        hud::at(at.x, at.y, size.x, size.y), LineCell { colour: c.colour, shadow: c.shadow }, ChildOf(parent)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fade (0xca980): -1 at the make, 0 after the first update (a fading-out one too), then
    /// dt a frame to 1.0 (a second in at any frame rate), 2 dt a frame down to 0 (half a second out);
    /// the alpha's byte is its truncated x 255.
    #[test]
    fn the_fade_is_a_second_in_and_half_a_second_out() {
        let mut s = State::new(false);
        assert_eq!(s.level(), 0.0);
        s.fade(1.0 / 15.0);
        assert_eq!(s.alpha, 0.0);
        for _ in 0..14 {
            s.fade(1.0 / 15.0);
        }
        assert!((s.alpha - 14.0 / 15.0).abs() < 1e-5, "{}", s.alpha);
        s.fade(1.0 / 15.0);
        assert_eq!((s.alpha, s.level()), (1.0, 1.0));
        s.fade(1.0 / 15.0);
        assert_eq!(s.alpha, 1.0);
        s.fade_out = true;
        for _ in 0..15 {
            s.fade(1.0 / 30.0);
        }
        assert!(s.alpha < 1e-5, "half a second at 30 Hz: {}", s.alpha);
        // a fade-out from the make: the first update takes it to 0, not under
        let mut d = State::new(false);
        d.fade_out = true;
        d.fade(0.5);
        assert_eq!(d.alpha, 0.0);
        // a pause (dt 0) stands it; the byte is the truncated 255 x alpha
        let mut p = State::new(false);
        p.fade(0.0);
        p.fade(0.5);
        p.fade(0.0);
        assert_eq!(p.alpha, 0.5);
        assert_eq!(p.level(), 127.0 / 255.0);
    }

    /// The smoothed sticks (FUN_000cade0) go 2.0 a second toward their targets and stop on them from
    /// either side, so a full push takes half a second.
    #[test]
    fn the_sticks_chase_at_two_a_second_without_overshoot() {
        let mut s = State::new(false);
        s.target = Vec2::new(1.0, -1.0);
        s.chase(0.25);
        assert_eq!(s.smooth, Vec2::new(0.5, -0.5));
        s.chase(0.25);
        assert_eq!(s.smooth, Vec2::new(1.0, -1.0));
        s.chase(0.25);
        assert_eq!(s.smooth, Vec2::new(1.0, -1.0));
        s.target = Vec2::new(0.9, 0.0);
        s.chase(1.0);
        assert_eq!(s.smooth, Vec2::new(0.9, 0.0));
        s.chase(0.0);
        assert_eq!(s.smooth, Vec2::new(0.9, 0.0));
    }

    /// The rings: 192, 128 and 64 units, at 255, 178 and 101 of 255 (1.0, 0.7 and 0.4), centred at
    /// rest; with reticule motion the second goes 8 units and the third 16 toward a full push, the sum
    /// truncated, and without it none moves.
    #[test]
    fn the_rings_are_three_sizes_and_move_by_eight_and_sixteen() {
        assert_eq!((ring_size(0), ring_size(1), ring_size(2)), (192.0, 128.0, 64.0));
        let bytes: Vec<u32> = (0..3).map(|i| (ring_alpha(i) * 255.0).round() as u32).collect();
        assert_eq!(bytes, [255, 178, 101]);
        let rest = |i: usize| ring_place(i, ring_size(i), Vec2::ZERO, true);
        assert_eq!((rest(0), rest(1), rest(2)), (Vec2::new(224.0, 144.0), Vec2::new(256.0, 176.0), Vec2::new(288.0, 208.0)));
        let push = Vec2::new(1.0, -1.0);
        let moved = |i: usize, m: bool| ring_place(i, ring_size(i), push, m);
        assert_eq!(moved(0, true), Vec2::new(224.0, 144.0));
        assert_eq!(moved(1, true), Vec2::new(264.0, 168.0));
        assert_eq!(moved(2, true), Vec2::new(304.0, 192.0));
        assert_eq!(moved(2, false), rest(2));
        // half a push: 4 and 8 units, and the truncation toward 0 of a fraction (2.4, -2.4)
        assert_eq!(ring_place(1, 128.0, Vec2::new(0.5, 0.5), true), Vec2::new(260.0, 180.0));
        assert_eq!(ring_place(1, 128.0, Vec2::new(0.3, -0.3), true), Vec2::new(258.0, 173.0));
    }

    /// The lines (0xcabc9-0xcac7d): the pair of 133 and 131 units centred with 25 between is at x 175
    /// and 333; line 2 hidden counts 0 wide; "to self-destruct" (146) 168 and 326; all with their top at
    /// the safe bottom (439 on the 640 x 480 view with the margin 36) less 25.
    #[test]
    fn the_lines_stand_side_by_side_above_the_safe_bottom() {
        assert_eq!(safe_bottom(36.0), 439.0);
        assert_eq!(LINE_HEIGHT, 25.0);
        assert_eq!(lines_place(133.0, 131.0, false, 439.0), (175.0, 333.0, 414.0));
        assert_eq!(lines_place(133.0, 131.0, true, 439.0), (241.0, 399.0, 414.0));
        assert_eq!(lines_place(133.0, 146.0, false, 439.0), (168.0, 326.0, 414.0));
        // no safe margin: the 2 the 478 leaves of the height and the 3 unit edge
        assert_eq!(safe_bottom(0.0), 475.0);
    }

    /// The shadow is half the line's alpha as a dark layer in linear light (play_hints.rs `words`),
    /// nothing at 0.
    #[test]
    fn the_shadow_takes_half_the_alpha() {
        assert_eq!(shadow_alpha(0.0), 0.0);
        assert!((shadow_alpha(1.0) - (1.0 - 0.5f32.powf(2.2))).abs() < 1e-6);
        assert!(shadow_alpha(0.5) < shadow_alpha(1.0));
    }

    /// The HUD off for the level (BF_NO_HUD or the Gameplay tab's HUD OFF) makes none of the type's
    /// rings, whatever the count; with it on they are all made.
    #[test]
    fn the_hud_off_makes_no_rings_and_leaves_the_lines() {
        assert_eq!((rings_made(3, false), rings_made(2, false), rings_made(1, false), rings_made(0, false)), (3, 2, 1, 0));
        assert_eq!((rings_made(3, true), rings_made(1, true), rings_made(0, true)), (0, 0, 0));
    }

    /// An icon cell stops at the centre of its last whole row (`icon_trimmed`): Y's, (112.44, 371.09)
    /// to (135.53, 393.17), at 392.5 with the height cut by the same share of its 22 units (21.3326)
    /// and the hair (`TRIM_HAIR`), which keeps it 32 rows at 1.5 px a unit; one already ending on a
    /// centre or with nothing to cut stays as it is.
    #[test]
    fn an_icon_cell_stops_short_of_the_row_below_it() {
        let y = Rect::new(112.44, 371.09, 135.53, 393.17);
        let (r, s) = icon_trimmed(y, Vec2::new(23.09, 22.0));
        assert_eq!((r.min, r.max.x, r.max.y), (y.min, y.max.x, 392.5));
        assert_eq!(s.x, 23.09);
        assert!((s.y - (22.0 * (392.5 - 371.09) / (393.17 - 371.09) + TRIM_HAIR)).abs() < 1e-4 && (s.y - 21.3426).abs() < 1e-3, "{s}");
        // (at 1.5 px a unit: 32.014 px, which a half-pixel top rounds to 32 rows, not 31)
        assert!(s.y * 1.5 > 32.0 && s.y * 1.5 < 32.5, "{}", s.y * 1.5);
        // the second row of cells (H, I, J end at 415.26) the same way
        assert_eq!(icon_trimmed(Rect::new(0.0, 393.17, 26.10, 415.26), Vec2::new(26.1, 22.0)).0.max.y, 414.5);
        // an edge on a centre, or a cell no taller than the cut, is left alone
        let same = Rect::new(0.0, 10.0, 8.0, 20.5);
        assert_eq!(icon_trimmed(same, Vec2::new(8.0, 10.5)), (same, Vec2::new(8.0, 10.5)));
        let thin = Rect::new(0.0, 20.1, 8.0, 20.4);
        assert_eq!(icon_trimmed(thin, Vec2::new(8.0, 0.3)), (thin, Vec2::new(8.0, 0.3)));
    }

    /// The rings under a mouse on screens of different speeds (play_turret_gun.rs `MouseRate` and
    /// `hud_target` into `chase`): a 125 Hz mouse reporting 2 px a report is 250 px a second, which at
    /// 0.004 rad a pixel is a full push, so the rings run at their 2.0 a second the whole way, 0.5 after a
    /// quarter of a second at any frame rate. With each frame's own pixels (as the rings took them before
    /// the window) the frames of a screen faster than the mouse that have no report took the push back:
    /// both are printed for each rate (`cargo test -- --nocapture`), the window kept on its mark at all
    /// and well above the frame alone from 144 Hz.
    #[test]
    fn the_rings_follow_a_mouse_at_every_frame_rate() {
        use crate::turret_gun::{hud_target, MouseRate};
        for fps in [15.0f32, 30.0, 60.0, 144.0, 200.0, 240.0] {
            let dt = 1.0 / fps;
            let frames = (0.25 * fps).round() as u32;
            let (mut windowed, mut alone) = (State::new(false), State::new(false));
            let (mut w, mut each, mut sent) = (MouseRate::default(), MouseRate::with_window(0.0), 0u32);
            for k in 1..=frames {
                // the mouse's reports up to this frame's end, 125 a second of 2 px
                let reports = (k as f32 * dt * 125.0) as u32;
                let px = Vec2::new(2.0 * (reports - sent) as f32, 0.0);
                sent = reports;
                windowed.target = hud_target(0.0, 0.0, 1.0, w.add(px, dt), 0.004);
                windowed.chase(dt);
                alone.target = hud_target(0.0, 0.0, 1.0, each.add(px, dt), 0.004);
                alone.chase(dt);
            }
            let seconds = frames as f32 * dt;
            println!("{fps} Hz, {seconds:.3} s: the rings at {:.3} with the window, {:.3} on each frame's own pixels (the full run {:.3})",
                     windowed.smooth.x, alone.smooth.x, 2.0 * seconds);
            // (a frame or two with no report at the start costs a step or two: 0.03 of slack)
            assert!((windowed.smooth.x - 2.0 * seconds).abs() < 0.03, "{fps} Hz: {}", windowed.smooth.x);
            if fps >= 144.0 {
                assert!(windowed.smooth.x > alone.smooth.x + 0.1, "{fps} Hz: {} against {}", windowed.smooth.x, alone.smooth.x);
            } else {
                assert!((windowed.smooth.x - alone.smooth.x).abs() < 1e-5, "{fps} Hz");
            }
        }
    }

    /// BF_TEST_TURRET_HUD: the ring count held to three, the two switches optional.
    #[test]
    fn the_test_hook_reads_rings_motion_and_bypass() {
        assert_eq!(parse_test_hud("1"), Some((1, None, None)));
        assert_eq!(parse_test_hud("1,0,0"), Some((1, Some(false), Some(false))));
        assert_eq!(parse_test_hud(" 7, 1 "), Some((MAX_RINGS, Some(true), None)));
        assert_eq!(parse_test_hud("x"), None);
        assert_eq!(parse_test_hud(""), None);
    }
}
