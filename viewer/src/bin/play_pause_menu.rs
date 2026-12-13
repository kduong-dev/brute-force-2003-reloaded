//! The in-game pause menu (#40; viewer/docs/play/pause-menu.md): START (the demo's Escape) opens
//! game-options' menu h_fdcd29b4, OPTIONS, over the frozen game: RESUME GAME, RESTART MISSION,
//! RESTART CHAPTER (a later zone only), AIMING: STANDARD / INVERTED, Reloaded's own SETTINGS (#514)
//! and QUIT, 272 x 204 at (184, 138) on the 640 x 480 screen. Written from the code
//! (todo/40-pause-menu leads.md; the addresses are in the comments and viewer/docs/code-map/) and
//! measured on six takes (spec.md).
//!
//! **Opening** (the player manager's world-update step, FUN_0008c8c0): `VB_PAUSE`, START, opens it
//! for the player who pressed it in every mode, unless the cutscene bit is set (world+0xc50 bit 4:
//! `script::in_cutscene`) or another menu has the game paused (the objectives menu, a tutorial
//! panel, the item list and the Squad Command menu: START can't open it over them). The panel is
//! drawn in one frame with no sound, RESUME GAME selected, every time. The frame START is read in
//! still runs its world update, and the next is the first paused one (the menu's open queues the
//! app's pause, which the session takes at its next frame's pre-update: 0x100a90, FUN_0007a230),
//! so `input` opens it and `hold` takes the game's clock (`PAUSE_MENU`) one frame later, and the
//! tutorial's START gate (play_hints.rs) sees the same press as the game's. That press is the
//! gate's and the mouse's too (`mouse_capture` frees the mouse), so it isn't taken.
//!
//! **What stands still** (FUN_00068d20 paused): the whole world update, which `frame_dt` has at 0
//! with the clock held (the characters, the AI, the effects, the timers, the doors, a grenade's
//! fuse, the match's clock), the HUD's update (`hud_step`, the squad-switch chevrons' clock too:
//! play_hud.rs `AppClock`), the player controller's (it returns at once under a modal menu,
//! 0x1332b8-0x1332cc: `modal_pause()` in play.rs, so a grenade's charge and the item section stand
//! and a button still held reads again at the close, and pausing mid-charge doesn't throw it), the
//! triggers' update (from the pause's second frame on: the events queued wait for the close; the
//! first frame, and a later one that brings a press, an AI event or a closed panel's, which only
//! that update reads and the next frame replaces, runs at dt 0: play_triggers.rs `stands`), and
//! **all sound**: the sound system's pause (FUN_0007a360 with its argument set, which a modal menu
//! of request flags 0x13 gives it: FUN_001824e0 pauses every playing voice of the four classes,
//! sfx, speech, ambient and music, in place) is every voice that plays at the pause paused and, at
//! the close, resumed where it was (`hold`): no fade, no restart. The menu's own sounds start after
//! the pause and play, as voices of their own (`MenuVoice`); a voice that starts while the clock is
//! held (the first paused frame still runs part of the world) is created paused and resumed at the
//! close (`quiet`). The draw
//! goes on: the world as it stood, no dim and no blur, the HUD as it stood, the panel over it (its
//! top and bottom bands let the world through, alpha 180, its body is opaque).
//!
//! **The game's pause rule** (0x100a90) is that a modal menu pauses the game only with one player
//! and no System Link. The demo has no second player and no System Link, so it always pauses,
//! squad deathmatch too (the original starts none with one player, "One of the squads is empty.":
//! the demo's own one-player match takes the campaign's rule).
//!
//! **The items** (game-options' data, the default controller's handlers 0xf88e0 and 0xf8ab0):
//!  * RESUME GAME and AIMING (A on either) close the menu (the menu system's close, +0x14);
//!  * RESTART MISSION asks "Are you sure you want to restart the mission and lose your progress?"
//!    (h_fea94d0f) in a campaign, "... the mission?" (h_0c0ef012) in any other mode, then
//!    FUN_00084da0: the campaign's mission again from its first zone's briefing
//!    (play_mission.rs `Go::ReplayMission`, "Saving..." and "Saving Campaign..." on the status
//!    line for a second each as take02 shows), a match's map again as the same match (take06:
//!    black, LOADING, a fade in at the spawn: play_menu.rs `restart_match`);
//!  * RESTART CHAPTER (h_14bb3852, "... restart this chapter and lose your progress?") is hidden
//!    when the zone is its campaign `<level>`'s first (FUN_000f7420: the session's first zone
//!    name against the current level's, case-blind): in the tutorial, every one-zone mission and
//!    every deathmatch and squad deathmatch map (one `<zone>` each) and in a mission's first
//!    zone, and AIMING and QUIT then move up a row. FUN_00084e80: `Go::ReplayChapter`;
//!  * AIMING is a spinner (h_fbe6d17c, the choices STANDARD and INVERTED, which wrap): LEFT and
//!    RIGHT flip the shown choice at once (the spinner's sound) and **nothing is applied until the
//!    menu closes by anything but B**: A, a second START, RESUME GAME or an accepted box
//!    apply it (`FUN_000f7960`: the player's profile's `aim-invert-enabled`, and "Updating player
//!    profile..." on the status line for 1 s), B and BACK drop it. Inverted turns the vertical
//!    look the other way (`FUN_001e7a40`: the control set's +8 is -1.0, the player controller's
//!    look is -VB_LOOK_AXIS x that): `AimInvert`, which `read_input` applies to the mouse's up and
//!    down; the turn isn't touched. The demo has no profiles (#27): the choice is the settings'
//!    (`Settings::aim_invert`, play_settings.rs, #506), which the settings file keeps from one
//!    run to the next;
//!  * SETTINGS (Reloaded's own, #514: the game has none; AIMING stays, the product owner's decision
//!    10) is a button in QUIT's style between AIMING and QUIT, its place one row under AIMING's
//!    (`places`: with RESTART CHAPTER hidden it is at AIMING's data y, 110, and QUIT at its own 135;
//!    shown, the sixth row puts QUIT at 160, so the panel's body grows by a row and the legends and
//!    the bottom band go down by as much, `GROW_AT`). A on it (the select sound) keeps a moved AIMING
//!    as any way out but B does, then opens the front end's OPTIONS screen in the menu's place over
//!    the frozen game (play_pause_settings.rs), the menu hidden as under a box, its clocks standing;
//!    the game stays paused. That screen's Back brings the menu back as it was, SETTINGS selected,
//!    AIMING's spinner at the setting as the screen left it (`Menu::settings_closed`);
//!  * QUIT asks "Are you sure you want to quit and lose your progess in this chapter?" (sic,
//!    h_1e86e447) in a one-player campaign, "Are you sure you want to quit?" (h_fa796b36) in any
//!    other mode, then FUN_00085090 -> FUN_00084f50: in a campaign the front end's main menu with
//!    CAMPAIGN selected (`Go::Quit`; take08: a cut to black 0.05 s after the A, 0.5 s of black, the
//!    menu fading in and settled 0.75 s after that; no saving card, no LOADING: `QUIT_BLACK`, then
//!    the demo's front end's own opening, which is that 0.75 s). In a match the game
//!    ends it and shows its **results scoreboard** first (take07: "TIE GAME", the teams' scores,
//!    each player's kills, deaths and accuracy, and the buttons Replay, Change Map / Rules, Change
//!    Characters and Quit; the picture fades to black over 0.25 s from 0.25 s after the A and the
//!    scoreboard comes 0.25 s after that), whose Quit asks the same question again and then cuts
//!    to the same main menu (take07 31.0 s: black 0.25 s, then the menu). The demo has no scoreboard (#217's): QUIT skips it and
//!    goes where the scoreboard's Quit does, the main menu on CAMPAIGN, as a campaign's does
//!    (`MATCH_QUIT`, one word to change to that map's SELECT MISSION, which was the demo's first
//!    choice; the product owner's call in the end).
//!
//! The boxes are the message box h_0ec41ef2 the end screen uses (play_endmenu.rs `confirm_box`),
//! at the same place, replacing the menu on screen (FUN_000fe630 shows one menu a controller); B
//! returns to the menu with the item that opened it selected, A accepts, silent.
//!
//! **The highlight** is a pulse, not the front end's white word with an echo: a selected item goes
//! from its style's `color-selected` (167 217 255) to half of it and back, 0.5 s each way
//! (FUN_000fbdd0 sets the colour block, FUN_000b2070 steps it by the menu's frame time while the
//! item is selected, FUN_000b2110 reads it), and the item it left is its `color-normal` (30 110
//! 150) at once. **Each item keeps its own clock**: the first selection starts at the peak, a
//! reselection carries on from where the item was left, the clocks stand while a box hides the
//! menu, and a fresh menu (the next START) starts them all at 0. AIMING's arrows (the style's
//! `texture-1`, the front end's carousel arrow at its own 32 x 32, the right one mirrored, at the
//! value's box's two edges) show while it is selected, with a clock of their own that goes back
//! to 0 whenever it isn't (0x10c600), pulsing between white and half of it.
//!
//! **Sounds** (game-options' `<global-sounds>`, the events the menu sends, 0x100250, 0x1096a6,
//! 0x10c460; played 2D at the library's volume): a move up or down h_ed2b5e99 (`menu_selection_
//! change`), a flip of AIMING h_1dffc5a1 (`menu_spinner_change`), A on an item that takes it
//! h_e6b8bf54 (`menu_selection_made`: a box, RESUME GAME, AIMING, and Reloaded's SETTINGS). The
//! open, B, a box's answer and the close have none.
//!
//! **Keys** (the pad's START and BACK stand for START and BACK; the keyboard is the demo's): Escape
//! or the pad's START opens it. Open: Up / Down / W / S or the d-pad move (wrapping), Left /
//! Right / A / D or the d-pad flip AIMING, Enter / Space or the pad's A act on the item (so does
//! the pad's START, the game's second START), Escape / Backspace or the pad's B or BACK close it,
//! dropping a flipped AIMING. Nothing else reaches the game while it is up: the frame's presses
//! are taken (so Backspace doesn't leave the map, Tab doesn't step the item box, a click doesn't
//! fire), the mouse is released (the Escape that used to free it opens this) and the close
//! captures it again (never under BF_BACKGROUND). Not in a cutscene, not in the editor's edit mode
//! nor in a test session (`--test`, the map editor: Escape frees the mouse there, as it did). The
//! settings screen has the front end's OPTIONS keys and mouse, the pad's START as A and BACK as B
//! (play_pause_settings.rs), and its presses are taken off the game the same way (`input`).
//!
//! **Test hooks** (neither reads the keyboard, which BF_BACKGROUND takes away):
//!  * `BF_TEST_PAUSE=<button>[:<arg>]@<s>[:<held s>][;...]`: those buttons pressed at those times,
//!    seconds of the run since the LOADING cover went (real time, the capture's steps under
//!    BF_CAPTURE: the game's clock stops under the menu, this one doesn't), once, in the first map of
//!    the run only (a restart would play them again). The buttons are `esc` (opens it; open, B),
//!    `start` (opens it; open, the pad's START: A), `back` (B), `a`, `b`, `up`, `down`, `left`,
//!    `right`, `row:<name>` (that row selected with the move sound, as a move onto it: `resume`,
//!    `restart`, `chapter`, `aiming`, `settings`, `quit`, so a test needn't count the rows to SETTINGS
//!    or QUIT, whose places change with RESTART CHAPTER; #514. In its own frame only, as a key's
//!    press: nothing where the menu takes no press, closed, in a box or under the settings screen),
//!    the settings screen's `x` (R: reset the tab), `tab_prev` (Q) and `tab_next` (E), `look:<px>`
//!    (the mouse moves that many pixels down, an up-and-down turn of the view that AIMING flips and
//!    Mouse Sensitivity scales, 0.004 rad a pixel times it, #510; a test run's BF_TEST_GOTO sets the
//!    view itself, so use none) and `key:<name>` (any key by its name: a letter, a digit, `tab`,
//!    `space`, `enter`, `esc`, `backspace`, `shift`...). `esc`, `a`, `b`, `up`, `x`... and `key:` go
//!    in as keyboard events, as a pressed key's, so every system that reads the keys sees them (the
//!    tutorial's START gate, the mouse's release); a key with a time held (`right@6:1.5`) stays down
//!    that long, which the settings screen repeats as a held key (its sliders), and is let go when
//!    the map ends before that (`end`); `start` and `back` are the pad's, which has no entity under
//!    BF_BACKGROUND.
//!  * `BF_PAUSE_PROBE=<s>[m][,<s>[m]...]`: a silent voice (a looping menu sound at volume 0, a real
//!    sink with no sound) is started at each of those times of the run's clock, and with
//!    BF_PAUSE_LOG each prints whether its sink is paused or playing as that changes: the sound
//!    pause can be seen under BF_MUTE, which starts none of the world's. A world voice (`5`) that
//!    starts while the menu is up is held as it appears and resumed at the close; one of the menu's
//!    own kind (`5m`, a `MenuVoice`) keeps playing. First map of the run only, as the presses.
//!  * `BF_MATCH_QUIT=select`: QUIT in a match goes to that map's SELECT MISSION instead of the
//!    main menu (`MATCH_QUIT`).
//!  * `BF_PAUSE_LOG=1`: the menu's events (open, each press and what it did, the close, the clock
//!    it holds, the voices paused and resumed; the settings screen's opening, each press it takes with
//!    the page it leaves it on, and its Back) with the run's clock. BF_SOUND_LOG shows the sounds
//!    it plays and every sound the world starts: while it is up, its own and a sound the first
//!    paused frame starts (a USE chain's), which `quiet` holds at once; the rest wait for the close.
//!    A `look:<px>` push logs its line (play.rs `read_input`, #510): the pitch it gave, AIMING, the
//!    mouse's factor with the radians a pixel it came to, and the pad's look factor (Look
//!    Sensitivity + 0.5, which nothing turns the view by until the pad's play, #154).
//!
//! Not done: the menu isn't placed in a split-screen viewport (the demo has one: the game's two
//! players put it in the presser's half and leave the game running, 0x1012e0, 0x100a90), System
//! Link's refusals (RESTART's items disabled for a client: no network), the stick as a menu axis
//! and the held d-pad's repeat, the mouse over the items, the objectives menu's, the tutorial
//! panels', the item list's and the Squad Command menu's own sound pause (they pause sfx and
//! speech only: todo/40 leads 1.5), the results scoreboard QUIT opens in a match (#217's), the
//! restored campaign state of a restart, and the 0.58 s the campaign's restart takes to start
//! saving (take02).

use bevy::ecs::event::EventUpdates;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::{ButtonState, InputSystem};
use bf_viewer::bf::character::{CampaignLevel, Game};
use bf_viewer::bf::menus::{GameMenu, ItemKind, MenuStyle};

use super::fonts::RecordText;
use super::mission::endmenu::{clear_presses, confirm_box, legend, pictures_grown, root, text_item, BOX_AT};
use super::mission::{go, string, Console, Go, MissionMode, S_SAVING, S_SAVING_CAMPAIGN};
use super::objectives::ObjectivesControls;
use super::triggers::panels::ICON12_ATLAS;
use super::*;

/// The pause menu in game-options (its `<menus><data name>`), 272 x 204, `is-modal` and
/// `auto-close`: the menu the opener FUN_0008c8c0 asks for (0x8c9cd), request flags 0x13.
const MENU: u32 = 0xFDCD_29B4;
/// Its items' names (`<item-data name>`, hashes of the game's names: `ingame-resume`,
/// `ingame-restart`, `ingame-restart-zone`, `ingame-aiming`, `ingame-quit`, `spinner-aiming` and
/// `options`, recovered by hashing, todo/40 leads 2.2 and 9): RESUME GAME, RESTART MISSION, RESTART
/// CHAPTER, AIMING: (the button, with the spinner as its buddy-control), QUIT, the spinner, the title.
const I_RESUME: u32 = 0x16C0_6C82;
const I_RESTART: u32 = 0x1439_8E21;
const I_CHAPTER: u32 = 0x1FFD_6617;
const I_AIMING: u32 = 0x0E61_0311;
const I_QUIT: u32 = 0x13D7_13E1;
const I_SPINNER: u32 = 0x1463_DDF4;
const I_TITLE: u32 = 0x048F_5124;
/// The strings: the confirmations (0xf8bbe, 0xf8c28, 0xf8c8e's table 0x40163c), "Updating player
/// profile..." (`FUN_000f7960`) and the spinner's two choices come from the data.
const S_ASK_RESTART_CAMPAIGN: u32 = 0xFEA9_4D0F;
const S_ASK_RESTART: u32 = 0x0C0E_F012;
const S_ASK_CHAPTER: u32 = 0x14BB_3852;
const S_ASK_QUIT_CAMPAIGN: u32 = 0x1E86_E447;
const S_ASK_QUIT: u32 = 0xFA79_6B36;
const S_UPDATING: u32 = 0x1C07_7B30;
/// The menu sounds (game-options' `<global-sounds>`: `menu_selection_change`,
/// `menu_selection_made`, `menu_spinner_change`; play_menu.rs has the same three).
const SND_MOVE: u32 = 0xED2B_5E99;
const SND_SELECT: u32 = 0xE6B8_BF54;
const SND_CHANGE: u32 = 0x1DFF_C5A1;
/// The spinner's arrow (its style's `texture-1`): the front end's carousel arrow, 32 x 32, its ink
/// 20 x 30 with a margin of 3 and 1; drawn at its own size at the spinner box's left edge and
/// mirrored at its right (0x10c490), centred down.
const ARROW: u32 = 0x158F_87C1;
const ARROW_SIZE: f32 = 32.0;
/// The menu's place over the game's pictures: the end screen's is 25, its box 26. The settings screen
/// takes it in the menu's place (play_pause_settings.rs, #514).
pub(crate) const MENU_Z: i32 = 25;
/// The SETTINGS row's word (#514): Reloaded's own (the game's pause menu has no such row; its title is
/// already "OPTIONS", h_1eb07ca1), in capitals as the other rows are, drawn in QUIT's button style
/// (h_0138c5f0).
const SETTINGS_WORD: &str = "SETTINGS";
/// The line under the data's rows (QUIT's box is 135-155) and over its legends (175) and its frame's
/// bottom band (172) where the panel grows when the menu has a row more than the data's five (the
/// SETTINGS row with RESTART CHAPTER shown: `places`, play_endmenu.rs `pictures_grown`).
const GROW_AT: f32 = 160.0;
/// A pulse's half period (s): FUN_000ee640 sets the colour block's period at item+0x40 to 0.5.
const PULSE_PERIOD: f32 = 0.5;
/// How long the picture is black between an accepted QUIT and the front end's main menu (s): take08
/// (e34): the A at 15.0 s (acknowledged 15.15), the picture at 34.7 mean luma at 15.15 and 0.0 at 15.2,
/// black (0.0) to 15.6, the main menu there at 15.75 (luma 42.1, fading in). The menu's own opening
/// then takes 0.75 s, the demo's front end's (a 0.25 s slide and a 0.5 s fade, play_menu.rs): take08's
/// "fades in at 15.75, settled at 16.5".
const QUIT_BLACK: f32 = 0.5;
/// The black cover's place in the order: over the menu (25) and its box (26), under the status line.
const BLACK_Z: i32 = 30;
/// The game's pause bit: `PAUSE_MENU` is play.rs's, one of the holders of the game's clock.
const PAUSE: u32 = super::PAUSE_MENU;

// ---------------------------------------------------------------------------------------------
// The menu as a state machine: rows, selection, pulses, the AIMING choice and the box.
// ---------------------------------------------------------------------------------------------

/// A row of the menu, in the data's order (resume, restart, chapter, aiming, quit), with Reloaded's
/// own SETTINGS between AIMING and QUIT (#514).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Row {
    Resume,
    Restart,
    Chapter,
    Aiming,
    /// Reloaded's own (#514): the front end's OPTIONS screen over the paused game
    Settings,
    Quit,
}

impl Row {
    /// The row's item in the data (SETTINGS has none: it is drawn from QUIT's, `build`).
    fn of(name: u32) -> Option<Row> {
        Some(match name {
            I_RESUME => Row::Resume,
            I_RESTART => Row::Restart,
            I_CHAPTER => Row::Chapter,
            I_AIMING => Row::Aiming,
            I_QUIT => Row::Quit,
            _ => return None,
        })
    }

    /// The row by its BF_TEST_PAUSE name (`row:<name>`): resume, restart, chapter, aiming, settings, quit.
    fn named(name: &str) -> Option<Row> {
        Some(match name.trim().to_ascii_lowercase().as_str() {
            "resume" => Row::Resume,
            "restart" => Row::Restart,
            "chapter" => Row::Chapter,
            "aiming" => Row::Aiming,
            "settings" => Row::Settings,
            "quit" => Row::Quit,
            _ => return None,
        })
    }
}

/// A question a row asks in a box.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Ask {
    Restart,
    Chapter,
    Quit,
}

/// A press of the menu (the buttons `FUN_000fff00` reads: up, down, left, right, A or START, B or
/// BACK).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Button {
    Up,
    Down,
    Left,
    Right,
    A,
    B,
}

/// The menu sounds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Sfx {
    Move,
    Select,
    Change,
}

impl Sfx {
    fn id(self) -> u32 {
        match self {
            Sfx::Move => SND_MOVE,
            Sfx::Select => SND_SELECT,
            Sfx::Change => SND_CHANGE,
        }
    }
}

/// What a press does besides its sound.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Act {
    None,
    /// the menu closes; `apply`: by anything but B, so it applies the AIMING choice (FUN_000f7960)
    Close { apply: bool },
    /// a box opens asking this
    Ask(Ask),
    /// the box closes, the menu is back (B in the box)
    Back,
    /// the box was accepted (A in it)
    Accept(Ask),
    /// SETTINGS: the settings screen opens in the menu's place (#514, play_pause_settings.rs)
    Settings,
}

/// What `Menu::press` came to: a sound, if it makes one, and an act.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Step {
    pub sound: Option<Sfx>,
    pub act: Act,
}

/// A colour animation block (FUN_000b2020's record, FUN_000b2070's mode 0): `time` runs between 0
/// and the period and `rate` is +1 going up, -1 coming down. A selected item steps its own with
/// the menu's frame time; the colour is A + (B - A) x time / period (FUN_000b2110), A the style's
/// `color-selected` and B that with red, green and blue halved.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Pulse {
    pub time: f32,
    pub rate: f32,
}

impl Pulse {
    /// A block at its start: the peak, going down.
    pub const START: Pulse = Pulse { time: 0.0, rate: 1.0 };

    /// FUN_000b2070 in mode 0 (ping-pong): the time moves by dt x the rate; past the period it
    /// comes back by what it went past (the period less the remainder of the time over the period:
    /// the CRT intrinsic FUN_00306c66 is taken to be the float remainder, which the takes' 1 s
    /// triangle fits; inferred) with the rate reversed, and below 0 it is reflected the same way.
    pub fn step(&mut self, dt: f32) {
        let t = self.time + dt * self.rate;
        self.time = t;
        if t > PULSE_PERIOD {
            self.time = PULSE_PERIOD - t % PULSE_PERIOD;
            self.rate = -self.rate;
        } else if t < 0.0 {
            self.time = -(t % PULSE_PERIOD);
            self.rate = -self.rate;
        }
    }

    /// FUN_000b2110 with both of its colours: each channel, alpha too, `a + (int)((b - a) x time /
    /// period)`. The slider's two blocks are such (FUN_00109bd0: 140 140 180 255 to 200 200 220 100
    /// lit, 60 60 80 255 to 90 90 110 160 unlit; the OPTIONS screen, play_settings_menu.rs).
    pub fn mix(&self, a: [u8; 4], b: [u8; 4]) -> [u8; 4] {
        let k = self.time / PULSE_PERIOD;
        let channel = |from: u8, to: u8| (from as i32 + ((to as i32 - from as i32) as f32 * k) as i32) as u8;
        [channel(a[0], b[0]), channel(a[1], b[1]), channel(a[2], b[2]), channel(a[3], b[3])]
    }

    /// FUN_000b2110: the colour now, each channel `a + (int)((b - a) x time / period)` with b a
    /// channel of `a` halved and truncated (FUN_000ee5c0); alpha stays.
    pub fn colour(&self, a: [u8; 4]) -> [u8; 4] {
        let k = self.time / PULSE_PERIOD;
        let mix = |a: u8| {
            let b = (a as f32 * 0.5) as i32;
            (a as i32 + ((b - a as i32) as f32 * k) as i32) as u8
        };
        [mix(a[0]), mix(a[1]), mix(a[2]), a[3]]
    }
}

/// The menu's state while it is up (the pure part of `PauseMenu`): which rows it shows, which is
/// selected, each row's pulse, the arrows' pulse, the AIMING choice as shown and the one it opened
/// with, the question a box asks while one is up, and whether the settings screen is up in its place.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Menu {
    pub rows: Vec<Row>,
    pub selected: usize,
    pub pulses: Vec<Pulse>,
    pub arrow: Pulse,
    /// the spinner's choice as shown: INVERTED (1) or STANDARD (0)
    pub inverted: bool,
    /// the choice the menu opened with (the setting then): what a move of the spinner is measured
    /// from (`aim_to_apply`), not the setting as it is when the menu closes, which something outside
    /// the menu may have changed while it was up (`BF_TEST_SETTINGS`; the settings screen, #514,
    /// after which `settings_closed` takes the setting as it is)
    pub opened: bool,
    pub asking: Option<Ask>,
    /// the settings screen is up in the menu's place (#514): the menu takes no press and its clocks
    /// stand, as under a box, until `settings_closed`
    pub settings: bool,
}

impl Menu {
    /// A fresh menu (FUN_000fc210 builds it, 0x100d10 opens it): RESUME GAME selected (the first
    /// selectable item), every clock at 0, the spinner at the player's choice (FUN_000f7920).
    /// `chapter`: RESTART CHAPTER shows (the zone isn't its level's first, FUN_000f7420). Reloaded's
    /// SETTINGS row is always there, between AIMING and QUIT (#514).
    pub fn new(chapter: bool, inverted: bool) -> Menu {
        let rows: Vec<Row> = [Row::Resume, Row::Restart, Row::Chapter, Row::Aiming, Row::Settings, Row::Quit].into_iter()
            .filter(|r| chapter || *r != Row::Chapter).collect();
        Menu { pulses: vec![Pulse::START; rows.len()], rows, selected: 0, arrow: Pulse::START, inverted, opened: inverted, asking: None, settings: false }
    }

    /// BF_TEST_PAUSE's `row:<name>`: that row selected, with the move sound if the focus moved (as a
    /// move onto it would); nothing for a row the menu doesn't show, nor in a box or under the
    /// settings screen.
    pub fn select(&mut self, row: Row) -> Step {
        let to = self.rows.iter().position(|r| *r == row);
        match to {
            Some(k) if k != self.selected && self.asking.is_none() && !self.settings => {
                self.selected = k;
                Step { sound: Some(Sfx::Move), act: Act::None }
            }
            _ => Step { sound: None, act: Act::None },
        }
    }

    /// The settings screen's Back (#514): the menu is back as it was left, SETTINGS selected and its
    /// clocks going on from where they stood, and AIMING's spinner shows the setting as it is now
    /// (`now`: the screen's own AIMING row may have changed it), which is also what a later move of
    /// it is measured from.
    pub fn settings_closed(&mut self, now: bool) {
        self.settings = false;
        self.inverted = now;
        self.opened = now;
    }

    /// The AIMING choice to write to the settings when the menu closes without B (FUN_000f7960,
    /// where the setting is `now`): the spinner's, when it ends off the choice the menu opened with
    /// and the setting isn't there already; otherwise nothing. So the menu **never undoes a change
    /// made outside it while it was up**: it used to compare with the setting as it stood at the
    /// close, and wrote the choice it had opened with over a newer one (#510's review; #514's
    /// OPTIONS from the pause menu needs it fixed). A flip and a flip back moved nothing.
    pub fn aim_to_apply(&self, now: bool) -> Option<bool> {
        (self.inverted != self.opened && self.inverted != now).then_some(self.inverted)
    }

    /// The selected row.
    pub fn row(&self) -> Row {
        self.rows[self.selected]
    }

    /// One press of the menu (0x100250 for the menu, 0x1096f0 for a button, 0x10c410 for the
    /// spinner, 0xf8ab0 for A on an item); in a box (`asking`), A accepts and B goes back and the
    /// rest does nothing (the box's only item takes A, FUN_00100ea0; B is its `auto-close`).
    pub fn press(&mut self, button: Button) -> Step {
        let step = |sound: Option<Sfx>, act: Act| Step { sound, act };
        // (the settings screen's presses are its own: play_pause_settings.rs)
        if self.settings {
            return step(None, Act::None);
        }
        if let Some(ask) = self.asking {
            return match button {
                Button::A => {
                    self.asking = None;
                    step(None, Act::Accept(ask))
                }
                Button::B => {
                    self.asking = None;
                    step(None, Act::Back)
                }
                _ => step(None, Act::None),
            };
        }
        let n = self.rows.len();
        match button {
            // (the focus moves to the next or previous selectable item, wrapping: FUN_000ffca0,
            // FUN_000ffc40; menu_selection_change when it moved)
            Button::Up => {
                self.selected = (self.selected + n - 1) % n;
                step(Some(Sfx::Move), Act::None)
            }
            Button::Down => {
                self.selected = (self.selected + 1) % n;
                step(Some(Sfx::Move), Act::None)
            }
            // (a spinner of two choices that wraps: either way flips it)
            Button::Left | Button::Right if self.row() == Row::Aiming => {
                self.inverted = !self.inverted;
                step(Some(Sfx::Change), Act::None)
            }
            Button::Left | Button::Right => step(None, Act::None),
            // (0xf8ab0: RESUME GAME and AIMING close, the others open their box; the button's
            // own action sends menu_selection_made first, 0x1096a6. SETTINGS, Reloaded's, opens the
            // settings screen in the menu's place with the same sound, as a row that opens a box)
            Button::A => match self.row() {
                Row::Resume | Row::Aiming => step(Some(Sfx::Select), Act::Close { apply: true }),
                Row::Restart => self.ask(Ask::Restart),
                Row::Chapter => self.ask(Ask::Chapter),
                Row::Settings => {
                    self.settings = true;
                    step(Some(Sfx::Select), Act::Settings)
                }
                Row::Quit => self.ask(Ask::Quit),
            },
            Button::B => step(None, Act::Close { apply: false }),
        }
    }

    /// A row asks its question in a box (the select sound).
    fn ask(&mut self, ask: Ask) -> Step {
        self.asking = Some(ask);
        Step { sound: Some(Sfx::Select), act: Act::Ask(ask) }
    }

    /// A frame of the menu's clocks (the menu's update, 0x10071e): the selected item's pulse steps
    /// by the frame's time, and the arrows' while AIMING is selected, else they go back to their
    /// start (0x10c600); none while a box or the settings screen hides the menu.
    pub fn step(&mut self, dt: f32) {
        if self.asking.is_some() || self.settings {
            return;
        }
        self.pulses[self.selected].step(dt);
        if self.row() == Row::Aiming {
            self.arrow.step(dt);
        } else {
            self.arrow = Pulse::START;
        }
    }
}

/// Whether RESTART CHAPTER is hidden in the zone `current` (FUN_000f7420: the session's
/// first-zone name, +0x6c, against the current level's, +0x60, case-blind; both found: equal
/// hides it): `levels` are the game's `<level>`s (campaign-bf), each with its `<zone>`s' files in
/// order, lower case. A map in none of them isn't hidden (the first zone's name is null: the
/// comparison is skipped).
pub(crate) fn first_zone(levels: &[CampaignLevel], current: &str) -> bool {
    let here = current.to_lowercase();
    levels.iter().find(|l| l.zones.contains(&here)).is_some_and(|l| l.zones.first() == Some(&here))
}

/// The question a row asks (0xf8bbe, 0xf8c28, FUN_000f6ed0), by whether the level is a campaign's
/// (the demo's one player and no System Link): RESTART MISSION in a campaign "... and lose your
/// progress?", elsewhere "... the mission?"; RESTART CHAPTER one text; QUIT in a one-player
/// campaign "... lose your progess in this chapter?", elsewhere "Are you sure you want to quit?".
pub(crate) fn question(ask: Ask, campaign: bool) -> u32 {
    match (ask, campaign) {
        (Ask::Restart, true) => S_ASK_RESTART_CAMPAIGN,
        (Ask::Restart, false) => S_ASK_RESTART,
        (Ask::Chapter, _) => S_ASK_CHAPTER,
        (Ask::Quit, true) => S_ASK_QUIT_CAMPAIGN,
        (Ask::Quit, false) => S_ASK_QUIT,
    }
}

/// Whether START may open the menu now (FUN_0008c8c0: the cutscene bit clear; the game not already
/// paused by another menu or the LOADING cover; the demo's own: not the map editor's edit mode and
/// no test session).
pub(crate) fn may_open(paused: bool, cutscene: bool, editing: bool, test_session: bool) -> bool {
    !(paused || cutscene || editing || test_session)
}

/// The rows' places down the menu, in `rows`' order, and how much taller the panel is for them (#514).
/// The data has its five rows `pitch` apart from `first` (RESUME GAME 35, RESTART MISSION 60, RESTART
/// CHAPTER 85, AIMING 110, QUIT 135), a hidden RESTART CHAPTER's place taken by the rows after it
/// (FUN_000f7420 moves AIMING and its spinner to its y and QUIT to AIMING's), and Reloaded's SETTINGS
/// is one row more, between AIMING and QUIT: so each shown row is at `first + k pitch`, its k-th. With
/// more rows than the data's `slots` (RESTART CHAPTER and SETTINGS both shown: six) the last would be over
/// the legends (175), so the panel grows by a pitch a row more (`GROW_AT`), the rows keeping the places the
/// takes measured.
pub(crate) fn places(rows: &[Row], first: f32, pitch: f32, slots: usize) -> (Vec<f32>, f32) {
    let ys = (0..rows.len()).map(|k| first + k as f32 * pitch).collect();
    (ys, rows.len().saturating_sub(slots) as f32 * pitch)
}

// ---------------------------------------------------------------------------------------------
// The player's choice, the mouse look it turns, and the buttons the hook presses.
// ---------------------------------------------------------------------------------------------

/// The AIMING choice (the player's profile's `aim-invert-enabled`, FUN_000f7960, applied to the
/// control set by FUN_001e7a40) as the look reads it. The demo has no profiles (#27): the choice is
/// `Settings::aim_invert`, kept in the settings file (#506); the readers make this from it.
#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub struct AimInvert(pub bool);

impl AimInvert {
    /// The look's sign: the player controller's look is -`VB_LOOK_AXIS` x the control set's +8
    /// (0x1335f5-0x133607), which is -1.0 inverted and 1.0 standard.
    pub fn sign(self) -> f32 {
        if self.0 { -1.0 } else { 1.0 }
    }
}

/// The pitch after a mouse move of `down` (screen up is negative, as the mouse reports it): mouse
/// down looks down, which AIMING's INVERTED turns the other way. Only the vertical look; the
/// turn is the mouse's x (play.rs `read_input`).
pub(crate) fn pitched(pitch: f32, down: f32, aim: AimInvert) -> f32 {
    pitch - down * aim.sign()
}

/// BF_TEST_PAUSE's `look:<px>`: mouse movement the next `read_input` takes as the mouse's own,
/// down in pixels.
#[derive(Resource, Default)]
pub struct TestLook(pub f32);

/// One press of the hook (BF_TEST_PAUSE): its button, when, and how long a key stays down (0: let go
/// the next frame).
#[derive(Clone, Debug, PartialEq)]
struct Press {
    at: f32,
    what: What,
    held: f32,
}

/// What the hook presses.
#[derive(Clone, Debug, PartialEq)]
enum What {
    /// the keyboard's Escape: START when the menu is closed, B open
    Esc,
    /// the pad's START: opens it, and A open
    Start,
    /// the pad's BACK: B
    Back,
    /// a key (A: Enter; B: Backspace; the arrows; the settings screen's X: R, its tabs: Q and E) as a
    /// keyboard event
    Key(KeyCode),
    /// the mouse moved down by this many pixels
    Look(f32),
    /// that row selected (`Menu::select`, #514): the way to a row whose place changes with RESTART
    /// CHAPTER (SETTINGS, QUIT) without counting the presses down to it
    Row(Row),
}

/// A key by its hook name: a letter or a digit, the arrows and the keys the game's controls use.
fn key_named(name: &str) -> Option<KeyCode> {
    use KeyCode::*;
    let name = name.trim().to_ascii_lowercase();
    let letters = [KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX,
                   KeyY, KeyZ];
    let digits = [Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9];
    match name.as_bytes() {
        [c @ b'a'..=b'z'] => Some(letters[(c - b'a') as usize]),
        [c @ b'0'..=b'9'] => Some(digits[(c - b'0') as usize]),
        _ => Some(match name.as_str() {
            "enter" => Enter,
            "space" => Space,
            "esc" | "escape" => Escape,
            "backspace" => Backspace,
            "tab" => Tab,
            "shift" => ShiftLeft,
            "ctrl" => ControlLeft,
            "up" => ArrowUp,
            "down" => ArrowDown,
            "left" => ArrowLeft,
            "right" => ArrowRight,
            _ => return None,
        }),
    }
}

/// A key's logical key, for the event (a letter's character, else the named key).
fn logical(code: KeyCode) -> Key {
    use bevy::input::keyboard::NativeKey;
    match code {
        KeyCode::Enter => Key::Enter,
        KeyCode::Space => Key::Space,
        KeyCode::Escape => Key::Escape,
        KeyCode::Backspace => Key::Backspace,
        KeyCode::Tab => Key::Tab,
        KeyCode::ShiftLeft => Key::Shift,
        KeyCode::ControlLeft => Key::Control,
        KeyCode::ArrowUp => Key::ArrowUp,
        KeyCode::ArrowDown => Key::ArrowDown,
        KeyCode::ArrowLeft => Key::ArrowLeft,
        KeyCode::ArrowRight => Key::ArrowRight,
        _ => Key::Unidentified(NativeKey::Unidentified),
    }
}

/// BF_TEST_PAUSE's entries (see the module notes): `<button>[:<arg>]@<s>[:<held s>]`, separated by
/// `;`. One that isn't a button is skipped.
fn parse_presses(spec: &str) -> Vec<Press> {
    let mut out: Vec<Press> = spec.split(';').filter_map(|e| {
        let (what, when) = e.trim().split_once('@')?;
        let (at, held) = match when.split_once(':') {
            Some((at, held)) => (at, held.trim().parse::<f32>().ok()?.max(0.0)),
            None => (when, 0.0),
        };
        let at: f32 = at.trim().parse().ok()?;
        let (name, arg) = what.split_once(':').map_or((what, None), |(n, a)| (n, Some(a)));
        let what = match name.trim().to_ascii_lowercase().as_str() {
            "esc" | "escape" => What::Esc,
            "start" => What::Start,
            "back" => What::Back,
            "a" => What::Key(KeyCode::Enter),
            "b" => What::Key(KeyCode::Backspace),
            "up" | "down" | "left" | "right" => What::Key(key_named(name)?),
            // (the settings screen's, #514: its reset and its tabs, the front end's keys for them)
            "x" => What::Key(KeyCode::KeyR),
            "tab_prev" => What::Key(KeyCode::KeyQ),
            "tab_next" => What::Key(KeyCode::KeyE),
            "row" => What::Row(Row::named(arg?)?),
            "look" => What::Look(arg?.trim().parse().ok()?),
            "key" => What::Key(key_named(arg?)?),
            _ => return None,
        };
        Some(Press { at, what, held })
    }).collect();
    out.sort_by(|a, b| a.at.total_cmp(&b.at));
    out
}

/// The hook is for the first map of a run: a restart (its accepted box) would play it all again
/// and ask for another, for ever.
static HOOK_SPENT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

// ---------------------------------------------------------------------------------------------
// The menu in the world.
// ---------------------------------------------------------------------------------------------

/// A row's text nodes (see `build`) and the colours they are drawn in: the style's `color-normal`
/// and the `color-selected` its pulse starts from (`pulses`: unless the style says
/// `enable-selection-pulse="false"`, then it stays at `color-selected`: FUN_000ef3a0). AIMING's has
/// the spinner's value besides.
struct RowNodes {
    row: Row,
    label: Entity,
    normal: [u8; 4],
    selected: [u8; 4],
    pulses: bool,
    value: Option<ValueNode>,
}

/// AIMING's spinner value: its text node, its own style's colours and its two choices' texts
/// (`MenuItem::entries`: STANDARD, INVERTED), of which `animate` writes the one the menu has chosen
/// (the text item the spinner makes of its selected entry, FUN_0010c660, 0x10c490).
struct ValueNode {
    node: Entity,
    normal: [u8; 4],
    selected: [u8; 4],
    pulses: bool,
    texts: [String; 2],
}

/// The menu while it is up: its state, its nodes, its box.
struct Open {
    menu: Menu,
    /// the menu's root (hidden while a box is up)
    root: Entity,
    /// one for each of `menu.rows` the data has an item for
    nodes: Vec<RowNodes>,
    /// AIMING's two arrows
    arrows: [Entity; 2],
    /// the box's root while one is up
    boxed: Option<Entity>,
    /// the frame it opens in doesn't step its clocks: the menu's update runs before the world's,
    /// which opens it (FUN_000d9a20), so its first frame is drawn at the peak
    fresh: bool,
}

/// The pause menu: the open menu, what the game's pause waits to do, the voices it paused, the
/// run's clock and the hook's presses.
#[derive(Resource, Default)]
pub struct PauseMenu {
    open: Option<Open>,
    /// the game's pause to take (true) or give back (false) at the next frame's start: the app's
    /// pause is queued, the session takes it at its next pre-update (0x7a320, FUN_0007a230)
    hold: Option<bool>,
    /// the game's clock is held by the menu now (`hold` took it and has not given it back)
    holding: bool,
    /// the sound voices (entities with an AudioSink) the pause stopped, to resume
    voices: Vec<Entity>,
    /// seconds of the run since the LOADING cover went (real time; the capture's steps)
    clock: f32,
    /// the hook's presses still to come, and the keys it holds down, each with the clock it is let go
    /// at (a press's own time for a tap: the next frame)
    presses: Vec<Press>,
    keys_down: Vec<(KeyCode, f32)>,
    /// an accepted QUIT's cut to black: the seconds of it left, then where it goes (`leave`)
    leaving: Option<(f32, Go)>,
    /// the hook's pad presses of this frame
    start: bool,
    back: bool,
    /// the hook's `row:<name>` due this frame (#514): `input` takes it in the same frame, acting on it or
    /// not (`unused_row`)
    hook_row: Option<Row>,
    /// BF_PAUSE_PROBE: the times its voices start (None once started; whether it is the menu's own
    /// kind), and each started voice's last logged state (paused or not)
    probes: Vec<Option<(f32, bool)>>,
    probed: Vec<Option<bool>>,
    /// BF_PAUSE_LOG
    log: bool,
}

/// A BF_PAUSE_PROBE voice: its number.
#[derive(Component)]
struct Probe(usize);

/// A voice of the menu's own (its move, flip and select sounds, `play`; the front end's menu sounds,
/// play_menu.rs `play`, which the settings screen over the paused game plays: #514): it plays through
/// the pause, which holds every other voice (`hold`, `quiet`).
#[derive(Component)]
pub(crate) struct MenuVoice;

impl PauseMenu {
    /// Whether the menu is up (in any state: a box too).
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// The run's clock (s since the LOADING cover went, see `real_dt`): the settings screen's over the
    /// game (#514), which runs while the game's is held.
    pub(crate) fn clock(&self) -> f32 {
        self.clock
    }

    /// Whether the log is on (BF_PAUSE_LOG): the settings screen's lines go with the menu's.
    pub(crate) fn logging(&self) -> bool {
        self.log
    }

    /// The hook's pad presses of this frame (BF_TEST_PAUSE's `start` once the menu is up, and `back`): the
    /// settings screen takes them as A and B while it is up (#514), as the menu does.
    pub(crate) fn hook_pads(&self) -> (bool, bool) {
        (self.start, self.back)
    }
}

/// What the player pressed this frame, the keyboard's, the pad's and the hook's.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(crate) struct Pressed {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    /// A: Enter, Space, the pad's A or START (the game's second START, 0x100f06)
    pub a: bool,
    /// B: Escape, Backspace, the pad's B or BACK
    pub b: bool,
    /// START to open it from play: Escape or the pad's START
    pub start: bool,
}

/// The frame's presses (`Pressed`) from the keys and the pads (`start` and `back` are the hook's
/// pad presses): the demo's keys are the end screen's (play_endmenu.rs) with W S A D and the
/// arrows for the directions, the d-pad for the pad's.
pub(crate) fn pressed(keys: &ButtonInput<KeyCode>, pads: &[&Gamepad], start: bool, back: bool) -> Pressed {
    let key = |ks: &[KeyCode]| keys.any_just_pressed(ks.iter().copied());
    let pad = |bs: &[GamepadButton]| pads.iter().any(|g| bs.iter().any(|b| g.just_pressed(*b)));
    Pressed {
        up: key(&[KeyCode::ArrowUp, KeyCode::KeyW]) || pad(&[GamepadButton::DPadUp]),
        down: key(&[KeyCode::ArrowDown, KeyCode::KeyS]) || pad(&[GamepadButton::DPadDown]),
        left: key(&[KeyCode::ArrowLeft, KeyCode::KeyA]) || pad(&[GamepadButton::DPadLeft]),
        right: key(&[KeyCode::ArrowRight, KeyCode::KeyD]) || pad(&[GamepadButton::DPadRight]),
        a: key(&[KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space]) || pad(&[GamepadButton::South, GamepadButton::Start]) || start,
        b: key(&[KeyCode::Escape, KeyCode::Backspace]) || pad(&[GamepadButton::East, GamepadButton::Select]) || back,
        start: key(&[KeyCode::Escape]) || pad(&[GamepadButton::Start]),
    }
}

/// The plugin: the open menu's input, its pulses, the game's pause and sound pause, the hook.
pub fn plugin(app: &mut App) {
    app.init_resource::<PauseMenu>()
        .init_resource::<TestLook>()
        .add_systems(OnEnter(AppState::Playing), begin)
        .add_systems(OnExit(AppState::Playing), end)
        // (a voice that starts under the pause is held as it appears, `quiet`)
        .add_observer(quiet)
        // (the hook's keys go in as keyboard events before bevy_input reads them)
        .add_systems(First, inject.after(EventUpdates).run_if(in_state(AppState::Playing)))
        // (the pause is taken and given back at a frame's start, before any system reads the
        // clock; the input is read once every other menu has taken what it wants of the frame:
        // the squad menu, the tutorial's panels, the hint lines' buttons and the objectives menu
        // are all ordered before the objectives' `ObjectivesControls`)
        .add_systems(PreUpdate, hold.before(InputSystem).run_if(in_state(AppState::Playing)))
        .add_systems(PreUpdate, input.after(InputSystem).after(ObjectivesControls).run_if(in_state(AppState::Playing)))
        .add_systems(Update, (animate, probe, leave).run_if(in_state(AppState::Playing)));
}

/// A map starts: no menu, the clock at 0, the hook read (once per run).
fn begin(mut menu: ResMut<PauseMenu>, mut look: ResMut<TestLook>) {
    let spent = HOOK_SPENT.load(std::sync::atomic::Ordering::Relaxed);
    let presses = if spent { vec![] } else { std::env::var("BF_TEST_PAUSE").map(|v| parse_presses(&v)).unwrap_or_default() };
    // (BF_PAUSE_PROBE's `<s>m`: a voice of the menu's own kind. First map only, as the presses)
    let probes = if spent {
        vec![]
    } else {
        std::env::var("BF_PAUSE_PROBE").map(|v| v.split(',').filter_map(|t| {
            let t = t.trim();
            let own = t.ends_with('m');
            t.trim_end_matches('m').parse().ok().map(|at| Some((at, own)))
        }).collect()).unwrap_or_default()
    };
    *menu = PauseMenu { presses, log: std::env::var("BF_PAUSE_LOG").is_ok(), probes, ..default() };
    look.0 = 0.0;
}

/// A map ends (or a restart leaves it): the game's clock let go (the voices go with the map's
/// entities), the hook spent, and every key the hook still holds down let go (`let_go`: `inject`,
/// which lets them go at their time, runs in play only, so a key held through an accepted RESTART or
/// QUIT would stay down for good; #514's review). The settings screen over the game goes too, and the
/// HUD's hide with it (`menu::PauseSettings::reset`: a call from here, not a system of its own in
/// `OnExit(Playing)`, which would re-sort that schedule; #514's review).
fn end(mut menu: ResMut<PauseMenu>, mut writer: EventWriter<KeyboardInput>, windows: Query<Entity, With<PrimaryWindow>>,
       mut screen: ResMut<menu::PauseSettings>, mut hidden: ResMut<hud::HudHidden>) {
    set_paused(PAUSE, false);
    screen.reset(&mut hidden);
    menu.open = None;
    menu.hold = None;
    menu.holding = false;
    menu.voices.clear();
    let held = let_go(&mut menu.keys_down, None);
    if menu.log && !held.is_empty() {
        println!("t {:.2}: pause menu: the map ends: the hook lets go of {held:?}", menu.clock);
    }
    if let Ok(window) = windows.single() {
        for code in held {
            writer.write(key_event(code, ButtonState::Released, window));
        }
    }
    HOOK_SPENT.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// The hook's keys to let go (`keys_down`, each with the clock it is let go at, taken out of it): those
/// whose time held is over at `now`, or every one when the map ends (`now` None: `end`).
fn let_go(keys_down: &mut Vec<(KeyCode, f32)>, now: Option<f32>) -> Vec<KeyCode> {
    let (gone, kept): (Vec<(KeyCode, f32)>, Vec<(KeyCode, f32)>) = keys_down.drain(..).partition(|&(_, until)| now.is_none_or(|t| until <= t));
    *keys_down = kept;
    gone.into_iter().map(|(code, _)| code).collect()
}

/// A key's event as the keyboard sends it (the hook's: no text, no repeat), for the window `window`.
fn key_event(code: KeyCode, state: ButtonState, window: Entity) -> KeyboardInput {
    KeyboardInput { key_code: code, logical_key: logical(code), state, text: None, repeat: false, window }
}

/// A frame's time for the menu's own clocks and the hook's: the real frame time, the capture's
/// step while capturing, nothing during the LOADING cover or a capture's warm-up (their number of
/// frames varies from run to run, #240; only a level counts the warm-up down, so this is 0 while a
/// capture is in the front end, and runs once a level has warmed up: a front-end capture that goes
/// through a briefing into a level has it running there). Also the run's clock of `BF_TEST_SETTINGS`
/// (play_settings.rs `RunClock`, #506), so the two hooks' times and logs line up.
pub fn real_dt(time: &Time<Real>) -> f32 {
    if loading_cover() {
        return 0.0;
    }
    if std::env::var("BF_CAPTURE").is_ok() {
        if WARMUP.load(std::sync::atomic::Ordering::Relaxed) > 0 { 0.0 } else { capture_step() }
    } else {
        time.delta_secs().min(0.1)
    }
}

/// BF_TEST_PAUSE's presses (see the module notes): the run's clock runs, those due go in this
/// frame as a keyboard's events (a key pressed before is let go first once its time held is over:
/// a tap's the frame after its press) or as the pad's presses `input` reads.
fn inject(time: Res<Time<Real>>, mut menu: ResMut<PauseMenu>, mut look: ResMut<TestLook>, mut writer: EventWriter<KeyboardInput>,
          windows: Query<Entity, With<PrimaryWindow>>) {
    menu.clock += real_dt(&time);
    (menu.start, menu.back) = (false, false);
    let Ok(window) = windows.single() else { return };
    let event = |code: KeyCode, state: ButtonState| key_event(code, state, window);
    let now = menu.clock;
    for code in let_go(&mut menu.keys_down, Some(now)) {
        writer.write(event(code, ButtonState::Released));
    }
    while menu.presses.first().is_some_and(|p| p.at <= menu.clock) {
        let press = menu.presses.remove(0);
        if menu.log {
            println!("t {:.2}: pause menu hook: {:?}{}", menu.clock, press.what, if press.held > 0.0 { format!(", held {} s", press.held) } else { String::new() });
        }
        let until = press.at + press.held;
        match press.what {
            What::Esc => {
                writer.write(event(KeyCode::Escape, ButtonState::Pressed));
                menu.keys_down.push((KeyCode::Escape, until));
            }
            What::Key(code) => {
                writer.write(event(code, ButtonState::Pressed));
                menu.keys_down.push((code, until));
            }
            // (START opens it as a keyboard's Escape does, where the game's START and Escape are the
            // same press for the tutorial's gate and the mouse; open it is the pad's: A)
            What::Start => {
                if menu.open.is_none() {
                    writer.write(event(KeyCode::Escape, ButtonState::Pressed));
                    menu.keys_down.push((KeyCode::Escape, until));
                } else {
                    menu.start = true;
                }
            }
            What::Back => menu.back = true,
            What::Look(px) => look.0 += px,
            What::Row(row) => menu.hook_row = Some(row),
        }
    }
}

/// BF_PAUSE_PROBE's voices (see the module notes): started at their times, and with BF_PAUSE_LOG
/// printed as their sinks pause and resume.
fn probe(mut commands: Commands, mut menu: ResMut<PauseMenu>, game: Res<GameData>, mut sources: ResMut<Assets<AudioSource>>, voices: Query<(&Probe, &AudioSink)>) {
    let now = menu.clock;
    for n in 0..menu.probes.len() {
        let Some((at, own)) = menu.probes[n] else { continue };
        if at > now {
            continue;
        }
        menu.probes[n] = None;
        if let Some(wav) = game.0.sounds.wav(SND_SELECT) {
            let source = sources.add(AudioSource { bytes: std::sync::Arc::from(wav.into_boxed_slice()) });
            // (the menu's own kind carries its marker in the spawn: `quiet` runs as the voice is added;
            // silent: its own volume is 0 whatever the sliders say, play_sound_classes.rs)
            let silent = sound_classes::Voice::new(if own { sound_classes::SoundClass::Menu } else { sound_classes::SoundClass::Sfx }, 0.0);
            if own {
                commands.spawn((AudioPlayer::new(source), PlaybackSettings::LOOP, silent, Probe(n), MenuVoice));
            } else {
                commands.spawn((AudioPlayer::new(source), PlaybackSettings::LOOP, silent, Probe(n)));
            }
            let all = menu.probes.len();
            menu.probed.resize(all, None);
            if menu.log {
                println!("t {now:.2}: pause menu probe {n}: a silent {} voice started", if own { "menu's own" } else { "world" });
            }
        }
    }
    for (Probe(n), sink) in &voices {
        let paused = sink.is_paused();
        if menu.probed.get(*n).copied().flatten() != Some(paused) {
            if let Some(last) = menu.probed.get_mut(*n) {
                *last = Some(paused);
            }
            if menu.log {
                println!("t {now:.2}: pause menu probe {n}: {}", if paused { "paused" } else { "playing" });
            }
        }
    }
}

/// A voice that starts while the pause menu holds the game's clock, the menu's own apart, is
/// created paused (`PlaybackSettings::paused`, before its sink exists) and resumed with the rest at
/// the close. The game's pause is the sound system's, which pauses the voices that exist at that
/// moment (FUN_001824e0), and its world update doesn't run; the demo's first paused frame still runs
/// parts of it (a trigger's queued event, a sound queued the frame before), and any of them may
/// start a voice after `hold` paused the rest: it would play through the pause (#40's review).
fn quiet(trigger: Trigger<OnAdd, AudioPlayer>, mut voices: Query<&mut PlaybackSettings, Without<MenuVoice>>, mut menu: ResMut<PauseMenu>) {
    if !menu.holding {
        return;
    }
    let e = trigger.target();
    if let Ok(mut settings) = voices.get_mut(e) {
        settings.paused = true;
        menu.voices.push(e);
        if menu.log || std::env::var("BF_SOUND_LOG").is_ok() {
            println!("t {:.2}: pause menu: a voice that starts under the pause is held", menu.clock);
        }
    }
}

/// The game's pause, taken and given back at a frame's start (see the module notes), and with it
/// the sound's: taking it pauses every voice that is playing (a DirectSound pause: it goes on from
/// where it stopped), giving it back resumes those and only those, so the menu's own sounds, which
/// start after the pause, play over it.
fn hold(mut menu: ResMut<PauseMenu>, sinks: Query<(Entity, &AudioSink), Without<MenuVoice>>, spatial: Query<(Entity, &SpatialAudioSink), Without<MenuVoice>>,
        mut settings: Query<&mut PlaybackSettings>) {
    let Some(on) = menu.hold.take() else { return };
    set_paused(PAUSE, on);
    menu.holding = on;
    let log = menu.log || std::env::var("BF_SOUND_LOG").is_ok();
    if on {
        let mut stopped = 0;
        for (e, sink) in &sinks {
            if !sink.is_paused() {
                sink.pause();
                menu.voices.push(e);
                stopped += 1;
            }
        }
        for (e, sink) in &spatial {
            if !sink.is_paused() {
                sink.pause();
                menu.voices.push(e);
                stopped += 1;
            }
        }
        if log {
            println!("t {:.2}: pause menu: the game's clock held, {stopped} voices paused", menu.clock);
        }
    } else {
        let mut resumed = 0;
        for e in std::mem::take(&mut menu.voices) {
            if let Ok((_, sink)) = sinks.get(e) {
                sink.play();
                resumed += 1;
            } else if let Ok((_, sink)) = spatial.get(e) {
                sink.play();
                resumed += 1;
            } else if let Ok(mut s) = settings.get_mut(e) {
                // (started held and its sink isn't up yet: it plays as it comes)
                s.paused = false;
                resumed += 1;
            }
        }
        if log {
            println!("t {:.2}: pause menu: the game's clock let go, {resumed} voices resumed", menu.clock);
        }
    }
}

/// The mouse as the game has none (the demo's own): released as the menu opens, captured again as
/// it closes (never under BF_BACKGROUND, which has no mouse). Returns what it did, for the log.
fn mouse(windows: &mut Query<&mut Window, With<PrimaryWindow>>, capture: bool) -> &'static str {
    let Ok(mut win) = windows.single_mut() else { return "no window" };
    set_mouse(&mut win, capture, background::on())
}

/// `mouse`'s change of one window: captured (locked, hidden) or released (free, visible); a capture
/// is skipped when `background` (BF_BACKGROUND, whose window the mouse never reaches) and while the
/// window has no focus (a pad's A or B can close the menu with the window in the background: the grab
/// would trap the cursor of a window nobody is at; the mouse stays free, and a click takes it
/// again, as after an alt-tab, play_focus.rs).
fn set_mouse(win: &mut Window, capture: bool, background: bool) -> &'static str {
    if !capture {
        win.cursor_options.grab_mode = CursorGrabMode::None;
        win.cursor_options.visible = true;
        "released"
    } else if background {
        "left free (BF_BACKGROUND has no mouse)"
    } else if !win.focused {
        "left free (the window has no focus)"
    } else {
        win.cursor_options.grab_mode = CursorGrabMode::Locked;
        win.cursor_options.visible = false;
        "captured again"
    }
}

/// A menu sound: the library's own volume (the session's event player 0x81200 plays the event's
/// sound 2D, `FUN_0017c020`), a voice of its own (`MenuVoice`: the pause lets it play) from the
/// world's decoded waves (`SoundCache`). It takes no class volume (the menus' play block 0x46d170,
/// FUN_0017e060: a voice with bit 5): the menu class, under Master alone (#508). BF_MUTE starts none;
/// BF_SOUND_LOG prints it as the world's queue does.
fn play(env: &mut Env, sfx: Sfx) {
    let id = sfx.id();
    let volume = env.game.0.sounds.params(id).map_or(1.0, |p| p.volume);
    if std::env::var("BF_SOUND_LOG").is_ok() {
        println!("t={:6.2} sound {id:08x} vol {volume:.2} (the pause menu's own) [{}]", env.player.sim_time,
                 sound_classes::describe(sound_classes::Mix::from_settings(&env.settings), sound_classes::SoundClass::Menu, volume));
    }
    if std::env::var("BF_MUTE").is_ok() {
        return;
    }
    let handle = env.cache.0.entry(id).or_insert_with(|| env.game.0.sounds.wav(id).map(|w| env.sources.add(AudioSource { bytes: std::sync::Arc::from(w.into_boxed_slice()) }))).clone();
    if let Some(h) = handle {
        env.commands.spawn((AudioPlayer::new(h), PlaybackSettings::DESPAWN, sound_classes::Voice::new(sound_classes::SoundClass::Menu, volume), MenuVoice));
    }
}

/// The spinner's chosen entry (its `text-entry` list, a string id each: STANDARD h_19b09350, INVERTED
/// h_fb3623f4): the second when the choice is INVERTED, else the first (0 when the data gives none).
fn spinner_entry(entries: &[u32], inverted: bool) -> u32 {
    entries.get(inverted as usize).copied().unwrap_or(0)
}

/// A row's text colour now (FUN_000ef3a0): `color-normal` when it isn't selected; selected, its
/// pulse block's colour (the item's +0x28 bit 4, on unless the style says
/// `enable-selection-pulse="false"`, `pulses`) else `color-selected` as it is.
pub(crate) fn row_colour(on: bool, pulses: bool, pulse: &Pulse, normal: [u8; 4], selected: [u8; 4]) -> [u8; 4] {
    match (on, pulses) {
        (false, _) => normal,
        (true, true) => pulse.colour(selected),
        (true, false) => selected,
    }
}

/// A colour as the menus' styles give it.
fn rgba(c: [u8; 4]) -> Color {
    Color::srgba_u8(c[0], c[1], c[2], c[3])
}

/// The menu's nodes (see the module notes) in a root over the game: its pictures, the title, the
/// rows, the spinner's value and arrows, the legends. Each row is at its place (`places`: the data's
/// rows' own, those after a hidden RESTART CHAPTER moved up into its place, FUN_000f7420, and
/// Reloaded's SETTINGS between AIMING and QUIT in QUIT's style, #514), the panel and its legends a row
/// taller for a sixth row. Returns the root, the rows' nodes in `menu.rows`' order and the arrows.
fn build(commands: &mut Commands, game: &mut Game, images: &mut Assets<Image>, data: &GameMenu, menu: &Menu) -> (Entity, Vec<RowNodes>, [Entity; 2]) {
    let (root, screen) = root(commands, "pause menu", MENU_Z);
    let y_of = |name: u32| data.items.iter().find(|i| i.name == name).map_or(0.0, |i| i.at.y);
    let slots = data.items.iter().filter(|i| Row::of(i.name).is_some()).count();
    let (ys, grow) = places(&menu.rows, y_of(I_RESUME), y_of(I_RESTART) - y_of(I_RESUME), slots);
    // (how far a row of the data moves to its place: by its place in the menu's rows)
    let dy = |row: Row, name: u32| menu.rows.iter().position(|r| *r == row).map_or(0.0, |k| ys[k] - y_of(name));
    pictures_grown(commands, screen, game, images, data, GROW_AT, grow);
    let icons = game.texture_rgba(ICON12_ATLAS).map(|(w, hgt, px)| images.add(Image::new(
        bevy::render::render_resource::Extent3d { width: w, height: hgt, depth_or_array_layers: 1 }, bevy::render::render_resource::TextureDimension::D2, px,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::default())));
    let dy_aiming = dy(Row::Aiming, I_AIMING);
    let mut nodes: Vec<(Row, RowNodes)> = vec![];
    let mut value = None;
    let mut spinner_box = (Vec2::ZERO, Vec2::new(158.0, 20.0));
    for item in &data.items {
        let style: MenuStyle = game.menus.styles.get(&item.style).cloned().unwrap_or_default();
        let (normal, selected) = (style.color.unwrap_or([255; 4]), style.selected.unwrap_or([255; 4]));
        match (&item.kind, item.name) {
            (ItemKind::Button { text, .. }, name) => {
                let Some(row) = Row::of(name) else { continue };
                // (SETTINGS, Reloaded's own, is QUIT's button with its own word at its own place)
                let mut rows = vec![(row, string(game, *text))];
                if row == Row::Quit && menu.rows.contains(&Row::Settings) {
                    rows.insert(0, (Row::Settings, SETTINGS_WORD.to_string()));
                }
                for (row, text) in rows {
                    if !menu.rows.contains(&row) {
                        continue;
                    }
                    // (the first row is selected as the menu opens: at its peak, 0x100d10)
                    let colour = rgba(if menu.rows.first() == Some(&row) { selected } else { normal });
                    let Some(&label) = text_item(commands, screen, BOX_AT, item, &style, &text, Some(vec![colour]), dy(row, name)).last() else { continue };
                    nodes.push((row, RowNodes { row, label, normal, selected, pulses: !style.no_pulse, value: None }));
                }
            }
            (ItemKind::Other(_), I_SPINNER) => {
                // the spinner's value: the text item it makes of its chosen entry (FUN_0010c660),
                // centred in its box (its flags 0xe), 14 points, with no fill (the style's
                // h_f679aef5 is the spinner's), and its shadow black as the label's, which its
                // own style doesn't give (it has no h_ed70ff4f; the frames show one: take01 4.5 s
                // zoomed, "STANDARD" has the dark offset "AIMING:" has)
                let mut moved = item.clone();
                moved.at.y += dy_aiming;
                spinner_box = (BOX_AT + moved.at, moved.size);
                let texts = [0, 1].map(|k| string(game, spinner_entry(&item.entries, k == 1)));
                let value_style = MenuStyle { fill: None, align: (2, 2), edge: Some([0, 0, 0, 255]), ..style };
                let pulses = !value_style.no_pulse;
                let text = &texts[menu.inverted as usize];
                value = text_item(commands, screen, BOX_AT, &moved, &value_style, text, Some(vec![rgba(normal)]), 0.0).last()
                    .map(|&node| ValueNode { node, normal, selected, pulses, texts: texts.clone() });
            }
            (ItemKind::Text(id), _) if item.name == I_TITLE => {
                // (the title shows in its style's color-normal: #28 take04, not the end screen's
                // disabled colours, which that controller sets)
                let text = string(game, *id);
                text_item(commands, screen, BOX_AT, item, &style, &text, Some(vec![rgba(normal)]), 0.0);
            }
            (ItemKind::Legend { button, label }, _) => {
                // (under the rows: down with the panel's bottom band when it grows)
                let word = string(game, *label);
                let at = if item.at.y >= GROW_AT { BOX_AT + Vec2::new(0.0, grow) } else { BOX_AT };
                legend(commands, screen, &icons, game, at, item, &style, *button, &word);
            }
            _ => {}
        }
    }
    if let Some((_, row)) = nodes.iter_mut().find(|(r, _)| *r == Row::Aiming) {
        row.value = value;
    }
    // the arrows: the style's texture-1 at its own size, at the value's box's left edge and
    // (mirrored) its right, centred down on it (0x10c490)
    let image = game.texture_rgba(ARROW).map(|(w, hgt, px)| images.add(Image::new(
        bevy::render::render_resource::Extent3d { width: w, height: hgt, depth_or_array_layers: 1 }, bevy::render::render_resource::TextureDimension::D2, px,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::default())));
    let (at, size) = spinner_box;
    let y = at.y + (size.y - ARROW_SIZE) * 0.5;
    let arrows = [0, 1].map(|k| {
        let x = if k == 0 { at.x } else { at.x + size.x - ARROW_SIZE };
        let mut e = commands.spawn((hud::at(x, y, ARROW_SIZE, ARROW_SIZE), Visibility::Hidden, ChildOf(screen)));
        if let Some(image) = image.clone() {
            // (game textures are stored bottom row first: drawn flipped; the right arrow mirrored)
            e.insert(ImageNode { flip_x: k == 1, flip_y: true, ..ImageNode::new(image) });
        }
        e.id()
    });
    let ordered = menu.rows.iter().filter_map(|r| nodes.iter().position(|(n, _)| n == r).map(|i| nodes.remove(i).1)).collect();
    (root, ordered, arrows)
}

/// The services the menu's input uses: the world's resources it opens, closes and leaves with.
#[derive(bevy::ecs::system::SystemParam)]
struct Env<'w, 's> {
    commands: Commands<'w, 's>,
    game: ResMut<'w, GameData>,
    images: ResMut<'w, Assets<Image>>,
    cache: ResMut<'w, SoundCache>,
    sources: ResMut<'w, Assets<AudioSource>>,
    player: ResMut<'w, Player>,
    settings: ResMut<'w, Settings>,
    console: ResMut<'w, Console>,
    mission: Res<'w, MissionMode>,
    current: Res<'w, CurrentMap>,
    mode: Res<'w, Mode>,
    rules: Res<'w, match_rules::Rules>,
    next: ResMut<'w, NextState<AppState>>,
    windows: Query<'w, 's, &'static mut Window, With<PrimaryWindow>>,
}

/// START opens the menu (FUN_0008c8c0 asks the menu system for h_fdcd29b4, 0x8c9cd): its nodes
/// built at once, the game's pause queued for the next frame (`hold`), the mouse released.
fn open(menu: &mut PauseMenu, env: &mut Env) {
    let Some(data) = env.game.0.menus.menus.get(&MENU).cloned() else {
        eprintln!("pause menu: game-options has no menu h_{MENU:08x}");
        return;
    };
    let chapter = !first_zone(&env.game.0.campaign, &env.current.0);
    let state = Menu::new(chapter, env.settings.aim_invert);
    let (root, nodes, arrows) = build(&mut env.commands, &mut env.game.0, &mut env.images, &data, &state);
    if menu.log {
        println!("t {:.2}: pause menu: opened on {:?} ({} rows: {:?}), AIMING {}", menu.clock, state.row(), state.rows.len(), state.rows,
                 if state.inverted { "INVERTED" } else { "STANDARD" });
    }
    menu.open = Some(Open { menu: state, root, nodes, arrows, boxed: None, fresh: true });
    menu.hold = Some(true);
    let done = mouse(&mut env.windows, false);
    if menu.log {
        println!("t {:.2}: pause menu: the mouse {done}", menu.clock);
    }
}

/// The menu closes (the menu system's close: its nodes go, the pause is given back at the next
/// frame's start, the mouse captured). `apply`: not a back-out, so the AIMING choice is kept
/// (FUN_000f7960: the profile's `aim-invert-enabled`, "Updating player profile..." on the status
/// line for 1 s); B drops it.
fn close(menu: &mut PauseMenu, env: &mut Env, apply: bool) {
    let Some(open) = menu.open.take() else { return };
    apply_aim(&open.menu, env, apply, menu.log, menu.clock);
    env.commands.entity(open.root).despawn();
    if let Some(boxed) = open.boxed {
        env.commands.entity(boxed).despawn();
    }
    menu.hold = Some(false);
    let done = mouse(&mut env.windows, true);
    if menu.log {
        println!("t {:.2}: pause menu: closed ({}), the mouse {done}", menu.clock, if apply { "AIMING kept" } else { "B: AIMING dropped" });
    }
}

/// FUN_000f7960: the AIMING choice into the profile (the settings, which save it: #506) when the menu
/// didn't close by B and the player moved the spinner (`Menu::aim_to_apply`: not when the setting
/// was changed from outside the menu and the spinner left alone).
fn apply_aim(menu: &Menu, env: &mut Env, apply: bool, log: bool, clock: f32) {
    let Some(inverted) = menu.aim_to_apply(env.settings.aim_invert).filter(|_| apply) else {
        return;
    };
    env.settings.aim_invert = inverted;
    let line = string(&env.game.0, S_UPDATING);
    env.console.say(&line, 1.0);
    if log {
        println!("t {clock:.2}: pause menu: AIMING is now {}: \"{line}\" on the status line for 1 s", if inverted { "INVERTED" } else { "STANDARD" });
    }
}

/// Where QUIT goes in a match (not a campaign: there it is the front end's main menu, take08).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum MatchQuit {
    /// the front end's main menu on CAMPAIGN, as the campaign's (`Go::Quit`): where the game's
    /// scoreboard's own B (its box) and A lead (take07 31.0 s: a cut to black and the main menu
    /// 0.25 s later, fading in, CAMPAIGN highlighted)
    MainMenu,
    /// that map's SELECT MISSION, as Backspace goes (play.rs `back_to_menu`): the demo's first
    /// default, before take07
    SelectMission,
}

/// QUIT in a match. The game ends the match and shows its results scoreboard first, "TIE GAME"
/// with the teams' scores, a table of each player's kills, deaths and accuracy, and the buttons
/// Replay, Change Map / Rules, Change Characters and Quit (take07 15.75-27.0 s, 0.25 s after a cut
/// to black), whose Quit asks the same question again and goes to the main menu. The demo has no
/// scoreboard (#217's), so QUIT skips it and goes where the scoreboard's Quit does: the main
/// menu on CAMPAIGN (the lead's instruction after take07; the product owner's call in the end).
/// `MatchQuit::SelectMission` is the other choice, one word to change.
pub(crate) const MATCH_QUIT: MatchQuit = MatchQuit::MainMenu;

/// `MATCH_QUIT`, unless BF_MATCH_QUIT=select (a test hook, and the way to see the other choice
/// without a build) says that map's SELECT MISSION.
fn match_quit() -> MatchQuit {
    if std::env::var("BF_MATCH_QUIT").is_ok_and(|v| v.trim().eq_ignore_ascii_case("select")) { MatchQuit::SelectMission } else { MATCH_QUIT }
}

/// A box was accepted (the default controller's 0xf8fe0, by its key): the menus close, which keeps
/// the AIMING choice, and what it asked is done: the campaign's mission or chapter again
/// (FUN_00084da0, FUN_00084e80: `go`), a match's map again, the front end. The state change that
/// follows ends the map, and with it this menu.
fn accept(menu: &mut PauseMenu, env: &mut Env, ask: Ask) {
    let Some(open) = menu.open.as_ref() else { return };
    let inverted = open.menu.inverted;
    apply_aim(&open.menu, env, true, menu.log, menu.clock);
    let campaign = env.mission.active;
    if menu.log {
        println!("t {:.2}: pause menu: {ask:?} accepted ({}), AIMING {}", menu.clock, if campaign { "campaign" } else { "a match" },
                 if inverted { "INVERTED" } else { "STANDARD" });
    }
    match ask {
        Ask::Restart if campaign => {
            // (the campaign's restart saves it first: take02's "Saving..." then "Saving Campaign...",
            // a second each, over the briefing movie)
            for text in [S_SAVING, S_SAVING_CAMPAIGN] {
                let line = string(&env.game.0, text);
                env.console.say(&line, 1.0);
            }
            go(&mut env.commands, &mut env.next, &env.game.0, &env.mission, &env.current.0, Go::ReplayMission);
        }
        Ask::Restart => {
            // (a match: the same map again by the same rules: take06's black, LOADING, a fade in at
            // the spawn, no movies)
            menu::restart_match(&mut env.commands, &mut env.next, &env.current.0, env.mode.deathmatch, *env.rules);
        }
        Ask::Chapter => go(&mut env.commands, &mut env.next, &env.game.0, &env.mission, &env.current.0, Go::ReplayChapter),
        Ask::Quit if campaign || match_quit() == MatchQuit::MainMenu => {
            // (take08: the picture cuts to black, `QUIT_BLACK` s before the main menu opens)
            env.commands.spawn((Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
                                BackgroundColor(Color::BLACK), GlobalZIndex(BLACK_Z), Name::new("quit cut")));
            menu.leaving = Some((QUIT_BLACK, Go::Quit));
        }
        Ask::Quit => {
            env.commands.insert_resource(menu::Return { map: Some(env.current.0.clone()), deathmatch: env.mode.deathmatch, main: false, editor: false });
            env.next.set(AppState::Menu);
        }
    }
}

/// The menu's input (see the module notes): closed, START opens it where it may; open, the frame's
/// presses are its own (taken from the game's) and go to the menu one at a time, directions first,
/// then A, then B; the first that opens a box, closes it, goes back, accepts or opens the settings
/// screen ends the frame's. While the settings screen is up the presses are its own (it reads them
/// first, `menu::PauseSettings::input`), and its Back brings the menu back (#514); the HUD is hidden
/// under it (`hud::HudHidden::settings`). The screen's input is a call from here, not a system of its
/// own before this one: that system, and the set that ordered it, re-sorted `PreUpdate` (#514's
/// review). What it reads shares the settings, the mouse buttons and the window with `Env`, so the two
/// are a `ParamSet`, the screen's first: its commands are applied before the menu's, as they were.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn input(mut menu: ResMut<PauseMenu>, mut set: ParamSet<(menu::ScreenInput, (Env, ResMut<ButtonInput<MouseButton>>))>,
         mut keys: ResMut<ButtonInput<KeyCode>>, mut pads: Query<&mut Gamepad>, test: Option<Res<testmap::TestMap>>,
         editing: Option<Res<State<editor::EditorMode>>>, mut screen: ResMut<menu::PauseSettings>, mut hidden: ResMut<hud::HudHidden>) {
    // (the settings screen over the game reads the frame first, every frame of play; the presses it
    // takes are taken off the game below with the menu's)
    screen.input(&mut set.p0(), &menu, &keys, &pads.as_readonly(), &mut hidden);
    let (mut env, mut clicks) = set.p1();
    let p = {
        let list: Vec<&Gamepad> = pads.iter().collect();
        pressed(&keys, &list, menu.start, menu.back)
    };
    // (the hook's `row:<name>` of this frame is taken now: it acts in this frame, where the menu takes
    // presses, or not at all, as a press of a key would; #514's review)
    let hook_row = menu.hook_row.take();
    if !menu.is_open() {
        unused_row(&menu, hook_row, "the menu isn't up");
        // (the press isn't taken: it is the tutorial's START gate's and the mouse's release's too)
        if p.start && may_open(paused(), script::in_cutscene(), editing.is_some_and(|m| *m.get() == editor::EditorMode::Edit), test.is_some()) {
            open(&mut menu, &mut env);
        }
        return;
    }
    clear_presses(&mut keys, &mut clicks, &mut pads);
    // (the picture has cut to black for the front end: nothing more is asked of the menu)
    if menu.leaving.is_some() {
        unused_row(&menu, hook_row, "the picture has cut to black");
        return;
    }
    // (the settings screen in the menu's place: the frame's presses were its own; its Back this frame
    // brings the menu back, the press that did it taken with the rest)
    if screen.is_open() {
        unused_row(&menu, hook_row, "the settings screen is up");
        return;
    }
    if screen.take_left() {
        unused_row(&menu, hook_row, "the settings screen's Back is the frame's press");
        settings_closed(&mut menu, &mut env);
        return;
    }
    // (the hook's `row:<name>`: that row selected, as a move onto it; nothing in a box or for a row the
    // menu doesn't show, `Menu::select`)
    if let Some(row) = hook_row {
        if let Some(open) = menu.open.as_mut() {
            let step = open.menu.select(row);
            if let Some(sfx) = step.sound {
                play(&mut env, sfx);
            }
            if menu.log {
                let now = menu.open.as_ref().map(|o| o.menu.row());
                println!("t {:.2}: pause menu: row {row:?}{} now {now:?}", menu.clock, step.sound.map_or(String::new(), |s| format!(", sound h_{:08x}", s.id())));
            }
        }
    }
    let order = [(p.up, Button::Up), (p.down, Button::Down), (p.left, Button::Left), (p.right, Button::Right), (p.a, Button::A), (p.b, Button::B)];
    for (on, button) in order {
        if !on {
            continue;
        }
        let Some(open) = menu.open.as_mut() else { break };
        let step = open.menu.press(button);
        if let Some(sfx) = step.sound {
            play(&mut env, sfx);
        }
        if menu.log {
            let now = menu.open.as_ref().map(|o| (o.menu.row(), o.menu.inverted));
            println!("t {:.2}: pause menu: {button:?}: {:?}{} now {now:?}", menu.clock, step.act,
                     step.sound.map_or(String::new(), |s| format!(", sound h_{:08x}", s.id())));
        }
        match step.act {
            Act::None => continue,
            Act::Close { apply } => close(&mut menu, &mut env, apply),
            Act::Ask(ask) => {
                // (the box replaces the menu on screen, at the same place: FUN_000fe630 shows one
                // menu a controller)
                let campaign = env.mission.active;
                let boxed = confirm_box(&mut env.commands, &mut env.game.0, &mut env.images, question(ask, campaign));
                if let Some(open) = menu.open.as_mut() {
                    match boxed {
                        Some(_) => env.commands.entity(open.root).insert(Visibility::Hidden),
                        // (game-options has no message box: the menu stays, the question not asked)
                        None => {
                            open.menu.asking = None;
                            continue;
                        }
                    };
                    open.boxed = boxed;
                }
            }
            Act::Back => {
                if let Some(open) = menu.open.as_mut() {
                    if let Some(boxed) = open.boxed.take() {
                        env.commands.entity(boxed).despawn();
                    }
                    env.commands.entity(open.root).insert(Visibility::Inherited);
                }
            }
            Act::Accept(ask) => accept(&mut menu, &mut env, ask),
            Act::Settings => open_settings(&mut menu, &mut env, &mut screen, &mut hidden),
        }
        break;
    }
}

/// BF_TEST_PAUSE's `row:<name>` in a frame where the menu takes no press (it isn't up, its picture has cut
/// to black, the settings screen has the frame): nothing, which the log says (`why`). It used to wait for a
/// frame where it could act, so a row given before the menu opened selected that row once it had (#514's
/// review).
fn unused_row(menu: &PauseMenu, row: Option<Row>, why: &str) {
    if let Some(row) = row.filter(|_| menu.log) {
        println!("t {:.2}: pause menu: row {row:?}: nothing ({why})", menu.clock);
    }
}

/// SETTINGS (#514): the settings screen opens in the menu's place, over the frozen game (play_pause_settings.rs
/// draws it from the next system on), the menu hidden as under a box, the HUD too (the product owner's decision
/// of 2026-12-13: play_pause_settings.rs `hide_hud`). AIMING's choice is kept first, as every way out of the menu
/// but B keeps it (FUN_000f7960's rule, `apply_aim`): the screen's own AIMING row then shows what the menu's
/// spinner did. The game's clock and its sound stay held: the menu is still open.
fn open_settings(menu: &mut PauseMenu, env: &mut Env, screen: &mut menu::PauseSettings, hidden: &mut hud::HudHidden) {
    let Some(open) = menu.open.as_ref() else { return };
    apply_aim(&open.menu, env, true, menu.log, menu.clock);
    if let Some(open) = menu.open.as_mut() {
        env.commands.entity(open.root).insert(Visibility::Hidden);
    }
    screen.open(menu.clock, hidden);
    if menu.log {
        println!("t {:.2}: pause menu: SETTINGS: the settings screen is up in the menu's place, the game still paused", menu.clock);
    }
}

/// The settings screen's Back (#514): the menu is shown again as it was left, SETTINGS selected, its
/// AIMING spinner at the setting as the screen left it (`Menu::settings_closed`).
fn settings_closed(menu: &mut PauseMenu, env: &mut Env) {
    let now = env.settings.aim_invert;
    let Some(open) = menu.open.as_mut() else { return };
    open.menu.settings_closed(now);
    env.commands.entity(open.root).insert(Visibility::Inherited);
    if menu.log {
        println!("t {:.2}: pause menu: back from the settings screen on {:?}, AIMING {}", menu.clock, open.menu.row(), if now { "INVERTED" } else { "STANDARD" });
    }
}

/// An accepted QUIT's black has run its time: the front end opens (`Go::Quit`; the map and this menu
/// end with the state change).
fn leave(time: Res<Time<Real>>, mut menu: ResMut<PauseMenu>, mut env: Env) {
    let dt = real_dt(&time);
    let Some((left, to)) = menu.leaving.as_mut() else { return };
    *left -= dt;
    if *left > 0.0 {
        return;
    }
    let to = *to;
    menu.leaving = None;
    go(&mut env.commands, &mut env.next, &env.game.0, &env.mission, &env.current.0, to);
}

/// The menu's frame: the selected row's pulse and the arrows' step by the frame's time (not in the
/// frame it opens, nor while a box hides it), and the rows are drawn in their colours: the
/// selected one's pulse (its value's with it), the others' `color-normal`; the arrows show while
/// AIMING is selected in the pulse's grey.
fn animate(time: Res<Time<Real>>, mut menu: ResMut<PauseMenu>, mut texts: Query<&mut RecordText>, mut arrows: Query<(&mut ImageNode, &mut Visibility)>) {
    let dt = real_dt(&time);
    let Some(open) = menu.open.as_mut() else { return };
    if !std::mem::take(&mut open.fresh) {
        open.menu.step(dt);
    }
    let m = &open.menu;
    let set = |texts: &mut Query<&mut RecordText>, e: Entity, c: [u8; 4]| {
        if let Ok(mut t) = texts.get_mut(e) {
            let want = rgba(c);
            if t.colours.first() != Some(&want) {
                t.colours = vec![want];
                t.redraw();
            }
        }
    };
    for n in &open.nodes {
        let Some(i) = m.rows.iter().position(|r| *r == n.row) else { continue };
        let on = i == m.selected;
        set(&mut texts, n.label, row_colour(on, n.pulses, &m.pulses[i], n.normal, n.selected));
        if let Some(v) = &n.value {
            set(&mut texts, v.node, row_colour(on, v.pulses, &m.pulses[i], v.normal, v.selected));
            // LEFT and RIGHT change the chosen entry at once (take01 51.0 s: INVERTED within 0.1 s)
            if let Ok(mut t) = texts.get_mut(v.node) {
                let want = &v.texts[m.inverted as usize];
                if t.text != *want {
                    t.text = want.clone();
                }
            }
        }
    }
    // the arrows' colour: white at the peak, half of it at the trough. A FIT, not the game's code:
    // the arrow's colour block (+0x84, stepped by 0x10c600) was traced as far as its clock, and its
    // two colours are the spinner style's application's, which weren't found, so the tint is the
    // rows' own pulse (`Pulse::colour`: a colour to half of it) on white, which take01 fits (10.6
    // and 11.05 s: the arrow's brightest pixels (71, 181, 217) and (40, 108, 131) against the
    // texture's own (90, 225, 255) and its half (45, 112, 127), the video's chroma reading green
    // and blue high)
    let [r, g, b, _] = m.arrow.colour([255; 4]);
    let shown = m.row() == Row::Aiming;
    for e in open.arrows {
        if let Ok((mut node, mut vis)) = arrows.get_mut(e) {
            let want = if shown { Visibility::Inherited } else { Visibility::Hidden };
            if *vis != want {
                *vis = want;
            }
            node.color = Color::srgb_u8(r, g, b);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A level of the game's list with these zones (campaign-bf's `<level>`).
    fn level(zones: &[&str]) -> CampaignLevel {
        CampaignLevel { file: zones[0].to_string(), zones: zones.iter().map(|z| z.to_string()).collect(), name: 0, description: 0, preview: 0, planet: 0, kind: 0,
                        players: (0, 0), id: 0, movies: vec![] }
    }

    /// RESTART CHAPTER is hidden in a level's first zone and in every one-zone level, shown in
    /// the others (take01 e34, take05 m09_b, take06 sdm_e34, #28 take04's tutorial; FUN_000f7420),
    /// whatever the case of the name; a map in no level isn't hidden.
    #[test]
    fn restart_chapter_shows_after_a_levels_first_zone() {
        let levels = [level(&["e34"]), level(&["m09_a", "m09_x", "m09_b", "m09_c"]), level(&["sdm_e34"]), level(&["tutorial"])];
        for (map, hidden) in [("e34", true), ("sdm_e34", true), ("tutorial", true), ("m09_a", true), ("M09_A", true), ("m09_x", false), ("m09_b", false),
                              ("M09_B", false), ("m09_c", false), ("not_a_level", false)] {
            assert_eq!(first_zone(&levels, map), hidden, "{map}");
        }
    }

    /// The rows: the game's four (RESUME GAME, RESTART MISSION, AIMING, QUIT) with RESTART CHAPTER
    /// hidden, five with it, and Reloaded's SETTINGS between AIMING and QUIT (#514); it opens on RESUME
    /// GAME, every time, and UP and DOWN wrap both ways one row a press with the move sound (take01
    /// 8.5-24.5 s: four DOWNs round to RESUME GAME, four UPs, a press more now for SETTINGS).
    #[test]
    fn opens_on_resume_and_the_focus_wraps() {
        let mut m = Menu::new(false, false);
        assert_eq!(m.rows, [Row::Resume, Row::Restart, Row::Aiming, Row::Settings, Row::Quit]);
        assert_eq!(Menu::new(true, false).rows, [Row::Resume, Row::Restart, Row::Chapter, Row::Aiming, Row::Settings, Row::Quit]);
        assert_eq!(m.row(), Row::Resume);
        let down = |m: &mut Menu| {
            let s = m.press(Button::Down);
            assert_eq!(s, Step { sound: Some(Sfx::Move), act: Act::None });
            m.row()
        };
        assert_eq!([down(&mut m), down(&mut m), down(&mut m), down(&mut m), down(&mut m)], [Row::Restart, Row::Aiming, Row::Settings, Row::Quit, Row::Resume]);
        let up = |m: &mut Menu| {
            let s = m.press(Button::Up);
            assert_eq!(s, Step { sound: Some(Sfx::Move), act: Act::None });
            m.row()
        };
        assert_eq!([up(&mut m), up(&mut m), up(&mut m), up(&mut m), up(&mut m)], [Row::Quit, Row::Settings, Row::Aiming, Row::Restart, Row::Resume]);
    }

    /// The rows' places (#514): one pitch apart from RESUME GAME's, each its k-th, so with RESTART CHAPTER
    /// hidden AIMING takes its 85 (FUN_000f7420), SETTINGS AIMING's 110 and QUIT keeps its own 135 (the
    /// data's five slots, the panel as it is); shown, the sixth row, QUIT, is at 160, over the legends'
    /// 175, and the panel grows a pitch. The game's own four (#40) are where they were: RESUME GAME 35,
    /// RESTART MISSION 60, AIMING 85 hidden, 110 shown.
    #[test]
    fn the_rows_take_their_places_and_a_sixth_grows_the_panel() {
        let hidden = Menu::new(false, false);
        assert_eq!(places(&hidden.rows, 35.0, 25.0, 5), (vec![35.0, 60.0, 85.0, 110.0, 135.0], 0.0));
        let shown = Menu::new(true, false);
        assert_eq!(places(&shown.rows, 35.0, 25.0, 5), (vec![35.0, 60.0, 85.0, 110.0, 135.0, 160.0], 25.0));
        assert!(160.0 + 20.0 > 175.0 && GROW_AT > 155.0 && GROW_AT < 172.0, "the line is under QUIT's own box and over the legends and the bottom band");
    }

    /// SETTINGS (#514): A opens the settings screen with the select sound, the menu taking no press and its
    /// clocks standing while it is up; its Back (`settings_closed`) brings the menu back on SETTINGS, its
    /// pulse going on from where it stood, and AIMING's spinner at the setting as the screen left it, also
    /// what a later move of it is measured from.
    #[test]
    fn settings_opens_the_screen_and_comes_back_on_its_row() {
        let mut m = Menu::new(false, false);
        assert_eq!(m.select(Row::Settings), Step { sound: Some(Sfx::Move), act: Act::None });
        assert_eq!((m.row(), m.select(Row::Settings)), (Row::Settings, Step { sound: None, act: Act::None }), "already there: no sound");
        m.step(0.2);
        assert_eq!(m.press(Button::A), Step { sound: Some(Sfx::Select), act: Act::Settings });
        assert!(m.settings);
        let held = m.clone();
        for b in [Button::Up, Button::Down, Button::Left, Button::Right, Button::A, Button::B] {
            assert_eq!(m.press(b), Step { sound: None, act: Act::None }, "{b:?} under the settings screen");
        }
        m.step(1.0);
        assert_eq!(m.select(Row::Quit).act, Act::None);
        assert_eq!(m, held, "nothing runs while it is up");
        // the screen's AIMING row turned it INVERTED: the spinner shows it, and nothing is left to write
        m.settings_closed(true);
        assert_eq!((m.settings, m.row(), m.inverted, m.opened, m.aim_to_apply(true)), (false, Row::Settings, true, true, None));
        m.step(0.1);
        assert!((m.pulses[3].time - 0.3).abs() < 1e-6, "SETTINGS' pulse goes on: {:?}", m.pulses[3]);
        // a row the menu doesn't show: nothing
        assert_eq!(m.select(Row::Chapter), Step { sound: None, act: Act::None });
        assert_eq!(m.row(), Row::Settings);
    }

    /// The pulse is the game's: a colour block from `color-selected` to half of it (each channel
    /// truncated: 167 217 255 to 83 108 127), 0.5 s each way, a triangle (FUN_000b2070's mode 0,
    /// FUN_000b2110's bytes): the peak at 0, 1 s and 2 s, the trough at 0.5 s and 1.5 s, straight lines
    /// between, and past an end it comes back by what it went over.
    #[test]
    fn the_pulse_is_a_one_second_triangle() {
        let peak = [167, 217, 255, 255];
        let mut p = Pulse::START;
        assert_eq!(p.colour(peak), peak);
        p.step(0.25);
        assert_eq!(p.colour(peak), [167 - 42, 217 - 54, 255 - 64, 255], "a quarter of a second in, half way down");
        p.step(0.25);
        assert_eq!(p.colour(peak), [83, 108, 127, 255], "the trough");
        p.step(0.25);
        assert_eq!(p.colour(peak), [167 - 42, 217 - 54, 255 - 64, 255], "and half way back");
        p.step(0.25);
        assert_eq!(p.colour(peak), peak, "the peak again after a second");
        // a step that goes over the end comes back: 0.6 s is 0.1 s past the trough, so at 0.4 s
        let mut q = Pulse::START;
        q.step(0.6);
        assert!((q.time - 0.4).abs() < 1e-6 && q.rate < 0.0, "{q:?}");
        // and a long one keeps inside: 2.3 s is 0.3 s into the third cycle
        let mut r = Pulse::START;
        for _ in 0..23 {
            r.step(0.1);
            assert!((0.0..=PULSE_PERIOD).contains(&r.time), "{r:?}");
        }
        assert!((r.time - 0.3).abs() < 1e-4, "{r:?}");
    }

    /// Each row keeps its own clock (take01: a reselected RESUME GAME carries on from where it was
    /// left, 4.5 s selected, at the trough; the first selection of a row starts at the peak), the
    /// clocks stand while a box hides the menu, and the arrows' clock goes back to 0 whenever AIMING
    /// isn't selected (0x10c600), a fresh menu starting every clock at 0.
    #[test]
    fn each_row_keeps_its_own_clock() {
        let mut m = Menu::new(false, false);
        m.step(0.5);
        assert_eq!(m.pulses[0], Pulse { time: 0.5, rate: 1.0 }, "RESUME GAME, selected half a second, at the trough");
        assert_eq!(m.pulses[1], Pulse::START, "RESTART MISSION hasn't been selected");
        m.press(Button::Down);
        m.step(0.1);
        assert!((m.pulses[1].time - 0.1).abs() < 1e-6, "a row first selected starts at the peak");
        assert_eq!(m.pulses[0].time, 0.5, "the one it left stands");
        m.press(Button::Up);
        m.step(0.1);
        assert!(m.pulses[0].rate < 0.0 && (m.pulses[0].time - 0.4).abs() < 1e-6, "RESUME GAME carries on from its trough: {:?}", m.pulses[0]);
        // AIMING's arrows: their own clock, back to the start while it isn't selected
        m.press(Button::Down);
        m.press(Button::Down);
        assert_eq!(m.row(), Row::Aiming);
        m.step(0.3);
        assert!((m.arrow.time - 0.3).abs() < 1e-6);
        m.press(Button::Down);
        m.step(0.1);
        assert_eq!(m.arrow, Pulse::START, "AIMING deselected: the arrows start again");
        // a box: the clocks stand, and the row's clock carries on after B
        let mut q = Menu::new(false, false);
        q.press(Button::Down);
        assert_eq!(q.press(Button::A).act, Act::Ask(Ask::Restart));
        let held = q.clone();
        q.step(1.0);
        assert_eq!(q, held, "a box up: nothing runs");
        q.press(Button::B);
        q.step(0.2);
        assert!((q.pulses[1].time - 0.2).abs() < 1e-6, "and it carries on after B");
        // (a fresh menu: every clock at 0)
        assert!(Menu::new(true, false).pulses.iter().all(|p| *p == Pulse::START));
    }

    /// AIMING: LEFT or RIGHT flips the shown choice on that row only, with the spinner's sound
    /// (take01 51.0 s: RIGHT; the spinner wraps, so LEFT does the same); the choice isn't applied
    /// until the menu closes by anything but B (FUN_000f7960).
    #[test]
    fn aiming_flips_on_its_row_only() {
        let mut m = Menu::new(false, false);
        assert_eq!(m.press(Button::Right), Step { sound: None, act: Act::None }, "nothing on RESUME GAME");
        assert!(!m.inverted);
        m.press(Button::Down);
        m.press(Button::Down);
        assert_eq!(m.row(), Row::Aiming);
        assert_eq!(m.press(Button::Right), Step { sound: Some(Sfx::Change), act: Act::None });
        assert!(m.inverted);
        m.press(Button::Left);
        assert!(!m.inverted, "either way flips it");
        m.press(Button::Left);
        assert!(m.inverted);
        // A on AIMING closes it and applies; B closes it and drops
        assert_eq!(m.clone().press(Button::A), Step { sound: Some(Sfx::Select), act: Act::Close { apply: true } });
        assert_eq!(m.press(Button::B), Step { sound: None, act: Act::Close { apply: false } });
    }

    /// What the menu writes of AIMING when it closes without B (`aim_to_apply`, #510's review): the
    /// spinner's choice if it moved off the one the menu opened with, and nothing otherwise, so a
    /// change made outside the menu while it was up (the setting `now` differs from `opened`) is
    /// never put back to the choice the menu opened with.
    #[test]
    fn the_menu_writes_aiming_only_for_its_own_move() {
        // opened on STANDARD, the spinner untouched: nothing, whatever the setting became meanwhile
        let mut m = Menu::new(false, false);
        assert_eq!((m.opened, m.inverted), (false, false));
        assert_eq!(m.aim_to_apply(false), None, "nothing moved, nothing changed outside");
        assert_eq!(m.aim_to_apply(true), None, "an outside change to INVERTED stays");
        // the player moves it to INVERTED: written while the setting still says STANDARD
        m.press(Button::Down);
        m.press(Button::Down);
        m.press(Button::Right);
        assert_eq!((m.opened, m.inverted), (false, true), "the opening choice is kept as the spinner moves");
        assert_eq!(m.aim_to_apply(false), Some(true));
        // and not when the setting got there on its own meanwhile (nothing to write)
        assert_eq!(m.aim_to_apply(true), None);
        // a flip and a flip back moved nothing: an outside change stays
        m.press(Button::Left);
        assert_eq!((m.inverted, m.aim_to_apply(false), m.aim_to_apply(true)), (false, None, None));
        // opened on INVERTED the same the other way: STANDARD is the move
        let mut n = Menu::new(false, true);
        assert_eq!((n.aim_to_apply(true), n.aim_to_apply(false)), (None, None), "untouched");
        n.press(Button::Down);
        n.press(Button::Down);
        n.press(Button::Left);
        assert_eq!((n.opened, n.inverted, n.aim_to_apply(true), n.aim_to_apply(false)), (true, false, Some(false), None));
    }

    /// RESUME GAME's A closes and applies with the select sound (take01 60.99 s); the box rows ask
    /// with the select sound and nothing else (take01 25.96, 34.95 s), B in the box goes back with the
    /// row still selected and no sound (30.6, 39.6 s), A accepts, silent; up, down and the rest do
    /// nothing in a box.
    #[test]
    fn the_buttons_and_the_boxes() {
        let mut m = Menu::new(true, false);
        assert_eq!(m.press(Button::A), Step { sound: Some(Sfx::Select), act: Act::Close { apply: true } });
        // (QUIT three rows on from RESTART CHAPTER: AIMING, Reloaded's SETTINGS, QUIT)
        for (downs, ask) in [(1, Ask::Restart), (1, Ask::Chapter), (3, Ask::Quit)] {
            for _ in 0..downs {
                m.press(Button::Down);
            }
            let row = m.row();
            assert_eq!(m.press(Button::A), Step { sound: Some(Sfx::Select), act: Act::Ask(ask) });
            for b in [Button::Up, Button::Down, Button::Left, Button::Right] {
                assert_eq!(m.press(b), Step { sound: None, act: Act::None }, "{ask:?} {b:?}");
                assert_eq!(m.row(), row);
            }
            assert_eq!(m.press(Button::B), Step { sound: None, act: Act::Back });
            assert_eq!((m.row(), m.asking), (row, None));
            assert_eq!(m.press(Button::A).act, Act::Ask(ask), "asks again");
            assert_eq!(m.press(Button::A), Step { sound: None, act: Act::Accept(ask) });
            assert_eq!(m.asking, None);
        }
    }

    /// The question by row and mode (0xf8bbe, 0xf8c28, FUN_000f6ed0; take01, take05, take06): a
    /// campaign's restart and quit say "and lose your progress", the match's don't, the chapter's
    /// is one text.
    #[test]
    fn the_questions() {
        assert_eq!(question(Ask::Restart, true), 0xFEA9_4D0F);
        assert_eq!(question(Ask::Restart, false), 0x0C0E_F012);
        assert_eq!(question(Ask::Chapter, true), question(Ask::Chapter, false));
        assert_eq!(question(Ask::Quit, true), 0x1E86_E447);
        assert_eq!(question(Ask::Quit, false), 0xFA79_6B36);
    }

    /// START opens it unless the cutscene bit is set, another menu or the LOADING cover has the
    /// game paused, or it's the editor's edit mode or a test session (the demo's own).
    #[test]
    fn when_start_opens_it() {
        assert!(may_open(false, false, false, false));
        for (paused, cutscene, editing, test) in [(true, false, false, false), (false, true, false, false), (false, false, true, false), (false, false, false, true)] {
            assert!(!may_open(paused, cutscene, editing, test), "{paused} {cutscene} {editing} {test}");
        }
    }

    /// AIMING: INVERTED turns the vertical look the other way (the control set's +8 is -1.0), the
    /// turn not at all: a mouse move down looks down, inverted up.
    #[test]
    fn inverted_turns_the_vertical_look() {
        assert!((pitched(0.1, 10.0 * 0.004, AimInvert(false)) - 0.06).abs() < 1e-6);
        assert!((pitched(0.1, 10.0 * 0.004, AimInvert(true)) - 0.14).abs() < 1e-6);
        assert_eq!(AimInvert(true).sign(), -1.0);
        assert_eq!(AimInvert::default().sign(), 1.0);
    }

    /// AIMING's value shows the chosen entry: the first (STANDARD) for a standard choice, the second
    /// (INVERTED) after a flip, and nothing when the data gives none.
    #[test]
    fn the_spinners_text_follows_its_choice() {
        let entries = [0x19B0_9350, 0xFB36_23F4];
        assert_eq!(spinner_entry(&entries, false), 0x19B0_9350);
        assert_eq!(spinner_entry(&entries, true), 0xFB36_23F4);
        assert_eq!(spinner_entry(&[], true), 0);
        // the menu's flip is what picks it: RIGHT on AIMING, and again back
        let mut m = Menu::new(false, false);
        m.press(Button::Down);
        m.press(Button::Down);
        assert_eq!(spinner_entry(&entries, m.inverted), 0x19B0_9350);
        m.press(Button::Right);
        assert_eq!(spinner_entry(&entries, m.inverted), 0xFB36_23F4);
        m.press(Button::Left);
        assert_eq!(spinner_entry(&entries, m.inverted), 0x19B0_9350);
    }

    /// `animate` writes the value's text node: the frame after RIGHT it says INVERTED (the bug: it
    /// was built once and only recoloured), and STANDARD again after LEFT, with the colours as before.
    #[test]
    fn animate_redraws_the_value_after_a_flip() {
        use super::super::fonts::{record_text, Across, BODY14};
        let mut app = App::new();
        app.insert_resource(Time::<Real>::default()).insert_resource(PauseMenu::default()).add_systems(Update, animate);
        let text = |s: &str| record_text(s, 0.0, 0.0, &BODY14, vec![Color::WHITE], None, Across::Left);
        let (label, value) = (app.world_mut().spawn(text("AIMING:")).id(), app.world_mut().spawn(text("STANDARD")).id());
        let arrows = [app.world_mut().spawn((ImageNode::default(), Visibility::Hidden)).id(), app.world_mut().spawn((ImageNode::default(), Visibility::Hidden)).id()];
        let root = app.world_mut().spawn_empty().id();
        let mut menu = Menu::new(false, false);
        menu.press(Button::Down);
        menu.press(Button::Down);
        let (normal, selected) = ([30, 110, 150, 255], [167, 217, 255, 255]);
        let nodes = vec![RowNodes { row: Row::Aiming, label, normal, selected, pulses: true,
                                    value: Some(ValueNode { node: value, normal, selected, pulses: true, texts: ["STANDARD".into(), "INVERTED".into()] }) }];
        // (the rows: only AIMING has nodes here, the menu's other rows none)
        app.world_mut().resource_mut::<PauseMenu>().open = Some(Open { menu, root, nodes, arrows, boxed: None, fresh: true });
        let shows = |app: &App| app.world().get::<RecordText>(value).unwrap().text.clone();
        app.update();
        assert_eq!(shows(&app), "STANDARD");
        let press = |app: &mut App, b: Button| {
            app.world_mut().resource_mut::<PauseMenu>().open.as_mut().unwrap().menu.press(b);
        };
        press(&mut app, Button::Right);
        app.update();
        assert_eq!(shows(&app), "INVERTED", "RIGHT: the value changes in the next frame");
        press(&mut app, Button::Left);
        app.update();
        assert_eq!(shows(&app), "STANDARD", "LEFT: and back");
    }

    /// A style that turns the pulse off keeps its selected row at `color-selected`; one that doesn't
    /// pulses it, and an unselected row is `color-normal` either way (FUN_000ef3a0).
    #[test]
    fn a_style_can_turn_the_pulse_off() {
        let (normal, selected) = ([30, 110, 150, 255], [167, 217, 255, 255]);
        let trough = Pulse { time: PULSE_PERIOD, rate: -1.0 };
        assert_eq!(row_colour(true, true, &trough, normal, selected), [83, 108, 127, 255]);
        assert_eq!(row_colour(true, false, &trough, normal, selected), selected);
        assert_eq!(row_colour(false, true, &trough, normal, selected), normal);
        assert_eq!(row_colour(false, false, &trough, normal, selected), normal);
    }

    /// A voice that starts while the menu holds the game's clock is created paused and kept for the
    /// close, except the menu's own (`MenuVoice`); with the clock not held nothing is touched (#40's
    /// review: a sound started in the first paused frame played through the pause).
    #[test]
    fn a_voice_started_under_the_pause_is_held() {
        let mut app = App::new();
        app.init_resource::<PauseMenu>().add_observer(quiet);
        let voice = |app: &mut App, own: bool| {
            let player = AudioPlayer::<AudioSource>::new(Handle::default());
            if own { app.world_mut().spawn((player, PlaybackSettings::DESPAWN, MenuVoice)).id() } else { app.world_mut().spawn((player, PlaybackSettings::DESPAWN)).id() }
        };
        let paused = |app: &App, e: Entity| app.world().get::<PlaybackSettings>(e).unwrap().paused;
        let before = voice(&mut app, false);
        assert!(!paused(&app, before), "the clock isn't held: nothing is touched");
        app.world_mut().resource_mut::<PauseMenu>().holding = true;
        let (world, own) = (voice(&mut app, false), voice(&mut app, true));
        assert!(paused(&app, world), "a world voice starts held");
        assert!(!paused(&app, own), "the menu's own plays");
        assert_eq!(app.world().resource::<PauseMenu>().voices, [world], "kept to resume at the close");
    }

    /// The mouse: released as the menu opens, captured again as it closes (locked and hidden), but
    /// left free under BF_BACKGROUND, which has none.
    #[test]
    fn the_mouse_is_released_then_captured() {
        let mut win = Window::default();
        win.cursor_options.grab_mode = CursorGrabMode::Locked;
        win.cursor_options.visible = false;
        assert_eq!(set_mouse(&mut win, false, false), "released");
        assert_eq!((win.cursor_options.grab_mode, win.cursor_options.visible), (CursorGrabMode::None, true));
        assert_eq!(set_mouse(&mut win, true, true), "left free (BF_BACKGROUND has no mouse)");
        assert_eq!((win.cursor_options.grab_mode, win.cursor_options.visible), (CursorGrabMode::None, true));
        win.focused = false;
        assert_eq!(set_mouse(&mut win, true, false), "left free (the window has no focus)");
        assert_eq!((win.cursor_options.grab_mode, win.cursor_options.visible), (CursorGrabMode::None, true), "an unfocused window isn't grabbed");
        win.focused = true;
        assert_eq!(set_mouse(&mut win, true, false), "captured again");
        assert_eq!((win.cursor_options.grab_mode, win.cursor_options.visible), (CursorGrabMode::Locked, false));
    }

    /// The hook's entries: `<button>[:<arg>]@<s>[:<held s>]` by time, a bad one skipped; the settings
    /// screen's `x`, `tab_prev` and `tab_next` are the front end's R, Q and E, `row:<name>` a row by its name
    /// (#514), and a time held keeps a key down that long.
    #[test]
    fn the_hook_parses() {
        let p = parse_presses("esc@2; down@3;look:25@2.5;key:tab@4;start@5;back@6;a@7;b@8;zz@9;key:nope@1;up;x@9;tab_prev@10;tab_next@11;row:settings@12;\
                               row:QUIT@13;row:nowhere@14;right@15:1.5;left@16:oops");
        let got: Vec<(f32, What, f32)> = p.into_iter().map(|p| (p.at, p.what, p.held)).collect();
        assert_eq!(got, [(2.0, What::Esc, 0.0), (2.5, What::Look(25.0), 0.0), (3.0, What::Key(KeyCode::ArrowDown), 0.0), (4.0, What::Key(KeyCode::Tab), 0.0),
                         (5.0, What::Start, 0.0), (6.0, What::Back, 0.0), (7.0, What::Key(KeyCode::Enter), 0.0), (8.0, What::Key(KeyCode::Backspace), 0.0),
                         (9.0, What::Key(KeyCode::KeyR), 0.0), (10.0, What::Key(KeyCode::KeyQ), 0.0), (11.0, What::Key(KeyCode::KeyE), 0.0),
                         (12.0, What::Row(Row::Settings), 0.0), (13.0, What::Row(Row::Quit), 0.0), (15.0, What::Key(KeyCode::ArrowRight), 1.5)]);
        assert_eq!(key_named("W"), Some(KeyCode::KeyW));
        assert_eq!(key_named("3"), Some(KeyCode::Digit3));
        assert_eq!(key_named("nothing"), None);
        assert_eq!(["resume", "restart", "chapter", "aiming", "settings", "quit"].map(Row::named),
                   [Some(Row::Resume), Some(Row::Restart), Some(Row::Chapter), Some(Row::Aiming), Some(Row::Settings), Some(Row::Quit)]);
    }

    /// The hook's keys are let go at the end of their time held (a tap the frame after its press), and every
    /// one still down when the map ends (#514's review: a key held through an accepted RESTART or QUIT was
    /// never let go, `inject` running in play only).
    #[test]
    fn the_hooks_keys_are_let_go_in_time_and_at_the_maps_end() {
        let mut down = vec![(KeyCode::Enter, 3.0), (KeyCode::ArrowRight, 7.5), (KeyCode::Escape, 2.0)];
        assert_eq!(let_go(&mut down, Some(1.0)), [], "none is due");
        assert_eq!(let_go(&mut down, Some(3.0)), [KeyCode::Enter, KeyCode::Escape], "their times are up");
        assert_eq!(down, [(KeyCode::ArrowRight, 7.5)], "the held one stays down");
        assert_eq!(let_go(&mut down, None), [KeyCode::ArrowRight], "the map ends: every one");
        assert!(down.is_empty());
        let e = key_event(KeyCode::ArrowRight, ButtonState::Released, Entity::PLACEHOLDER);
        assert_eq!((e.key_code, e.state, e.repeat, e.text.is_none()), (KeyCode::ArrowRight, ButtonState::Released, false, true));
    }

    /// The presses: the keyboard's (Up / Down / W / S, Left / Right / A / D, Enter / Space,
    /// Escape / Backspace) and the pad's (the d-pad, A and START, B and BACK), START or Escape to open.
    #[test]
    fn the_keys_and_the_pad() {
        let none = Pressed::default();
        let keys = |ks: &[KeyCode]| {
            let mut k = ButtonInput::<KeyCode>::default();
            for &c in ks {
                k.press(c);
            }
            k
        };
        assert_eq!(pressed(&keys(&[]), &[], false, false), none);
        assert_eq!(pressed(&keys(&[KeyCode::KeyW]), &[], false, false), Pressed { up: true, ..none });
        assert_eq!(pressed(&keys(&[KeyCode::ArrowDown]), &[], false, false), Pressed { down: true, ..none });
        assert_eq!(pressed(&keys(&[KeyCode::KeyA]), &[], false, false), Pressed { left: true, ..none });
        assert_eq!(pressed(&keys(&[KeyCode::ArrowRight]), &[], false, false), Pressed { right: true, ..none });
        assert_eq!(pressed(&keys(&[KeyCode::Space]), &[], false, false), Pressed { a: true, ..none });
        assert_eq!(pressed(&keys(&[KeyCode::Escape]), &[], false, false), Pressed { b: true, start: true, ..none }, "Escape is START closed, B open");
        assert_eq!(pressed(&keys(&[KeyCode::Backspace]), &[], false, false), Pressed { b: true, ..none });
        // (the hook's pad START open is the game's second START: A)
        assert_eq!(pressed(&keys(&[]), &[], true, false), Pressed { a: true, ..none });
        assert_eq!(pressed(&keys(&[]), &[], false, true), Pressed { b: true, ..none });
        let mut pad = Gamepad::default();
        let set = |g: &mut Gamepad, bs: &[GamepadButton]| {
            g.digital_mut().reset_all();
            for &b in bs {
                g.digital_mut().press(b);
            }
        };
        set(&mut pad, &[GamepadButton::Start]);
        assert_eq!(pressed(&keys(&[]), &[&pad], false, false), Pressed { a: true, start: true, ..none }, "START opens it, and is A once it's open");
        set(&mut pad, &[GamepadButton::South]);
        assert_eq!(pressed(&keys(&[]), &[&pad], false, false), Pressed { a: true, ..none });
        set(&mut pad, &[GamepadButton::East]);
        assert_eq!(pressed(&keys(&[]), &[&pad], false, false), Pressed { b: true, ..none });
        set(&mut pad, &[GamepadButton::Select]);
        assert_eq!(pressed(&keys(&[]), &[&pad], false, false), Pressed { b: true, ..none }, "BACK closes it as B");
        set(&mut pad, &[GamepadButton::DPadUp, GamepadButton::DPadRight]);
        assert_eq!(pressed(&keys(&[]), &[&pad], false, false), Pressed { up: true, right: true, ..none });
        set(&mut pad, &[GamepadButton::North, GamepadButton::West]);
        assert_eq!(pressed(&keys(&[]), &[&pad], false, false), none, "X and Y do nothing");
    }
}
