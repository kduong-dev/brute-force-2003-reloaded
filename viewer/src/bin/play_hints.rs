//! The tutorial's HUD hints and button gates (#224, step 5 of #28; viewer/docs/hints.md): the
//! message trigger h_e9b3ae8e, the input trigger h_e2b9c3a2, the event-trigger and the AI events
//! it hears, and the HUD's two hint lines. A child of play_triggers.rs: the three classes are the
//! runtime's (their handlers and updates are `Triggers`' and dispatched from there); this
//! module's systems feed it the frame's virtual buttons and AI events and draw the lines. Written
//! from default.xbe's code (the addresses are in the comments and in
//! viewer/docs/code-map/README.md); take04 confirms the line's place, font and blink to a unit and
//! a frame.
//!
//! The message trigger (vtable 0x395bf0; parser FUN_002077b0, handler 0x2078e0): OPERATE sends
//! OPERATED (its iD, the event's subject and data) to its targets, then sets each player's two
//! hint lines (the widgets at the player view's +0x3c and +0x40, class 0x39f0f8): a line it shows
//! gets the kind, button and text of the trigger's line and starts blinking; one it doesn't is
//! hidden at once.
//!
//! A hint line (constructor FUN_000cb1c0, update 0xcb220; the glyph line's three texts made by
//! 0xc9b50: +0x68 "Press " / "Hold ", +0x64 the button's glyph, +0x6c the text):
//!  * it stands at the HUD's safe area's left (51) and its top (39) + 30 + 16 full screen:
//!    (51, 85); the second line 20 lower. The skill's name below the bars moves 20 lower for each
//!    line up (0xc73b4, play_hud.rs);
//!  * kind 1 is "Press " then the glyph of the pad button bound to its virtual button, kind 2
//!    "Hold " then the glyph (FUN_000ca000); the glyph 3 units lower, the text 4 units after it.
//!    A stick or a d-pad direction is a word instead of a glyph ("D-Pad Up": FUN_000ca1a0); with
//!    no button (kind 0's VB 0) the text alone, from the line's start (FUN_000c9d70);
//!  * the words in the body font at 14 points (h_0c626fd5, the record 0x3c35a8, as the briefings'
//!    subtitles), pale blue (192, 215, 255) over a shadow 1 unit down and right (10, 10, 10) at
//!    half the alpha (FUN_000c99d0); the glyph in the button icon font at 16 (h_0e38a4ca: the atlas
//!    h_0b630034, the record 0x3c6920), white;
//!  * a line just shown blinks: its timer (+0x78) is set to 3 s and counted down by the frame's
//!    time, and it's drawn while the fraction of 2 x the timer is under a half (FUN_000cb410:
//!    +0x7c 4 x 0.5): off 0.25 s, on 0.25 s, six times, then steady. take04's BACK hint: off from
//!    49.77 s, six off phases 0.51 s apart, steady from 52.60 s (the watched take's clock runs
//!    at ~0.95).
//!
//! The input trigger (vtable 0x3954a8; update 0x2008a0): while it's enabled, every frame its
//! virtual button's value isn't 0 on a controller's pad, TRUE (iD 0, no subject, data -1) to its
//! targets. Its `controller` isn't read: any pad counts. A virtual button's value comes from the
//! pad's bindings (0x1e57d0: game-options' `<action>` block and the hard-coded START, BACK and
//! d-pad; FUN_001e7b30 counts a mode 0 binding while it's held, a mode 1 one the frame it goes
//! down). The demo's keys stand for the pad's buttons (`BINDINGS`); none is read while the
//! game's clock is stopped under a menu, as the world isn't updated then.
//!
//! The event-trigger (vtable 0x395440; handler 0x202dd0): an AI event about an object it listens
//! to (FUN_001fe440 hands the object's AI events to its event-triggers: signal 17, the object as
//! the subject, the EVT_ number at the event's +0x14) that passes its filter (FUN_0004c800: with
//! the default h_fe4bc988 the number is its `event-id`, with any other it is the personality
//! priorities of its first object's brain, play_event_filter.rs, #450) goes to its targets as
//! EVENT_MATCH, and it disables itself. The AI events the demo posts (`ai_events`): the events its
//! brains relay (play_alarm.rs `relay`: a heard noise, a call, the damage events, EVT_FIRST_ENEMY_KNOWN),
//! EVT_ENEMY_SEEN the frame a character starts to see a hostile, and a character's health falling
//! under 75, 50 and 25 percent of its most (EVT_HEALTH_PCT_75 / 50 / 25: the damage handler, 0x116180).
//!
//! Test hooks: BF_TEST_VB=<vb>,<s>[,<hold s>][;...] holds a virtual button from that time (the
//! game's clock) for that long (0.1 s by default, and at least the first frame from that time),
//! as a pad would, its first frame the pad's press (`HintWorld::pad_press`, #826: `BF_TEST_VB=6`
//! is the pad's X out of a vehicle, `BF_TEST_VB=36` the pad's A off a turret); BF_HINT_LOG=1 prints the hint
//! lines shown and cleared, the AI events posted, the presses that reach an input trigger and
//! the panels (play_panels.rs).

use std::collections::HashMap;

use bevy::input::InputSystem;

use super::super::briefing::{self, FontAtlas};
use super::super::hud::HudRoot;
use super::*;

/// The hint line's place below the HUD's safe area's top: 30 ([0x3a221c], added at 0xcb280) and
/// 16 more full screen (0xcb2b7, in a view at least 600 x 400), so (51, 85) with game-options'
/// margins (the safe area's left and top: FUN_000b2870 / FUN_000b2800, the margins 48 and 36
/// + SAFE_IN).
const LINE_DOWN: f32 = 30.0 + 16.0;
/// The safe area's edge inside the margins (FUN_000b2870 / FUN_000b2800: + 3.0).
const SAFE_IN: f32 = 3.0;
/// The second line is this much lower full screen (0xcb37b: its +0x74 is 2).
const LINE_STEP: f32 = 20.0;
/// The gap between the glyph and the text: +0x70, 4.0 (FUN_000c9b10), added by FUN_000ca000.
pub(crate) const GLYPH_GAP: f32 = 4.0;
/// The glyph stands this much lower than the words (FUN_000ca000 sets its +6 to 3).
pub(crate) const GLYPH_DROP: f32 = 3.0;
/// A line just shown blinks this long (s): the handler sets +0x78 to at least 3.0 (0x207b3f).
const BLINK_TIME: f32 = 3.0;
/// The blink: shown while the fraction of BLINK_RATE x 0.5 x the timer is under a half
/// (FUN_000cb410 with +0x7c, 4.0 from the constructor): two blinks a second.
const BLINK_RATE: f32 = 4.0;
/// The words' colour: bytes c0 d7 ff (0x4a5ca0, set by 0xc9c0a; the draw's ARGB puts +0x38 red,
/// +0x3a green, +0x39 blue). take04 measures 200-212, 215-228, 251-255.
pub(crate) const TEXT_COLOUR: [u8; 3] = [0xC0, 0xD7, 0xFF];
/// The words' shadow: 1 unit down and right in 0a 0a 0a at half the line's alpha (FUN_000c99d0:
/// alpha x 128). The console blends in stored sRGB values, Bevy's UI in linear light: a dark
/// shadow at a share p is drawn at 1 - (1 - p)^2.2 (as play_stealth.rs `srgb_alpha`).
pub(crate) const SHADOW_COLOUR: [u8; 3] = [10, 10, 10];
const SHADOW_SHARE: f32 = 0.5;
/// "Press " and "Hold " (string ids h_ff43bc83 and h_1cc51f04: FUN_000ca000 for kinds 1 and 2).
const S_PRESS: u32 = 0xFF43_BC83;
const S_HOLD: u32 = 0x1CC5_1F04;
/// The use prompt (a HUD widget of its own, vtable 0x3a02b4, its update 0xaa130): a glyph line as
/// the hint lines are (the same three texts, 0xc9b50; the body font at 14 points full screen,
/// FUN_000ca2f0): for a target in reach whose use takes a hold (0xaad20), "Hold " and the
/// ACTION_BUTTON's glyph (VB 6, the X button: FUN_000ca290 at 0xaa19c), then its text
/// (FUN_000aa600): a world button's "to activate %s." (h_f9d29692, 0xaa801) with its name. take09
/// and take11 show it at the first hint line's place, steady.
const PROMPT_KIND: i64 = 2;
const PROMPT_VB: i64 = 6;
const S_TO_ACTIVATE: u32 = 0xF9D2_9692;
/// A lying gun's lines (FUN_000aa600's weapon case, #17): the character can take it (FUN_000aad20
/// -> FUN_000a9910 agreeing), "Hold [X] to swap %s." (h_f1285f72, 0xaa789) or, for a gun with no
/// magazine prop and no ammo-regen, "Hold [X] to swap %s. (%d shots)" (h_e456c40f, 0xaa774); it
/// can't, "%s cannot pick up %s." (h_0ff85d29, 0xaa7e6), with no "Hold " and no glyph
/// (FUN_000ca000 with the empty glyph): the words from the line's start (#61 take04 3.25 s).
const S_TO_SWAP: u32 = 0xF128_5F72;
const S_TO_SWAP_SHOTS: u32 = 0xE456_C40F;
const S_CANNOT_PICK_UP: u32 = 0x0FF8_5D29;
/// The use prompt stands at the first hint line's place, 20 lower while the HUD's message widget
/// (hud+0xfc: the skill's name) shows, and 20 lower again for each of the update's two tests of
/// the player view's +0x3c, the first hint line (0xaa292-0xaa2e8: the second test reads +0x3c again
/// where +0x40, the second line, would be expected; so 40 under a first line, none for a second).
const PROMPT_STEP: f32 = 20.0;

/// How much lower than its place the use prompt's widget stands (PROMPT_STEP): 20 while the
/// skill's name shows (`label_shown`), 40 more while the first hint line is up (`first_line`). The
/// widget is placed the same whatever it says (0xaa130): a target's line (`draw_prompt`) and, with
/// no target, "switch to %s." (play_hud.rs `Part::SwitchHint`, #969).
pub(crate) fn prompt_drop(label_shown: bool, first_line: bool) -> f32 {
    PROMPT_STEP * (label_shown as u32 + 2 * first_line as u32) as f32
}
/// The button icon font's atlas, h_0b630034 (256 x 512; FUN_000cd5d0 registers its 16-point
/// record with v x 0.5 + 0.684).
pub(crate) const ICON_ATLAS: u32 = 0x0B63_0034;
/// The icon font's 16-point line height (the record 0x3c6920's +4): a glyph's cell is one more.
pub(crate) const ICON_LINE: f32 = 21.0;
/// The icon font's 16-point glyphs the hint lines use, 'A' to 'J' (the record 0x3c6920 from its
/// +0x1c, 0x18 bytes each, read from default.xbe): the cell's corners on the atlas in pixels (u x
/// 256, (v x 0.5 + 0.68359375) x 512 - 1), then the offset, width and advance. A, B, C, D are the
/// A, B, X and Y buttons, E and F the left and right triggers, G START, H BACK, I White, J Black
/// (the atlas's own pictures; take04 BACK, X, B, Y, take08 Black). The renderer takes one of the
/// record's texels off each corner (FUN_000ccd20: (coordinate x size - 1) / size, the record's
/// size, 0x40d644-0x40d650): one atlas row for the 14-point body font, whose cells the demo draws
/// as the record has them (as the briefings do: take01 matches), and two here, the record being 256
/// tall on a 512 atlas; so these are a row higher than the record's. take03 / take04 show it: the
/// top row of START's and BACK's letters drawn, no stray texel of the row below, the discs' top
/// three rows cut (take04's B disc 30 px, 20 rows).
pub(crate) const ICON_GLYPHS: [(char, f32, f32, f32, f32, i8, u8, u8); 10] = [
    ('A', 40.16, 371.09, 63.25, 393.17, 1, 22, 22),
    ('B', 64.25, 371.09, 87.34, 393.17, 1, 22, 22),
    ('C', 88.35, 371.09, 111.44, 393.17, 1, 22, 22),
    ('D', 112.44, 371.09, 135.53, 393.17, 1, 22, 22),
    ('E', 136.53, 371.09, 153.60, 393.17, 1, 16, 17),
    ('F', 154.60, 371.09, 171.67, 393.17, 1, 16, 17),
    ('G', 172.67, 371.09, 204.80, 393.17, 1, 31, 33),
    ('H', 0.00, 393.17, 26.10, 415.26, 4, 25, 30),
    ('I', 27.11, 393.17, 45.18, 415.26, 2, 17, 19),
    ('J', 46.18, 393.17, 64.25, 415.26, 2, 17, 19),
];

/// EVT_HEALTH_PCT_75, _50 and _25 (the EVT_ table 0x3bdb9c), each with the share of the most it
/// marks: posted when a character's health, in whole percent of its most, falls from at least
/// the mark to under it (a character's damage, FUN_00115f90 at 0x116180: 0x39, 0x38, 0x37 against
/// 75, 50, 25).
const HEALTH_EVENTS: [(i32, i64); 3] = [(75, 57), (50, 56), (25, 55)];
/// BF_TEST_VB's default hold (s).
const TEST_HOLD: f32 = 0.1;
/// The hint lines over the rest of the HUD (whose root has no z-index), under the menus (20).
const HINT_Z: i32 = 1;

/// What stands for a pad button in a hint line (FUN_000c9d70's table at 0xc9ee4 by the pad input
/// bound to the virtual button): a letter of the icon font (the face buttons, the triggers,
/// White, Black, START, BACK) or, for a stick or a d-pad direction, a string's words.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Glyph {
    Icon(char),
    Word(u32),
}

/// A virtual button (the VB_ name table 0x3bf39c, its records from 0x3bf398: 5 VB_FIRE, 6
/// VB_ACTION_BUTTON, 7 VB_USE_INV ... 62 VB_OPEN_OBJECTIVES_MENU, 63 VB_USE_HEALTHPACK) as the
/// pad's default bindings give it and the
/// demo's controls stand for it: its number, whether its binding counts the frame it goes down
/// (mode 1) or every frame it's held (mode 0), what its hint shows, and the demo's keys, mouse
/// button and pad buttons (a pad isn't read under BF_BACKGROUND).
struct Binding {
    vb: i64,
    press: bool,
    glyph: Glyph,
    keys: &'static [KeyCode],
    mouse: Option<MouseButton>,
    pads: &'static [GamepadButton],
}

/// The bindings (0x1e57d0 builds them; the modes are game-options' `<action>` h_efb3b9f5 and the
/// hard-coded records'): the pad input each is bound to picks the glyph (0xc9ee4: 9 A 'A', 10 B
/// 'B', 11 X 'C', 12 Y 'D', 13 White 'I', 14 Black 'J', 15 left trigger 'E', 16 right trigger
/// 'F', 17 / 18 the stick clicks' words, 19 START 'G', 20 BACK 'H', 5-8 the d-pad's words). The
/// demo's keys are its controls for the same actions (viewer/docs/play/README.md): the left mouse
/// fires, E and R are the X button (use, reload), G the left trigger, V White, Q Y, Z the left
/// stick's click, Tab B, the digits the d-pad (4 up to Tex's portrait, 2 right to Flint's, 1 down
/// to Brutus's, 3 left to Hawk's), Escape START, the right mouse the right stick's click, Space A,
/// Backspace / I BACK; B stands for Black (its Medkit shortcut is play_itembox.rs's). On the pad,
/// White and Black are the shoulder buttons (as xemu maps them: take08 RB, take09 LB).
const BINDINGS: [Binding; 16] = [
    Binding { vb: 5, press: false, glyph: Glyph::Icon('F'), keys: &[], mouse: Some(MouseButton::Left), pads: &[GamepadButton::RightTrigger2] },
    Binding { vb: 6, press: false, glyph: Glyph::Icon('C'), keys: &[KeyCode::KeyE, KeyCode::KeyR], mouse: None, pads: &[GamepadButton::West] },
    Binding { vb: 7, press: false, glyph: Glyph::Icon('E'), keys: &[KeyCode::KeyG], mouse: None, pads: &[GamepadButton::LeftTrigger2] },
    Binding { vb: 9, press: true, glyph: Glyph::Icon('I'), keys: &[KeyCode::KeyV], mouse: None, pads: &[GamepadButton::LeftTrigger] },
    Binding { vb: 10, press: true, glyph: Glyph::Icon('D'), keys: &[KeyCode::KeyQ], mouse: None, pads: &[GamepadButton::North] },
    Binding { vb: 11, press: false, glyph: Glyph::Word(0x0DB4_9C4B), keys: &[KeyCode::KeyZ], mouse: None, pads: &[GamepadButton::LeftThumb] },
    Binding { vb: 12, press: false, glyph: Glyph::Icon('B'), keys: &[KeyCode::Tab], mouse: None, pads: &[GamepadButton::East] },
    Binding { vb: 13, press: false, glyph: Glyph::Word(0x1E25_1D69), keys: &[KeyCode::Digit4], mouse: None, pads: &[GamepadButton::DPadUp] },
    Binding { vb: 14, press: false, glyph: Glyph::Word(0xF48C_E0DC), keys: &[KeyCode::Digit2], mouse: None, pads: &[GamepadButton::DPadRight] },
    Binding { vb: 15, press: false, glyph: Glyph::Word(0xF1B3_F1AA), keys: &[KeyCode::Digit1], mouse: None, pads: &[GamepadButton::DPadDown] },
    Binding { vb: 16, press: false, glyph: Glyph::Word(0xFB51_5609), keys: &[KeyCode::Digit3], mouse: None, pads: &[GamepadButton::DPadLeft] },
    Binding { vb: 17, press: true, glyph: Glyph::Icon('G'), keys: &[KeyCode::Escape], mouse: None, pads: &[GamepadButton::Start] },
    Binding { vb: 34, press: true, glyph: Glyph::Word(0x1327_F9ED), keys: &[], mouse: Some(MouseButton::Right), pads: &[GamepadButton::RightThumb] },
    Binding { vb: 36, press: true, glyph: Glyph::Icon('A'), keys: &[KeyCode::Space], mouse: None, pads: &[GamepadButton::South] },
    Binding { vb: 62, press: true, glyph: Glyph::Icon('H'), keys: &[KeyCode::Backspace, KeyCode::KeyI], mouse: None, pads: &[GamepadButton::Select] },
    Binding { vb: 63, press: false, glyph: Glyph::Icon('J'), keys: &[KeyCode::KeyB], mouse: None, pads: &[GamepadButton::RightTrigger] },
];

/// A virtual button's binding, if it has one.
fn binding(vb: i64) -> Option<&'static Binding> {
    BINDINGS.iter().find(|b| b.vb == vb)
}

/// One of the HUD's two hint lines as the message triggers leave it (the widget's fields):
/// shown (+0x13 bit 0 clear), what the trigger that last showed it set (its line), the blink's
/// timer (+0x78), who set it, and a count of its changes (the drawing rebuilds on one).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct LineState {
    pub(crate) shown: bool,
    line: data::HintLine,
    timer: f32,
    by: u32,
    serial: u32,
}

/// A BF_TEST_VB entry: the virtual button, from when and for how long (the game's clock), and
/// whether its press has gone down yet (a mode 1 button counts that frame only).
#[derive(Clone, Copy, Debug)]
struct TestPress {
    vb: i64,
    at: f32,
    hold: f32,
    down: bool,
}

/// What a character looked like to the AI events last frame (`ai_events`): its health in whole
/// percent of its most, its most, and whether it saw a hostile.
#[derive(Clone, Copy, Debug)]
struct Watch {
    percent: i32,
    most: f32,
    saw: bool,
}

/// What an event-trigger's filter made of an AI event (FUN_0004c800, `ai_events`): the first object of its list,
/// whose brain the filter reads (None: it has no object, or none made yet), what it read there (None: that object
/// has no brain) and the answer.
#[derive(Clone, Copy, Debug)]
struct Verdict {
    first: Option<u32>,
    brain: Option<event_filter::Reading>,
    passes: bool,
}

/// One AI event of the frame (`ai_events`): the object it is about (by name), its EVT_ number, and for each event-trigger
/// listening to the object whose filter isn't the default, the trigger's place and what the filter made of it.
#[derive(Clone, Debug, Default)]
struct AiEvent {
    object: u32,
    number: i64,
    verdicts: Vec<(usize, Verdict)>,
}

/// The hint side of the triggers' state (`Triggers::hints`), one per level: the HUD's two hint
/// lines, the virtual buttons held this frame (the `buttons` system's), this frame's AI events
/// (`ai_events`'), what those watch, and the panels (play_panels.rs).
#[derive(Default)]
pub(crate) struct HintWorld {
    pub(crate) lines: [LineState; 2],
    held: Vec<i64>,
    /// the virtual buttons whose pad button went down this frame, whatever their mode, and BF_TEST_VB's at the first frame of an
    /// entry (as a pad would press it): a pad's press apart from the keyboard's key for the same button (#826: the get-out, where E
    /// is the keyboard's and the pad keeps its own button, the X out of a vehicle and the game's A off a turret; `pad_press`)
    pad_pressed: Vec<i64>,
    /// the AI events of this frame, each with the verdicts of the filters that read a brain
    ai_events: Vec<AiEvent>,
    watch: HashMap<u32, Watch>,
    /// BF_TEST_VB's entries, read at the level's first frame
    tests: Option<Vec<TestPress>>,
    /// BF_HINT_LOG is set
    pub(crate) log: bool,
    /// the virtual buttons held last frame (BF_HINT_LOG logs a hold the frame it starts)
    logged: Vec<i64>,
    pub(crate) panels: super::panels::PanelWorld,
}

impl HintWorld {
    /// Whether this frame brought input that only the triggers' frame reads, and that is replaced
    /// or lost if that frame doesn't run: virtual buttons pressed or held (`held`, taken afresh every
    /// frame by `buttons`), AI events (`ai_events`, overwritten every frame), or a panel closed since
    /// the last triggers' frame (its press waits in `PanelWorld::closed`). `run` goes on at dt 0 for
    /// such a frame even under a pause that stands it (play_triggers.rs `stands`, #40).
    pub(crate) fn pending(&self) -> bool {
        !self.held.is_empty() || !self.ai_events.is_empty() || self.panels.has_closed()
    }

    /// Whether virtual button `vb` is on this frame (`held`, the `buttons` system's): a mode 1 one
    /// only the frame it goes down, as FUN_001e7b30 counts it, so a press, not a hold. The turret's
    /// Y reads VB 10 so (FUN_0022a7c0, play_turret_control.rs), and the hummer's righting its Y
    /// (play_vehicles.rs). The turret's A read VB_JUMP so until #826 (a tap disconnects, and an A
    /// held since before the take-over doesn't); since #826 it is the pad's alone (`pad_press`), E
    /// being the keyboard's get-out, and Space, VB_JUMP's key, lets no turret go.
    pub(crate) fn on(&self, vb: i64) -> bool {
        self.held.contains(&vb)
    }

    /// Whether a pad's button for virtual button `vb` went down this frame, or BF_TEST_VB's entry for it began (`pad_pressed`): a
    /// press on the pad alone, the keyboard's keys for `vb` left out, read where the frame's buttons are (`buttons`: nothing under
    /// a menu, so a menu's own A, the objectives' close for one, is never taken for it, nor a button the Squad Command menu or its
    /// Move To cursor took off the pads before). The button's own press edge whatever its binding's mode: A's (VB 36) is a mode 1
    /// binding, a press as FUN_001e7b30 counts it, but X's (VB 6) is held (mode 0, the use's hold), so its edge is Reloaded's own.
    /// Reloaded's own split (#826): the game has one pad and no keyboard. A turret's A (VB_JUMP, play_turret_control.rs) and a vehicle's X (VB 6, play_vehicles.rs) read it,
    /// E being the keyboard's get-out for both.
    pub(crate) fn pad_press(&self, vb: i64) -> bool {
        self.pad_pressed.contains(&vb)
    }
}

/// Which hint lines are up (shown, blinking or not), for the skill's name under the bars, which
/// stands 20 lower for each (0xc73b4-0xc73cb; play_hud.rs), and for the drop of the use prompt and
/// the switch hint (`prompt_drop`).
#[derive(Resource, Default)]
pub(crate) struct HintLines(pub(crate) [bool; 2]);

/// The hint lines' nodes and atlases (`build`): each line's node, the icon atlas, the safe
/// area's corner, and the change each line was last drawn for; the use prompt's node and the
/// text and drop it was last drawn with.
/// A place in `Update` before the prompt is drawn (does nothing itself).
pub(crate) fn prompt_set() {}

#[derive(Resource)]
struct HintHud {
    lines: [Entity; 2],
    icons: Option<Handle<Image>>,
    corner: Vec2,
    drawn: [u32; 2],
    prompt: Entity,
    prompt_drawn: Option<(String, f32)>,
}

/// The frame's virtual buttons once a tutorial panel has taken the frame's presses (none reaches
/// the gates under one) and before the objectives menu does (its opening on BACK must still let
/// the BACK gate see it: take04's START hint 3 s of clock after the BACK press), and the AI events
/// before the triggers' frame; the lines after it, and after the use prompt's target is known
/// (play_usables.rs `target`, play_weapon_pickups.rs `use_target`). Both the buttons and the events
/// are replaced every frame and read only by the triggers' frame, which therefore still runs (at
/// dt 0) in the first frame of a modal pause, the one the objectives menu takes in the press's own
/// frame: the BACK press that opens it reaches its gate (play_triggers.rs `stands`, #40).
pub fn plugin(app: &mut App) {
    app.init_resource::<HintLines>()
        .add_systems(OnEnter(AppState::Playing), build.after(setup))
        .add_systems(PreUpdate, buttons.after(InputSystem).after(super::panels::input).before(super::super::objectives::ObjectivesControls)
                     .run_if(in_state(AppState::Playing)))
        .add_systems(Update, (ai_events.before(super::run), draw.after(super::run).after(super::super::weapon_pickups::use_target))
                     .run_if(in_state(AppState::Playing)))
        // (a place in Update before the prompt is drawn, for what else sets the use prompt: play_chopper_board.rs `door_prompt`)
        .add_systems(Update, prompt_set.before(draw).run_if(in_state(AppState::Playing)));
}

/// The first hint line's corner on the 640 x 480 screen, with the HUD's safe margins `safe`
/// (`Game::hud_safe`): the safe area's left and its top + `LINE_DOWN`, (51, 85) with game-options'
/// margins. The use prompt stands there too, and the deathmatch's kill line, which is this line's
/// widget outside a mission (play_kill_message.rs, #886).
pub(crate) fn first_line_corner(safe: [f32; 2]) -> Vec2 {
    Vec2::new(safe[0] + SAFE_IN, safe[1] + SAFE_IN + LINE_DOWN)
}

/// The hint lines' nodes, hidden, in a HUD root of their own, and the icon atlas.
///
/// The lines are a HUD widget and go with the HUD: their root is a `HudRoot`, which the editor's
/// edit mode hides and the letterbox fades with the rest of the HUD (play_hud_fade.rs: alpha 1 - 2 x
/// the bars, #380). A line set under the bars shows once the HUD is back, its blink timer having
/// run on meanwhile (whether the game's widget counts down while the HUD is off isn't traced).
fn build(mut commands: Commands, mut game: ResMut<GameData>, mut images: ResMut<Assets<Image>>, mut cache: ResMut<super::super::hud::HudImages>,
         mut shown: ResMut<HintLines>) {
    let icons = icon_atlas(&mut game.0, &mut images, &mut cache);
    let window = commands.spawn((HudRoot, Name::new("hint lines"), GlobalZIndex(HINT_Z),
                                 Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0),
                                        justify_content: JustifyContent::Center, ..default() })).id();
    let screen = commands.spawn((Node { height: Val::Percent(100.0), aspect_ratio: Some(4.0 / 3.0), ..default() }, ChildOf(window))).id();
    let full = || Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Percent(100.0),
                         height: Val::Percent(100.0), ..default() };
    let lines = [commands.spawn((full(), Visibility::Hidden, ChildOf(screen))).id(), commands.spawn((full(), Visibility::Hidden, ChildOf(screen))).id()];
    let prompt = commands.spawn((full(), Visibility::Hidden, ChildOf(screen))).id();
    let corner = first_line_corner(game.0.hud_safe);
    commands.insert_resource(HintHud { lines, icons, corner, drawn: [0; 2], prompt, prompt_drawn: None });
    shown.0 = [false; 2];
}

/// BF_TEST_VB's entries (see the module notes).
fn read_tests() -> Vec<TestPress> {
    let Ok(v) = std::env::var("BF_TEST_VB") else { return vec![] };
    v.split(';').filter_map(|e| {
        let n: Vec<f32> = e.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        Some(TestPress { vb: *n.first()? as i64, at: *n.get(1)?, hold: n.get(2).copied().unwrap_or(TEST_HOLD), down: false })
    }).collect()
}

/// The frame's virtual buttons (FUN_001e7b30 for each binding): a mode 0 one while any of its
/// keys, its mouse button or its pad buttons is held, a mode 1 one the frame one goes down; the
/// mouse's buttons only while it's captured (the click that captures it doesn't fire); the left
/// one also when the autopilot fires (BF_TEST_FIRE); and BF_TEST_VB's. None while the game's
/// clock is stopped (a menu or a panel over the game: the world isn't updated) or in the map
/// editor's edit mode. Logged with BF_HINT_LOG when one reaches an enabled input trigger
/// (`input_update`). The pads' presses are noted apart too (`HintWorld::pad_press`, #826).
#[allow(clippy::too_many_arguments)]
fn buttons(mut tr: ResMut<Triggers>, keys: Res<ButtonInput<KeyCode>>, mouse: Res<ButtonInput<MouseButton>>, pads: Query<&Gamepad>,
           windows: Query<&Window, With<PrimaryWindow>>, player: Res<Player>, editing: Option<Res<State<editor::EditorMode>>>) {
    let h = &mut tr.hints;
    // (last frame's, for the log: a hold is logged the frame it starts)
    h.logged = std::mem::take(&mut h.held);
    h.pad_pressed.clear();
    if h.tests.is_none() {
        h.tests = Some(read_tests());
        h.log = std::env::var("BF_HINT_LOG").is_ok();
    }
    if paused() || editing.is_some_and(|m| *m.get() == editor::EditorMode::Edit) {
        return;
    }
    let captured = windows.single().is_ok_and(|w| w.cursor_options.grab_mode != bevy::window::CursorGrabMode::None);
    for b in &BINDINGS {
        let on = if b.press {
            keys.any_just_pressed(b.keys.iter().copied()) || b.mouse.is_some_and(|m| captured && mouse.just_pressed(m))
                || pads.iter().any(|p| b.pads.iter().any(|&x| p.just_pressed(x)))
        } else {
            keys.any_pressed(b.keys.iter().copied()) || b.mouse.is_some_and(|m| captured && mouse.pressed(m))
                || pads.iter().any(|p| b.pads.iter().any(|&x| p.pressed(x)))
                || (b.vb == 5 && player.fire)
        };
        if on {
            h.held.push(b.vb);
        }
        // (a pad's press of it, whatever its mode, apart from its keys': #826's get-out)
        if pads.iter().any(|p| b.pads.iter().any(|&x| p.just_pressed(x))) {
            h.pad_pressed.push(b.vb);
        }
    }
    let t = player.sim_time;
    for p in h.tests.iter_mut().flatten() {
        // (held for at least the first frame from its time, a hold shorter than a frame too)
        let within = t >= p.at && (t < p.at + p.hold || !p.down);
        let press = binding(p.vb).is_some_and(|b| b.press);
        if within && (!press || !p.down) && !h.held.contains(&p.vb) {
            h.held.push(p.vb);
        }
        // (the entry's first frame is its pad's press, #826)
        if within && !p.down && !h.pad_pressed.contains(&p.vb) {
            h.pad_pressed.push(p.vb);
        }
        p.down |= within;
    }
}

/// The AI events of this frame, about the characters the triggers know by name (the player and the squad, the copies the
/// triggers spawned among them): the events their brains' handlers relayed since the last frame (play_alarm.rs `relay`:
/// the noises they heard, the calls, a hit's EVT_DAMAGED and the damage events after it, a near miss's EVT_SHOT_AT, EVT_TURRET's post
/// about a hostile turret (#568), their spawn-events, EVT_FIRST_ENEMY_KNOWN, the target pick's EVT_ENEMY_SEEN at each post, #547), EVT_ENEMY_SEEN the frame one
/// with no brain of the demo's that isn't the player's starts to see a hostile (its AI's target: the stand-in for the target
/// pick's post, FUN_0004a860 at 0x4aadd, which a brain relays itself since #547), and a character's health, in whole percent
/// of its most (truncated, as the damage handler's cvttss2si), falling from at least 75, 50 or 25 to under it
/// (`HEALTH_EVENTS`). The game's handler relays each as it takes the message (0x3dd57-0x3dd80); here they come a frame
/// later, before the triggers' frame, which hands them to the event-triggers listening (`event_update`). The filters that read a brain (FUN_0004c800: any but the default) are
/// answered here, where the brains are: the priorities of the trigger's event-id and of the event in the personality of
/// **the trigger's first object**, and the front of that brain's queue (play_event_filter.rs, #450). The relays are taken
/// whether the level has triggers or not.
fn ai_events(mut tr: ResMut<Triggers>, mut player: ResMut<Player>, mut squad: ResMut<Squad>, game: Res<GameData>) {
    let mut events: Vec<(u32, i64, String)> = vec![];
    for u in std::iter::once(&mut *player).chain(squad.0.iter_mut()) {
        let relayed = alarm::take_relayed(u);
        // (a character still being set up, its body not loaded, isn't heard yet)
        if u.trigger_name != 0 && u.loaded.is_some() {
            events.extend(relayed.into_iter().map(|n| (u.trigger_name, n, "its brain's handler relays it".to_string())));
        }
    }
    if tr.live.is_empty() {
        return;
    }
    let mut seen = HashMap::new();
    for (u, controlled) in std::iter::once((&*player, true)).chain(squad.0.iter().map(|m| (m, false))) {
        let name = u.trigger_name;
        if name == 0 || u.loaded.is_none() {
            continue;
        }
        let percent = if u.max_health > 0.0 { (u.health.max(0.0) * 100.0 / u.max_health) as i32 } else { 0 };
        let now = Watch { percent, most: u.max_health, saw: u.ai_target.is_some() };
        if let Some(was) = tr.hints.watch.get(&name).filter(|w| w.most == u.max_health) {
            for &(mark, event) in &HEALTH_EVENTS {
                if was.percent >= mark && percent < mark {
                    events.push((name, event, format!("health {}% -> {percent}%", was.percent)));
                }
            }
            // (a brain's own post is relayed with the rest above: play_brain.rs `pick`)
            if !controlled && u.brain.is_none() && !u.dead && now.saw && !was.saw {
                events.push((name, goals::EVT_ENEMY_SEEN, "starts to see a hostile".into()));
            }
        }
        seen.insert(name, now);
    }
    tr.hints.watch = seen;
    // the brains the filters can read, by the name their character goes by: its personality and its heap
    let brains: HashMap<u32, (u32, event_filter::Heap)> = if events.is_empty() { HashMap::new() } else {
        std::iter::once(&*player).chain(squad.0.iter())
            .filter(|u| u.trigger_name != 0 && !u.absent)
            .filter_map(|u| u.brain.as_ref().map(|b| (u.trigger_name, (b.personality(), event_filter::heap(u, &event_filter::priorities(&game.0, b.personality()))))))
            .collect()
    };
    let mut posted = vec![];
    for (object, number, why) in events {
        let mut verdicts = vec![];
        for i in 0..tr.live.len() {
            let ClassState::Event { event, filter } = tr.live[i].state else { continue };
            if filter == data::EVENT_FILTER_NONE || !tr.listens(i, object) {
                continue;
            }
            let first = tr.first_object(i);
            let brain = first.and_then(|f| brains.get(&f))
                .map(|(personality, heap)| event_filter::reading(&event_filter::priorities(&game.0, *personality), heap, event, number));
            verdicts.push((i, Verdict { first, brain, passes: event_filter::trigger_filter(filter, event, number, brain) }));
        }
        if tr.hints.log {
            println!("t {:.2}: AI event {} about {} ({why})", tr.log_clock, event_filter::name(number), tr.label(object));
        }
        posted.push(AiEvent { object, number, verdicts });
    }
    tr.hints.ai_events = posted;
}

/// A piece of a hint line: a glyph's cell from one of the two atlases, where it goes (units from
/// the line's corner), its size, and its colour; `shadow` for the body font's drop shadows
/// (`words`), whose alpha a line that fades takes as its own share of the line's (the turret's
/// controls, play_turret_hud.rs).
pub(crate) struct Cell {
    pub(crate) icon: bool,
    pub(crate) rect: Rect,
    pub(crate) at: Vec2,
    pub(crate) size: Vec2,
    pub(crate) colour: Color,
    pub(crate) shadow: bool,
}

/// A text in the body font at 14 points as FUN_000ccd20 draws it: each glyph's cell, (width + 1)
/// x 24, at the pen + its offset (a space's left empty), its shadow first; the pen then moved by
/// the offset and the advance. Returns how far the pen went (FUN_000ccae0's width: its furthest).
fn words(cells: &mut Vec<Cell>, text: &str, from: Vec2) -> f32 {
    let shadow = Color::srgba_u8(SHADOW_COLOUR[0], SHADOW_COLOUR[1], SHADOW_COLOUR[2], 255)
        .with_alpha(1.0 - (1.0 - SHADOW_SHARE).powf(2.2));
    let colour = Color::srgb_u8(TEXT_COLOUR[0], TEXT_COLOUR[1], TEXT_COLOUR[2]);
    let (mut pen, mut width) = (0.0f32, 0.0f32);
    let mut glyphs = vec![];
    for c in text.chars() {
        let ((gx, gy, offset, w, _), advance) = briefing::glyph(c);
        if c != ' ' {
            let rect = Rect::new(gx as f32, gy as f32, gx as f32 + w as f32 + 1.0, gy as f32 + briefing::LINE);
            glyphs.push((rect, Vec2::new(from.x + pen + offset as f32, from.y), Vec2::new(w as f32 + 1.0, briefing::LINE)));
        }
        pen += advance;
        width = width.max(pen);
    }
    for &(rect, at, size) in &glyphs {
        cells.push(Cell { icon: false, rect, at: at + Vec2::ONE, size, colour: shadow, shadow: true });
    }
    for (rect, at, size) in glyphs {
        cells.push(Cell { icon: false, rect, at, size, colour, shadow: false });
    }
    width
}

/// A glyph line's cells (a hint line's or the use prompt's; see the module notes): "Press " or
/// "Hold " and the glyph of virtual button `vb` for kinds 1 and 2 (the glyph alone for kind 0),
/// or the word of a stick or a d-pad direction, then `words` 4 units after them; the words alone
/// for a line with no button.
fn layout(kind: i64, vb: i64, words_text: &str, strings: &HashMap<u32, String>) -> Vec<Cell> {
    layout_width(kind, vb, words_text, strings).0
}

/// A kind 0 glyph line, the glyph of virtual button `vb` and `words_text` after it, with its
/// width in units: how far the line reaches from its left, the widget's +0xe, which is the furthest
/// of its children's right edges (the words', here: the glyph's cell, its offset and advance, then
/// `GLYPH_GAP`, then the words' pen). The turret's controls (play_turret_hud.rs) are two of these
/// side by side: the glyph line widgets of FUN_000ca4e0, set by FUN_000c9d70 and FUN_000ca000 as the
/// hint lines are.
pub(crate) fn glyph_line(vb: i64, words_text: &str, strings: &HashMap<u32, String>) -> (Vec<Cell>, f32) {
    layout_width(0, vb, words_text, strings)
}

/// The words alone in a glyph line's look (`words`: the body font at 14 points over its shadow) and how far they reach: the
/// hummer's HUD's label (play_vehicle_hud.rs, #556; the demo's own).
pub(crate) fn text_line(words_text: &str) -> (Vec<Cell>, f32) {
    let mut cells = vec![];
    let reach = words(&mut cells, words_text, Vec2::ZERO);
    (cells, reach)
}

/// `layout`'s cells and the line's width (see `glyph_line`).
fn layout_width(kind: i64, vb: i64, words_text: &str, strings: &HashMap<u32, String>) -> (Vec<Cell>, f32) {
    let text = |id: u32| strings.get(&id).cloned().unwrap_or_default();
    let mut cells = vec![];
    let mut x = 0.0;
    match binding(vb).map(|b| b.glyph) {
        Some(Glyph::Icon(c)) => {
            let lead = match kind {
                1 => text(S_PRESS),
                2 => text(S_HOLD),
                _ => String::new(),
            };
            let pen = if lead.is_empty() { 0.0 } else { words(&mut cells, &lead, Vec2::ZERO) };
            if let Some(&(_, x0, y0, x1, y1, offset, _, advance)) = ICON_GLYPHS.iter().find(|g| g.0 == c) {
                cells.push(Cell { icon: true, rect: Rect::new(x0, y0, x1, y1), at: Vec2::new(pen + offset as f32, GLYPH_DROP),
                                  size: Vec2::new(x1 - x0, ICON_LINE + 1.0), colour: Color::WHITE, shadow: false });
                x = pen + GLYPH_GAP + (offset as f32 + advance as f32);
            }
        }
        Some(Glyph::Word(id)) => {
            x = words(&mut cells, &text(id), Vec2::ZERO) + GLYPH_GAP;
        }
        None => {}
    }
    let reach = x + words(&mut cells, words_text, Vec2::new(x, 0.0));
    (cells, reach)
}

/// The atlas row the icon font's second row of cells starts in (`ICON_GLYPHS`'s H, I and J begin at
/// 393.17, the first row's A to G end at 393.17): the demo's copy of the atlas (`icon_atlas`) opens
/// its gap here.
const ICON_ROW_SPLIT: u32 = 393;
/// The key the demo's icon atlas is cached under in `hud::HudImages` (the texture's name xor this:
/// the demo's own, beside the plain texture's and the grey ones' complements).
const ICON_ATLAS_KEY: u32 = ICON_ATLAS ^ 0x0542_0542;

/// The icon atlas the hint lines and the turret's controls row draw from: **the demo's fix, no part
/// of the game**, for a faint dash under the A and Y glyphs (#542, found at #478). The record's
/// cells for A to G end at row 393.17 and the game point-samples them 1:1, so it never draws a texel
/// past the cell; Bevy filters the magnified node bilinearly, and its last pixel row then takes
/// part of row 393, which holds other art: the top of the second row of cells (a white block at
/// x 113-120 under Y, the Black button's dark top edge under A; the ink above ends at row 390 (391
/// for E, F and G) and row 392 is empty under all seven: read from h_0b630034 through
/// tools/tex_tool.py). So a row is added at
/// `ICON_ROW_SPLIT`, a copy of the empty row 392 (`ICON_GAP` rows), and the second row's cells are
/// drawn from where it moved to (`icon_rect`). Every sample then lands where it did, the glyphs
/// drawing as before at any size, and the row under the first cells is empty. The menus' own
/// uses of the atlas (play_menu.rs `BUTTONS`) are left on the plain texture.
pub(crate) fn icon_atlas(game: &mut Game, images: &mut Assets<Image>, cache: &mut super::super::hud::HudImages) -> Option<Handle<Image>> {
    super::super::hud::texture_edited(game, images, cache, ICON_ATLAS, ICON_ATLAS_KEY, gapped)
}

/// Rows `icon_atlas` adds. One is enough: every sample of A to G lies above row 393.17 (the cell's
/// bottom edge), so the bilinear filter reaches row 393 at most, and that row is the added copy.
const ICON_GAP: u32 = 1;

/// `texture` (width, height, RGBA8) with `ICON_GAP` copies of row `ICON_ROW_SPLIT` - 1 inserted before
/// row `ICON_ROW_SPLIT` (`icon_atlas`). A texture too short to have the row is returned as it is.
fn gapped(w: u32, h: u32, px: Vec<u8>) -> (u32, u32, Vec<u8>) {
    if h < ICON_ROW_SPLIT {
        return (w, h, px);
    }
    let row = w as usize * 4;
    let split = ICON_ROW_SPLIT as usize * row;
    let mut out = Vec::with_capacity(px.len() + ICON_GAP as usize * row);
    out.extend_from_slice(&px[..split]);
    for _ in 0..ICON_GAP {
        out.extend_from_slice(&px[split - row..split]);
    }
    out.extend_from_slice(&px[split..]);
    (w, h + ICON_GAP, out)
}

/// An icon cell's rect on `icon_atlas`: the record's rect, a second-row cell (H, I, J) moved down
/// by the rows added above it.
pub(crate) fn icon_rect(rect: Rect) -> Rect {
    if rect.min.y < ICON_ROW_SPLIT as f32 {
        return rect;
    }
    let g = ICON_GAP as f32;
    Rect::new(rect.min.x, rect.min.y + g, rect.max.x, rect.max.y + g)
}

/// A glyph line's cells as nodes under `parent`, from `corner` (units on the 640 x 480 screen):
/// the icon font's from `icons` (`icon_atlas`, their rects `icon_rect`), the body font's from `font`.
pub(crate) fn spawn_cells(commands: &mut Commands, parent: Entity, cells: Vec<Cell>, corner: Vec2, icons: &Option<Handle<Image>>, font: &Handle<Image>) {
    for c in cells {
        let image = if c.icon { icons.clone() } else { Some(font.clone()) };
        let Some(image) = image else { continue };
        let at = corner + c.at;
        let rect = if c.icon { icon_rect(c.rect) } else { c.rect };
        commands.spawn((ImageNode { rect: Some(rect), color: c.colour, ..ImageNode::new(image) },
                        Node { position_type: PositionType::Absolute, left: Val::Percent(at.x / 6.4), top: Val::Percent(at.y / 4.8),
                               width: Val::Percent(c.size.x / 6.4), height: Val::Percent(c.size.y / 4.8), ..default() },
                        ChildOf(parent)));
    }
}

/// Whether a line blinking with `timer` s left is drawn now (FUN_000cb410: the fraction of
/// BLINK_RATE x 0.5 x the timer under a half; steady once the timer is out).
fn blink_on(timer: f32) -> bool {
    (BLINK_RATE * 0.5 * timer).fract() < 0.5
}

/// After the triggers' frame: each line's blink counted down by the frame's time (the game's
/// clock: still under a menu), its glyphs rebuilt when it changed, shown while it's up and its
/// blink is on; then the use prompt (`draw_prompt`).
#[allow(clippy::too_many_arguments)]
fn draw(mut commands: Commands, time: Res<Time>, mut tr: ResMut<Triggers>, game: Res<GameData>, font: Option<Res<FontAtlas>>,
        hud: Option<ResMut<HintHud>>, mut nodes: Query<&mut Visibility>, mut shown: ResMut<HintLines>,
        (use_panel, player, stamina): (Res<UsePanel>, Res<Player>, Res<super::super::hud::StaminaBar>)) {
    let (Some(mut hud), Some(font)) = (hud, font) else { return };
    let dt = frame_dt(&time);
    for n in 0..2 {
        let state = &mut tr.hints.lines[n];
        state.timer = (state.timer - dt).max(0.0);
        let (line, serial, up, timer) = (state.line, state.serial, state.shown, state.timer);
        shown.0[n] = up;
        if serial != hud.drawn[n] {
            hud.drawn[n] = serial;
            let parent = hud.lines[n];
            commands.entity(parent).despawn_related::<Children>();
            let corner = hud.corner + Vec2::Y * LINE_STEP * n as f32;
            let words_text = game.0.strings.get(&line.text).cloned().unwrap_or_default();
            spawn_cells(&mut commands, parent, layout(line.kind, line.vb, &words_text, &game.0.strings), corner, &hud.icons, &font.0);
        }
        if let Ok(mut v) = nodes.get_mut(hud.lines[n]) {
            let want = if up && blink_on(timer) { Visibility::Inherited } else { Visibility::Hidden };
            if *v != want {
                *v = want;
            }
        }
    }
    draw_prompt(&mut commands, &mut hud, &font.0, &game.0.strings, &mut nodes, &use_panel, &player, &stamina, shown.0[0]);
}

/// The prompt line's kind (1 for Press X, 2 for Hold X, 0 for words alone) and words for a
/// prompt (`Prompt`, FUN_000aa600's cases), from the string table.
fn prompt_words(prompt: &Prompt, strings: &HashMap<u32, String>) -> (i64, String) {
    let text = |id: u32, fallback: &str| strings.get(&id).cloned().unwrap_or_else(|| fallback.to_string());
    match prompt {
        Prompt::Press(words) => (1, (*words).into()),
        Prompt::Activate(what) => (PROMPT_KIND, text(S_TO_ACTIVATE, "to activate %s.").replacen("%s", what, 1)),
        Prompt::Swap { name, shots: None } => (PROMPT_KIND, text(S_TO_SWAP, "to swap %s.").replacen("%s", name, 1)),
        Prompt::Swap { name, shots: Some(n) } => (PROMPT_KIND, text(S_TO_SWAP_SHOTS, "to swap %s. (%d shots)").replacen("%s", name, 1)
            .replacen("%d", &n.to_string(), 1)),
        Prompt::Refuse { who, name } => (0, text(S_CANNOT_PICK_UP, "%s cannot pick up %s.").replacen("%s", who, 1).replacen("%s", name, 1)),
        // (a special-use object's line, made from its own formats: play_special_use.rs `prompt`, #145)
        Prompt::Special { glyph, text } => (if *glyph { PROMPT_KIND } else { 0 }, text.clone()),
    }
}

/// The use prompt (see PROMPT_KIND): a gate's wall panel or a console in reach and in view
/// (play_usables.rs, #262), "Hold [X] to activate panel." / "... console.", or a lying gun's line
/// (play_weapon_pickups.rs, #17: "Hold [X] to swap L-Shot-50.", "Tex cannot pick up Jax-iP.");
/// none while scoped, as before. At the first hint line's place, lowered for the skill's name and
/// a first hint line (`prompt_drop`), steady; rebuilt when its text or place changes. While there's
/// a target the "switch to" line, which is the same widget's in the game, isn't drawn
/// (play_hud.rs, #969).
#[allow(clippy::too_many_arguments)]
fn draw_prompt(commands: &mut Commands, hud: &mut HintHud, font: &Handle<Image>, strings: &HashMap<u32, String>, nodes: &mut Query<&mut Visibility>,
               use_panel: &UsePanel, player: &Player, stamina: &super::super::hud::StaminaBar, first_line: bool) {
    let want = use_panel.prompt.as_ref().filter(|_| player.scope < 0.5).map(|prompt| {
        let (kind, text) = prompt_words(prompt, strings);
        let drop = prompt_drop(stamina.label_shown(), first_line);
        (kind, text, drop)
    });
    if let Some((kind, text, drop)) = want.as_ref().filter(|w| hud.prompt_drawn.as_ref() != Some(&(w.1.clone(), w.2))) {
        let parent = hud.prompt;
        commands.entity(parent).despawn_related::<Children>();
        let vb = if *kind == 0 { 0 } else { PROMPT_VB };
        // (a line with no glyph is set with the empty one, FUN_000ca000 with DAT_004a5ba4: no lead, the
        // glyph's advance 0, the words GLYPH_GAP in as after any glyph. #145: take02's "console is in use."
        // starts 5 px right of where the demo had it at the line's start; #17's "%s cannot pick up %s." is
        // set the same way, FUN_000aa600's row)
        let indent = if *kind == 0 { GLYPH_GAP } else { 0.0 };
        spawn_cells(commands, parent, layout(*kind, vb, text, strings), hud.corner + Vec2::new(indent, *drop), &hud.icons, font);
        hud.prompt_drawn = Some((text.clone(), *drop));
    }
    if let Ok(mut v) = nodes.get_mut(hud.prompt) {
        let vis = if want.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        if *v != vis {
            *v = vis;
        }
    }
}

impl Triggers {
    /// 0x2078e0: a message trigger. Disabled, its base actions; enabled, each entry that answers:
    /// OPERATE sends OPERATED (its iD, the event's subject and data) to its targets, then sets the
    /// player's two hint lines from its own (`set_line`); the rest the base's; the entry counted.
    pub(super) fn message(&mut self, i: usize, ev: Ev) {
        if !self.live[i].enabled {
            return self.base_and_after(i, &ev);
        }
        let mut k = 0;
        while let Some(j) = self.next_entry(i, &ev, k) {
            k = j + 1;
            if self.live[i].t.entries[j].action != act::OPERATE {
                self.base_and_after(i, &ev);
                continue;
            }
            let id = self.live[i].t.id;
            self.send(i, Ev { signal: sig::OPERATED, id, ..ev });
            let ClassState::Message(lines) = self.live[i].state else { return };
            let by = self.live[i].t.name;
            for (n, line) in lines.iter().enumerate() {
                self.set_line(n, *line, by);
            }
            self.entry_used(i, j, &ev);
        }
    }

    /// A message trigger's line `n` on the player's view (0x207a17-0x207b6e): shown, it takes the
    /// line's kind, button and text, and its blink starts over (the widget's update with 1.0,
    /// then +0x78 at least BLINK_TIME: BLINK_TIME); not shown, it's hidden. BF_HINT_LOG prints it.
    fn set_line(&mut self, n: usize, line: data::HintLine, by: u32) {
        let was = self.hints.lines[n];
        let state = &mut self.hints.lines[n];
        if line.show {
            state.line = line;
            state.timer = BLINK_TIME;
            state.serial += 1;
        }
        state.shown = line.show;
        state.by = by;
        if self.hints.log && (line.show || was.shown) {
            let what = if line.show { format!("kind {} VB {} h_{:08x}", line.kind, line.vb, line.text) } else { "cleared".into() };
            println!("t {:.2}: hint line {} {what} by {}", self.log_clock, n + 1, self.label(by));
        }
    }

    /// The handler of the input trigger (0x2007f0) and the event-trigger (0x202dd0) for anything
    /// but an AI event: disabled, the base's; enabled, OPERATE only counted, the rest the base's.
    pub(super) fn counts_operate(&mut self, i: usize, ev: Ev) {
        if !self.live[i].enabled {
            return self.base_and_after(i, &ev);
        }
        let mut k = 0;
        while let Some(j) = self.next_entry(i, &ev, k) {
            k = j + 1;
            if self.live[i].t.entries[j].action != act::OPERATE {
                self.base_and_after(i, &ev);
                continue;
            }
            self.entry_used(i, j, &ev);
        }
    }

    /// 0x2008a0: an input trigger's update: the base update (its FIRST_UPDATE), then while it's
    /// enabled, its virtual button held this frame (`buttons`): TRUE to its targets (iD 0, no
    /// subject, data -1). BF_HINT_LOG: the first frame of each hold.
    pub(super) fn input_update(&mut self, i: usize) {
        self.base_update(i);
        let ClassState::Input { vb } = self.live[i].state else { return };
        if !self.live[i].enabled || vb == 0 || !self.hints.held.contains(&vb) {
            return;
        }
        if self.hints.log && !self.hints.logged.contains(&vb) {
            println!("t {:.2}: VB {vb} held: {} sends TRUE", self.log_clock, self.who(i));
        }
        self.send(i, Ev { signal: sig::TRUE, id: 0, subject: 0, data: -1 });
    }

    /// Whether trigger `i` listens to `object` (its h_0b6b92ba lists it, or the spawn-trigger whose
    /// copy it is: FUN_001fe320's list).
    fn listens(&self, i: usize, object: u32) -> bool {
        self.listeners.get(&object).is_some_and(|l| l.contains(&i))
            || self.copy_of.get(&object).is_some_and(|t| self.copy_listeners.get(t).is_some_and(|l| l.contains(&i)))
    }

    /// The first object of trigger `i`'s list (h_0b6b92ba), as the character that stands for it now: the copy a spawn-trigger
    /// made (FUN_001fb020 resolves a spawn-trigger to its copy; its latest, or the one the squad's start made), else the
    /// object itself; None for a list with no object or a spawn-trigger that has made none. The object FUN_0004c800 reads
    /// the brain of (EAX at its call, 0x202dd0).
    fn first_object(&self, i: usize) -> Option<u32> {
        let o = *self.live[i].t.objects.first()?;
        let Some(&k) = self.by_name.get(&o).filter(|&&k| matches!(self.live[k].state, ClassState::Spawn { .. })) else { return Some(o) };
        match self.live[k].state {
            ClassState::Spawn { copy, .. } if copy != 0 => Some(copy),
            _ => self.copy_of.iter().filter(|&(_, &t)| t == k).map(|(&c, _)| c).min(),
        }
    }

    /// An event-trigger's update (0x20a5a0: the base update), then this frame's AI events about the objects it listens to,
    /// as its handler (0x202dd0) takes FUN_001fe440's signal 17: disabled, the base's; enabled, an event that passes its
    /// filter (FUN_0004c800) goes to its targets as EVENT_MATCH (the AI event's fields, FUN_001fdee0: iD 0, the object,
    /// data -1) and it disables itself (its vtable +0x48, the base's 0x1feff0). With the default filter h_fe4bc988 the
    /// event's number must be the trigger's `event-id`; with another (the tutorial's, e23's and the campaign's
    /// h_08267484) `ai_events` has read the brain of the trigger's first object and left the verdict
    /// (play_event_filter.rs). BF_HINT_LOG and BF_TRIGGER_LOG print what passed and what a filter refused, with the
    /// priorities it read.
    pub(super) fn event_update(&mut self, i: usize) {
        self.base_update(i);
        let ClassState::Event { event, filter } = self.live[i].state else { return };
        let events: Vec<(u32, i64, Option<Verdict>)> = self.hints.ai_events.iter().filter(|e| self.listens(i, e.object))
            .map(|e| (e.object, e.number, e.verdicts.iter().find(|v| v.0 == i).map(|v| v.1))).collect();
        for (object, number, verdict) in events {
            let ev = Ev { signal: sig::AI_EVENT, id: 0, subject: object, data: -1 };
            if !self.live[i].enabled {
                self.base_and_after(i, &ev);
                continue;
            }
            let passes = if filter == data::EVENT_FILTER_NONE { number == event } else { verdict.is_some_and(|v| v.passes) };
            if self.log || self.hints.log {
                let note = verdict.map_or(String::new(), |v| format!(" ({})", self.explain(filter, event, number, &v)));
                if passes {
                    println!("t {:.2}: {} hears {} about {}{note}", self.log_clock, self.who(i), event_filter::name(number), self.label(object));
                } else if filter != data::EVENT_FILTER_NONE {
                    println!("t {:.2}: {} doesn't take {} about {}{note}", self.log_clock, self.who(i), event_filter::name(number), self.label(object));
                }
            }
            if !passes {
                continue;
            }
            self.send(i, Ev { signal: sig::EVENT_MATCH, ..ev });
            self.disable(i);
        }
    }

    /// What a filter read and answered, for the log: the filter, the brain it read (the trigger's first object's) and the
    /// priorities of the trigger's event-id (P1), of the event (P2) and of the front of the queue (F), and the larger of
    /// the last two (M).
    fn explain(&self, filter: u32, event: i64, number: i64, v: &Verdict) -> String {
        let op = match filter {
            event_filter::FILTER_AT_LEAST => "M >= P1",
            event_filter::FILTER_OVER => "M > P1",
            event_filter::FILTER_AT_MOST => "M <= P1",
            event_filter::FILTER_UNDER => "M < P1",
            event_filter::FILTER_SAME => "the numbers equal",
            _ => "a filter the game answers false",
        };
        let Some(first) = v.first else {
            // FUN_0004c800 answers false for a null object: the list's first object is a spawn-trigger that has made no copy yet
            return format!("filter h_{filter:08x}, {op}: the trigger's first object isn't in the world (its spawn-trigger has made no copy), so the filter answers false");
        };
        let whose = self.label(first);
        match v.brain {
            None => format!("filter h_{filter:08x}, {op}: {whose} has no brain"),
            Some(r) => format!("filter h_{filter:08x}, {op}: the brain of {whose}: P1 {} of {}, P2 {} of {}, F {}{}", r.p1, event_filter::name(event), r.p2, event_filter::name(number),
                               r.front.map_or("none: the queue is empty".to_string(), |f| f.to_string()),
                               r.most().map_or(String::new(), |m| format!(", M {m}"))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::live as tests_live;
    use super::*;

    /// The demo's icon atlas (`gapped`, `icon_rect`): a copy of row 392 goes in before row 393, the
    /// rows from 393 move down by one and the second row's cells with them; the first row's stay.
    #[test]
    fn the_icon_atlas_has_a_blank_row_under_the_first_cells() {
        let (w, h) = (2u32, 395u32);
        let px: Vec<u8> = (0..h).flat_map(|y| std::iter::repeat_n((y % 200) as u8, w as usize * 4)).collect();
        let (w2, h2, out) = gapped(w, h, px);
        assert_eq!((w2, h2, out.len()), (2, 396, 2 * 396 * 4));
        let row = |y: usize| out[y * 8];
        assert_eq!((row(391), row(392), row(393), row(394), row(395)), (191, 192, 192, 193, 194));
        let a = Rect::new(40.16, 371.09, 63.25, 393.17);
        assert_eq!(icon_rect(a), a);
        let y0 = ICON_GLYPHS[7].2;
        let h_cell = Rect::new(0.0, y0, 26.10, 415.26);
        assert_eq!(icon_rect(h_cell), Rect::new(0.0, y0 + 1.0, 26.10, 416.26));
        assert_eq!(gapped(2, 100, vec![0; 800]).1, 100);
    }

    /// The atlas rows the gap leans on, read from the game: row 392 of h_0b630034 has no ink (alpha 0)
    /// under the first row's cells (x 40 to 205; the triggers' and START's ink reaches row 391), and the second row's cells (H, I, J) begin
    /// in row 393 and end before the empty rows 414 to 417.
    #[test]
    #[ignore = "needs the game's data"]
    fn the_rows_under_the_first_cells_are_empty_in_the_atlas() {
        let dir = std::env::var_os("BF_DATA_DIR").map(std::path::PathBuf::from).unwrap_or_else(|| "../Brute Force/data".into());
        let mut game = bf_viewer::bf::character::Game::load(&dir).expect("the game's data");
        let (w, h, px) = game.texture_rgba(ICON_ATLAS).expect("the icon atlas");
        assert_eq!((w, h), (256, 512));
        let alpha = |x: u32, y: u32| px[((y * w + x) * 4 + 3) as usize];
        assert!((40..206).all(|x| alpha(x, 392) == 0));
        for y in 414..418 {
            assert!((0..70).all(|x| alpha(x, y) == 0), "row {y}");
        }
        assert!((0..70).any(|x| alpha(x, 393) > 0));
    }

    /// A line just shown blinks off six times, a quarter second each, then stays on (FUN_000cb410
    /// with BLINK_TIME and BLINK_RATE; take04's BACK hint: six off phases, then steady).
    #[test]
    fn a_new_line_blinks_six_times() {
        let (mut offs, mut was, mut t) = (0, true, BLINK_TIME);
        while t > 0.0 {
            let on = blink_on(t);
            if was && !on {
                offs += 1;
            }
            was = on;
            t -= 0.01;
        }
        assert_eq!(offs, 6);
        assert!(blink_on(0.0));
    }

    /// `pending` is what only the triggers' frame reads: nothing for a fresh world, true for a pressed
    /// button or an AI event (a pause that stands the triggers' frame would lose either: #40).
    #[test]
    fn pending_input_is_what_only_the_triggers_frame_reads() {
        let mut h = HintWorld::default();
        assert!(!h.pending());
        h.held.push(62);
        assert!(h.pending());
        h.held.clear();
        assert!(!h.pending());
        h.ai_events.push(AiEvent { object: 7, number: 56, ..Default::default() });
        assert!(h.pending());
        h.ai_events.clear();
        assert!(!h.pending());
    }

    /// A spawn-trigger named `name` (`copy` the copy it made last, 0 for none yet), as play_triggers.rs's tests make one.
    fn spawn_live(name: u32, copy: u32) -> Live {
        let class = Class::Spawn { template: 7, copy_name: 0, ai_point: 0, fade: 1.0, delay: 0.0, rearm: true, member_check: true };
        let state = ClassState::Spawn { armed: true, rearm: true, pending: 0.0, delay: 0.0, template: 7, copy_name: 0, fade: 1.0, copy, member: None, check: true };
        tests_live(h("spawn-trigger"), name, class, state, &[], &[])
    }

    /// An event-trigger named `name` (`event-id` `event`, `filter`) listing `objects`, sending to `targets`: its EVENT_MATCH
    /// reaches a timer that starts on it.
    fn event_live(name: u32, event: i64, filter: u32, objects: &[u32], targets: &[u32]) -> Live {
        let mut l = tests_live(h("event-trigger"), name, Class::Event { event, filter }, ClassState::Event { event, filter }, &[], targets);
        l.t.objects = objects.to_vec();
        l
    }

    /// The first object of an event-trigger's list is the character that stands for it now (FUN_001fb020): a spawn-trigger
    /// stands for the copy it made last, and for none before it has made one (the filter then reads a null object and answers
    /// false); the squad's start (no `copy`, but copies on the map) the smallest copy; any other object stands for itself, and
    /// an empty list has none (#450's review).
    #[test]
    fn the_first_object_is_the_copy_a_spawn_trigger_made() {
        let (spawn, other, copy, squad_a, squad_b) = (0x0000_0100, 0x0000_0200, 0x0000_0301, 0x0000_0402, 0x0000_0401);
        let mut tr = Triggers::default();
        tr.live.push(spawn_live(spawn, 0));
        tr.live.push(event_live(0x10, 48, data::EVENT_FILTER_NONE, &[spawn, other], &[]));
        tr.live.push(event_live(0x11, 48, data::EVENT_FILTER_NONE, &[other, spawn], &[]));
        tr.live.push(event_live(0x12, 48, data::EVENT_FILTER_NONE, &[], &[]));
        tr.live.push(tests_live(h("router-trigger"), other, Class::Other, ClassState::Other, &[], &[]));
        tr.by_name.extend([(spawn, 0), (other, 4)]);
        assert_eq!(tr.first_object(1), None, "a spawn-trigger that has made no copy stands for none");
        assert_eq!(tr.first_object(2), Some(other), "a trigger that isn't a spawn-trigger stands for itself");
        assert_eq!(tr.first_object(3), None, "an empty list");
        tr.live[0].state = ClassState::Spawn { armed: true, rearm: true, pending: 0.0, delay: 0.0, template: 7, copy_name: 0, fade: 1.0, copy, member: None, check: true };
        assert_eq!(tr.first_object(1), Some(copy), "the copy it made last");
        // (the squad's start: no copy of its own, two on the map: the smallest)
        tr.live[0].state = ClassState::Spawn { armed: true, rearm: true, pending: 0.0, delay: 0.0, template: 7, copy_name: 0, fade: 1.0, copy: 0, member: None, check: true };
        tr.copy_of.extend([(squad_a, 0), (squad_b, 0)]);
        assert_eq!(tr.first_object(1), Some(squad_b));
    }

    /// The verdict `ai_events` left drives an event-trigger with a filter: a passing one sends EVENT_MATCH to its targets and
    /// disables the trigger, a refusing one (a footstep under e23's shot) sends nothing and leaves it enabled and listening; with
    /// the default filter the numbers decide and the verdict is ignored (#450's review).
    #[test]
    fn a_refusing_verdict_sends_no_event_match() {
        let (object, timer, trigger) = (0x0000_0100, 0x0000_0020, 0x0000_0010);
        let timer_live = || tests_live(h("timer-trigger"), timer, Class::Other,
                                       ClassState::Timer { running: false, looping: false, stops: true, initial: 5.0, current: 5.0, subject: 0 },
                                       &[(sig::EVENT_MATCH, act::OPERATE)], &[]);
        let running = |tr: &Triggers| matches!(tr.live[1].state, ClassState::Timer { running: true, .. });
        let build = |filter: u32| {
            let mut tr = Triggers::default();
            tr.live.push(event_live(trigger, 48, filter, &[object], &[timer]));
            tr.live.push(timer_live());
            tr.by_name.extend([(trigger, 0), (timer, 1)]);
            tr.listeners.insert(object, vec![0]);
            tr
        };
        let reading = event_filter::Reading { p1: 13.0, p2: 9.0, front: Some(9.0) };
        let heard = |number: i64, passes: bool| AiEvent { object, number, verdicts: vec![(0, Verdict { first: Some(object), brain: Some(reading), passes })] };
        // (the filter h_08267484, a footstep: refused; nothing starts, the trigger stays on)
        let mut tr = build(event_filter::FILTER_AT_LEAST);
        tr.hints.ai_events = vec![heard(52, false)];
        tr.event_update(0);
        assert!(!running(&tr) && tr.live[0].enabled, "a refused event starts nothing");
        // (the shot: passes, the timer starts and the trigger disables itself)
        tr.hints.ai_events = vec![heard(48, true)];
        tr.event_update(0);
        assert!(running(&tr) && !tr.live[0].enabled, "a passing event is matched once");
        // (the default filter: the numbers decide, a verdict with no brain read or a refusing one doesn't matter)
        let mut tr = build(data::EVENT_FILTER_NONE);
        tr.hints.ai_events = vec![AiEvent { object, number: 52, verdicts: vec![] }];
        tr.event_update(0);
        assert!(!running(&tr), "another number");
        tr.hints.ai_events = vec![AiEvent { object, number: 48, verdicts: vec![] }];
        tr.event_update(0);
        assert!(running(&tr), "the trigger's own number, whatever the brain holds");
        // (an event about an object it doesn't listen to is none of its business)
        let mut tr = build(event_filter::FILTER_AT_LEAST);
        tr.hints.ai_events = vec![AiEvent { object: 0x0000_0999, number: 48, verdicts: vec![(0, Verdict { first: Some(object), brain: Some(reading), passes: true })] }];
        tr.event_update(0);
        assert!(!running(&tr));
    }

    /// The log's reading of a refusal names what was read, and for a first object that isn't in the world (a spawn-trigger with no
    /// copy yet) says so instead of printing a brain's priorities.
    #[test]
    fn a_refusal_is_explained_by_what_was_read() {
        let tr = Triggers::default();
        let none = Verdict { first: None, brain: None, passes: false };
        assert!(tr.explain(event_filter::FILTER_AT_LEAST, 48, 52, &none).contains("isn't in the world"));
        let read = Verdict { first: Some(7), brain: Some(event_filter::Reading { p1: 13.0, p2: 9.0, front: Some(9.0) }), passes: false };
        let why = tr.explain(event_filter::FILTER_AT_LEAST, 48, 52, &read);
        assert!(why.contains("M >= P1") && why.contains("P1 13") && why.contains("P2 9") && why.contains("M 9"), "{why}");
    }

    /// Every icon a binding names has its cell (FUN_000c9d70's letters in ICON_GLYPHS).
    #[test]
    fn every_icon_binding_has_a_cell() {
        for b in &BINDINGS {
            if let Glyph::Icon(c) = b.glyph {
                assert!(ICON_GLYPHS.iter().any(|g| g.0 == c), "VB {} glyph {c}", b.vb);
            }
        }
    }
}
