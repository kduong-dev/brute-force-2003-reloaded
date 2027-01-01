//! The in-game pause menu (#40; viewer/docs/play/pause-menu.md): START (the demo's Escape) opens
//! game-options' menu h_fdcd29b4, OPTIONS, over the frozen game: RESUME GAME, RESTART MISSION,
//! RESTART CHAPTER (a later zone only), Reloaded's own SETTINGS (#514) and QUIT, 272 x 204 at (184,
//! 138) on the 640 x 480 screen. Written from the code (todo/40-pause-menu leads.md; the addresses
//! are in the comments and viewer/docs/code-map/) and measured on six takes (spec.md). The game's
//! AIMING: STANDARD / INVERTED row is off it since #760 (the product owner's decision of 2026-12-13,
//! which reverses #514's decision 10 to keep it): aiming is set on the settings screen's GAMEPLAY
//! tab, and the menu takes the mouse (Reloaded's own: the game's has none).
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
//! fuse, and with one human the match's clock, Reloaded's own rule, #881: play_match.rs
//! `stopping_menu`; with two or more it runs on), the HUD's update (`hud_step`, the squad-switch
//! chevrons' clock too:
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
//!  * RESUME GAME (A) closes the menu (the menu system's close, +0x14);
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
//!    zone, and the rows after it then move up a row. FUN_00084e80: `Go::ReplayChapter`;
//!  * **not AIMING** (#760): the game's row (`ingame-aiming` h_0e610311, its spinner h_1463ddf4 of
//!    STANDARD and INVERTED, which FUN_000f7960 wrote into the player's profile as the menu closed
//!    by anything but B) isn't drawn, and the rows after it take its place (`places`). Aiming is the
//!    settings screen's GAMEPLAY row (play_settings_menu.rs `AIMING`), the profile in force's
//!    `Settings::profile.aim_invert` (#744, play_profiles.rs), which the look reads every frame (`AimInvert`, `pitched`: play.rs `read_input`), so a change made
//!    there from this menu's SETTINGS acts at the first look after the close;
//!  * SETTINGS (Reloaded's own, #514: the game has none) is a button in QUIT's style before QUIT, at
//!    the k-th row's place as every row is (`places`): with RESTART CHAPTER hidden at 85 and QUIT at
//!    110, shown at 110 and QUIT at 135, the places the game's own rows have there, so the panel and
//!    its legends are the game's. A on it (the select sound) opens the front end's OPTIONS screen in
//!    the menu's place over the frozen game (play_pause_settings.rs), the menu hidden as under a box,
//!    its clocks standing; the game stays paused. That screen's Back brings the menu back as it was,
//!    SETTINGS selected (`Menu::settings_closed`);
//!  * QUIT asks "Are you sure you want to quit and lose your progess in this chapter?" (sic,
//!    h_1e86e447) in a one-player campaign, "Are you sure you want to quit?" (h_fa796b36) in any
//!    other mode, then FUN_00085090 -> FUN_00084f50: in a campaign the front end's main menu with
//!    CAMPAIGN selected (`Go::Quit`; take08: a cut to black 0.05 s after the A, 0.5 s of black, the
//!    menu fading in and settled 0.75 s after that; no saving card, no LOADING: `QUIT_BLACK`, then
//!    the demo's front end's own opening, which is that 0.75 s). In a match (`results::in_match`)
//!    the game ends it and shows its **results screen** (#217, play_results.rs; take07: the picture
//!    stands 0.1 s after the box's A, then the end's 0.5 s fade to black, and the screen), whose B
//!    Quit asks the same question again and goes to the same main menu (take07 31.0 s: black 0.25 s,
//!    then the menu). The product owner's decision of 2026-12-22: QUIT ends the match and shows the
//!    results in deathmatch and squad deathmatch alike; a quit match adds nothing to matches won.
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
//! menu, and a fresh menu (the next START) starts them all at 0.
//!
//! **Sounds** (game-options' `<global-sounds>`, the events the menu sends, 0x100250, 0x1096a6;
//! played 2D at the library's volume): a move up or down h_ed2b5e99 (`menu_selection_change`), A
//! on an item that takes it h_e6b8bf54 (`menu_selection_made`: a box, RESUME GAME, and Reloaded's
//! SETTINGS). The open, B, a box's answer and the close have none.
//!
//! **Keys** (the pad's START and BACK stand for START and BACK; the keyboard is the demo's): Escape
//! or the pad's START opens it. Open: Up / Down / W / S or the d-pad move (wrapping), held on again and
//! again (below), Enter / Space
//! or the pad's A act on the item (so does the pad's START, the game's second START), Escape /
//! Backspace or the pad's B or BACK close it. Nothing else reaches the game while it is up: the
//! frame's presses are taken (so Backspace doesn't reach `back_to_menu`, Tab doesn't step the item
//! box, a click doesn't fire), the mouse is released (the Escape that used to free it opens this) and the
//! close captures it again (never under BF_BACKGROUND). Not in a cutscene, not in the editor's edit
//! mode nor in a test session (`--test`, the map editor: Escape frees the mouse there, as it did).
//! The settings screen has the front end's OPTIONS keys and mouse, the pad's START as A and BACK as
//! B (play_pause_settings.rs), and its presses are taken off the game the same way (`input`).
//!
//! **A held direction** (#950): the game's pause menu is a menu of the front end's class (vtable 0x39e3d8),
//! so Up or Down held steps the rows on the same repeat timer (0x100510, FUN_000fff00, FUN_000ffeb0): in the
//! press's own frame, then after 0.25 s, each wait 0.025 s shorter, down to 0.05 s for good, wrapping, the
//! move sound a step (play_menu_repeat.rs `HeldRows`, kept with the open menu: a new menu's timer is at
//! zero). Under a box the timer stands, as the game's does while its menu isn't active, and goes on from
//! there when B brings the menu back. Two rules of Reloaded's own, the front end's (#882): a key counts as
//! held only once the open menu has seen it pressed, so W or S held from walking as Escape opens it doesn't
//! step it; and a press, a click or the mouse on a repeat's frame takes it alone (`steps_held`; the game's
//! gives A the frame too: the selected item is handed the buttons before the menu moves its focus).
//!
//! **The mouse** (#760, Reloaded's own: the game's menu has none; the settings screen's,
//! play_settings_menu.rs `mouse`, is its model): the cursor is read where the menu's root lays the
//! screen out (`menu::Fit::Game`, the settings screen's over the game). Over a row it selects it
//! with the move sound, in a frame the cursor moved only (so a still cursor doesn't fight the keys);
//! a left click on a row selects it and is A there, on the A Accept legend A, on the B Back legend
//! B; the right button is B; the wheel moves the selection a row a notch as Up and Down do,
//! wrapping. In a box only its legends (the left button) and the right button (B) count, as on the
//! settings screen's "Keep these settings?". The click that closes the menu is the menu's until it
//! is let go (`ButtonInput::reset`): held on into play, the left button would fire and the right
//! aim in the first frame the game runs again. While the settings screen is up the mouse is its own.
//!
//! **Test hooks** (neither reads the keyboard, which BF_BACKGROUND takes away):
//!  * `BF_TEST_PAUSE=<button>[:<arg>]@<s>[:<held s>][;...]`: those buttons pressed at those times,
//!    seconds of the run since the LOADING cover went (real time, the capture's steps under
//!    BF_CAPTURE: the game's clock stops under the menu, this one doesn't), once, in the first map of
//!    the run only (a restart would play them again; BF_TEST_AGAIN=<n>, play_memory.rs: in each of the
//!    first n). The buttons are `esc` (opens it; open, B),
//!    `start` (opens it; open, the pad's START: A), `back` (B), `a`, `b`, `up`, `down`, `left`,
//!    `right` (the settings screen's: the menu has no row they change since #760), `row:<name>` (that
//!    row selected with the move sound, as a move onto it: `resume`, `restart`, `chapter`, `settings`,
//!    `quit`, so a test needn't count the rows to SETTINGS or QUIT, whose places change with RESTART
//!    CHAPTER; #514. In its own frame only, as a key's press: nothing where the menu takes no press,
//!    closed, in a box or under the settings screen), the settings screen's `x` (R: reset the tab),
//!    `tab_prev` (Q) and `tab_next` (E), `look:<px>` (the mouse moves that many pixels down, an
//!    up-and-down turn of the view that AIMING flips and Mouse Sensitivity scales, 0.004 rad a pixel
//!    times it, #510; a test run's BF_TEST_GOTO sets the view itself, so use none), `key:<name>` (any
//!    key by its name: a letter, a digit, `tab`, `space`, `enter`, `esc`, `backspace`, `shift`...),
//!    `repeat:<name>` (#835: that key held as a keyboard holds it, the OS's key repeat with it: from
//!    `REPEAT_DELAY` after the press a press event marked `repeat` every `REPEAT_EVERY` until it is let
//!    go, which bevy takes for a press of a key something let go while it was down: the Move To
//!    cursor's E, play_usables.rs `UseKey`; `key:` sends no repeat)
//!    and the mouse (#760): `mouse:<x>,<y>` (the cursor moves to that point of the 640 x 480 screen,
//!    the menu's units), `click[:<x>,<y>]` and `rclick[:<x>,<y>]` (the left or the right button
//!    pressed, the cursor moved there first when a point is given) and `wheel:<notches>` (the wheel
//!    turned, up +). `esc`, `a`, `b`, `up`, `x`..., `key:` and `repeat:` go in as keyboard events, as a pressed
//!    key's, so every system that reads the keys sees them (the tutorial's START gate, the mouse's
//!    release), and the buttons and the wheel as the mouse's events (after BF_BACKGROUND has dropped
//!    the real mouse's: play_background.rs `drop_mouse`), so the menu reads them as a real click;
//!    the hook's cursor is the menu's own (`PauseMenu::cursor`: the window's, which a hook mustn't
//!    move, is the player's real one), the only one under BF_BACKGROUND. A key or a button with a
//!    time held (`right@6:1.5`) stays down that long, which the settings screen repeats as a held key
//!    (its sliders) and the menu too (`down@4:1.5`, its rows: #950), and is let go when the map ends
//!    before that (`end`); `start` and `back` are the
//!    pad's, which has no entity under BF_BACKGROUND. The settings screen reads no mouse under
//!    BF_BACKGROUND (play_settings_menu.rs `input`), so there the hook's mouse is the menu's and its
//!    boxes' only.
//!  * `BF_PAUSE_PROBE=<s>[m][,<s>[m]...]`: a silent voice (a looping menu sound at volume 0, a real
//!    sink with no sound) is started at each of those times of the run's clock, and with
//!    BF_PAUSE_LOG each prints whether its sink is paused or playing as that changes: the sound
//!    pause can be seen under BF_MUTE, which starts none of the world's. A world voice (`5`) that
//!    starts while the menu is up is held as it appears and resumed at the close; one of the menu's
//!    own kind (`5m`, a `MenuVoice`) keeps playing. First map of the run only, as the presses.
//!  * `BF_PAUSE_LOG=1`: the menu's events (open, each press and what it did, with the mouse's and a held
//!    direction's said as such, `Up (the wheel)`, `A (a left click)`, `Down (held)`; a row the mouse
//!    selects; the close, the clock it
//!    holds, the voices paused and resumed; the settings screen's opening, each press it takes with
//!    the page it leaves it on, and its Back) with the run's clock. BF_SOUND_LOG shows the sounds
//!    it plays and every sound the world starts: while it is up, its own and a sound the first
//!    paused frame starts (a USE chain's), which `quiet` holds at once; the rest wait for the close.
//!    A `look:<px>` push logs its line (play.rs `read_input`, #510): the pitch it gave, AIMING, the
//!    mouse's factor with the radians a pixel it came to, and the pad's look factor (Look
//!    Sensitivity + 0.5, which nothing turns the view by until the pad's play, #154).
//!
//! Not done: the menu isn't placed in a split-screen viewport (the demo has one: the game's two
//! players put it in the presser's half and leave the game running, 0x1012e0, 0x100a90), System
//! Link's refusals (RESTART's items disabled for a client: no network), the stick as a menu axis,
//! the objectives menu's, the tutorial
//! panels', the item list's and the Squad Command menu's own sound pause (they pause sfx and
//! speech only: todo/40 leads 1.5), the restored campaign state of a restart, and the 0.58 s the
//! campaign's restart takes to start saving (take02).

use bevy::ecs::event::EventUpdates;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::{MouseButtonInput, MouseScrollUnit, MouseWheel};
use bevy::input::{ButtonState, InputSystem};
use bf_viewer::bf::character::{CampaignLevel, Game};
use bf_viewer::bf::menus::{GameMenu, ItemKind, MenuStyle};

use super::fonts::RecordText;
use super::mission::endmenu::{clear_presses, confirm_box, legend, pictures, root, text_item, BOX_AT, BOX_MENU};
use super::mission::{go, string, Console, Go, MissionMode, S_SAVING, S_SAVING_CAMPAIGN};
use super::objectives::ObjectivesControls;
use super::triggers::panels::ICON12_ATLAS;
use super::*;

/// The pause menu in game-options (its `<menus><data name>`), 272 x 204, `is-modal` and
/// `auto-close`: the menu the opener FUN_0008c8c0 asks for (0x8c9cd), request flags 0x13.
const MENU: u32 = 0xFDCD_29B4;
/// Its items' names (`<item-data name>`, hashes of the game's names: `ingame-resume`,
/// `ingame-restart`, `ingame-restart-zone`, `ingame-quit` and `options`, recovered by hashing,
/// todo/40 leads 2.2 and 9): RESUME GAME, RESTART MISSION, RESTART CHAPTER, QUIT, the title. The
/// data's `ingame-aiming` (h_0e610311) and its spinner `spinner-aiming` (h_1463ddf4) have no row
/// since #760: `Row::of` knows neither, so `build` draws neither.
const I_RESUME: u32 = 0x16C0_6C82;
const I_RESTART: u32 = 0x1439_8E21;
const I_CHAPTER: u32 = 0x1FFD_6617;
const I_QUIT: u32 = 0x13D7_13E1;
const I_TITLE: u32 = 0x048F_5124;
/// The legends' items (game-options' h_0499ce0b, A "Accept" at (34, 175), and h_0e8204a4, B "Back" at
/// (148, 175), each 110 x 20; the message box h_0ec41ef2 has the same two at the same places, and
/// OPTIONS too, play_settings_menu.rs `I_LEGEND_A`): where a left click does A or B (#760, `Areas`).
const I_LEGEND_A: u32 = 0x0499_CE0B;
const I_LEGEND_B: u32 = 0x0E82_04A4;
/// The strings: the confirmations (0xf8bbe, 0xf8c28, 0xf8c8e's table 0x40163c).
const S_ASK_RESTART_CAMPAIGN: u32 = 0xFEA9_4D0F;
const S_ASK_RESTART: u32 = 0x0C0E_F012;
const S_ASK_CHAPTER: u32 = 0x14BB_3852;
const S_ASK_QUIT_CAMPAIGN: u32 = 0x1E86_E447;
const S_ASK_QUIT: u32 = 0xFA79_6B36;
/// The menu sounds (game-options' `<global-sounds>`: `menu_selection_change` and
/// `menu_selection_made`; play_menu.rs has them too, with the spinner's `menu_spinner_change`, which
/// this menu has no row for since #760).
const SND_MOVE: u32 = 0xED2B_5E99;
const SND_SELECT: u32 = 0xE6B8_BF54;
/// The menu's place over the game's pictures: the end screen's is 25, its box 26. The settings screen
/// takes it in the menu's place (play_pause_settings.rs, #514).
pub(crate) const MENU_Z: i32 = 25;
/// The SETTINGS row's word (#514): Reloaded's own (the game's pause menu has no such row; its title is
/// already "OPTIONS", h_1eb07ca1), in capitals as the other rows are, drawn in QUIT's button style
/// (h_0138c5f0).
const SETTINGS_WORD: &str = "SETTINGS";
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
// The menu as a state machine: rows, selection, pulses and the box.
// ---------------------------------------------------------------------------------------------

/// A row of the menu, in the data's order (resume, restart, chapter, quit), with Reloaded's own
/// SETTINGS before QUIT (#514). The data's AIMING, between RESTART CHAPTER and QUIT, is no row since
/// #760 (the product owner's decision of 2026-12-13: aiming is the settings screen's).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Row {
    Resume,
    Restart,
    Chapter,
    /// Reloaded's own (#514): the front end's OPTIONS screen over the paused game
    Settings,
    Quit,
}

impl Row {
    /// The row's item in the data (SETTINGS has none: it is drawn from QUIT's, `build`; the data's
    /// AIMING, h_0e610311, has no row: #760).
    fn of(name: u32) -> Option<Row> {
        Some(match name {
            I_RESUME => Row::Resume,
            I_RESTART => Row::Restart,
            I_CHAPTER => Row::Chapter,
            I_QUIT => Row::Quit,
            _ => return None,
        })
    }

    /// The row by its BF_TEST_PAUSE name (`row:<name>`): resume, restart, chapter, settings, quit.
    fn named(name: &str) -> Option<Row> {
        Some(match name.trim().to_ascii_lowercase().as_str() {
            "resume" => Row::Resume,
            "restart" => Row::Restart,
            "chapter" => Row::Chapter,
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

/// A press of the menu (of the buttons `FUN_000fff00` reads, those a row of this menu takes: up,
/// down, A or START, B or BACK; left and right were AIMING's alone, which has no row since #760).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Button {
    Up,
    Down,
    A,
    B,
}

/// The menu sounds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Sfx {
    Move,
    Select,
}

impl Sfx {
    /// The sound's id (`SND_MOVE`, `SND_SELECT`).
    fn id(self) -> u32 {
        match self {
            Sfx::Move => SND_MOVE,
            Sfx::Select => SND_SELECT,
        }
    }
}

/// What a press does besides its sound.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Act {
    None,
    /// the menu closes (A on RESUME GAME, B)
    Close,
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
/// selected, each row's pulse, the question a box asks while one is up, and whether the settings
/// screen is up in its place.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Menu {
    pub rows: Vec<Row>,
    pub selected: usize,
    pub pulses: Vec<Pulse>,
    pub asking: Option<Ask>,
    /// the settings screen is up in the menu's place (#514): the menu takes no press and its clocks
    /// stand, as under a box, until `settings_closed`
    pub settings: bool,
}

impl Menu {
    /// A fresh menu (FUN_000fc210 builds it, 0x100d10 opens it): RESUME GAME selected (the first
    /// selectable item), every clock at 0. `chapter`: RESTART CHAPTER shows (the zone isn't its
    /// level's first, FUN_000f7420). Reloaded's SETTINGS row is always there, before QUIT (#514); the
    /// data's AIMING never is (#760).
    pub fn new(chapter: bool) -> Menu {
        let rows: Vec<Row> = [Row::Resume, Row::Restart, Row::Chapter, Row::Settings, Row::Quit].into_iter()
            .filter(|r| chapter || *r != Row::Chapter).collect();
        Menu { pulses: vec![Pulse::START; rows.len()], rows, selected: 0, asking: None, settings: false }
    }

    /// A row selected as a move onto it would (BF_TEST_PAUSE's `row:<name>`, #514; the mouse over a
    /// row and a click on one, #760), with the move sound if the focus moved; nothing for a row the
    /// menu doesn't show, nor in a box or under the settings screen.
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
    /// clocks going on from where they stood.
    pub fn settings_closed(&mut self) {
        self.settings = false;
    }

    /// The selected row.
    pub fn row(&self) -> Row {
        self.rows[self.selected]
    }

    /// One press of the menu (0x100250 for the menu, 0x1096f0 for a button, 0xf8ab0 for A on an
    /// item); in a box (`asking`), A accepts and B goes back and the rest does nothing (the box's only
    /// item takes A, FUN_00100ea0; B is its `auto-close`).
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
            // (0xf8ab0: RESUME GAME closes, the others open their box; the button's own action
            // sends menu_selection_made first, 0x1096a6. SETTINGS, Reloaded's, opens the settings
            // screen in the menu's place with the same sound, as a row that opens a box)
            Button::A => match self.row() {
                Row::Resume => step(Some(Sfx::Select), Act::Close),
                Row::Restart => self.ask(Ask::Restart),
                Row::Chapter => self.ask(Ask::Chapter),
                Row::Settings => {
                    self.settings = true;
                    step(Some(Sfx::Select), Act::Settings)
                }
                Row::Quit => self.ask(Ask::Quit),
            },
            Button::B => step(None, Act::Close),
        }
    }

    /// A row asks its question in a box (the select sound).
    fn ask(&mut self, ask: Ask) -> Step {
        self.asking = Some(ask);
        Step { sound: Some(Sfx::Select), act: Act::Ask(ask) }
    }

    /// A frame of the menu's clocks (the menu's update, 0x10071e): the selected item's pulse steps
    /// by the frame's time; none while a box or the settings screen hides the menu.
    pub fn step(&mut self, dt: f32) {
        if self.asking.is_some() || self.settings {
            return;
        }
        self.pulses[self.selected].step(dt);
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

/// The rows' places down the menu, in `rows`' order: each shown row at `first + k pitch`, its k-th.
/// The data has its five rows `pitch` apart from `first` (RESUME GAME 35, RESTART MISSION 60, RESTART
/// CHAPTER 85, AIMING 110, QUIT 135), and FUN_000f7420 moves the rows after a hidden RESTART CHAPTER up
/// into its place (AIMING and its spinner to its y, QUIT to AIMING's): the same rule. Reloaded's
/// SETTINGS (#514) has the place the data's AIMING had (#760): with RESTART CHAPTER hidden SETTINGS is
/// at 85 and QUIT at 110, shown at 110 and QUIT at its own 135. So the menu is the game's four or five
/// rows and fits the game's panel (204 tall, the legends at 175) as it is. (With AIMING and SETTINGS
/// both there, #514's menu had a sixth row and grew the panel by one; none has had six since #760.)
pub(crate) fn places(rows: &[Row], first: f32, pitch: f32) -> Vec<f32> {
    (0..rows.len()).map(|k| first + k as f32 * pitch).collect()
}

// ---------------------------------------------------------------------------------------------
// The mouse (#760; Reloaded's own: the game's menu has none).
// ---------------------------------------------------------------------------------------------

/// A box of the 640 x 480 screen: its top left corner and its size, in the screen's units.
pub(crate) type Area = (Vec2, Vec2);

/// Whether `at` is in `area`: its left and top edges in, the right and bottom ones out, as the
/// settings screen's boxes are (play_settings_menu.rs `hit`).
fn inside(at: Vec2, (corner, size): Area) -> bool {
    at.x >= corner.x && at.x < corner.x + size.x && at.y >= corner.y && at.y < corner.y + size.y
}

/// What the mouse is tested against: each shown row's box (its button's data box, 272 x 20, at the
/// row's place: `build`) and the A Accept and B Back legends' (the data's 110 x 20 boxes:
/// `legend_areas`). A box's have no rows: it has no button to point at (none of it is highlighted,
/// play_endmenu.rs `confirm_box`), only its two legends.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Areas {
    pub rows: Vec<(Row, Area)>,
    pub accept: Option<Area>,
    pub back: Option<Area>,
}

/// What the mouse is on: a row, the A Accept legend or the B Back legend.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Spot {
    Row(Row),
    Accept,
    Back,
}

impl Areas {
    /// What `at` (screen units) is on: a row's box, else a legend's; nothing between the rows (they are
    /// 25 apart, each 20 high) nor off the panel.
    pub fn spot(&self, at: Vec2) -> Option<Spot> {
        if let Some(&(row, _)) = self.rows.iter().find(|&&(_, area)| inside(at, area)) {
            return Some(Spot::Row(row));
        }
        if self.accept.is_some_and(|area| inside(at, area)) {
            return Some(Spot::Accept);
        }
        self.back.filter(|&area| inside(at, area)).map(|_| Spot::Back)
    }
}

/// A menu's A Accept and B Back legends' boxes on the screen (its items `I_LEGEND_A` and `I_LEGEND_B`,
/// at `BOX_AT`, where the pause menu and the message box both are), and no rows.
fn legend_areas(data: &GameMenu) -> Areas {
    let area = |name: u32| data.items.iter().find(|i| i.name == name).map(|i| (BOX_AT + i.at, i.size));
    Areas { rows: vec![], accept: area(I_LEGEND_A), back: area(I_LEGEND_B) }
}

/// The mouse in a frame the menu takes presses in: where the cursor is on the 640 x 480 screen (none
/// off the window, nor under BF_BACKGROUND but the hook's: `cursor_at`), whether it moved, the left
/// and the right button just pressed, and the wheel's step (up 1, down -1, none 0: a notch a frame from
/// `PauseMenu::wheel_queue`).
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(crate) struct MouseFrame {
    pub at: Option<Vec2>,
    pub moved: bool,
    pub left: bool,
    pub right: bool,
    pub wheel: i32,
}

/// What made a step of the frame: the keys (the pad's buttons and the hook's keys too), a direction held
/// down (#950), the hook's `row:<name>`, the cursor moved onto a row, a left or a right click, the wheel.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum By {
    Keys,
    Held,
    Hook,
    Pointer,
    LeftClick,
    RightClick,
    Wheel,
}

impl By {
    /// The mouse button a step was made with (a click's): the one the menu keeps till it is let go if
    /// the step closes it (`input`).
    fn button(self) -> Option<MouseButton> {
        match self {
            By::LeftClick => Some(MouseButton::Left),
            By::RightClick => Some(MouseButton::Right),
            _ => None,
        }
    }

    /// How BF_PAUSE_LOG says a press of it, after the button's name (nothing for the keys': their line
    /// is #40's).
    fn said(self) -> &'static str {
        match self {
            By::Keys | By::Hook | By::Pointer => "",
            By::Held => " (held)",
            By::LeftClick => " (a left click)",
            By::RightClick => " (a right click)",
            By::Wheel => " (the wheel)",
        }
    }
}

/// One thing a frame asks of the menu: a row selected (`Menu::select`) or a press (`Menu::press`),
/// and what made it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Do {
    Select(Row, By),
    Press(Button, By),
}

/// The frame's steps, in the order `input` gives them to the menu, the first that acts ending the
/// frame's, as the keys' did (#40): the hook's `row:`, the keys' Up and Down, the wheel's step as Up or
/// Down (wrapping, as the keys), the row a moved cursor is over, the row a left click is on, then A (a
/// key, else a left click on a row or on the A Accept legend) and B (a key, else a right click or a
/// left click on the B Back legend). So the mouse's row wins over a key's move made in the same frame,
/// and A acts on the row clicked. `areas` are the menu's, or a box's while one is up: no rows, so only
/// A and B reach a box (which takes nothing else, `Menu::press`).
pub(crate) fn steps(p: &Pressed, hook_row: Option<Row>, mouse: &MouseFrame, areas: &Areas) -> Vec<Do> {
    let mut out = vec![];
    if let Some(row) = hook_row {
        out.push(Do::Select(row, By::Hook));
    }
    for (on, button) in [(p.up, Button::Up), (p.down, Button::Down)] {
        if on {
            out.push(Do::Press(button, By::Keys));
        }
    }
    match mouse.wheel.signum() {
        1 => out.push(Do::Press(Button::Up, By::Wheel)),
        -1 => out.push(Do::Press(Button::Down, By::Wheel)),
        _ => {}
    }
    let on = mouse.at.and_then(|at| areas.spot(at));
    let pointed = match on {
        Some(Spot::Row(row)) if mouse.moved => Some(row),
        _ => None,
    };
    if let Some(row) = pointed {
        out.push(Do::Select(row, By::Pointer));
    }
    let clicked = on.filter(|_| mouse.left);
    if let Some(Spot::Row(row)) = clicked.filter(|_| pointed.is_none()) {
        out.push(Do::Select(row, By::LeftClick));
    }
    if p.a {
        out.push(Do::Press(Button::A, By::Keys));
    } else if matches!(clicked, Some(Spot::Row(_) | Spot::Accept)) {
        out.push(Do::Press(Button::A, By::LeftClick));
    }
    if p.b {
        out.push(Do::Press(Button::B, By::Keys));
    } else if mouse.right {
        out.push(Do::Press(Button::B, By::RightClick));
    } else if clicked == Some(Spot::Back) {
        out.push(Do::Press(Button::B, By::LeftClick));
    }
    out
}

/// The frame's steps with a held Up's or Down's (#950): `steps`', or in a frame that asks nothing else the row
/// a direction held on steps to, on the menu's repeat timer (`menu::HeldRows`; `dt`, the frame's time). In any
/// other frame the repeat is dropped, the timer keeping its time, as on the front end's screens. In a box
/// (`asking`) the timer stands: the game's menu under one isn't active, and its input returns before it counts
/// the timer (0x100531-0x100539).
fn steps_held(held: &mut menu::HeldRows, p: &Pressed, hook_row: Option<Row>, mouse: &MouseFrame, areas: &Areas, asking: bool, dt: f32) -> Vec<Do> {
    let mut out = steps(p, hook_row, mouse, areas);
    if asking {
        return out;
    }
    let step = held.step(menu::UpDown { up: p.up, down: p.down }, dt);
    if out.is_empty() {
        for (on, button) in [(step.up, Button::Up), (step.down, Button::Down)] {
            if on {
                out.push(Do::Press(button, By::Held));
            }
        }
    }
    out
}

/// The cursor on the 640 x 480 screen: the hook's once BF_TEST_PAUSE has put it somewhere (`hook`),
/// else the window's (logical pixels), read for where the menu's root lays the screen out (the settings
/// screen's over the game, `menu::Fit::Game`: 4:3 at the window's height, centred across, play_endmenu.rs
/// `root`). None under BF_BACKGROUND without the hook's (`background`: its window never has the mouse,
/// and a real cursor that passes over it is the player's, not the test's), nor with the cursor off the
/// window.
fn cursor_at(hook: Option<Vec2>, window: Option<&Window>, background: bool) -> Option<Vec2> {
    // (`Fit::Game` doesn't read the UI scale: the root is laid out by the window's height alone)
    hook.or_else(|| window.filter(|_| !background).and_then(|w| w.cursor_position().map(|c| menu::on_screen(c, w.size(), menu::Fit::Game, 1.0))))
}

/// The wheel's turn this frame in whole notches (up +): a mouse wheel's notch comes as a line, and a
/// fine wheel's fractions of one and a touchpad's pixels (`itembox::WHEEL_PIXELS` a notch) are added up
/// in `part` until they make one, as the item box counts them (play_itembox.rs `item_input`).
fn notches(scroll: &AccumulatedMouseScroll, part: &mut f32) -> i32 {
    *part += match scroll.unit {
        MouseScrollUnit::Line => scroll.delta.y,
        MouseScrollUnit::Pixel => scroll.delta.y / itembox::WHEEL_PIXELS,
    };
    let whole = part.trunc();
    *part -= whole;
    whole as i32
}

// ---------------------------------------------------------------------------------------------
// The player's choice, the mouse look it turns, and the buttons the hook presses.
// ---------------------------------------------------------------------------------------------

/// The AIMING choice (the player's profile's `aim-invert-enabled`, FUN_000f7960, applied to the
/// control set by FUN_001e7a40) as the look reads it: the profile in force's `Settings::profile.aim_invert`
/// (#744, play_profiles.rs; a settings key from #506 to #744), set on the settings screen's GAMEPLAY tab
/// (play_settings_menu.rs `AIMING`; this menu's own row went with #760) and on PROFILE OPTIONS; the readers
/// make this from it.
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

/// One press of the hook (BF_TEST_PAUSE): its button, when, and how long a key or a mouse button
/// stays down (0: let go the next frame).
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
    /// a key (A: Enter; B: Backspace; the arrows, whose left and right are the settings screen's;
    /// the settings screen's X: R, its tabs: Q and E) as a keyboard event
    Key(KeyCode),
    /// a key as `Key`, held with the OS's key repeat (#835: `repeat:<name>`, `REPEAT_DELAY`, `REPEAT_EVERY`)
    Repeat(KeyCode),
    /// the mouse moved down by this many pixels
    Look(f32),
    /// that row selected (`Menu::select`, #514): the way to a row whose place changes with RESTART
    /// CHAPTER (SETTINGS, QUIT) without counting the presses down to it
    Row(Row),
    /// the hook's cursor moved to that point of the 640 x 480 screen (#760, `PauseMenu::cursor`)
    Mouse(Vec2),
    /// a mouse button pressed, the hook's cursor moved to the point first when one is given (#760)
    Click(MouseButton, Option<Vec2>),
    /// the wheel turned by that many notches (lines), up more than 0 (#760)
    Wheel(f32),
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
            "repeat" => What::Repeat(key_named(arg?)?),
            // (the mouse, #760: a point given that isn't one skips the entry, as a bad time does)
            "mouse" => What::Mouse(point(arg?)?),
            "click" => What::Click(MouseButton::Left, arg.map(|a| point(a).ok_or(())).transpose().ok()?),
            "rclick" => What::Click(MouseButton::Right, arg.map(|a| point(a).ok_or(())).transpose().ok()?),
            "wheel" => What::Wheel(arg?.trim().parse().ok()?),
            _ => return None,
        };
        Some(Press { at, what, held })
    }).collect();
    out.sort_by(|a, b| a.at.total_cmp(&b.at));
    out
}

/// A point of the hook's, `<x>,<y>` on the 640 x 480 screen (the menu's units: `hud::at`'s, the
/// panel at (184, 138)).
fn point(text: &str) -> Option<Vec2> {
    let (x, y) = text.split_once(',')?;
    Some(Vec2::new(x.trim().parse().ok()?, y.trim().parse().ok()?))
}

/// The hook is for the first map of a run: a restart (its accepted box) would play it all again
/// and ask for another, for ever. BF_TEST_AGAIN says for how many maps it may (play_memory.rs, #1058).
static HOOK_SPENT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

// ---------------------------------------------------------------------------------------------
// The menu in the world.
// ---------------------------------------------------------------------------------------------

/// A row's text node (see `build`) and the colours it is drawn in: the style's `color-normal` and
/// the `color-selected` its pulse starts from (`pulses`: unless the style says
/// `enable-selection-pulse="false"`, then it stays at `color-selected`: FUN_000ef3a0).
struct RowNodes {
    row: Row,
    label: Entity,
    normal: [u8; 4],
    selected: [u8; 4],
    pulses: bool,
}

/// The menu while it is up: its state, its nodes, its box, and where the mouse finds its rows and
/// legends.
struct Open {
    menu: Menu,
    /// the menu's root (hidden while a box is up)
    root: Entity,
    /// one for each of `menu.rows` the data has an item for
    nodes: Vec<RowNodes>,
    /// the box's root while one is up
    boxed: Option<Entity>,
    /// the frame it opens in doesn't step its clocks: the menu's update runs before the world's,
    /// which opens it (FUN_000d9a20), so its first frame is drawn at the peak
    fresh: bool,
    /// Up or Down held on: its repeat timer (#950)
    held: menu::HeldRows,
    /// the menu's rows and legends on the screen (`build`) and a box's legends (the message box's,
    /// at the same place whatever it asks: `open`), for the mouse (#760)
    areas: Areas,
    box_areas: Areas,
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
    /// seconds of the run since the LOADING cover went (real time; the capture's steps), and this frame's
    /// share of them (`real_dt`), which the rows' repeat timer counts (#950)
    clock: f32,
    dt: f32,
    /// the hook's presses still to come, and the keys and the mouse buttons it holds down, each with
    /// the clock it is let go at (a press's own time for a tap: the next frame)
    presses: Vec<Press>,
    keys_down: Vec<(KeyCode, f32)>,
    buttons_down: Vec<(MouseButton, f32)>,
    /// the keys `repeat:` holds (#835) with their OS key repeats still to come (`repeats_due`)
    repeats: Vec<Repeating>,
    /// the hook's cursor (#760: `mouse:`, `click:<x>,<y>`), the point of the 640 x 480 screen it was
    /// last put at, which the menu reads in the window's place (`cursor_at`), and whether it moved
    /// this frame (`input` takes it, as a real cursor's `CursorMoved`)
    cursor: Option<Vec2>,
    cursor_moved: bool,
    /// the wheel's turn short of a whole notch (`notches`) and the notches still to step, one a frame
    /// (#760, `input`)
    wheel_part: f32,
    wheel_queue: i32,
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
    /// a squad deathmatch's round banner closes every open menu as it opens (#800, `shut`): `input`
    /// takes it at its next run
    shut: bool,
}

/// A BF_PAUSE_PROBE voice: its number.
#[derive(Component)]
struct Probe(usize);

/// A voice of the menu's own (its move and select sounds, `play`; the front end's menu sounds,
/// play_menu.rs `play`, which the settings screen over the paused game plays: #514): it plays through
/// the pause, which holds every other voice (`hold`, `quiet`).
#[derive(Component)]
pub(crate) struct MenuVoice;

impl PauseMenu {
    /// Whether the menu is up (in any state: a box too).
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// The menu closed from outside, with whatever is over it (a box, the settings screen), as a
    /// squad deathmatch's round banner closes every open menu as it opens (FUN_00088840 and
    /// FUN_00088770 through the menu manager's +0x1c, 0x88899; #800, play_match.rs): `input` closes it
    /// at its next run, in the next frame's `PreUpdate`, and the game's clock is given back the frame
    /// after, as at any close. Nothing when it isn't up.
    pub(crate) fn shut(&mut self) {
        self.shut = true;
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

    /// The hook's cursor put at `at` (the 640 x 480 screen's units: `mouse:`, `click:<x>,<y>`), a move
    /// as a real cursor's `CursorMoved` is (#760).
    fn point(&mut self, at: Vec2) {
        self.cursor = Some(at);
        self.cursor_moved = true;
    }

    /// The wheel's turn dropped (#760): none is kept for a frame the menu takes no move in (closed, its
    /// picture cut to black, under the settings screen or a box), so a turn made there doesn't move
    /// the rows later.
    fn drop_wheel(&mut self) {
        self.wheel_part = 0.0;
        self.wheel_queue = 0;
    }
}

/// What the player pressed this frame, the keyboard's, the pad's and the hook's (the directions this
/// menu takes: up and down; left and right were AIMING's alone, which has no row since #760).
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(crate) struct Pressed {
    pub up: bool,
    pub down: bool,
    /// A: Enter, Space, the pad's A or START (the game's second START, 0x100f06)
    pub a: bool,
    /// B: Escape, Backspace, the pad's B or BACK
    pub b: bool,
    /// START to open it from play: Escape or the pad's START
    pub start: bool,
}

/// The directions' keys: the arrows up and down, W and S (`pressed`, `held`).
const UP_KEYS: [KeyCode; 2] = [KeyCode::ArrowUp, KeyCode::KeyW];
const DOWN_KEYS: [KeyCode; 2] = [KeyCode::ArrowDown, KeyCode::KeyS];

/// The frame's presses (`Pressed`) from the keys and the pads (`start` and `back` are the hook's
/// pad presses): Reloaded's keys are the end screen's (play_endmenu.rs) with W and S and the arrows
/// up and down for the directions, the d-pad for the pad's.
pub(crate) fn pressed(keys: &ButtonInput<KeyCode>, pads: &[&Gamepad], start: bool, back: bool) -> Pressed {
    let key = |ks: &[KeyCode]| keys.any_just_pressed(ks.iter().copied());
    let pad = |bs: &[GamepadButton]| pads.iter().any(|g| bs.iter().any(|b| g.just_pressed(*b)));
    Pressed {
        up: key(&UP_KEYS) || pad(&[GamepadButton::DPadUp]),
        down: key(&DOWN_KEYS) || pad(&[GamepadButton::DPadDown]),
        a: key(&[KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space]) || pad(&[GamepadButton::South, GamepadButton::Start]) || start,
        b: key(&[KeyCode::Escape, KeyCode::Backspace]) || pad(&[GamepadButton::East, GamepadButton::Select]) || back,
        start: key(&[KeyCode::Escape]) || pad(&[GamepadButton::Start]),
    }
}

/// Up and Down held down this frame, on the keys `pressed` reads and the d-pads (#950: a held one steps the
/// rows on, `menu::HeldRows`). Taking the presses off the game (`clear_presses`) leaves a key down.
fn held(keys: &ButtonInput<KeyCode>, pads: &[&Gamepad]) -> menu::UpDown {
    let pad = |b: GamepadButton| pads.iter().any(|g| g.pressed(b));
    menu::UpDown { up: keys.any_pressed(UP_KEYS) || pad(GamepadButton::DPadUp), down: keys.any_pressed(DOWN_KEYS) || pad(GamepadButton::DPadDown) }
}

/// The plugin: the open menu's input, its pulses, the game's pause and sound pause, the hook.
pub fn plugin(app: &mut App) {
    app.init_resource::<PauseMenu>()
        .init_resource::<TestLook>()
        .add_systems(OnEnter(AppState::Playing), begin)
        .add_systems(OnExit(AppState::Playing), end)
        // (a voice that starts under the pause is held as it appears, `quiet`)
        .add_observer(quiet)
        // (the hook's keys go in as keyboard events, and since #760 its mouse buttons and wheel as the
        // mouse's events, before bevy_input reads them: after `EventUpdates`, so after BF_BACKGROUND's
        // `drop_mouse` too, which runs before it and would clear them)
        .add_systems(First, inject.after(EventUpdates).run_if(in_state(AppState::Playing)))
        // (the pause is taken and given back at a frame's start, before any system reads the
        // clock; the input is read once every other menu has taken what it wants of the frame:
        // the squad menu, the tutorial's panels, the hint lines' buttons and the objectives menu
        // are all ordered before the objectives' `ObjectivesControls`)
        .add_systems(PreUpdate, hold.before(InputSystem).run_if(in_state(AppState::Playing)))
        .add_systems(PreUpdate, input.after(InputSystem).after(ObjectivesControls).run_if(in_state(AppState::Playing)))
        .add_systems(Update, (animate, probe, leave).run_if(in_state(AppState::Playing)));
}

/// A map starts: no menu, the clock at 0, the hook read (once per run, or in each of BF_TEST_AGAIN's maps).
fn begin(mut menu: ResMut<PauseMenu>, mut look: ResMut<TestLook>) {
    let spent = HOOK_SPENT.load(std::sync::atomic::Ordering::Relaxed) && !memory::plays_again();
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
/// entities), the hook spent, and every key and mouse button the hook still holds down let go
/// (`let_go`: `inject`, which lets them go at their time, runs in play only, so a key held through an
/// accepted RESTART or QUIT would stay down for good; #514's review). A button is let go in its
/// `ButtonInput` itself: its release as an event would come in the next frame, which BF_BACKGROUND
/// drops before bevy_input reads it (play_background.rs `drop_mouse`; #760). The settings screen over
/// the game goes too, and the HUD's hide with it (`menu::PauseSettings::reset`: a call from here, not
/// a system of its own in `OnExit(Playing)`, which would re-sort that schedule; #514's review). A
/// match left under the menu (its RESTART) says in the log that its clock goes on (`Match::go_on`,
/// #881: from here for the same reason).
fn end(mut menu: ResMut<PauseMenu>, mut writer: EventWriter<KeyboardInput>, windows: Query<Entity, With<PrimaryWindow>>,
       mut screen: ResMut<menu::PauseSettings>, mut hidden: ResMut<hud::HudHidden>, mut clicks: ResMut<ButtonInput<MouseButton>>,
       state: Option<ResMut<super::match_rules::Match>>) {
    set_paused(PAUSE, false);
    if let Some(mut state) = state {
        state.go_on(", the match left");
    }
    screen.reset(&mut hidden);
    menu.open = None;
    menu.hold = None;
    menu.holding = false;
    menu.voices.clear();
    menu.repeats.clear();
    let held = let_go(&mut menu.keys_down, None);
    let buttons = let_go(&mut menu.buttons_down, None);
    if menu.log && !(held.is_empty() && buttons.is_empty()) {
        println!("t {:.2}: pause menu: the map ends: the hook lets go of {held:?} {buttons:?}", menu.clock);
    }
    if let Ok(window) = windows.single() {
        for code in held {
            writer.write(key_event(code, ButtonState::Released, window));
        }
    }
    for button in buttons {
        clicks.release(button);
    }
    HOOK_SPENT.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// The hook's keys or mouse buttons to let go (`down`, each with the clock it is let go at, taken out
/// of it): those whose time held is over at `now`, or every one when the map ends (`now` None: `end`).
fn let_go<T>(down: &mut Vec<(T, f32)>, now: Option<f32>) -> Vec<T> {
    let (gone, kept): (Vec<(T, f32)>, Vec<(T, f32)>) = down.drain(..).partition(|(_, until)| now.is_none_or(|t| *until <= t));
    *down = kept;
    gone.into_iter().map(|(what, _)| what).collect()
}

/// A key's event as the keyboard sends it (the hook's: no text, no repeat), for the window `window`.
fn key_event(code: KeyCode, state: ButtonState, window: Entity) -> KeyboardInput {
    KeyboardInput { key_code: code, logical_key: logical(code), state, text: None, repeat: false, window }
}

/// How long a key `repeat:` holds is down before the OS's first key repeat (s): Windows' default keyboard delay (the
/// Keyboard control panel's "Repeat delay", setting 1 of 0-3, 250 ms a step from 250; `SPI_GETKEYBOARDDELAY`). A
/// hook's value (#835): the player's own setting may differ, and the repeat's effect doesn't depend on it.
const REPEAT_DELAY: f32 = 0.5;
/// How often the OS repeats a held key after `REPEAT_DELAY` (s): Windows' default rate, about 30 a second (the
/// "Repeat rate" at its fastest, 31 of 0-31; `SPI_GETKEYBOARDSPEED`). A hook's value (#835), as `REPEAT_DELAY`.
const REPEAT_EVERY: f32 = 1.0 / 30.0;

/// A key `repeat:` holds (#835, `PauseMenu::repeats`): the run's clock of its next OS key repeat and of its
/// release, and whether it has repeated yet (BF_PAUSE_LOG logs the first). Its press and its release are the
/// hook's `keys_down`'s, as `key:`'s are.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Repeating {
    key: KeyCode,
    next: f32,
    until: f32,
    began: bool,
}

impl Repeating {
    /// `key` pressed at `at` and let go at `until`: its first repeat `REPEAT_DELAY` after the press.
    fn new(key: KeyCode, at: f32, until: f32) -> Repeating {
        Repeating { key, next: at + REPEAT_DELAY, until, began: false }
    }
}

/// The OS's key repeats due by the run's clock `now` from the keys `repeat:` holds (#835): a key for each
/// repeat, in their order, with whether it is its hold's first, while it is still down (a repeat at or after
/// its release time is none); a key that will repeat no more is taken off.
fn repeats_due(repeats: &mut Vec<Repeating>, now: f32) -> Vec<(KeyCode, bool)> {
    let mut due = vec![];
    for r in repeats.iter_mut() {
        while r.next <= now && r.next < r.until {
            due.push((r.key, !r.began));
            (r.began, r.next) = (true, r.next + REPEAT_EVERY);
        }
    }
    repeats.retain(|r| r.next < r.until);
    due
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
/// a tap's the frame after its press; a `repeat:` key's OS key repeats due before that, #835), as the
/// mouse's (its buttons and its wheel, #760: written after
/// BF_BACKGROUND has dropped the real mouse's, so bevy_input reads them as a real click), as the hook's
/// cursor or as the pad's presses `input` reads.
fn inject(time: Res<Time<Real>>, mut menu: ResMut<PauseMenu>, mut look: ResMut<TestLook>, mut writer: EventWriter<KeyboardInput>,
          mut buttons: EventWriter<MouseButtonInput>, mut wheel: EventWriter<MouseWheel>, windows: Query<Entity, With<PrimaryWindow>>) {
    menu.dt = real_dt(&time);
    menu.clock += menu.dt;
    (menu.start, menu.back) = (false, false);
    let Ok(window) = windows.single() else { return };
    let event = |code: KeyCode, state: ButtonState| key_event(code, state, window);
    let now = menu.clock;
    // (#835: the repeats come before a release due in the same frame, being earlier: the other way round bevy would
    // press the key again after letting it go)
    let log = menu.log;
    for (code, first) in repeats_due(&mut menu.repeats, now) {
        if log && first {
            println!("t {now:.2}: pause menu hook: {code:?} held on: the OS's key repeat from here");
        }
        writer.write(KeyboardInput { repeat: true, ..event(code, ButtonState::Pressed) });
    }
    for code in let_go(&mut menu.keys_down, Some(now)) {
        writer.write(event(code, ButtonState::Released));
    }
    for button in let_go(&mut menu.buttons_down, Some(now)) {
        buttons.write(MouseButtonInput { button, state: ButtonState::Released, window });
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
            // (#835: a press as `Key`'s, and its repeats from `REPEAT_DELAY` on while it is held)
            What::Repeat(code) => {
                writer.write(event(code, ButtonState::Pressed));
                menu.keys_down.push((code, until));
                menu.repeats.push(Repeating::new(code, press.at, until));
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
            What::Mouse(at) => menu.point(at),
            What::Click(button, at) => {
                if let Some(at) = at {
                    menu.point(at);
                }
                buttons.write(MouseButtonInput { button, state: ButtonState::Pressed, window });
                menu.buttons_down.push((button, until));
            }
            What::Wheel(notches) => {
                wheel.write(MouseWheel { unit: MouseScrollUnit::Line, x: 0.0, y: notches, window });
            }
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

/// The mouse as the game has none (Reloaded's own): released as the menu opens, so it can point at
/// the rows (#760), captured again as it closes (never under BF_BACKGROUND, which has no mouse).
/// Returns what it did, for the log.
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
/// rows, the legends. Each row is at its place (`places`: its k-th, so the rows after a hidden RESTART
/// CHAPTER move up into its place, FUN_000f7420, and Reloaded's SETTINGS, #514, in QUIT's style before
/// QUIT, has the place the data's AIMING had, #760). Returns the root, the rows' nodes in `menu.rows`'
/// order, and where the mouse finds the rows and the legends (`Areas`, #760): each row in its
/// button's box (272 x 20) at the row's place.
fn build(commands: &mut Commands, game: &mut Game, images: &mut Assets<Image>, data: &GameMenu, menu: &Menu) -> (Entity, Vec<RowNodes>, Areas) {
    let (root, screen) = root(commands, "pause menu", MENU_Z);
    let y_of = |name: u32| data.items.iter().find(|i| i.name == name).map_or(0.0, |i| i.at.y);
    let ys = places(&menu.rows, y_of(I_RESUME), y_of(I_RESTART) - y_of(I_RESUME));
    // (how far a row of the data moves to its place: by its place in the menu's rows)
    let dy = |row: Row, name: u32| menu.rows.iter().position(|r| *r == row).map_or(0.0, |k| ys[k] - y_of(name));
    pictures(commands, screen, game, images, data);
    let icons = game.texture_rgba(ICON12_ATLAS).map(|(w, hgt, px)| images.add(Image::new(
        bevy::render::render_resource::Extent3d { width: w, height: hgt, depth_or_array_layers: 1 }, bevy::render::render_resource::TextureDimension::D2, px,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::default())));
    let mut nodes: Vec<(Row, RowNodes, Area)> = vec![];
    for item in &data.items {
        let style: MenuStyle = game.menus.styles.get(&item.style).cloned().unwrap_or_default();
        let (normal, selected) = (style.color.unwrap_or([255; 4]), style.selected.unwrap_or([255; 4]));
        match (&item.kind, item.name) {
            // (the data's AIMING, its label and its spinner, is none of these: no row since #760)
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
                    let down = dy(row, name);
                    let Some(&label) = text_item(commands, screen, BOX_AT, item, &style, &text, Some(vec![colour]), down).last() else { continue };
                    let area = (BOX_AT + item.at + Vec2::new(0.0, down), item.size);
                    nodes.push((row, RowNodes { row, label, normal, selected, pulses: !style.no_pulse }, area));
                }
            }
            (ItemKind::Text(id), _) if item.name == I_TITLE => {
                // (the title shows in its style's color-normal: #28 take04, not the end screen's
                // disabled colours, which that controller sets)
                let text = string(game, *id);
                text_item(commands, screen, BOX_AT, item, &style, &text, Some(vec![rgba(normal)]), 0.0);
            }
            (ItemKind::Legend { button, label }, _) => {
                let word = string(game, *label);
                legend(commands, screen, &icons, game, BOX_AT, item, &style, *button, &word);
            }
            _ => {}
        }
    }
    // (in the menu's order: they came in the data's)
    let (mut ordered, mut rows) = (vec![], vec![]);
    for r in &menu.rows {
        if let Some(i) = nodes.iter().position(|(n, _, _)| n == r) {
            let (row, node, area) = nodes.remove(i);
            ordered.push(node);
            rows.push((row, area));
        }
    }
    (root, ordered, Areas { rows, ..legend_areas(data) })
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
    settings: Res<'w, Settings>,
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
    let state = Menu::new(chapter);
    let (root, nodes, areas) = build(&mut env.commands, &mut env.game.0, &mut env.images, &data, &state);
    // (a box's legends, for the mouse: the message box's, play_endmenu.rs `confirm_box`, whatever it asks)
    let box_areas = env.game.0.menus.menus.get(&BOX_MENU).map(legend_areas).unwrap_or_default();
    if menu.log {
        println!("t {:.2}: pause menu: opened on {:?} ({} rows: {:?})", menu.clock, state.row(), state.rows.len(), state.rows);
    }
    menu.open = Some(Open { menu: state, root, nodes, boxed: None, fresh: true, held: default(), areas, box_areas });
    menu.hold = Some(true);
    let done = mouse(&mut env.windows, false);
    if menu.log {
        println!("t {:.2}: pause menu: the mouse {done}", menu.clock);
    }
}

/// The menu closes (the menu system's close: its nodes go, the pause is given back at the next
/// frame's start, the mouse captured).
fn close(menu: &mut PauseMenu, env: &mut Env) {
    let Some(open) = menu.open.take() else { return };
    env.commands.entity(open.root).despawn();
    if let Some(boxed) = open.boxed {
        env.commands.entity(boxed).despawn();
    }
    menu.hold = Some(false);
    let done = mouse(&mut env.windows, true);
    if menu.log {
        println!("t {:.2}: pause menu: closed, the mouse {done}", menu.clock);
    }
}

/// A box was accepted (the default controller's 0xf8fe0, by its key): the menus close and what it
/// asked is done: the campaign's mission or chapter again (FUN_00084da0, FUN_00084e80: `go`), a
/// match's map again, a match's results screen (QUIT: FUN_00085090, FUN_00084f50 ends it), the front
/// end. A state change ends the map, and with it this menu.
fn accept(menu: &mut PauseMenu, env: &mut Env, ask: Ask) {
    if !menu.is_open() {
        return;
    }
    let campaign = env.mission.active;
    if menu.log {
        println!("t {:.2}: pause menu: {ask:?} accepted ({})", menu.clock, if campaign { "campaign" } else { "a match" });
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
        Ask::Quit if !campaign && results::in_match(&env.game.0, &env.current.0, &env.mode, &env.rules) => {
            // (#217: the match ends and its results screen comes, after the end's fade: the menu closed)
            close(menu, env);
            results::request(&mut env.commands, true);
        }
        Ask::Quit => {
            // (take08: the picture cuts to black, `QUIT_BLACK` s before the main menu opens)
            env.commands.spawn((Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
                                BackgroundColor(Color::BLACK), GlobalZIndex(BLACK_Z), Name::new("quit cut")));
            menu.leaving = Some((QUIT_BLACK, Go::Quit));
        }
    }
}

/// The menu's input (see the module notes): closed, START opens it where it may; open, the frame's
/// presses and the mouse's are its own (taken from the game's) and go to the menu one at a time in
/// `steps`' order: the hook's row, the directions and the wheel, the row the mouse points at or
/// clicks, then A, then B; the first that opens a box, closes it, goes back, accepts or opens the
/// settings screen ends the frame's; with none of them a direction held on steps a row (`steps_held`,
/// #950). A click that closes the menu or accepts a box is the menu's until
/// it is let go (`ButtonInput::reset`, #760). While the settings screen is up the presses are its own
/// (it reads them first, `menu::PauseSettings::input`), and its Back brings the menu back (#514); the
/// HUD is hidden under it (`hud::HudHidden::settings`). The screen's input is a call from here, not a
/// system of its own before this one: that system, and the set that ordered it, re-sorted `PreUpdate`
/// (#514's review). What it reads shares the settings, the mouse buttons and the window with `Env`, so
/// the two are a `ParamSet`, the screen's first: its commands are applied before the menu's, as they
/// were. The cursor's moves and the wheel are read every frame of play, the menu up or not, so a move
/// made before it opens isn't taken for one in it.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn input(mut menu: ResMut<PauseMenu>, mut set: ParamSet<(menu::ScreenInput, (Env, ResMut<ButtonInput<MouseButton>>))>,
         mut keys: ResMut<ButtonInput<KeyCode>>, mut pads: Query<&mut Gamepad>, test: Option<Res<testmap::TestMap>>,
         editing: Option<Res<State<editor::EditorMode>>>, mut screen: ResMut<menu::PauseSettings>, mut hidden: ResMut<hud::HudHidden>,
         mut cursor: EventReader<CursorMoved>, scroll: Res<AccumulatedMouseScroll>) {
    // (the settings screen over the game reads the frame first, every frame of play; the presses it
    // takes are taken off the game below with the menu's)
    screen.input(&mut set.p0(), &menu, &keys, &pads.as_readonly(), &mut hidden);
    let (mut env, mut clicks) = set.p1();
    // (#800: closed from outside, a squad deathmatch's round banner: the settings screen over it and a box with it, no
    // sound; not once the picture has cut to black for the front end)
    if std::mem::take(&mut menu.shut) && menu.is_open() && menu.leaving.is_none() {
        if screen.is_open() {
            screen.shut(&mut env.commands, &mut hidden);
        }
        menu.drop_wheel();
        close(&mut menu, &mut env);
        return;
    }
    let (p, down) = {
        let list: Vec<&Gamepad> = pads.iter().collect();
        (pressed(&keys, &list, menu.start, menu.back), held(&keys, &list))
    };
    // (the hook's `row:<name>` of this frame is taken now: it acts in this frame, where the menu takes
    // presses, or not at all, as a press of a key would; #514's review)
    let hook_row = menu.hook_row.take();
    // (the mouse's frame, before the presses are taken off the game: #760. The hook's move is taken
    // every frame, a real cursor's moves with it or not, so it never waits for a later frame)
    let hook_moved = std::mem::take(&mut menu.cursor_moved);
    let moved = cursor.read().count() > 0 || hook_moved;
    let (left, right) = (clicks.just_pressed(MouseButton::Left), clicks.just_pressed(MouseButton::Right));
    let turned = notches(&scroll, &mut menu.wheel_part);
    if !menu.is_open() {
        menu.drop_wheel();
        unused_row(&menu, hook_row, "the menu isn't up");
        // (the press isn't taken: it is the tutorial's START gate's and the mouse's release's too)
        if p.start && may_open(paused(), script::in_cutscene(), editing.is_some_and(|m| *m.get() == editor::EditorMode::Edit), test.is_some()) {
            open(&mut menu, &mut env);
        }
        return;
    }
    clear_presses(&mut keys, &mut clicks, &mut pads);
    // (a direction counts as held once the open menu has seen it pressed, whatever is over it: #950)
    if let Some(open) = menu.open.as_mut() {
        open.held.arm(menu::UpDown { up: p.up, down: p.down }, down);
    }
    // (the picture has cut to black for the front end: nothing more is asked of the menu)
    if menu.leaving.is_some() {
        menu.drop_wheel();
        unused_row(&menu, hook_row, "the picture has cut to black");
        return;
    }
    // (the settings screen in the menu's place: the frame's presses were its own; its Back this frame
    // brings the menu back, the press that did it taken with the rest)
    if screen.is_open() {
        menu.drop_wheel();
        unused_row(&menu, hook_row, "the settings screen is up");
        return;
    }
    if screen.take_left() {
        menu.drop_wheel();
        unused_row(&menu, hook_row, "the settings screen's Back is the frame's press");
        settings_closed(&mut menu, &mut env);
        return;
    }
    let Some(open) = menu.open.as_ref() else { return };
    // (in a box only its legends count: it has no rows to point at; the wheel's turn is dropped there)
    let asking = open.menu.asking.is_some();
    let areas = if asking { open.box_areas.clone() } else { open.areas.clone() };
    if asking {
        menu.drop_wheel();
    } else {
        menu.wheel_queue += turned;
    }
    // (the wheel: a notch a frame, as the item box steps them, play_itembox.rs `wheel_queue`)
    let wheel = menu.wheel_queue.signum();
    menu.wheel_queue -= wheel;
    let at = cursor_at(menu.cursor, env.windows.single().ok(), background::on());
    let mouse = MouseFrame { at, moved, left, right, wheel };
    let dt = menu.dt;
    let Some(open) = menu.open.as_mut() else { return };
    for todo in steps_held(&mut open.held, &p, hook_row, &mouse, &areas, asking, dt) {
        let Some(open) = menu.open.as_mut() else { break };
        let (step, by) = match todo {
            Do::Select(row, by) => (open.menu.select(row), by),
            Do::Press(button, by) => (open.menu.press(button), by),
        };
        if let Some(sfx) = step.sound {
            play(&mut env, sfx);
        }
        if menu.log {
            let now = menu.open.as_ref().map(|o| o.menu.row());
            let sound = step.sound.map_or(String::new(), |s| format!(", sound h_{:08x}", s.id()));
            let what = match todo {
                Do::Select(row, By::Pointer) => format!("the mouse over {row:?}"),
                Do::Select(row, By::LeftClick) => format!("a left click on {row:?}"),
                Do::Select(row, _) => format!("row {row:?}"),
                Do::Press(button, by) => format!("{button:?}{}: {:?}", by.said(), step.act),
            };
            println!("t {:.2}: pause menu: {what}{sound} now {now:?}", menu.clock);
        }
        // (a click that leaves the menu is its own until it is let go: held on, the left button would
        // fire and the right aim in the first frame the game runs again, play.rs `read_input`)
        if let (Act::Close | Act::Accept(_), Some(button)) = (step.act, by.button()) {
            clicks.reset(button);
            if menu.log {
                println!("t {:.2}: pause menu: the {button:?} button is the menu's until it is let go", menu.clock);
            }
        }
        match step.act {
            Act::None => continue,
            Act::Close => close(&mut menu, &mut env),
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
/// of 2026-12-13: play_pause_settings.rs `hide_hud`). The game's clock and its sound stay held: the menu is still
/// open. Aiming is set there (its GAMEPLAY tab's AIMING, #760), and the look reads it at the first look after
/// the close.
fn open_settings(menu: &mut PauseMenu, env: &mut Env, screen: &mut menu::PauseSettings, hidden: &mut hud::HudHidden) {
    let Some(open) = menu.open.as_ref() else { return };
    env.commands.entity(open.root).insert(Visibility::Hidden);
    screen.open(menu.clock, hidden);
    if menu.log {
        println!("t {:.2}: pause menu: SETTINGS: the settings screen is up in the menu's place, the game still paused", menu.clock);
    }
}

/// The settings screen's Back (#514): the menu is shown again as it was left, SETTINGS selected
/// (`Menu::settings_closed`).
fn settings_closed(menu: &mut PauseMenu, env: &mut Env) {
    let Some(open) = menu.open.as_mut() else { return };
    open.menu.settings_closed();
    env.commands.entity(open.root).insert(Visibility::Inherited);
    if menu.log {
        println!("t {:.2}: pause menu: back from the settings screen on {:?}", menu.clock, open.menu.row());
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

/// The menu's frame: the selected row's pulse steps by the frame's time (not in the frame it opens,
/// nor while a box or the settings screen hides it), and the rows are drawn in their colours: the
/// selected one's pulse, the others' `color-normal`.
fn animate(time: Res<Time<Real>>, mut menu: ResMut<PauseMenu>, mut texts: Query<&mut RecordText>) {
    let dt = real_dt(&time);
    let Some(open) = menu.open.as_mut() else { return };
    if !std::mem::take(&mut open.fresh) {
        open.menu.step(dt);
    }
    let m = &open.menu;
    for n in &open.nodes {
        let Some(i) = m.rows.iter().position(|r| *r == n.row) else { continue };
        let want = rgba(row_colour(i == m.selected, n.pulses, &m.pulses[i], n.normal, n.selected));
        if let Ok(mut t) = texts.get_mut(n.label) {
            if t.colours.first() != Some(&want) {
                t.colours = vec![want];
                t.redraw();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::menus::MenuItem;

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

    /// The rows: the game's three (RESUME GAME, RESTART MISSION, QUIT) with RESTART CHAPTER hidden, four
    /// with it, and Reloaded's SETTINGS before QUIT (#514); the data's AIMING is none (#760). It opens on
    /// RESUME GAME, every time, and UP and DOWN wrap both ways one row a press with the move sound
    /// (take01 8.5-24.5 s: four DOWNs round to RESUME GAME with AIMING there, four UPs; four now with
    /// SETTINGS in AIMING's place).
    #[test]
    fn opens_on_resume_and_the_focus_wraps() {
        let mut m = Menu::new(false);
        assert_eq!(m.rows, [Row::Resume, Row::Restart, Row::Settings, Row::Quit]);
        assert_eq!(Menu::new(true).rows, [Row::Resume, Row::Restart, Row::Chapter, Row::Settings, Row::Quit]);
        assert_eq!(m.row(), Row::Resume);
        let down = |m: &mut Menu| {
            let s = m.press(Button::Down);
            assert_eq!(s, Step { sound: Some(Sfx::Move), act: Act::None });
            m.row()
        };
        assert_eq!([down(&mut m), down(&mut m), down(&mut m), down(&mut m)], [Row::Restart, Row::Settings, Row::Quit, Row::Resume]);
        let up = |m: &mut Menu| {
            let s = m.press(Button::Up);
            assert_eq!(s, Step { sound: Some(Sfx::Move), act: Act::None });
            m.row()
        };
        assert_eq!([up(&mut m), up(&mut m), up(&mut m), up(&mut m)], [Row::Quit, Row::Settings, Row::Restart, Row::Resume]);
    }

    /// The rows' places: one pitch apart from RESUME GAME's, each its k-th, so with RESTART CHAPTER hidden
    /// SETTINGS takes its 85 (FUN_000f7420's move up) and QUIT the data's AIMING's 110; shown, SETTINGS has
    /// AIMING's 110 and QUIT its own 135 (#760). Five rows at most, in the data's five places: the panel is
    /// the game's, its legends at 175 under QUIT's box.
    #[test]
    fn the_rows_take_their_places() {
        assert_eq!(places(&Menu::new(false).rows, 35.0, 25.0), [35.0, 60.0, 85.0, 110.0]);
        assert_eq!(places(&Menu::new(true).rows, 35.0, 25.0), [35.0, 60.0, 85.0, 110.0, 135.0]);
        assert!(135.0 + 20.0 <= 175.0, "QUIT's box ends over the legends");
    }

    /// SETTINGS (#514): A opens the settings screen with the select sound, the menu taking no press and its
    /// clocks standing while it is up; its Back (`settings_closed`) brings the menu back on SETTINGS, its
    /// pulse going on from where it stood.
    #[test]
    fn settings_opens_the_screen_and_comes_back_on_its_row() {
        let mut m = Menu::new(false);
        assert_eq!(m.select(Row::Settings), Step { sound: Some(Sfx::Move), act: Act::None });
        assert_eq!((m.row(), m.select(Row::Settings)), (Row::Settings, Step { sound: None, act: Act::None }), "already there: no sound");
        m.step(0.2);
        assert_eq!(m.press(Button::A), Step { sound: Some(Sfx::Select), act: Act::Settings });
        assert!(m.settings);
        let held = m.clone();
        for b in [Button::Up, Button::Down, Button::A, Button::B] {
            assert_eq!(m.press(b), Step { sound: None, act: Act::None }, "{b:?} under the settings screen");
        }
        m.step(1.0);
        assert_eq!(m.select(Row::Quit).act, Act::None);
        assert_eq!(m, held, "nothing runs while it is up");
        m.settings_closed();
        assert_eq!((m.settings, m.row()), (false, Row::Settings));
        m.step(0.1);
        assert!((m.pulses[2].time - 0.3).abs() < 1e-6, "SETTINGS' pulse goes on: {:?}", m.pulses[2]);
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
    /// clocks stand while a box hides the menu, and a fresh menu starts every clock at 0.
    #[test]
    fn each_row_keeps_its_own_clock() {
        let mut m = Menu::new(false);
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
        // a box: the clocks stand, and the row's clock carries on after B
        let mut q = Menu::new(false);
        q.press(Button::Down);
        assert_eq!(q.press(Button::A).act, Act::Ask(Ask::Restart));
        let held = q.clone();
        q.step(1.0);
        assert_eq!(q, held, "a box up: nothing runs");
        q.press(Button::B);
        q.step(0.2);
        assert!((q.pulses[1].time - 0.2).abs() < 1e-6, "and it carries on after B");
        // (a fresh menu: every clock at 0)
        assert!(Menu::new(true).pulses.iter().all(|p| *p == Pulse::START));
    }

    /// RESUME GAME's A closes with the select sound (take01 60.99 s) and B closes silent; the box rows
    /// ask with the select sound and nothing else (take01 25.96, 34.95 s), B in the box goes back with
    /// the row still selected and no sound (30.6, 39.6 s), A accepts, silent; up and down do nothing in
    /// a box.
    #[test]
    fn the_buttons_and_the_boxes() {
        let mut m = Menu::new(true);
        assert_eq!(m.press(Button::A), Step { sound: Some(Sfx::Select), act: Act::Close });
        assert_eq!(m.clone().press(Button::B), Step { sound: None, act: Act::Close });
        // (QUIT two rows on from RESTART CHAPTER: Reloaded's SETTINGS, QUIT)
        for (downs, ask) in [(1, Ask::Restart), (1, Ask::Chapter), (2, Ask::Quit)] {
            for _ in 0..downs {
                m.press(Button::Down);
            }
            let row = m.row();
            assert_eq!(m.press(Button::A), Step { sound: Some(Sfx::Select), act: Act::Ask(ask) });
            for b in [Button::Up, Button::Down] {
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

    /// `animate` draws the rows: the selected one in its pulse (at the peak, `color-selected`, as the menu
    /// opens), the others in `color-normal`, and a move recolours both in the next frame.
    #[test]
    fn animate_draws_the_rows_in_their_colours() {
        use super::super::fonts::{record_text, Across, BODY14};
        let mut app = App::new();
        app.insert_resource(Time::<Real>::default()).insert_resource(PauseMenu::default()).add_systems(Update, animate);
        let text = |s: &str| record_text(s, 0.0, 0.0, &BODY14, vec![Color::WHITE], None, Across::Left);
        let (resume, restart) = (app.world_mut().spawn(text("RESUME GAME")).id(), app.world_mut().spawn(text("RESTART MISSION")).id());
        let root = app.world_mut().spawn_empty().id();
        let (normal, selected) = ([30, 110, 150, 255], [167, 217, 255, 255]);
        let node = |row: Row, label: Entity| RowNodes { row, label, normal, selected, pulses: true };
        // (the rows: only these two have nodes here, the menu's other rows none)
        app.world_mut().resource_mut::<PauseMenu>().open = Some(Open { menu: Menu::new(false), root, nodes: vec![node(Row::Resume, resume), node(Row::Restart, restart)],
                                                                       boxed: None, fresh: true, held: default(), areas: Areas::default(), box_areas: Areas::default() });
        let colours = |app: &App| [resume, restart].map(|e| app.world().get::<RecordText>(e).unwrap().colours.first().copied());
        app.update();
        assert_eq!(colours(&app), [Some(rgba(selected)), Some(rgba(normal))]);
        app.world_mut().resource_mut::<PauseMenu>().open.as_mut().unwrap().menu.press(Button::Down);
        app.update();
        assert_eq!(colours(&app), [Some(rgba(normal)), Some(rgba(selected))], "a move: the next frame has it");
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
    /// (#514; AIMING none since #760), a time held keeps a key or a mouse button down that long, and the
    /// mouse's entries (#760) take a point `<x>,<y>` (a click's is its own choice) and a wheel's notches; `repeat:<name>`
    /// is a key held with the OS's key repeat (#835).
    #[test]
    fn the_hook_parses() {
        let p = parse_presses("esc@2; down@3;look:25@2.5;key:tab@4;start@5;back@6;a@7;b@8;zz@9;key:nope@1;up;x@9;tab_prev@10;tab_next@11;row:settings@12;\
                               row:QUIT@13;row:nowhere@14;right@15:1.5;left@16:oops;row:aiming@17;mouse:320,233@18;click@19;click: 320.5 , 248@20:0.5;\
                               rclick:10,20@21;rclick@22;wheel:-1@23;wheel:0.5@24;mouse:320@25;click:x,y@26;wheel@27;mouse@28;repeat:e@29:2.0;\
                               repeat:nope@30;repeat@31");
        let got: Vec<(f32, What, f32)> = p.into_iter().map(|p| (p.at, p.what, p.held)).collect();
        assert_eq!(got, [(2.0, What::Esc, 0.0), (2.5, What::Look(25.0), 0.0), (3.0, What::Key(KeyCode::ArrowDown), 0.0), (4.0, What::Key(KeyCode::Tab), 0.0),
                         (5.0, What::Start, 0.0), (6.0, What::Back, 0.0), (7.0, What::Key(KeyCode::Enter), 0.0), (8.0, What::Key(KeyCode::Backspace), 0.0),
                         (9.0, What::Key(KeyCode::KeyR), 0.0), (10.0, What::Key(KeyCode::KeyQ), 0.0), (11.0, What::Key(KeyCode::KeyE), 0.0),
                         (12.0, What::Row(Row::Settings), 0.0), (13.0, What::Row(Row::Quit), 0.0), (15.0, What::Key(KeyCode::ArrowRight), 1.5),
                         (18.0, What::Mouse(Vec2::new(320.0, 233.0)), 0.0), (19.0, What::Click(MouseButton::Left, None), 0.0),
                         (20.0, What::Click(MouseButton::Left, Some(Vec2::new(320.5, 248.0))), 0.5), (21.0, What::Click(MouseButton::Right, Some(Vec2::new(10.0, 20.0))), 0.0),
                         (22.0, What::Click(MouseButton::Right, None), 0.0), (23.0, What::Wheel(-1.0), 0.0), (24.0, What::Wheel(0.5), 0.0),
                         (29.0, What::Repeat(KeyCode::KeyE), 2.0)]);
        assert_eq!(key_named("W"), Some(KeyCode::KeyW));
        assert_eq!(key_named("3"), Some(KeyCode::Digit3));
        assert_eq!(key_named("nothing"), None);
        assert_eq!(["resume", "restart", "chapter", "aiming", "settings", "quit"].map(Row::named),
                   [Some(Row::Resume), Some(Row::Restart), Some(Row::Chapter), None, Some(Row::Settings), Some(Row::Quit)]);
    }

    /// The hook's keys and mouse buttons are let go at the end of their time held (a tap the frame after its
    /// press), and every one still down when the map ends (#514's review: a key held through an accepted
    /// RESTART or QUIT was never let go, `inject` running in play only).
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
        let mut buttons = vec![(MouseButton::Left, 2.0), (MouseButton::Right, 4.5)];
        assert_eq!(let_go(&mut buttons, Some(2.0)), [MouseButton::Left], "a click's tap");
        assert_eq!(let_go(&mut buttons, None), [MouseButton::Right], "the map ends");
    }

    /// `repeat:`'s OS key repeat (#835, `repeats_due`): none for `REPEAT_DELAY` after the press, then one every
    /// `REPEAT_EVERY` while the key is down, the first said to be its hold's first, none at or after the release,
    /// and the key taken off once it will repeat no more; a tap shorter than the delay repeats nothing.
    #[test]
    fn the_hooks_repeat_is_the_oss() {
        let e = KeyCode::KeyE;
        let mut r = vec![Repeating::new(e, 1.0, 2.21)];
        assert_eq!(repeats_due(&mut r, 1.49), [], "the OS's delay");
        assert_eq!(repeats_due(&mut r, 1.5), [(e, true)], "the first repeat");
        assert_eq!(repeats_due(&mut r, 1.55), [(e, false)], "1/30 s on");
        assert_eq!(repeats_due(&mut r, 1.55 + 1.0 / 15.0), [(e, false), (e, false)], "two in a 15 fps frame");
        let rest = repeats_due(&mut r, 9.0);
        assert_eq!(4 + rest.len(), 22, "1.5 to 2.2 s, and none at or after the release at 2.21");
        assert!(r.is_empty(), "taken off");
        let mut tap = vec![Repeating::new(KeyCode::Escape, 3.0, 3.3)];
        assert!(repeats_due(&mut tap, 4.0).is_empty() && tap.is_empty(), "a tap");
    }

    /// The presses: the keyboard's (Up / Down / W / S, Enter / Space, Escape / Backspace) and the pad's
    /// (the d-pad up and down, A and START, B and BACK), START or Escape to open; left and right, AIMING's
    /// alone, are nothing since #760.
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
        assert_eq!(pressed(&keys(&[KeyCode::KeyA]), &[], false, false), none);
        assert_eq!(pressed(&keys(&[KeyCode::ArrowRight]), &[], false, false), none);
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
        assert_eq!(pressed(&keys(&[]), &[&pad], false, false), Pressed { up: true, ..none });
        set(&mut pad, &[GamepadButton::North, GamepadButton::West]);
        assert_eq!(pressed(&keys(&[]), &[&pad], false, false), none, "X and Y do nothing");
    }

    /// A row's box (the data's 272 x 20 at the row's place) and the legends' (110 x 20).
    fn areas_of(rows: &[Row]) -> Areas {
        let ys = places(rows, 35.0, 25.0);
        Areas { rows: rows.iter().zip(ys).map(|(&r, y)| (r, (BOX_AT + Vec2::new(0.0, y), Vec2::new(272.0, 20.0)))).collect(),
                accept: Some((BOX_AT + Vec2::new(34.0, 175.0), Vec2::new(110.0, 20.0))), back: Some((BOX_AT + Vec2::new(148.0, 175.0), Vec2::new(110.0, 20.0))) }
    }

    /// What the mouse is on (#760): a row's box, its top and left edges in and its bottom and right ones out,
    /// nothing in the 5 units between two rows nor off the panel, and the legends A Accept and B Back; the
    /// legends' boxes are the data's (`legend_areas`: the items by name, at `BOX_AT`).
    #[test]
    fn the_mouse_finds_the_rows_and_the_legends() {
        let a = areas_of(&Menu::new(false).rows);
        // (RESUME GAME at 173-193 down the screen, 184-456 across; SETTINGS at 223, QUIT at 248)
        for (at, on) in [((184.0, 173.0), Some(Spot::Row(Row::Resume))), ((455.9, 192.9), Some(Spot::Row(Row::Resume))), ((456.0, 180.0), None),
                         ((320.0, 193.0), None), ((320.0, 197.9), None), ((320.0, 198.0), Some(Spot::Row(Row::Restart))), ((320.0, 233.0), Some(Spot::Row(Row::Settings))),
                         ((320.0, 258.0), Some(Spot::Row(Row::Quit))), ((320.0, 283.0), None), ((100.0, 180.0), None), ((250.0, 320.0), Some(Spot::Accept)),
                         ((330.0, 320.0), None), ((400.0, 320.0), Some(Spot::Back)), ((400.0, 333.0), None)] {
            assert_eq!(a.spot(Vec2::from(at)), on, "{at:?}");
        }
        let item = |name: u32, x: f32| MenuItem { kind: ItemKind::Legend { button: 0, label: 0 }, name, style: 0, at: Vec2::new(x, 175.0), size: Vec2::new(110.0, 20.0),
                                                 anims: vec![], entries: vec![] };
        let data = GameMenu { items: vec![item(I_LEGEND_B, 148.0), item(I_LEGEND_A, 34.0)], ..default() };
        assert_eq!(legend_areas(&data), Areas { rows: vec![], accept: a.accept, back: a.back });
        assert_eq!(legend_areas(&GameMenu::default()), Areas::default(), "no data, nothing to click");
    }

    /// The frame's steps (#760): a moved cursor selects the row it is over and a still one doesn't, a left
    /// click on a row selects it and is A there, on a legend A or B, off the panel nothing; the right button is
    /// B anywhere, the wheel Up or Down; the keys' presses come as they did, the hook's row first; in a box
    /// (its legends' areas, no rows) a click on a row's place is nothing.
    #[test]
    fn the_mouse_and_the_keys_make_the_frames_steps() {
        let a = areas_of(&Menu::new(false).rows);
        let none = Pressed::default();
        let at = |x: f32, y: f32| MouseFrame { at: Some(Vec2::new(x, y)), ..default() };
        let over_quit = at(320.0, 258.0);
        assert_eq!(steps(&none, None, &MouseFrame::default(), &a), []);
        assert_eq!(steps(&none, None, &over_quit, &a), [], "a still cursor selects nothing");
        assert_eq!(steps(&none, None, &MouseFrame { moved: true, ..over_quit }, &a), [Do::Select(Row::Quit, By::Pointer)]);
        assert_eq!(steps(&none, None, &MouseFrame { left: true, ..over_quit }, &a), [Do::Select(Row::Quit, By::LeftClick), Do::Press(Button::A, By::LeftClick)]);
        assert_eq!(steps(&none, None, &MouseFrame { left: true, moved: true, ..over_quit }, &a),
                   [Do::Select(Row::Quit, By::Pointer), Do::Press(Button::A, By::LeftClick)], "moved and clicked: one select");
        assert_eq!(steps(&none, None, &MouseFrame { left: true, ..at(250.0, 320.0) }, &a), [Do::Press(Button::A, By::LeftClick)], "the A legend");
        assert_eq!(steps(&none, None, &MouseFrame { left: true, ..at(400.0, 320.0) }, &a), [Do::Press(Button::B, By::LeftClick)], "the B legend");
        assert_eq!(steps(&none, None, &MouseFrame { left: true, moved: true, ..at(100.0, 100.0) }, &a), [], "off the panel");
        assert_eq!(steps(&none, None, &MouseFrame { right: true, ..default() }, &a), [Do::Press(Button::B, By::RightClick)], "the right button: B, wherever");
        assert_eq!(steps(&none, None, &MouseFrame { wheel: 1, ..default() }, &a), [Do::Press(Button::Up, By::Wheel)]);
        assert_eq!(steps(&none, None, &MouseFrame { wheel: -1, ..default() }, &a), [Do::Press(Button::Down, By::Wheel)]);
        // the keys and the hook's row, with the mouse: the row first, the moves, the mouse's row, one A, one B
        let keys = Pressed { down: true, a: true, b: true, ..none };
        assert_eq!(steps(&keys, Some(Row::Restart), &MouseFrame { left: true, right: true, wheel: 1, ..over_quit }, &a),
                   [Do::Select(Row::Restart, By::Hook), Do::Press(Button::Down, By::Keys), Do::Press(Button::Up, By::Wheel), Do::Select(Row::Quit, By::LeftClick),
                    Do::Press(Button::A, By::Keys), Do::Press(Button::B, By::Keys)]);
        // a box: its legends only (the right button is B there too, `Menu::press`'s Back)
        let boxed = Areas { rows: vec![], ..a.clone() };
        assert_eq!(steps(&none, None, &MouseFrame { left: true, moved: true, ..over_quit }, &boxed), []);
        assert_eq!(steps(&none, None, &MouseFrame { left: true, ..at(250.0, 320.0) }, &boxed), [Do::Press(Button::A, By::LeftClick)]);
        // the steps on the menu: a click on QUIT asks, a right click in its box goes back, the wheel wraps
        let mut m = Menu::new(false);
        let run = |m: &mut Menu, list: Vec<Do>| list.into_iter().map(|d| match d { Do::Select(r, _) => m.select(r), Do::Press(b, _) => m.press(b) }).collect::<Vec<Step>>();
        assert_eq!(run(&mut m, steps(&none, None, &MouseFrame { left: true, ..over_quit }, &a)),
                   [Step { sound: Some(Sfx::Move), act: Act::None }, Step { sound: Some(Sfx::Select), act: Act::Ask(Ask::Quit) }]);
        assert_eq!(run(&mut m, steps(&none, None, &MouseFrame { right: true, ..default() }, &boxed)), [Step { sound: None, act: Act::Back }]);
        assert_eq!(run(&mut m, steps(&none, None, &MouseFrame { wheel: -1, ..default() }, &a)), [Step { sound: Some(Sfx::Move), act: Act::None }]);
        assert_eq!(m.row(), Row::Resume, "down from QUIT wraps");
    }

    /// The button a step was made with (the one the menu keeps till it is let go when the step closes it), and
    /// how the log says the mouse's.
    #[test]
    fn a_click_is_said_and_kept() {
        assert_eq!([By::Keys, By::Held, By::Hook, By::Pointer, By::LeftClick, By::RightClick, By::Wheel].map(By::button),
                   [None, None, None, None, Some(MouseButton::Left), Some(MouseButton::Right), None]);
        assert_eq!([By::Keys, By::Held, By::LeftClick, By::RightClick, By::Wheel].map(By::said),
                   ["", " (held)", " (a left click)", " (a right click)", " (the wheel)"]);
    }

    /// The open menu's frames as `input` takes them, one a 29.97th of a second apart (#950): a frame's keys and
    /// pads read, the directions armed, the frame's steps made on the menu, the settings screen taking the frame
    /// while it is up.
    struct Frames {
        menu: Menu,
        held: menu::HeldRows,
        frame: usize,
    }

    impl Frames {
        /// A menu just opened, RESTART CHAPTER hidden: RESUME GAME, RESTART MISSION, SETTINGS, QUIT.
        fn new() -> Frames {
            Frames { menu: Menu::new(false), held: default(), frame: 0 }
        }

        /// One frame of the presses `p`, the directions `down` held and the mouse: the steps it made.
        fn take(&mut self, p: Pressed, down: menu::UpDown, mouse: &MouseFrame) -> Vec<Do> {
            self.frame += 1;
            self.held.arm(menu::UpDown { up: p.up, down: p.down }, down);
            if self.menu.settings {
                return vec![];
            }
            let areas = areas_of(&self.menu.rows);
            let list = steps_held(&mut self.held, &p, None, mouse, &areas, self.menu.asking.is_some(), 1001.0 / 30000.0);
            for d in &list {
                match *d {
                    Do::Select(r, _) => self.menu.select(r),
                    Do::Press(b, _) => self.menu.press(b),
                };
            }
            list
        }

        /// `n` frames with Down held and nothing pressed: the frames (from 0) that stepped, with the row after each.
        fn hold(&mut self, n: usize) -> Vec<(usize, Row)> {
            let from = self.frame;
            (0..n).filter_map(|_| {
                let f = self.frame - from;
                let list = self.take(Pressed::default(), DOWN, &MouseFrame::default());
                assert!(list.iter().all(|d| *d == Do::Press(Button::Down, By::Held)) && list.len() < 2, "{list:?}");
                (!list.is_empty()).then(|| (f, self.menu.row()))
            }).collect()
        }

        /// The press of Down, held on.
        fn press_down(&mut self) {
            let list = self.take(Pressed { down: true, ..default() }, DOWN, &MouseFrame::default());
            assert_eq!(list, [Do::Press(Button::Down, By::Keys)], "a press passes as it is");
        }
    }

    /// Down held down.
    const DOWN: menu::UpDown = menu::UpDown { up: false, down: true };

    /// Down held in the pause menu (#950) steps on the game's ramp: the press's frame, then 8, 7, 6, 6, 5, 4, 3,
    /// 3 frames and 2 for good at the console's 29.97 a second, round at the end as a press does; Up and Down
    /// at once step neither; let go, the next press steps at once and starts the ramp again.
    #[test]
    fn a_held_direction_steps_the_rows_on_the_menus_ramp() {
        let mut m = Frames::new();
        m.press_down();
        assert_eq!(m.menu.row(), Row::Restart);
        let got = m.hold(60);
        assert_eq!(got[..4], [(7, Row::Settings), (14, Row::Quit), (20, Row::Resume), (26, Row::Restart)], "round past QUIT");
        let gaps: Vec<usize> = got.windows(2).map(|w| w[1].0 - w[0].0).collect();
        assert_eq!(gaps[..10], [7, 6, 6, 5, 4, 3, 3, 2, 2, 2], "{got:?}");
        let both = menu::UpDown { up: true, down: true };
        assert_eq!(m.take(Pressed { up: true, ..default() }, both, &MouseFrame::default()), [Do::Press(Button::Up, By::Keys)], "Up pressed as well");
        for _ in 0..30 {
            assert_eq!(m.take(Pressed::default(), both, &MouseFrame::default()), [], "both ways at once");
        }
        m.take(Pressed::default(), menu::UpDown::default(), &MouseFrame::default());
        m.press_down();
        assert_eq!(m.hold(9).iter().map(|s| s.0).collect::<Vec<usize>>(), [7], "the ramp from its start");
    }

    /// A key already down as the menu opens (S held from walking backwards) doesn't step it (#950, Reloaded's own rule,
    /// the front end's); let go and pressed again it does, and one pressed under a box or the settings screen counts.
    #[test]
    fn a_key_held_from_play_doesnt_step_the_rows() {
        let mut m = Frames::new();
        assert_eq!(m.hold(40), [], "S held as Escape opened it");
        assert_eq!(m.menu.row(), Row::Resume);
        m.take(Pressed::default(), menu::UpDown::default(), &MouseFrame::default());
        m.press_down();
        assert_eq!(m.hold(9).len(), 1, "pressed again");
        let mut m = Frames::new();
        m.menu.settings = true;
        assert_eq!(m.take(Pressed { down: true, ..default() }, DOWN, &MouseFrame::default()), [], "the settings screen's press");
        assert_eq!(m.hold(20), [], "and its frames");
        m.menu.settings_closed();
        assert_eq!(m.hold(9).iter().map(|s| s.0).collect::<Vec<usize>>(), [0, 8], "held on as it closes: at once, the menu's timer at zero");
    }

    /// Under a box the menu's timer stands (#950: the game's menu isn't active there, and its input returns before
    /// it counts the timer) and goes on from there when B brings the menu back, the direction still held.
    #[test]
    fn the_ramp_stands_under_a_box() {
        let mut m = Frames::new();
        m.press_down();
        assert_eq!(m.hold(4), [], "4 of the first wait's 8 frames");
        assert_eq!(m.take(Pressed { a: true, ..default() }, DOWN, &MouseFrame::default()), [Do::Press(Button::A, By::Keys)]);
        assert_eq!(m.menu.asking, Some(Ask::Restart));
        assert_eq!(m.hold(30), [], "nothing steps in the box");
        assert_eq!(m.take(Pressed { b: true, ..default() }, DOWN, &MouseFrame::default()), [Do::Press(Button::B, By::Keys)]);
        assert_eq!((m.menu.asking, m.menu.row()), (None, Row::Restart));
        assert_eq!(m.hold(9), [(2, Row::Settings)], "the 3 frames left of the wait, the A's among the 8");
    }

    /// A press or the mouse on a repeat's frame takes it alone (#950), the repeat dropped and the ramp keeping its
    /// time: A opens the box of the row it is on, a moved cursor picks its row, and a still one leaves the frame
    /// to the repeat.
    #[test]
    fn a_press_takes_a_repeats_frame() {
        let mut m = Frames::new();
        m.press_down();
        m.hold(7);
        assert_eq!(m.take(Pressed { a: true, ..default() }, DOWN, &MouseFrame::default()), [Do::Press(Button::A, By::Keys)], "the repeat's frame");
        assert_eq!((m.menu.asking, m.menu.row()), (Some(Ask::Restart), Row::Restart), "RESTART MISSION's box, not SETTINGS'");
        let mut m = Frames::new();
        let over_quit = MouseFrame { at: Some(Vec2::new(320.0, 258.0)), ..default() };
        m.press_down();
        m.hold(7);
        assert_eq!(m.take(Pressed::default(), DOWN, &MouseFrame { moved: true, ..over_quit }), [Do::Select(Row::Quit, By::Pointer)]);
        assert_eq!(m.hold(9), [(6, Row::Resume)], "the next wait's 7 frames on, from the mouse's row");
        let mut m = Frames::new();
        m.press_down();
        m.hold(7);
        assert_eq!(m.take(Pressed::default(), DOWN, &over_quit), [Do::Press(Button::Down, By::Held)], "a still cursor");
    }

    /// Up and Down held down: the arrows, W and S and the pads' d-pad, whether pressed this frame or not (#950).
    #[test]
    fn the_directions_held_are_read() {
        let mut keys = ButtonInput::<KeyCode>::default();
        assert_eq!(held(&keys, &[]), menu::UpDown::default());
        for (key, up) in [(KeyCode::ArrowUp, true), (KeyCode::KeyW, true), (KeyCode::ArrowDown, false), (KeyCode::KeyS, false)] {
            keys.press(key);
            keys.clear();
            assert_eq!(held(&keys, &[]), menu::UpDown { up, down: !up }, "{key:?}, a frame after its press");
            keys.release(key);
        }
        keys.press(KeyCode::KeyD);
        assert_eq!(held(&keys, &[]), menu::UpDown::default(), "D isn't the menu's");
        let mut pad = Gamepad::default();
        pad.digital_mut().press(GamepadButton::DPadDown);
        pad.digital_mut().clear_just_pressed(GamepadButton::DPadDown);
        assert_eq!(held(&keys, &[&pad]), DOWN);
    }

    /// The cursor on the 640 x 480 screen (#760): the hook's once it has put one, else the window's, read for
    /// the root over the game (4:3 at the window's height, centred across: a 1280 x 720 window's middle is the
    /// screen's (320, 240), its left 160 pixels off it); none under BF_BACKGROUND but the hook's, nor with the
    /// cursor off the window.
    #[test]
    fn the_cursor_is_read_where_the_menu_is() {
        let mut w = Window::default();
        w.resolution.set(1280.0, 720.0);
        assert_eq!(cursor_at(None, Some(&w), false), None, "off the window");
        w.set_cursor_position(Some(Vec2::new(640.0, 360.0)));
        assert_eq!(cursor_at(None, Some(&w), false), Some(Vec2::new(320.0, 240.0)));
        w.set_cursor_position(Some(Vec2::new(160.0, 0.0)));
        assert_eq!(cursor_at(None, Some(&w), false), Some(Vec2::ZERO));
        assert_eq!(cursor_at(None, Some(&w), true), None, "BF_BACKGROUND: the real cursor isn't the test's");
        let hook = Some(Vec2::new(320.0, 233.0));
        assert_eq!((cursor_at(hook, Some(&w), true), cursor_at(hook, Some(&w), false), cursor_at(hook, None, false)), (hook, hook, hook));
    }

    /// The wheel's whole notches (#760): a line a notch, a fine wheel's fractions and a touchpad's pixels
    /// (`itembox::WHEEL_PIXELS` a notch) added up until they make one, either way.
    #[test]
    fn the_wheel_counts_whole_notches() {
        let lines = |y: f32| AccumulatedMouseScroll { unit: MouseScrollUnit::Line, delta: Vec2::new(0.0, y) };
        let mut part = 0.0;
        assert_eq!(notches(&lines(1.0), &mut part), 1);
        assert_eq!((notches(&lines(0.5), &mut part), notches(&lines(0.5), &mut part)), (0, 1), "two halves");
        assert_eq!((notches(&lines(-0.5), &mut part), notches(&lines(-0.75), &mut part)), (0, -1));
        assert!((part + 0.25).abs() < 1e-6, "{part}");
        let mut part = 0.0;
        let pixels = AccumulatedMouseScroll { unit: MouseScrollUnit::Pixel, delta: Vec2::new(0.0, 2.5 * itembox::WHEEL_PIXELS) };
        assert_eq!((notches(&pixels, &mut part), part), (2, 0.5));
        assert_eq!(notches(&AccumulatedMouseScroll::default(), &mut part), 0);
    }
}
