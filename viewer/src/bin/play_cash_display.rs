//! The cash display (#176; viewer/docs/play/cash-display.md): the "+ 300" that rises above the
//! radar when a kill pays, the "+ 3000" of an objective, and the red "- 3000" of a squad member's
//! death; and a deathmatch's kill message, the victim's name rising for the one who killed him
//! (#886, viewer/docs/play/kill-message.md). Written from the code (the rows of its functions are in viewer/docs/code-map/hud.md,
//! the HUD's file: FUN_000b1a00, FUN_000b1bb0, FUN_000b1d70, 0xb1e70 ...); the takes and the
//! Friendly Fire 2 video measured the look.
//!
//! **What it is.** A container widget of the player's HUD (class h_f0bc0b1b, vtable 0x3a0004:
//! FUN_000b1a00, its update 0xb1ac0) holding a pool of 15 text widgets (FUN_000b1a40, FUN_000b1c70
//! makes each one). The campaign's cash (play_flags.rs `Cash`) hands it every amount it adds:
//! FUN_0005c730 (a death's award, FUN_00157070) and FUN_0005c5e0 (a score-trigger's amount) each
//! call FUN_000b1bb0 to take a popup and FUN_000b1d70 to set it, on the widget of every human
//! player (`Campaign::show` queues them; `Pool::take` and `Pool::set` are those two).
//!
//! **Taking a popup (FUN_000b1bb0).** The pool is a ring: the widget taken last (+0xa4) is
//! merged into when it is shown, younger than the container's merge window (+0xa8, 0.4 s), of the
//! same own flag and not a name text (below), so a burst of kills adds up in one popup that keeps
//! its age. Otherwise a last popup under half the window old is pushed on by 3 / 96 x 1.6 = 0.05 s,
//! and the next widget of the ring is taken, its age and value 0.
//!
//! **A name text (FUN_000b1b80, FUN_000b1cc0; #886).** The deathmatch's kill message puts the
//! victim's name in the same container: a take with merging off (always a widget of its own, a last
//! popup under 0.2 s old still pushed on), then the name in place of an amount, its age 0.01, its
//! value 0, green for the player's own kill and pale blue for a squad member's (`Pool::set_name`;
//! who gets it: play_kill_message.rs). Its flag (+0x5c bit 1) keeps any amount from merging into
//! the widget while it holds the name: the widget's next take clears it with the own bit (0xb1c48 /
//! 0xb1c5d), and so does the popup's end (0xb1ec1).
//!
//! **Setting it (FUN_000b1d70).** A fresh popup's age is 0.01; a merged one adds the amount to its
//! value and keeps its age. Its text is `"+%8.0f"` (0x40d720) of the value, or, when the value is
//! 0 or less, `"-%8.0f"` (0x40d710) of its size: a plus or a minus, then the number in eight
//! places, so the sign stays at the left and the digits end in a column. There is no "$" (the
//! "+ $ %d" of the common strings, h_1a06da6d, is the mission bonus list's). Its colour:
//!  * the player's own gain green (30, 190, 30), another's the HUD's pale blue (192, 215, 255,
//!    0x4a5ca0, FUN_000b87a0);
//!  * the player's own loss red (160, 32, 32, 0x4a5c88, FUN_000b8820), another's dark red (90, 10, 10).
//!
//! **Own and another's** (FUN_0005c730 with FUN_0005be70): a death's award passes the character
//! that dealt the killing hit; the widget of the player controlling that character shows it as
//! its own, and with any other attacker (an AI squad member, an enemy, none) every human player's
//! widget shows it as another's. A score-trigger's amount is always the player's own, and the
//! second share of a death (the squad member's penalty) is paid with no attacker: another's.
//! An object's award (a turret's) passes the character the object kept as its killer (#492,
//! play_scenery.rs `Scenery::killer`), and a kill by an explosion chain the character that set off
//! its first object: an AI squad member's turret kill is pale (#233's take24), the player's green.
//! A kill by a turret's bolt is another's even when the player runs the turret: the bolt names the
//! turret (FUN_0022bac0), which FUN_00157070 drops for not being a character. While the player runs
//! a turret a popup is set and ages but isn't drawn (`hud::HudHidden::turret`): one younger than
//! its 1.6 s shows the rest of its rise when he leaves.
//!
//! **Each frame (the update 0xb1e70, with the container's 0xb1ac0).**
//!  * the container's place: the HUD's safe area's left (51) + 5.0 across and its bottom (439) -
//!    148.0 down, truncated, (56, 291), plus 33 or 65 in a view under 600 x 400 (split screen, not
//!    made) and 64 in the deathmatch's mode (`lowered`: (56, 355), on one full screen too, #886);
//!  * a popup shown (age over 0) ages by the frame's time and ends when the age is over its life,
//!    1.6 s (+0x54, FUN_000b1c70): age, value, the own flag and the name flag go back to 0 and the
//!    widget is hidden;
//!  * its alpha is trunc(255 x clamp((1 - age / 1.6) x 6, 0, 1)): whole for the first 1.33 s, then
//!    out over the last 0.27 s;
//!  * its y under the container's is -(trunc(96 x (age / 1.6)^2) + its height): it rises 96 units
//!    over its life, slowly at first (half as far in a view under 600 x 400). The height is the
//!    widget's own field, copied from the measured text at the END of each update, so a widget's
//!    first update uses 0: the first use of each of the 15 widgets is drawn 20 units low, for two
//!    frames (below). FUN_000b1fd0 is the rise, 0xb1f0a the height read;
//!  * the newest popup is drawn on top (FUN_000b2610 swaps it with the last of the draw order).
//!
//! **The order in a frame.** The HUD's update comes before the frame's payments: FUN_000b1d70
//! clears the widget's hidden flag, so a popup is drawn in the frame it is set in as its last
//! update left it (age 0.01, not yet updated), and its first update is the next frame's. Measured
//! on the footage, two ways. The tutorial take12's "+ 3000" (a widget already used, so no low
//! frame) stays at its first height for 10 video frames, 5 game frames at the take's 2.1 video
//! frames to one (ages 0.01, 0.043, 0.077, 0.11, 0.143; the first with a rise of 1 is 0.177),
//! where an update straight after the set would give 4. And the Friendly Fire 2 and Sonic Grenade
//! videos (a console capture, 60 Hz of a 30 Hz game) show a widget's first use 20 units low for
//! two game frames (ink top 294.7 and 295.0 for 4 video frames: 2 + 2 in the Sonic Grenade's
//! pairs), then the 275.0 of three, as the ages 0.077, 0.11 and 0.143 give, then 274.0.
//!
//! **Game frames.** The game's HUD updates once a game frame, 30 a second, so those two low frames
//! last 67 ms. Counted in the demo's frames they would be 133 ms at the capture's default 15 fps
//! and 33 ms live at 60 Hz. So the pool is stepped in game frames of 1/30 s (`GAME_FRAME`,
//! `Pool::advance`): a demo frame completes none, one or several of them (every other frame at
//! 60 Hz, two at 15 fps), each runs the widgets' update and then takes the amounts that are
//! waiting, and the frame draws what the last one left. An amount waits for the next game frame,
//! at most 33 ms. The low start is then four frames at a capture's 60 fps (the console videos'
//! four), two at 30 fps and one at 15 (that frame holds both game frames and shows the state of
//! the second, the first update).
//!
//! **The look.** The body font h_0c626fd5 at 12 points (the widget is made at 16, FUN_000bb4d0,
//! and FUN_000bb600 sets 12: `BODY12`), left-aligned at the container's x, with the one-unit
//! 0a0a0a shadow at half the alpha every record text has. It is a node of the HUD, so the HUD's
//! letterbox fade (play_hud_fade.rs) and the editor's hide take it.
//!
//! **Not done.**
//!  * The awards of the objects that pay but aren't turrets (the Seer Pylon's 800, three class-game
//!    types' 200, 400 and 250000) aren't paid, so they show no popup (#493).
//!  * Not filmed (#492): a kill by a barrel the player set off (green by the code), a kill by a
//!    turret the player runs (pale by the code), the player's own turret kill (green).
//!  * The split-screen sizes (the halved rise, the +33 and +65) aren't made: Reloaded has the one
//!    full screen.
//!  * A sum of exactly 0 (a merge of an amount and its opposite, which nothing makes): the game
//!    negates the value before it formats it (`fchs` at 0xb1deb), so it likely prints "-0" in the
//!    eight places, where `text_of` prints a "-" and a 0. Not checked.
//!
//! Test hooks: none of its own: a kill (`BF_TEST_FIRE` at a test map's enemy), a squad member's
//! death (`BF_TEST_DIE`, `BF_TEST_KILL`) and an objective (`BF_TRIGGER_FIRE`) in a mission make
//! the popups, and a match's kill the name (play_kill_message.rs's recipes). BF_CASH_LOG=1 also
//! prints each amount handed over and each widget it is taken into or merged into, and
//! BF_KILL_LOG=1 each name's widget and place.

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;

use super::fonts::{record_text, Across, RecordText, BODY12};
use super::*;

/// How many popups the pool has: FUN_000b1a40's loop makes 15 (0xf) text widgets.
const SLOTS: usize = 15;
/// The merge window (s): the container's +0xa8, 0x3ecccccd = 0.4 (FUN_000b1a00). A last popup
/// younger than it takes the next amount into its sum (FUN_000b1bb0).
const WINDOW: f32 = 0.4;
/// A fresh popup's age (s): FUN_000b1d70 gives an unused one 0x3c23d70a = 0.01, so it counts as
/// shown from the update after.
const FIRST_AGE: f32 = 0.01;
/// A popup's life (s): the widget's +0x54 = 0x3fcccccd = 1.6 (FUN_000b1c70).
const LIFE: f32 = 1.6;
/// The game's frame (s): the console runs 30 frames a second, and the HUD's update takes each
/// frame's time. Measured, not read from the code: the Friendly Fire 2 and Sonic Grenade videos
/// (60 Hz captures) hold each state of the popup for two video frames, and the tutorial's take12
/// (a capture that runs a little slow) has 2.1 video frames, 35 ms, to a game frame.
/// `Pool::advance` steps the pool in these, so the popup's two low first frames last the same
/// 67 ms at any frame rate.
const GAME_FRAME: f32 = 1.0 / 30.0;
/// The slack (s) `Pool::advance` gives a game frame: a demo frame that is one to within rounding
/// (an f32 step an ulp short of 1/30 s, or a live 33.33 ms) completes it, and doesn't leave it
/// for the next demo frame. The capture's own step at 30 fps needs none: `capture_step` is
/// `1.0 / 30.0` in f32, exactly `GAME_FRAME`. 10 microseconds: far above the f32's error at these
/// sizes, far under any real frame.
const TICK_SLACK: f32 = 1e-5;
/// How far a popup rises over its life (units): the widget's +0x50 = 0x42c00000 = 96.0
/// (FUN_000b1c70), as t squared of the life (FUN_000b1fd0).
const RISE: f32 = 96.0;
/// The alpha's slope: (1 - age / life) x 6.0 ([0x3a5048], FUN_000b1f80), so it is whole until
/// five sixths of the life are gone, then falls to 0 at its end.
const FADE_SLOPE: f32 = 6.0;
/// The container's place from the safe area's left, across (units): 5.0 ([0x3a4fd4], 0xb1ad2).
const LEFT_IN: f32 = 5.0;
/// The container's place from the safe area's bottom, up (units): 148.0 ([0x3a524c], 0xb1af1).
/// Why 148 (what it sits above) is not traced.
const BOTTOM_UP: f32 = 148.0;
/// How much lower the container is in a deathmatch (units): 0xb1ac0 adds 0x40 to its y when the
/// session's level kind is the deathmatch's (0x120785ef; 0xb1b1d-0xb1b33), on the full screen's path
/// as well as the split views'. A squad deathmatch's (0xefb18d28) isn't. A deathmatch's HUD has no
/// radar panel under the popups (FUN_000b8710's build), which is likely why.
const DEATHMATCH_DOWN: f32 = 64.0;
/// How far inside the HUD's margins the safe area is (units): the + 3.0 of FUN_000b2870 and
/// FUN_000b2770 (0x39a848), so with the shipped margins its left edge is at x 51 and its bottom
/// at y 439.
const SAFE_IN: f32 = 3.0;
/// The line the safe area's bottom edge counts the HUD's down margin from (units): 478 (0x1de) in
/// FUN_000b2770, the screen's 480 less 2.
const SAFE_BOTTOM: f32 = 478.0;
/// The screen's height in HUD units (the 4:3 screen the HUD is laid out on).
const SCREEN_H: f32 = 480.0;
/// The amount's colour, the player's own gain: bytes 1e 1e be at the widget's +0x38 (FUN_000b1d70),
/// stored red, blue, green: (30, 190, 30).
const OWN_GAIN: [u8; 3] = [30, 190, 30];
/// Another's gain: the HUD's text colour, the dword 0xffffd7c0 at 0x4a5ca0, bytes c0 d7 ff ff
/// (FUN_000b87a0 sets them): red c0, green d7, blue ff: (192, 215, 255).
const OTHER_GAIN: [u8; 3] = [192, 215, 255];
/// The player's own loss: the dword 0xff2020a0 at 0x4a5c88, bytes a0 20 20 ff (FUN_000b8820 sets
/// them): red a0, then 20 and 20: (160, 32, 32).
const OWN_LOSS: [u8; 3] = [160, 32, 32];
/// Another's loss: 5a 0a 0a stored red, blue, green (FUN_000b1d70): (90, 10, 10).
const OTHER_LOSS: [u8; 3] = [90, 10, 10];
/// The shadow's colour (0a 0a 0a) and its share of the text's alpha (half), drawn one unit down
/// and right (FUN_000c99d0; `RecordText` draws the offset): the same as the mission title card's.
const SHADOW: [f32; 3] = [10.0 / 255.0, 10.0 / 255.0, 10.0 / 255.0];
/// The shadow's share of the text's alpha: half.
const SHADOW_SHARE: f32 = 0.5;
/// The power the game's alphas are raised to for the demo's blend: the console blends the stored
/// sRGB values, Bevy blends in linear light, so the same alpha doesn't give the same picture. 1.4,
/// the HUD fade's (play_hud_fade.rs `BLEND_POWER`, a fit over a lit picture), not 2.2, which is
/// exact only over black (play_title.rs). Measured on this widget: the tutorial take12's "+ 3000"
/// is 0.78 and 0.66 of its whole strength at the game's alphas 0.81 and 0.57 (its last 0.27 s,
/// the game clock of its watch log), where the demo's frames at 2.2 read 0.77 and 0.43; the
/// stored-value blend of a (30, 190, 30) layer over the picture there needs an alpha of 0.73 and
/// 0.46 in linear light: the power 1.5. Only those 8 frames show it.
const BLEND_POWER: f32 = 1.4;
/// Where the popups draw in the order: over the HUD (0) and under the Squad Command menu's
/// backdrop (2) and the radar over it (3), which the menu leaves bright. The demo's layering: not
/// a guess about the game's.
const CASH_Z: i32 = 1;

/// One text widget of the pool (a FUN_000b1c70 widget): the fields the update and the take read.
#[derive(Clone, Debug)]
struct Entry {
    /// +0x4c: seconds since it was set; 0 while it is not showing a popup
    age: f32,
    /// +0x58: the popup's value, the sum of the amounts merged into it
    value: f32,
    /// the flags' +0x5c bit 0: the value is the player's own
    own: bool,
    /// the flags' +0x5c bit 1: it holds a name text (FUN_000b1cc0, #886), which no amount merges
    /// into. A new take clears it with bit 0 (0xb1c48 / 0xb1c5d), and so does the popup's end
    /// (0xb1ec1)
    name: bool,
    /// the flags' +0x13 bit 0: not drawn (the update sets it when the age isn't over 0)
    hidden: bool,
    /// the widget's height (+0xc): the measured text's, copied at the end of an update; 0 until
    /// the first one of a widget that has never shown a text
    height: f32,
    /// the string the widget holds (FUN_000b1d70 sets it; it stays after the popup ends)
    text: String,
    /// the colour (+0x38..0x3a)
    colour: [u8; 3],
    /// the alpha byte (+0x10)
    alpha: u8,
    /// the widget's y under the container's (+6), set by the update
    y: i32,
}

impl Entry {
    /// A widget as FUN_000b1c70 leaves it: the base constructor (0xba5b0) puts it at 0, 0 with
    /// width and height 0 and the alpha 255 (0x437f0000 = 255.0 stored as a byte), and
    /// FUN_000b1c70 sets its hidden flag. Its first popup is drawn from these before its first
    /// update (the order in a frame, in the module notes).
    fn new() -> Self {
        Self { age: 0.0, value: 0.0, own: false, name: false, hidden: true, height: 0.0, text: String::new(), colour: [0; 3], alpha: 255, y: 0 }
    }
}

/// A name for the display's non-merging text: the victim's name the kill message shows the player
/// (#886; play_kill_message.rs), green for his own kill and pale blue for his squad's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KillName {
    /// the name (the victim's: play_kill_message.rs)
    pub text: String,
    /// the player's own kill (FUN_000b1cc0's own argument): green, not the pale blue
    pub own: bool,
}

/// The names that have come in and wait for the display's step (`step`, as `Campaign::shown`'s
/// amounts do): play_kill_message.rs adds them in the schedule before the display's.
#[derive(Resource, Default)]
pub struct KillNames(pub Vec<KillName>);

/// The cash display's pool: its 15 widgets in the ring's order, the ring's two ends and the draw
/// order, with the nodes that draw them.
#[derive(Resource)]
struct Pool {
    /// the 15 widgets (container +0x64..+0x9c)
    entries: Vec<Entry>,
    /// the next widget to take (+0xa0)
    next: usize,
    /// the one taken last (+0xa4); the same as `next` while none has been taken
    last: usize,
    /// the widgets in the order they are drawn, back to front (the container's child list that
    /// FUN_000b2610 reorders)
    order: Vec<usize>,
    /// `Campaign::serial` of the level this belongs to; another level starts it again
    serial: u32,
    /// the widgets' nodes, in the ring's order (made with the first popup of the level)
    nodes: Vec<Entity>,
    /// BF_CASH_LOG is set
    log: bool,
    /// BF_KILL_LOG is set (play_kill_message.rs)
    kill_log: bool,
    /// how much lower the container stands (`lowered`), of the level in play
    lower: f32,
    /// the amounts that have come in and wait for the next game frame (`advance`)
    waiting: Vec<flags::Shown>,
    /// the names that have come in and wait for the next game frame, as `waiting`'s (#886)
    names: Vec<KillName>,
    /// the time (s) the demo's frames have given that no game frame has used yet (`advance`)
    clock: f32,
}

impl Default for Pool {
    fn default() -> Self {
        Self { entries: vec![Entry::new(); SLOTS], next: 0, last: 0, order: (0..SLOTS).collect(), serial: 0, nodes: vec![],
               log: std::env::var("BF_CASH_LOG").is_ok(), kill_log: std::env::var("BF_KILL_LOG").is_ok(), lower: 0.0, waiting: vec![],
               names: vec![], clock: 0.0 }
    }
}

/// What an amount did when its game frame took it, for the log.
struct Applied {
    /// the widget it went to
    widget: usize,
    /// whether it started the widget or was merged into it
    how: Taken,
    /// the widget's text once set
    text: String,
    /// the amount's own flag
    own: bool,
    /// a name text (`set_name`), not an amount
    name: bool,
}

/// What a taken popup did, for the log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Taken {
    /// the last popup took the amount into its sum
    Merged,
    /// a widget of the ring was started
    New,
}

impl Pool {
    /// FUN_000b1bb0 with merging on: the widget the next amount goes in. The last one taken when it
    /// is shown, under the window old, of the same own flag and not a name text (it keeps its age;
    /// the amount adds to its value); else a new one (`next_widget`).
    fn take(&mut self, own: bool) -> (usize, Taken) {
        if self.last != self.next {
            let e = &self.entries[self.last];
            if !e.hidden && e.age < WINDOW && e.own == own && !e.name {
                return (self.last, Taken::Merged);
            }
        }
        (self.next_widget(), Taken::New)
    }

    /// FUN_000b1bb0 with merging off (the name text's take, FUN_000b1b80), and the rest of the
    /// merging one: a last popup under half the window old pushes on by (3 / rise) x life, 0.05 s,
    /// and the next widget of the ring is taken, its age and value 0 and its own and name flags
    /// clear (`and cl, 0xfc`, 0xb1c48 / 0xb1c5d).
    fn next_widget(&mut self) -> usize {
        if self.last != self.next {
            let e = &mut self.entries[self.last];
            if !e.hidden && e.age < WINDOW * 0.5 {
                e.age += (3.0 / RISE) * LIFE;
            }
        }
        let i = self.next;
        self.last = i;
        self.next = (i + 1) % SLOTS;
        let e = &mut self.entries[i];
        e.age = 0.0;
        e.value = 0.0;
        e.own = false;
        e.name = false;
        i
    }

    /// FUN_000b1d70: widget `i` holds `amount`, `own` or another's. Unused (age 0) it starts at
    /// 0.01 s; shown, the amount adds to its value and the age goes on. Its text and colour follow
    /// the sum, and it is drawn again.
    fn set(&mut self, i: usize, amount: f32, own: bool) {
        let e = &mut self.entries[i];
        let value = if e.age <= 0.0 {
            e.age = FIRST_AGE;
            amount
        } else {
            amount + e.value
        };
        e.text = text_of(value);
        e.colour = colour_of(value, own);
        e.value = value;
        e.own = own;
        e.hidden = false;
    }

    /// FUN_000b1cc0: widget `i` holds the name `text`, the player's own or his squad's kill: its age
    /// 0.01, its value 0, green or the pale blue, shown, and flagged a name text.
    fn set_name(&mut self, i: usize, text: &str, own: bool) {
        let e = &mut self.entries[i];
        e.age = FIRST_AGE;
        e.value = 0.0;
        e.own = own;
        e.name = true;
        e.hidden = false;
        e.text = text.to_string();
        e.colour = if own { OWN_GAIN } else { OTHER_GAIN };
    }

    /// FUN_000b2610: widget `i` goes to the back of the draw order's end (the front): it swaps
    /// places with the widget drawn last.
    fn raise(&mut self, i: usize) {
        let Some(at) = self.order.iter().position(|&s| s == i) else { return };
        let last = self.order.len() - 1;
        if at != last {
            self.order.swap(at, last);
        }
    }

    /// The update 0xb1e70 of every widget with the frame's `dt`: a shown popup ages and ends past
    /// its life; the widget is hidden when its age isn't over 0; its alpha and its y (the rise and
    /// the height the PREVIOUS update left) are set; and the height is taken from the text now.
    fn update(&mut self, dt: f32) {
        for e in &mut self.entries {
            if e.age > 0.0 {
                e.age += dt;
                if e.age > LIFE {
                    e.age = 0.0;
                    e.value = 0.0;
                    e.own = false;
                    e.name = false;
                }
            }
            e.hidden = e.age <= 0.0;
            e.alpha = alpha_at(e.age);
            e.y = -(rise_at(e.age) + e.height as i32);
            e.height = if e.text.is_empty() { 0.0 } else { BODY12.height() };
        }
    }

    /// Whether no widget shows a popup (every age is 0 and every widget hidden) and none waits.
    fn is_idle(&self) -> bool {
        self.waiting.is_empty() && self.names.is_empty() && self.entries.iter().all(|e| e.age <= 0.0 && e.hidden)
    }

    /// One demo frame of `dt` seconds, with the amounts `pay` that came in it. The pool runs in
    /// game frames of `GAME_FRAME` (the module notes, "Game frames"): the frame completes none,
    /// one or several of them, and each updates the widgets and then takes the amounts that are
    /// waiting, as the game's frame does (the order in a frame), then the names (`names`, a death's
    /// cash before its name: FUN_00157070 before FUN_00125f40). Returns what each did, for the
    /// log.
    fn advance(&mut self, dt: f32, pay: Vec<flags::Shown>) -> Vec<Applied> {
        self.waiting.extend(pay);
        self.clock += dt;
        let mut done = vec![];
        while self.clock + TICK_SLACK >= GAME_FRAME {
            self.clock = (self.clock - GAME_FRAME).max(0.0);
            self.update(GAME_FRAME);
            for s in std::mem::take(&mut self.waiting) {
                let (i, how) = self.take(s.own);
                self.set(i, s.amount, s.own);
                self.raise(i);
                done.push(Applied { widget: i, how, text: self.entries[i].text.clone(), own: s.own, name: false });
            }
            for n in std::mem::take(&mut self.names) {
                let i = self.next_widget();
                self.set_name(i, &n.text, n.own);
                self.raise(i);
                done.push(Applied { widget: i, how: Taken::New, text: n.text, own: n.own, name: true });
            }
        }
        done
    }
}

/// A popup's text for the value `value` (FUN_000b1d70's string choice and the 0x40d720 / 0x40d710
/// formats): "+%8.0f" of the value over 0, "-%8.0f" of its size at 0 or under.
fn text_of(value: f32) -> String {
    if value > 0.0 { format!("+{value:>8.0}") } else { format!("-{:>8.0}", value.abs()) }
}

/// A popup's colour for the value `value`, the player's own or another's (FUN_000b1d70): a value
/// over 0 is a gain, 0 or under a loss.
fn colour_of(value: f32, own: bool) -> [u8; 3] {
    match (value > 0.0, own) {
        (true, true) => OWN_GAIN,
        (true, false) => OTHER_GAIN,
        (false, true) => OWN_LOSS,
        (false, false) => OTHER_LOSS,
    }
}

/// The alpha byte at age `age` (0xb1f80 and 0xb1eef): trunc(255 x clamp((1 - age / life) x 6, 0, 1)).
fn alpha_at(age: f32) -> u8 {
    (255.0 * ((1.0 - age / LIFE) * FADE_SLOPE).clamp(0.0, 1.0)) as u8
}

/// How far up a popup of age `age` has risen (FUN_000b1fd0): trunc(96 x (age / life)^2).
fn rise_at(age: f32) -> i32 {
    let t = age / LIFE;
    (t * (t * RISE)) as i32
}

/// The container's place (0xb1ac0) in a full-screen view with the HUD's safe margins `safe` (across,
/// down; `Game::hud_safe`): the safe area's left + 5 and its bottom - 148, each truncated, and
/// `lower` further down (`lowered`).
fn container_at(safe: [f32; 2], lower: f32) -> (f32, f32) {
    let left = safe[0].max(0.0) + SAFE_IN;
    let bottom = SCREEN_H - (SCREEN_H + safe[1] - SAFE_BOTTOM).max(0.0) - SAFE_IN;
    ((left + LEFT_IN).trunc(), (bottom - BOTTOM_UP).trunc() + lower)
}

/// How much lower the container stands on the map in play: `DEATHMATCH_DOWN` in a deathmatch,
/// Reloaded's `Mode::deathmatch` on a multiplayer map (`multiplayer`, `damage::multiplayer_map`), 0
/// otherwise. A mission run with `BF_NO_SQUAD` has Reloaded's deathmatch mode but is a mission's
/// level kind, as the game's test reads it. `BF_DEATHMATCH=1` on an sdm_* map lowers it too, which
/// is Reloaded's own: the game tests the level's kind (0x120785ef), not such a switch.
fn lowered(deathmatch: bool, multiplayer: bool) -> f32 {
    if deathmatch && multiplayer { DEATHMATCH_DOWN } else { 0.0 }
}

/// The alpha the demo's UI blend needs for the game's `alpha` (see BLEND_POWER).
fn shown(alpha: f32) -> f32 {
    alpha.powf(BLEND_POWER)
}

/// The popups' schedule: right after the turrets' (`TurretUpdate`, which is after the characters'
/// and the scenery's step, `Update` and `SpecialUpdate`), so every payment of the frame is in
/// the queue. A schedule of its own, as the turrets' is: a system added to `Update` reorders the
/// rest of it (`BF_SCHEDULE_DUMP`, play_determinism.rs; testtools/captures.md), and the maps with
/// no popup then no longer capture as main did.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct CashUpdate;

/// The cash display's schedule and its systems: the nodes made with a level's first popup, then
/// the queue taken and the pool stepped. Added after `turrets::plugin` (its schedule is the one
/// this goes after).
pub fn plugin(app: &mut App) {
    app.init_schedule(CashUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(turrets::TurretUpdate, CashUpdate);
    app.init_resource::<Pool>().init_resource::<KillNames>().add_systems(CashUpdate, (make_nodes, step).chain().run_if(in_state(AppState::Playing)));
}

/// The widgets' nodes, made when the level's first amount or name comes (so a level that pays nothing
/// has none, and nothing else in it changes): a window and the 4:3 screen as the HUD's other
/// roots have, a `HudRoot` (the HUD's fade, hide and turret hide take it), and in it one empty
/// record text per widget in the BODY12 record, with the shadow, in the ring's order. None when the
/// HUD is off for the level (`hud::HudOff`, which `setup_hud` took as the level started, not the
/// setting as it is at the first amount: #510).
#[allow(clippy::too_many_arguments)]
fn make_nodes(mut commands: Commands, campaign: Res<flags::Campaign>, mut pool: ResMut<Pool>, game: Res<GameData>, hidden: Res<hud::HudHidden>,
              off: Res<hud::HudOff>, names: Res<KillNames>, mode: Option<Res<Mode>>, map: Option<Res<CurrentMap>>) {
    if pool.serial != campaign.serial {
        // (a level's start: what the last level had is gone with its entities, `end_play`)
        *pool = Pool { serial: campaign.serial, ..default() };
    }
    if !pool.nodes.is_empty() || (campaign.shown.is_empty() && names.0.is_empty()) || off.0 {
        return;
    }
    pool.lower = lowered(mode.is_some_and(|m| m.deathmatch), map.is_some_and(|m| damage::multiplayer_map(&game.0, &m.0)));
    let window = commands.spawn((hud::HudRoot, Name::new("cash display"), GlobalZIndex(CASH_Z),
                                 if hidden.any() { Visibility::Hidden } else { Visibility::Inherited },
                                 Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0),
                                        justify_content: JustifyContent::Center, ..default() })).id();
    let screen = commands.spawn((Node { height: Val::Percent(100.0), aspect_ratio: Some(4.0 / 3.0), ..default() }, ChildOf(window))).id();
    let (x, y) = container_at(game.0.hud_safe, pool.lower);
    let shadow = Color::srgba(SHADOW[0], SHADOW[1], SHADOW[2], 1.0 - (1.0 - SHADOW_SHARE).powf(BLEND_POWER));
    pool.nodes = (0..SLOTS).map(|i| {
        commands.spawn((ChildOf(screen), ZIndex(i as i32), Name::new(format!("cash popup {i}")),
                        record_text("", x, y, &BODY12, vec![Color::WHITE], Some(shadow), Across::Left))).id()
    }).collect();
}

/// The frame: the pool run through the game frames this frame's time completes (the clock stood
/// still while paused), each updating every widget and then taking and setting each amount handed
/// over, in the order it came (FUN_000b1bb0, then FUN_000b1d70, then FUN_000b2610; `Pool::advance`),
/// then each node given its text, place, colour and alpha. A popup just set is drawn as its last
/// update left it (the order in a frame, in the module notes). With no popup showing and no
/// amount in, it does nothing.
fn step(time: Res<Time>, mut campaign: ResMut<flags::Campaign>, game: Res<GameData>, mut pool: ResMut<Pool>,
        mut names: ResMut<KillNames>, mut nodes: Query<(&mut RecordText, &mut ZIndex)>) {
    let queued: Vec<flags::Shown> = campaign.shown.drain(..).collect();
    if queued.is_empty() && names.0.is_empty() && pool.is_idle() {
        // (no time is owed while nothing shows: the next amount starts the game frames from 0)
        pool.clock = 0.0;
        return;
    }
    pool.names.append(&mut names.0);
    let done = pool.advance(frame_dt(&time), queued);
    let (x, y) = container_at(game.0.hud_safe, pool.lower);
    for a in done {
        if a.name && pool.kill_log {
            println!("kill message: name {:?} in widget {} at ({x}, {y}), {}, for {LIFE} s", a.text, a.widget,
                     if a.own { "own (green)" } else { "the squad's (pale blue)" });
        }
        if pool.log {
            println!("cash display: widget {} {}: {:?}, {}", a.widget, if a.how == Taken::Merged { "merged into" } else { "taken" }, a.text,
                     if a.own { "own" } else { "another's" });
        }
    }
    for (i, &node) in pool.nodes.iter().enumerate() {
        let Ok((mut t, mut z)) = nodes.get_mut(node) else { continue };
        let e = &pool.entries[i];
        // (a widget not shown draws nothing: its text stays in the entry for the height)
        let (text, alpha) = if e.hidden { ("", 0.0) } else { (e.text.as_str(), shown(f32::from(e.alpha) / 255.0)) };
        let colour = Color::srgb_u8(e.colour[0], e.colour[1], e.colour[2]);
        let top = y + e.y as f32;
        if t.text != text {
            t.text = text.to_string();
        }
        if t.x != x {
            t.x = x;
        }
        if t.y != top {
            t.y = top;
        }
        if t.colours.first() != Some(&colour) {
            t.colours = vec![colour];
            t.redraw();
        }
        if t.alpha != alpha {
            t.alpha = alpha;
        }
        let draw = pool.order.iter().position(|&s| s == i).unwrap_or(i) as i32;
        if z.0 != draw {
            z.0 = draw;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The game's frame: 30 a second.
    const DT: f32 = 1.0 / 30.0;

    /// The container sits at the safe area's left + 5 and bottom - 148, (56, 291), with the shipped
    /// margins 48 and 36 (0xb1ac0 over FUN_000b2870 / FUN_000b2770: 51 and 439), and 64 lower in a
    /// deathmatch: (56, 355), but not in a squad deathmatch or in a mission run as a deathmatch.
    #[test]
    fn container_is_the_games_place() {
        assert_eq!(container_at([48.0, 36.0], 0.0), (56.0, 291.0));
        assert_eq!(container_at([48.0, 36.0], lowered(true, true)), (56.0, 355.0));
        assert_eq!(lowered(false, true), 0.0, "a squad deathmatch");
        assert_eq!(lowered(true, false), 0.0, "a mission with BF_NO_SQUAD");
    }

    /// The text is a sign and the number in eight places: a plus for a gain, a minus and the size
    /// for a loss or nothing. Its widths in the body font at 12 are the takes': the "+" at x 57 and
    /// the digits' end at 111 for 3000 and 107 for 300 (the pen at 56 + 56 and 56 + 52, the ink one
    /// short: the takes #129 and the tutorial's take12).
    #[test]
    fn text_and_its_width() {
        assert_eq!(text_of(3000.0), "+    3000");
        assert_eq!(text_of(300.0), "+     300");
        assert_eq!(text_of(-3000.0), "-    3000");
        assert_eq!(text_of(0.0), "-       0");
        assert_eq!(text_of(779.99994), "+     780");
        assert_eq!(BODY12.measure(&text_of(3000.0)), 56.0);
        assert_eq!(BODY12.measure(&text_of(300.0)), 52.0);
    }

    /// The four colours are the code's, by the sign of the sum and the own flag.
    #[test]
    fn colours() {
        assert_eq!(colour_of(300.0, true), [30, 190, 30]);
        assert_eq!(colour_of(300.0, false), [192, 215, 255]);
        assert_eq!(colour_of(-3000.0, true), [160, 32, 32]);
        assert_eq!(colour_of(-3000.0, false), [90, 10, 10]);
        assert_eq!(colour_of(0.0, true), [160, 32, 32]);
    }

    /// A popup rises 96 units over its 1.6 s as the square of the time and is whole until 1.33 s.
    #[test]
    fn rise_and_fade() {
        assert_eq!(rise_at(0.0), 0);
        assert_eq!(rise_at(0.8), 24);
        assert_eq!(rise_at(1.6), 96);
        assert_eq!(alpha_at(0.0), 255);
        assert_eq!(alpha_at(1.3), 255);
        assert_eq!(alpha_at(1.4), 191);
        assert_eq!(alpha_at(1.6), 0);
    }

    /// One game frame as `Pool::advance` runs it: the widgets' update, then the payment of the
    /// frame (written out, so a test can pay with a flavour of its own).
    fn frame(p: &mut Pool, pay: Option<(f32, bool)>) {
        p.update(DT);
        if let Some((amount, own)) = pay {
            let (i, _) = p.take(own);
            p.set(i, amount, own);
            p.raise(i);
        }
    }

    /// A widget's first popup is drawn 20 units low (its height not yet read) for two frames: the
    /// frame it is set in, drawn as the constructor left it (0, 0, whole) before its first update,
    /// and the frame of that update, which still reads the height 0; then it is 20 up. It rises to
    /// 96 and is over after 1.6 s: the age 0.01 + n x 1/30 first passes 1.6 at the 48th update.
    #[test]
    fn one_popup_through_its_life() {
        let mut p = Pool::default();
        frame(&mut p, Some((300.0, true)));
        assert_eq!(p.entries[0].age, FIRST_AGE);
        assert_eq!((p.entries[0].y, p.entries[0].alpha, p.entries[0].hidden), (0, 255, false));
        frame(&mut p, None);
        assert_eq!((p.entries[0].y, p.entries[0].hidden), (0, false));
        frame(&mut p, None);
        assert_eq!(p.entries[0].y, -20);
        let mut updates = 2;
        while !p.entries[0].hidden {
            frame(&mut p, None);
            updates += 1;
        }
        assert_eq!(updates, 48);
        assert_eq!(p.entries[0].value, 0.0);
        assert!(!p.entries[0].own);
    }

    /// The distance a first popup is up (the rise and the height, 0 until it is read) by the frame,
    /// from the one it is set in: 0, 0, then 20 for the ages 0.077, 0.11 and 0.143 (rise 0: 3
    /// frames at the 275.0 of the Friendly Fire 2 and Sonic Grenade videos), 21 for 0.177 and 0.21
    /// (their 274.0: 2 frames), 22 for the next two (273.0), 23 from 0.31.
    #[test]
    fn the_first_frames_of_the_rise() {
        let mut p = Pool::default();
        frame(&mut p, Some((300.0, true)));
        let mut up = vec![];
        for _ in 0..12 {
            up.push(-p.entries[0].y);
            frame(&mut p, None);
        }
        assert_eq!(up, [0, 0, 20, 20, 20, 21, 21, 22, 22, 23, 24, 25]);
    }

    /// Two amounts of the same flavour within 0.4 s are one popup (its age kept, the sum shown);
    /// a third after the window is a popup of its own.
    #[test]
    fn merging() {
        let mut p = Pool::default();
        let (a, _) = p.take(true);
        p.set(a, 300.0, true);
        p.update(DT);
        let age = p.entries[a].age;
        let (b, how) = p.take(true);
        assert_eq!((b, how), (a, Taken::Merged));
        p.set(b, 780.0, true);
        assert_eq!(p.entries[a].text, "+    1080");
        assert_eq!(p.entries[a].age, age);
        for _ in 0..13 {
            p.update(DT);
        }
        assert!(p.entries[a].age >= WINDOW);
        let (c, how) = p.take(true);
        assert_eq!((c, how), (1, Taken::New));
    }

    /// Another's amount right after an own one is a popup of its own, and pushes the first on by
    /// 0.05 s when it is under half the window old (FUN_000b1bb0); older, it leaves it.
    #[test]
    fn another_flavour_takes_the_next_widget() {
        let mut p = Pool::default();
        let (a, _) = p.take(true);
        p.set(a, 300.0, true);
        p.update(DT);
        let age = p.entries[a].age;
        let (b, how) = p.take(false);
        assert_eq!((b, how), (1, Taken::New));
        assert!((p.entries[a].age - (age + 0.05)).abs() < 1e-6);
        p.set(b, 180.0, false);
        // (the second is the last now: a third of its flavour merges into it)
        let (c, how) = p.take(false);
        assert_eq!((c, how), (b, Taken::Merged));
    }

    /// A merge that crosses zero changes the sign and the colour; the penalty is dark red.
    #[test]
    fn a_penalty_is_another_losses_red() {
        let mut p = Pool::default();
        let (a, _) = p.take(false);
        p.set(a, -3000.0, false);
        assert_eq!(p.entries[a].text, "-    3000");
        assert_eq!(p.entries[a].colour, [90, 10, 10]);
        p.update(DT);
        let (b, how) = p.take(false);
        assert_eq!((b, how), (a, Taken::Merged));
        p.set(b, 780.0, false);
        assert_eq!(p.entries[a].text, "-    2220");
    }

    /// The ring has 15 widgets: the 16th taken is the first again, which has its height and shows
    /// 20 up from the frame it is set in (the low first frames are a widget's first use only).
    #[test]
    fn the_ring_wraps_and_a_used_widget_keeps_its_height() {
        let mut p = Pool::default();
        for n in 0..SLOTS {
            p.update(DT);
            let (i, _) = p.take(n % 2 == 0);
            assert_eq!(i, n);
            p.set(i, 100.0, n % 2 == 0);
            // (alternating flavours, each older than the window by the next take)
            for _ in 0..13 {
                p.update(DT);
            }
        }
        for _ in 0..60 {
            p.update(DT);
        }
        assert!(p.entries.iter().all(|e| e.hidden && e.y == -20 && e.alpha == 255));
        p.update(DT);
        let (i, how) = p.take(true);
        assert_eq!((i, how), (0, Taken::New));
        p.set(i, 100.0, true);
        assert_eq!((p.entries[0].y, p.entries[0].hidden), (-20, false));
        p.update(DT);
        assert_eq!(p.entries[0].y, -20);
    }

    /// An amount of 300, the player's own.
    const PAY: flags::Shown = flags::Shown { amount: 300.0, own: true };

    /// Runs `frames` demo frames of `dt` seconds through `Pool::advance`, `PAY` coming in the
    /// first, and lists where widget 0 shows after each: its y (the rise and the height), or None
    /// while it isn't shown.
    fn shown_after(p: &mut Pool, dt: f32, frames: usize) -> Vec<Option<i32>> {
        (0..frames).map(|f| {
            p.advance(dt, if f == 0 { vec![PAY] } else { vec![] });
            let e = &p.entries[0];
            if e.hidden { None } else { Some(e.y) }
        }).collect()
    }

    /// The popup's two low first frames are two game frames, 67 ms, at any frame rate: two demo
    /// frames at 30 fps, four at 60 (the Friendly Fire 2 and Sonic Grenade videos' four video
    /// frames), and at the capture's default 15 fps one, whose two game frames are the set and
    /// the first update (the next frame is up). At 60 the amount waits one frame for its game
    /// frame to complete.
    #[test]
    fn the_low_start_lasts_two_game_frames_at_any_rate() {
        assert_eq!(shown_after(&mut Pool::default(), 1.0 / 30.0, 4), [Some(0), Some(0), Some(-20), Some(-20)]);
        assert_eq!(shown_after(&mut Pool::default(), 1.0 / 15.0, 2), [Some(0), Some(-20)]);
        assert_eq!(shown_after(&mut Pool::default(), 1.0 / 60.0, 8),
                   [None, Some(0), Some(0), Some(0), Some(0), Some(-20), Some(-20), Some(-20)]);
    }

    /// A frame an f32 ulp short of the game frame (0.033333333 s; the capture's own step is
    /// exactly `GAME_FRAME`, but a live or Duration-derived one can come out a hair short) still
    /// completes it, and the clock keeps what frames that aren't multiples of it leave: 30 frames
    /// of 50 ms are 45 game frames, the first of which sets the popup.
    #[test]
    fn frame_times_that_are_not_the_game_frame() {
        let mut p = Pool::default();
        assert_eq!(shown_after(&mut p, 0.033_333_333, 2), [Some(0), Some(0)]);
        let mut p = Pool::default();
        shown_after(&mut p, 0.05, 30);
        assert!((p.entries[0].age - (FIRST_AGE + 44.0 * GAME_FRAME)).abs() < 1e-3, "age {}", p.entries[0].age);
    }

    /// Amounts that come in one frame take the same game frame: the second merges into the first.
    /// None showing and none coming in, the pool does nothing (`is_idle`).
    #[test]
    fn amounts_in_one_frame_merge() {
        let mut p = Pool::default();
        assert!(p.is_idle());
        let done = p.advance(GAME_FRAME, vec![PAY, flags::Shown { amount: 780.0, own: true }]);
        assert_eq!(done.iter().map(|a| a.how).collect::<Vec<_>>(), [Taken::New, Taken::Merged]);
        assert_eq!(done[1].text, "+    1080");
        assert!(!p.is_idle());
    }

    /// #886: a name is a popup of its own with no value, green for the player's own kill and pale
    /// blue for his squad's; no amount merges into it while it holds the name (+0x5c bit 1), of
    /// either flavour, and two in one frame are two widgets, the first pushed on by 0.05 s. The flag
    /// goes with the widget's next take (0xb1c48 / 0xb1c5d) and with its popup's end (0xb1ec1).
    #[test]
    fn a_name_takes_no_amount_and_its_flag_goes_with_its_popup() {
        let mut p = Pool::default();
        p.names = vec![KillName { text: "PLAYER 2".into(), own: true }, KillName { text: "Hawk".into(), own: false }];
        let done = p.advance(GAME_FRAME, vec![]);
        assert_eq!(done.iter().map(|a| (a.widget, a.name, a.own)).collect::<Vec<_>>(), [(0, true, true), (1, true, false)]);
        assert_eq!((p.entries[0].text.as_str(), p.entries[0].colour, p.entries[0].value), ("PLAYER 2", [30, 190, 30], 0.0));
        assert_eq!((p.entries[1].text.as_str(), p.entries[1].colour), ("Hawk", [192, 215, 255]));
        assert!((p.entries[0].age - (FIRST_AGE + 0.05)).abs() < 1e-6, "pushed on: {}", p.entries[0].age);
        // an amount of the name's flavour right after takes the next widget, not the name's
        p.advance(GAME_FRAME, vec![flags::Shown { amount: 300.0, own: false }]);
        assert_eq!((p.entries[1].text.as_str(), p.entries[2].text.as_str()), ("Hawk", "+     300"));
        // the ring comes round: the take of the first name's widget clears the flag, so an amount set
        // in it takes others into its sum
        for _ in 0..SLOTS - 3 {
            let i = p.next_widget();
            p.set(i, 100.0, true);
        }
        let i = p.next_widget();
        assert_eq!(i, 0);
        p.set(i, 100.0, true);
        assert!(!p.entries[0].name);
        assert_eq!(p.take(true).1, Taken::Merged, "a widget that held a name takes amounts again");
        // and the end of a name's popup clears it, with the own flag
        let mut q = Pool::default();
        let i = q.next_widget();
        q.set_name(i, "Hawk", true);
        q.update(LIFE);
        assert!(!q.entries[i].name && !q.entries[i].own);
    }

    /// The newest popup swaps places with the one drawn last (FUN_000b2610).
    #[test]
    fn the_newest_is_drawn_on_top() {
        let mut p = Pool::default();
        p.raise(3);
        assert_eq!(p.order[SLOTS - 1], 3);
        assert_eq!(p.order[3], SLOTS - 1);
        p.raise(3);
        assert_eq!(p.order[SLOTS - 1], 3);
    }
}
