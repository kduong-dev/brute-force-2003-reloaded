//! The end screen (#226; viewer/docs/mission.md): game-options' menu h_e8e14fcf, which the
//! world's end step opens once the level's end fade is done (play_mission.rs), drawn from its
//! data and filled as its controller fills it (vtable 0x39e1cc; FUN_001070b0 sets up each item by
//! its name, 0x107720 is its update, 0x1074c0 / 0x107800 / 0x107960 / 0x107010 its A, X, Y and B).
//! A child of play_mission.rs.
//!
//! What it shows (take12: MISSION SUCCESSFUL; take05 and take10: SQUAD KILLED):
//!  * the title, by its selector (FUN_00107e50): MISSION SUCCESSFUL when every enabled primary
//!    objective is complete (FUN_00107dd0: `state` > 0), else SQUAD KILLED when the squad died
//!    (FUN_00107a40: the campaign mode's bit 1), else MISSION FAILED (0x400dc4's three strings);
//!    the A legend's word with it (0x400d7c: Continue, Replay Mission, Replay Chapter for a
//!    mission of more than one zone, Clone Squad);
//!  * three pages, the menu's three button items h_194fde78, h_006044ef, h_008c2555 with their
//!    buddy-controls: the summary first, Y going round them (0x107960, with the scroll sound
//!    h_1dffc5a1; take12's four Y presses: objectives, cash, summary, objectives);
//!  * the summary: "Objectives n / n" (the enabled objectives, primary and secondary, complete
//!    over all: FUN_00107c70), "Cash $x / $y" (x what the squad earned: its penalties, plus its
//!    awards capped at y, FUN_00106860; y the zone's max-score, BRUTAL's, at this difficulty: 11760
//!    / 1.4 x 0.6 = 5040 on STANDARD, FUN_00106b50), "Operatives Lost n", "DNA Sequences
//!    Recovered" with "<name> DNA" or "No DNA Found"; the failed primaries (" (failed)") under
//!    "Objectives" when the mission failed;
//!  * the objectives page: each enabled objective's line (`^c0` its own colour when complete, `^c1`
//!    the red 251 100 100 when not: FUN_00106c80 gives the texts that second colour) and beside
//!    it its cash x the difficulty's scale ("+ $ 3000") or "Failed" (a primary not complete; a
//!    secondary failed) or "Incomplete";
//!  * the cash page: "Cash Awards" (the awards capped, FUN_00106be0) with the entries above 0
//!    ("24 x Red Hand" "+ $ 1440"), "Cash Penalties" with those below ("1 x Tex" "- $ 3000");
//!  * the numbers count up as it opens (FUN_001090e0 from the update): its +0xc clock runs to 10 s
//!    and each number shows clock / 10 x the greater of a step and its target, cut to the target
//!    (FUN_00107e90: 20 for the objectives and the operatives, y for the cash): take12's cash
//!    $50 at 358.42 s, $2040 by 362.4 s; take05's from $-96 to $-3000 by 190 s ("$-1526" in the
//!    footage notes is a frame of that count). Its +8 clock shows the awards' icons one by one
//!    every 0.5 s (only when the mission succeeded: the objectives' by the difficulty, h_ef0224c4 /
//!    h_12e4a006 / h_001bdb97 below / at / above HARD's 0; the cash's when all of y was earned; the
//!    DNA's h_08b1797b when a DNA was found). A, X or Y while it counts finishes the count first
//!    (FUN_001091f0, then FUN_001090e0 with a 1 s step: the icons still to come show at once), Y
//!    turning the page all the same (0x1079a5); and the update puts the clocks at their ends as
//!    soon as every number is done (0x10776a), so the icons still to come show then and the
//!    presses after it go on;
//!  * the texts in their styles' disabled colours (FUN_000ef3a0: a static text isn't enabled),
//!    each after its shadow one unit down and right (FUN_0010a420); the title's box filled with
//!    its style's h_f679aef5 (153 209 251 at 100); the legends A Continue, X Replay Mission, Y More
//!    Stats, B Quit.
//!
//! As it opens (0x106ef0): the cutscene bit set; on success the mission's results saved
//! (FUN_00106d10; the status line's "Saving...", "Saving...", "Saving Campaign...", 1 s each:
//! take12; of what it saves Reloaded keeps the results (`record_mission_results`, #742), then the
//! campaign, which its end, the session's mission end 0x7ec40, saves for the next mission's first zone
//! (play_campaign_saves.rs, #741), and after it the DNA unlocks, FUN_0007ba50: play_unlocks.rs, #739);
//! the view cut to the
//! level's end camera, the letterbox in at once and a 1 s fade from black (FUN_001092e0; take12:
//! 358.42-359.40 s).
//!
//! Its buttons: A on Continue, Clone Squad (or Replay Mission / Chapter on a failure) goes on
//! (FUN_00085200, play_mission.rs `go`; Clone Squad hides the menu and fades the view to black for
//! 1 s first, play_mission.rs `CHOICE_FADE`: #266, the frame's presses taken off the game
//! meanwhile: `clear_presses`); X asks "Are you sure you want to restart the mission?",
//! B "Are you sure you want to quit?" in the message box h_0ec41ef2 (the menu system's +0x38,
//! centred at (184, 138), the end screen hidden under it: take10 at 209-226 s), A Accept going
//! on (FUN_00084da0, FUN_00084f50), B Back to the end screen. While it's up no press reaches the
//! game, and the end screen's update doesn't run: a menu's update calls its controller's +0x34
//! (here 0x107720) only while the menu's +0x28 bit 1 is set (0x1006f0 at 0x100746-0x100769), and in
//! play 0xfe7d0 clears that bit on every menu but the one it keeps for a pad (FUN_000fe630: the
//! message box first). So its clocks stand till Back.
//!
//! Its sounds (#761), each a 2D voice at its library entry's volume in the menus' play block
//! 0x46d170 (FUN_0017e060: no class volume, so under Master alone, `SoundClass::Menu`), a menu
//! voice (play_pause_menu.rs `MenuVoice`):
//!  * while any number still counts, the tick h_1395a95e (0.5) looping (the update at 0x1077a1:
//!    FUN_0017c170, its fades none in and 0.2 s out, FUN_0017f330, and FUN_0017c110 with the loop
//!    flag), stopped through that fade-out once they're all done (0x10774e: the sound system's
//!    +0x20 with 0, the envelope's release, `TICK_RELEASE`). take12: from 358.36 s to its stop at
//!    362.41 s, the cash's $2040 counted; take05: 182.11 to 188.20 s, its $-3000;
//!  * each award icon's h_064fc497 (0.5) as it shows (FUN_001090e0 at 0x109149): take12's two at
//!    358.76 and 359.30 s, 0.40 and 0.95 s into the count (the icons' 0.5 and 1 s less the first
//!    update's 0.1 s);
//!  * Y's page scroll h_1dffc5a1 (0.85; 0x107a08): take12's four 0.04-0.07 s after their presses;
//!  * A's and X's own h_0bb21169 (0x10750b, 0x107852), which only e16's library has: silent on
//!    every other map; and A's select h_e6b8bf54 (0.65), the event menu_selection_made its button
//!    sends once its A is taken (0x1096f0): take12's Continue at 413.48 s, take05's Clone Squad at
//!    223.39 s. A choice that leaves the map at once (Continue, Replay Mission or Chapter) takes
//!    it along (play.rs `end_play`); the game's plays 0.09 s before the level's end cuts it
//!    (take12);
//!  * none for B, nor in the box (take10's B at 208.73 s, the box's A at 226.43 s).
//! The box holds the tick, as the game's holds every voice playing as it opens: the box opener
//! 0xfea50 (the menu system's +0x38) gives it the request flags 0x13 (0xfea81), whose bit 4 is its
//! +0x66 bit 1, the pause's argument (0x100a90), and the pause steps each voice's pause count up
//! (FUN_001824e0): take10's tick cut at 208.84 s, 0.11 s after the B. That Back lets it go on is
//! the code's, as no take has a Back: the box's close gives the pause back (0x100c00) and the
//! count steps down, so the tick goes on where it stopped. Reloaded's box holds no other voice.
//!
//! Keys: A is Enter, Space or the pad's A; B is Escape, Backspace or the pad's B; X is R or the
//! pad's X; Y is Q or the pad's Y.
//!
//! Test hook: BF_END_PRESS=<a|b|x|y>@<s>[;...]: those buttons pressed that long after the end
//! screen opened (real time, or the capture's steps under BF_CAPTURE), in order; the message box's
//! A or B too. BF_SOUND_LOG prints each of its sounds as it starts, with its voice, and the tick's
//! stop, hold (the sink's state read back), release (its `own` each frame) and despawn; and, in every
//! state, the end screen's voices with their sinks' state whenever that changes (`log_voices`).
//!
//! Not done: the system-link variants (only the host may go on: h_180269c9 ...); a mission-wide
//! no-loss count (the bit uses this level's losses; save-game/h_08b97eea isn't written, #742); the
//! box's pause of the game and of its other sounds.

use bevy::input::InputSystem;
use bf_viewer::bf::character::Game;
use bf_viewer::bf::hash::h;
use bf_viewer::bf::menus::{GameMenu, ItemKind, MenuItem, MenuStyle};

use super::super::fonts::{self, record_text, Across, Record, BODY12};
use super::super::pause_menu::MenuVoice;
use super::super::sound_classes::{self, SoundClass, Voice};
use super::super::triggers::panels::{legend_icon, ICON12_ATLAS};
use super::super::triggers::sounds::FADE_OUT_DB;
use super::*;

/// The end screen's menu (the campaign mode's +0xc) and the confirmation box (the menu system's
/// +0x38 opens h_0ec41ef2: "Attention", a message, A Accept, B Back; the pause menu's mouse finds
/// its legends in it, play_pause_menu.rs `open`, #760).
const END_MENU: u32 = 0xE8E1_4FCF;
pub(crate) const BOX_MENU: u32 = 0x0EC4_1EF2;
/// Where the menu system puts the box: centred on the 640 x 480 screen ((640 - 272) / 2, (480 -
/// 204) / 2); take10's box from x 192 (its picture's 8 in) and y 139.
pub(crate) const BOX_AT: Vec2 = Vec2::new(184.0, 138.0);
/// The box's texts: "Are you sure you want to quit?" (h_fa796b36, 0x400db0) after B and "Are you
/// sure you want to restart the mission?" (h_0c0ef012, 0x1078b3) after X, under "Attention"
/// (h_0cc05846).
const S_QUIT_ASK: u32 = 0xFA79_6B36;
const S_RESTART_ASK: u32 = 0x0C0E_F012;
const S_ATTENTION: u32 = 0x0CC0_5846;
/// The titles by selector (0x400dc4): MISSION SUCCESSFUL, SQUAD KILLED, MISSION FAILED.
const TITLES: [u32; 3] = [0xEF09_CA83, 0xFC20_40F1, 0xEDA4_A8DD];
/// The A legend's word by selector (0x400d7c): Continue, Replay Mission, Replay Chapter, Clone
/// Squad.
const A_WORDS: [u32; 4] = [0x167A_4774, 0xE2A7_E3B3, 0x19F8_8621, 0x0FAD_FC8C];
/// The strings the items' texts are made with: "%d / %d", "$%d / $%d", "%d", " DNA", "No DNA
/// Found", " (failed)", "Failed", "Incomplete", "+ $ %d", "- $ %d", "%d x %s".
const S_OF: u32 = 0x1F28_106B;
const S_CASH_OF: u32 = 0x1FD5_DB3D;
const S_COUNT: u32 = 0x0C28_8E26;
const S_DNA: u32 = 0x0FD5_0A6D;
const S_NO_DNA: u32 = 0x0ED8_605A;
const S_FAILED_SUFFIX: u32 = 0x07AE_48A2;
const S_FAILED: u32 = 0x0FEA_A729;
const S_INCOMPLETE: u32 = 0x0CEB_196B;
const S_PLUS: u32 = 0x1A06_DA6D;
const S_MINUS: u32 = 0x0BF7_9BEE;
const S_TIMES: u32 = 0x1612_1172;
/// The items FUN_001070b0 fills, by their item-data names (see the module notes).
const I_TITLE: u32 = 0xF3CD_882F;
const I_OBJECTIVES: u32 = 0xFE27_2709;
const I_FAILED: u32 = 0xFC4B_414A;
const I_CASH: u32 = 0xEB8D_434B;
const I_LOST: u32 = 0x0F07_0A22;
const I_DNA: u32 = 0x0605_6D29;
const I_PRIMARY: u32 = 0x153E_3B76;
const I_PRIMARY_STATUS: u32 = 0x1957_B14B;
const I_SECONDARY: u32 = 0xF110_1A50;
const I_SECONDARY_STATUS: u32 = 0x0FBE_1A97;
const I_AWARDS: u32 = 0xF219_35F5;
const I_PENALTIES: u32 = 0x0254_2B8F;
const I_AWARD_LIST: u32 = 0xFA6E_46F9;
const I_AWARD_AMOUNTS: u32 = 0x1689_514D;
const I_PENALTY_LIST: u32 = 0x040E_BAE8;
const I_PENALTY_AMOUNTS: u32 = 0x0847_4EEE;
/// The rows FUN_001081a0 moves down under the failed objectives' lines (the labels and values of
/// Cash, Operatives Lost and DNA): by (lines - 1) x 16 + 5.
const MOVED_BY_FAILED: [u32; 6] = [0xE589_6D33, I_CASH, 0xF878_A063, I_LOST, 0x0228_8451, I_DNA];
/// The icons, in the slots' order (FUN_00108f90, FUN_00108fd0, FUN_00109080): objectives, cash,
/// DNA; and the legends A, X, Y, B.
const I_ICON_OBJECTIVES: u32 = 0xFA12_5125;
const I_ICON_CASH: u32 = 0x14A0_8C29;
const I_ICON_DNA: u32 = 0xEF9A_D673;
const I_LEGEND_A: u32 = 0x10B8_A5CF;
/// The objectives icon by the difficulty against HARD's (0x400dd0: below, at, above), the cash
/// icon's (0x400ddc) and the DNA icon (0x1090b8, h_08b1797b).
const ICON_OBJECTIVES: [u32; 3] = [0xEF02_24C4, 0x12E4_A006, 0x001B_DB97];
const ICON_CASH: [u32; 3] = [0xE3FA_BE34, 0x1E1C_3AF6, 0x0CE3_4167];
const ICON_DNA: u32 = 0x08B1_797B;
/// HARD's difficulty, n (game-options' h_ffc1becb `normal`; FUN_00106b10 compares the session's
/// with the app's +0x54).
const NORMAL_DIFFICULTY: i64 = 0;
/// FUN_001090e0's clocks: the icons one every 0.5 s up to 2 s, the count to 10 s; the steps the
/// objectives and operatives counts take (FUN_00107f60, FUN_001082a0: 20.0).
const ICON_EVERY: f32 = 0.5;
const ICONS_FOR: f32 = 2.0;
const COUNT_FOR: f32 = 10.0;
const COUNT_STEP: i32 = 20;
/// The red second colour FUN_00106c80 gives a text (0xfffb6464).
const RED: Color = Color::srgb(251.0 / 255.0, 100.0 / 255.0, 100.0 / 255.0);
/// The end screen over the fade (15) and the panels (20): the match's results screen too (#217,
/// play_results.rs).
pub(crate) const MENU_Z: i32 = 25;
/// A legend's word after its button: the icon font's A-D glyphs' offset and advance (1 + 17, the
/// 12-point record 0x3c5fe8: play_panels.rs ICON12_GLYPHS), the pen going on into the word.
const LEGEND_WORD_IN: f32 = 18.0;
/// The count's tick, looping while a number counts (the update 0x107720 at 0x1077b0): the common
/// library's h_1395a95e, two 8.2 kHz beeps in its 0.125 s (0-50 and 70-110 ms) at 0.5. take12's
/// repeats every 0.125 s from 358.36 s.
const SND_TICK: u32 = 0x1395_A95E;
/// The tick's release, s: its fade-out 0.2 s (0x3e4ccccd pushed at 0x1077c9 for FUN_0017f330) in
/// the voice's envelope (0x181c90: x 48000 / 512, cut to 18 whole units of 512 samples by its
/// cvttss2si at 0x181d06, 0.192 s).
const TICK_RELEASE: f32 = 18.0 * 512.0 / 48000.0;
/// An award icon's sound as it shows (FUN_001090e0 at 0x109152, one an icon): the common library's
/// h_064fc497, two 8.85 kHz beeps in its 0.125 s at 0.5. take12's two at 358.76 and 359.30 s
/// (0.93 and 0.83 correlations).
const SND_ICON: u32 = 0x064F_C497;
/// Y's page scroll (0x107960 at 0x107a11): h_1dffc5a1 at 0.85, the front end's change sound.
/// take12's four Y presses at 392.90, 395.03, 397.15 and 399.26 s, the scroll 0.04-0.07 s after
/// each.
const SND_PAGE: u32 = 0x1DFF_C5A1;
/// A's and X's own sound, first in their handlers (0x1074c0 at 0x107514, 0x107800 at 0x10785b):
/// h_0bb21169, which only e16's library has (sounds-e16.xml: a 0.3 s rumble at 66 Hz, 0.9), so it
/// is silent on every other map: none in take12's or take05's A.
const SND_PRESS: u32 = 0x0BB2_1169;
/// A's select: the event `menu_selection_made` h_f06bc0ab its button sends once the menu's A took
/// the press (the button item's input 0x1096f0 at 0x1096a6), the menus' `<global-sounds>` entry for
/// h_e6b8bf54 at 0.65 (0x81200; play_menu.rs SND_SELECT). take12's Continue at 413.48 s, take05's
/// Clone Squad at 223.39 s (0.90 correlation).
const SND_SELECT: u32 = 0xE6B8_BF54;

/// The end screen (see the module notes) while it's up.
#[derive(Resource, Default)]
pub struct EndMenu {
    open: bool,
    root: Option<Entity>,
    /// FUN_00107e50's selector: 0 success, 1 failed (Replay Mission), 2 failed (Replay Chapter), 3
    /// squad killed
    selector: usize,
    /// the page shown, and each page's items' nodes
    page: usize,
    pages: [Vec<Entity>; 3],
    /// its +8 and +0xc clocks
    icons_t: f32,
    count_t: f32,
    /// the icons shown so far, in order, and the counting texts with their targets and steps
    icons: Vec<Entity>,
    counts: Vec<Count>,
    /// the box up (its nodes and what it asks)
    confirm: Option<(Entity, Ask)>,
    /// a choice was made that waits for its fade (Clone Squad's: the menu is gone, the end view
    /// fading to black, `MissionMode::pending`): no press reaches the menu any more
    leaving: bool,
    /// how long it's been up (real time, the capture's steps) and BF_END_PRESS's presses left
    up: f32,
    presses: Vec<(Press, f32)>,
    /// the count's tick (the update's +0x14)
    tick: Tick,
    /// the box's hold on the tick taken (`animate`)
    held: bool,
    /// the icons whose sound has played: those the +8 clock has shown so far
    heard: usize,
}

/// The count's tick (`SND_TICK`), with its voice: none under BF_MUTE, or when the sound has no wave.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Tick {
    /// not started yet, or its release is over
    #[default]
    Off,
    /// looping while a number counts
    On(Option<Entity>),
    /// stopped through its release, s into it
    Released(Option<Entity>, f32),
}

impl Tick {
    /// Its voice, while it has one.
    fn voice(self) -> Option<Entity> {
        match self {
            Tick::On(v) | Tick::Released(v, _) => v,
            Tick::Off => None,
        }
    }
}

/// What the end screen's sounds are made from: the world's decoded waves and the audio assets
/// they're added to (as play.rs `play_sounds` makes the world's).
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct Sounds<'w> {
    cache: ResMut<'w, SoundCache>,
    sources: ResMut<'w, Assets<AudioSource>>,
}

/// A number counting up (FUN_00107e90): its text node, the format ("%d / %d" ...), its target,
/// the step and the second number.
struct Count {
    node: Entity,
    format: String,
    target: i32,
    step: i32,
    of: Option<i32>,
}

/// What the box asks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ask {
    Quit,
    Replay,
}

/// The end screen's buttons.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Press {
    A,
    B,
    X,
    Y,
}

/// The end screen: built when the flow opens it, its buttons as soon as the frame's input is in
/// (before the game's systems see it), its clocks each frame.
pub fn plugin(app: &mut App) {
    app.init_resource::<EndMenu>()
        .add_systems(OnEnter(AppState::Playing), reset)
        .add_systems(PreUpdate, input.after(InputSystem).run_if(in_state(AppState::Playing)))
        .add_systems(Update, (build, animate).chain().after(frame).run_if(in_state(AppState::Playing)));
    if std::env::var("BF_SOUND_LOG").is_ok() {
        app.add_systems(Last, log_voices);
    }
}

/// A map starts: no end screen (its nodes went with the last map's).
fn reset(mut menu: ResMut<EndMenu>) {
    *menu = EndMenu::default();
}

/// FUN_00107e90: a count's value `t` s into the count (`COUNT_FOR`): t / 10 x the greater of the
/// step and the target (below 0: the lesser of -step and the target), cut toward 0 and kept to
/// the target.
fn counted(t: f32, target: i32, step: i32) -> i32 {
    let k = (t / COUNT_FOR).min(1.0);
    if target >= 0 {
        ((k * step.max(target) as f32) as i32).min(target)
    } else {
        ((k * (-step).min(target) as f32) as i32).max(target)
    }
}

/// A count's text: its format's first "%d" the value, its second (if it has one) `of`.
fn count_text(format: &str, value: i32, of: Option<i32>) -> String {
    let text = format.replacen("%d", &value.to_string(), 1);
    match of {
        Some(of) => text.replacen("%d", &of.to_string(), 1),
        None => text,
    }
}

/// Whether a number still counts `t` s into the count: one short of its target. FUN_00107e90 says
/// so (1 while its value isn't the target), FUN_00107f60, FUN_001081f0 and FUN_001082a0 keep it for
/// the objectives, the cash and the operatives (+0x54, +0x55, +0x56: 1 once done), and the update
/// reads the three (0x107740).
fn still_counting(counts: &[Count], t: f32) -> bool {
    counts.iter().any(|c| counted(t, c.target, c.step) != c.target)
}

/// The tick's volume `gone` s into its release, from its own `own`: down linearly in dB by
/// `FADE_OUT_DB` over `TICK_RELEASE` (then it's cut), the envelope's shape as the sound triggers'
/// fade-out has it (play_sound_triggers.rs, take04's fit). The two beeps after the stop in the takes
/// fall 230-340 dB a second (the 7.5-9 kHz band in 5 ms steps), this 312: take12's from a stop at
/// about 362.405 s, -11.0 / -18.4 / -28.6 / -36.6 dB at 0.03 / 0.06 / 0.095 / 0.13 s (this: -9.4 /
/// -18.8 / -29.7 / -40.6); take05's from about 188.195 s, -5.3 / -13.8 / -26.7 / -35.0 dB at 0.015 /
/// 0.04 / 0.08 / 0.105 s (-4.7 / -12.5 / -25.0 / -32.8).
fn released(own: f32, gone: f32) -> f32 {
    own * 10f32.powf(-FADE_OUT_DB / 20.0 * (gone / TICK_RELEASE).clamp(0.0, 1.0))
}

/// Start one of the end screen's sounds (see the module notes): a 2D voice at its library entry's
/// volume in the menus' class (the play block 0x46d170: FUN_0017e060 keeps the class volumes off
/// it, so it plays under Master alone), a menu voice (play_pause_menu.rs `MenuVoice`), looping for
/// the tick (FUN_0017c110's flag 1: PlayEx with DSBPLAY_LOOPING, 0x1819b0) and gone at its end
/// otherwise. Returns its voice: none under BF_MUTE, nor when the loaded libraries don't have the
/// sound (the game's FUN_0017beb0 finds no entry and nothing plays: A's and X's h_0bb21169 off
/// e16). BF_SOUND_LOG prints each, with `what` it is, `up`, the end screen's time, and its voice.
pub(crate) fn play(commands: &mut Commands, game: &Game, sounds: &mut Sounds, id: u32, looped: bool, what: &str, up: f32) -> Option<Entity> {
    let entry = game.sounds.params(id);
    let volume = entry.map_or(1.0, |p| p.volume);
    let muted = std::env::var("BF_MUTE").is_ok();
    let voice = if muted || entry.is_none() {
        None
    } else {
        let Sounds { cache, sources } = sounds;
        let handle = cache.0.entry(id).or_insert_with(|| game.sounds.wav(id).map(|w| sources.add(AudioSource { bytes: std::sync::Arc::from(w.into_boxed_slice()) })))
            .clone();
        handle.map(|handle| {
            let playback = if looped { PlaybackSettings::LOOP } else { PlaybackSettings::DESPAWN };
            commands.spawn((AudioPlayer::new(handle), playback, Voice::new(SoundClass::Menu, volume), MenuVoice, Name::new(format!("end screen {what}")))).id()
        })
    };
    if std::env::var("BF_SOUND_LOG").is_ok() {
        let how = match voice {
            _ if entry.is_none() => " (not in the loaded libraries: silent)".to_string(),
            _ if muted => " (BF_MUTE: not played)".to_string(),
            Some(v) => format!(" (voice {v})"),
            None => " (no wave in the loaded banks: silent)".to_string(),
        };
        println!("end screen +{up:5.2} s: sound {id:08x} vol {volume:.2} (the end screen's {what}){how} [{}]",
                 sound_classes::describe_now(SoundClass::Menu, volume));
    }
    voice
}

/// The box's hold on the tick's voice (`animate`), taken or let go: its sink paused or played, or,
/// if it hasn't one yet, its playback made to start paused or not (as play_pause_menu.rs `quiet`).
/// Returns what it found and did, for BF_SOUND_LOG: the sink's own state read back after it.
fn hold(voice: Entity, on: bool, sinks: &Query<&AudioSink>, playback: &mut Query<&mut PlaybackSettings>) -> String {
    if let Ok(sink) = sinks.get(voice) {
        if on {
            sink.pause();
        } else {
            sink.play();
        }
        format!("voice {voice}: its sink {}", if sink.is_paused() { "paused" } else { "playing" })
    } else if let Ok(mut p) = playback.get_mut(voice) {
        p.paused = on;
        format!("voice {voice}: no sink yet, made to start {}", if on { "paused" } else { "playing" })
    } else {
        format!("voice {voice}: gone")
    }
}

/// BF_SOUND_LOG: the end screen's voices (its menu voices named "end screen ..."), each with its
/// sink's state, printed whenever that or the app's state changes, in every state (the `Last`
/// schedule, after the sinks are made in `PostUpdate`): how a run shows the tick made, held under
/// the box, let go, released and gone, and that none is left in the state after the map, without
/// hearing them (#761's review).
fn log_voices(time: Res<Time<Real>>, state: Res<State<AppState>>, voices: Query<(Entity, &Name, Option<&AudioSink>), With<MenuVoice>>,
              mut last: Local<Option<(AppState, String)>>) {
    let mut now: Vec<String> = voices.iter().filter(|(_, n, _)| n.as_str().starts_with("end screen ")).map(|(e, n, sink)| {
        let how = match sink {
            None => "no sink yet",
            Some(s) if s.is_paused() => "paused",
            Some(s) if s.empty() => "played out",
            Some(_) => "playing",
        };
        format!("{} {e} {how}", n.as_str().trim_start_matches("end screen "))
    }).collect();
    now.sort();
    let now = (state.get().clone(), if now.is_empty() { "none".to_string() } else { now.join("; ") });
    if last.as_ref() != Some(&now) {
        println!("t={:7.2} end screen voices ({:?}): {}", time.elapsed_secs(), now.0, now.1);
        *last = Some(now);
    }
}

/// A style's look for a static text: its record (`fonts::record_of`), its colour (disabled:
/// FUN_000ef3a0), its shadow (h_ed70ff4f) and its alignment.
fn look(style: &MenuStyle) -> (&'static Record, Color, Option<Color>, (i64, i64)) {
    let rgba = |c: [u8; 4]| Color::srgba_u8(c[0], c[1], c[2], c[3]);
    let colour = style.disabled.or(style.color).map_or(Color::WHITE, rgba);
    (fonts::record_of(style), colour, style.edge.map(rgba), style.align)
}

/// The lines of a static text item's string in its box: its "\n"s, each laid out to the box's width
/// as the game's static text does (FUN_0010a880, `briefing::lay_out_with`), by the record's
/// advances.
pub(crate) fn lines(text: &str, width: f32, record: &Record) -> Vec<String> {
    text.split('\n').flat_map(|line| {
        let chars: Vec<char> = line.chars().collect();
        let laid = briefing::lay_out_with(&chars, width, &|c| record.measure(&c.to_string()));
        laid.into_iter().map(|l| l.into_iter().collect::<String>().trim_end().to_string()).collect::<Vec<_>>()
    }).collect()
}

/// A static text item's nodes (one record text a line) on `screen`: placed in its box (its style's
/// alignment: across 0 left, 1 right, 2 centred; down 0 top, 2 centred), a line every (line + 1),
/// its box filled with the style's h_f679aef5; `dy` moves it down (FUN_001081a0). Returns the
/// nodes (the first is the fill when there is one). The front end's campaign screens draw theirs
/// so too (play_campaign_menus.rs).
#[allow(clippy::too_many_arguments)]
pub(crate) fn text_item(commands: &mut Commands, screen: Entity, menu_at: Vec2, item: &MenuItem, style: &MenuStyle, text: &str, colours: Option<Vec<Color>>,
             dy: f32) -> Vec<Entity> {
    let (record, colour, shadow, (across, down)) = look(style);
    let corner = menu_at + item.at + Vec2::new(0.0, dy);
    let mut out = vec![];
    if let Some(f) = style.fill {
        out.push(commands.spawn((hud::at(corner.x, corner.y, item.size.x, item.size.y), BackgroundColor(Color::srgba_u8(f[0], f[1], f[2], f[3])),
                                 ChildOf(screen))).id());
    }
    let lines = lines(text, item.size.x, record);
    let pitch = record.height();
    let top = match down {
        2 => corner.y + ((item.size.y - lines.len() as f32 * pitch) * 0.5).floor(),
        1 => corner.y + item.size.y - lines.len() as f32 * pitch,
        _ => corner.y,
    };
    let (x, how) = match across {
        1 => (corner.x + item.size.x, Across::Right),
        2 => (corner.x + item.size.x * 0.5, Across::Centre),
        _ => (corner.x, Across::Left),
    };
    let colours = colours.unwrap_or_else(|| vec![colour, RED]);
    for (n, line) in lines.iter().enumerate() {
        out.push(commands.spawn((record_text(line, x, top + n as f32 * pitch, record, colours.clone(), shadow, how), ChildOf(screen))).id());
    }
    out
}

/// A picture item's node (its own piece: the icons), or None.
fn picture(commands: &mut Commands, screen: Entity, game: &mut Game, images: &mut Assets<Image>, menu_at: Vec2, item: &MenuItem, texture: u32) -> Option<Entity> {
    let (w, hgt, px) = game.texture_rgba(texture)?;
    let image = images.add(Image::new(bevy::render::render_resource::Extent3d { width: w, height: hgt, depth_or_array_layers: 1 },
                                      bevy::render::render_resource::TextureDimension::D2, px,
                                      bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::default()));
    let at = menu_at + item.at;
    // (game pictures are stored bottom row first: drawn flipped)
    Some(commands.spawn((hud::at(at.x, at.y, item.size.x, item.size.y), ImageNode { flip_y: true, ..ImageNode::new(image) }, ChildOf(screen))).id())
}

/// A legend item's nodes: its button's glyph in the 12-point icon font (play_panels.rs
/// `legend_icon`) and its word after it in the 12-point body font, in its style's colour.
#[allow(clippy::too_many_arguments)]
pub(crate) fn legend(commands: &mut Commands, screen: Entity, icons: &Option<Handle<Image>>, game: &Game, menu_at: Vec2, item: &MenuItem, style: &MenuStyle,
          button: u32, word: &str) -> Vec<Entity> {
    let corner = menu_at + item.at;
    let mut out = vec![];
    let letter = game.strings.get(&button).and_then(|s| s.chars().next()).unwrap_or(' ');
    if let Some((node, image)) = icons.clone().and_then(|image| legend_icon(image, corner, letter)) {
        out.push(commands.spawn((node, image, ChildOf(screen))).id());
    }
    let rgba = |c: [u8; 4]| Color::srgba_u8(c[0], c[1], c[2], c[3]);
    let colour = style.color.map_or(Color::WHITE, rgba);
    out.push(commands.spawn((record_text(word, corner.x + LEGEND_WORD_IN, corner.y, &BODY12, vec![colour], style.edge.map(rgba), Across::Left),
                             ChildOf(screen))).id());
    out
}

/// A screen root over the game: the whole window with the 640 x 480 screen 4:3 at its height.
pub(crate) fn root(commands: &mut Commands, name: &str, z: i32) -> (Entity, Entity) {
    let root = commands.spawn((Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0),
                                      justify_content: JustifyContent::Center, ..default() }, GlobalZIndex(z), Name::new(name.to_string()))).id();
    let screen = commands.spawn((Node { height: Val::Percent(100.0), aspect_ratio: Some(4.0 / 3.0), ..default() }, ChildOf(root))).id();
    (root, screen)
}

/// What the end screen's texts say, worked out as FUN_001070b0's fillers do (see the module notes).
struct Numbers {
    /// the enabled objectives complete, and all of them
    done: i32,
    total: i32,
    /// the cash earned and the zone's max at this difficulty
    earned: i32,
    max: i32,
    /// the awards (capped) and the penalties (above 0)
    awards: i32,
    penalties: i32,
    lost: i32,
}

/// The figures (FUN_00107c70, FUN_00106860, FUN_00106b50, FUN_00106be0, FUN_00106c30, the session's
/// +0x1d4): from the campaign's flags and cash, and the zone's max-score at BRUTAL scaled to the
/// difficulty played.
fn numbers(campaign: &flags::Campaign, max_score: f32) -> Numbers {
    let (mut done, mut total) = (0, 0);
    for o in &campaign.objectives {
        let enabled = campaign.flags.value(&[o.path.as_slice(), &[h("enabled")]].concat()).is_some_and(|v| v.as_bool());
        if enabled {
            total += 1;
            if campaign.flags.value(&[o.path.as_slice(), &[h("state")]].concat()).is_some_and(|v| v.as_int() > 0) {
                done += 1;
            }
        }
    }
    let cash = &campaign.cash;
    // (FUN_00106b50: the max-score is BRUTAL's (FUN_00106660 sets its difficulty to 4): scaled
    // back to this difficulty's)
    let max = (campaign.cash_scale() * (max_score / (1.0 + 0.1 * 4.0))) as i32;
    let positive: f32 = cash.entries.iter().filter(|e| e.sum > 0.0).map(|e| e.sum).sum();
    let negative: f32 = cash.entries.iter().filter(|e| e.sum < 0.0).map(|e| e.sum).sum();
    let awards = (cash.awards + positive).min(max as f32);
    let penalties = cash.penalties + negative;
    Numbers { done, total, earned: (penalties + awards) as i32, max, awards: awards as i32, penalties: (-penalties) as i32, lost: cash.lost as i32 }
}

/// The end screen opens (0x106ef0 and FUN_001070b0, see the module notes): when the flow says so.
#[allow(clippy::too_many_arguments)]
fn build(mut commands: Commands, mode: Res<MissionMode>, mut menu: ResMut<EndMenu>, mut game: ResMut<GameData>, mut images: ResMut<Assets<Image>>,
         mut campaign: ResMut<flags::Campaign>, player: Res<Player>, map: Res<MapLevel>, mut cutscenes: ResMut<script::Cutscenes>, mut fade: ResMut<Fade>,
         mut console: ResMut<Console>, found: Res<super::super::pickups::DnaFound>, mut unlocks: super::super::unlocks::Keep) {
    if !mode.menu_open || menu.open {
        return;
    }
    let Some(data) = game.0.menus.menus.get(&END_MENU).cloned() else {
        eprintln!("end screen: game-options has no menu h_{END_MENU:08x}");
        menu.open = true;
        return;
    };
    let game = &mut game.0;
    let success = succeeded(&mode, &campaign);
    let zones = game.campaign.iter().find(|l| l.id == mode.mission).map_or(1, |l| l.zones.len());
    let selector = if success { 0 } else if mode.squad_dead { 3 } else if zones > 1 { 2 } else { 1 };
    let n = numbers(&campaign, map.0.as_ref().map_or(0.0, |l| l.max_score));
    let scale = campaign.cash_scale();
    let s = |game: &Game, id: u32| string(game, id);
    // the failed primaries (FUN_00108020: a failure that isn't the squad's death)
    let failed: Vec<String> = if selector == 1 || selector == 2 {
        campaign.objectives.iter().filter(|o| o.primary && campaign.flags.value(&[o.path.as_slice(), &[h("state")]].concat()).is_some_and(|v| v.as_int() < 0))
            .map(|o| format!("{}{}", s(game, o.text), s(game, S_FAILED_SUFFIX))).collect()
    } else {
        vec![]
    };
    let moved = if failed.is_empty() { 0.0 } else { (failed.len() as f32 - 1.0) * 16.0 + 5.0 };
    // the objectives' lists and their status column (FUN_00108430 .. FUN_00108950)
    let list = |primary: bool| -> (String, String) {
        let (mut names, mut status) = (vec![], vec![]);
        for o in campaign.objectives.iter().filter(|o| o.primary == primary) {
            let p = |k: &str| [o.path.as_slice(), &[h(k)]].concat();
            if !campaign.flags.value(&p("enabled")).is_some_and(|v| v.as_bool()) {
                continue;
            }
            let state = campaign.flags.value(&p("state")).map_or(0, |v| v.as_int());
            let complete = state > 0;
            names.push(format!("{}{}", if complete { "^c0" } else { "^c1" }, s(game, o.text)));
            status.push(if complete {
                format!("^c0{}", s(game, S_PLUS).replacen("%d", &((o.cash as f32 * scale) as i32).to_string(), 1))
            } else if primary || state < 0 {
                format!("^c1{}", s(game, S_FAILED))
            } else {
                format!("^c0{}", s(game, S_INCOMPLETE))
            });
        }
        (names.join("\n"), status.join("\n"))
    };
    let (primary_names, primary_status) = list(true);
    let (secondary_names, secondary_status) = list(false);
    // the cash entries (FUN_00108c60, FUN_00108de0): above 0 the awards, below the penalties
    let label = |game: &Game, key: u32| game.strings.get(&key).cloned().unwrap_or_else(|| format!("h_{key:08x}"));
    let entries = |above: bool| -> (String, String) {
        let picked: Vec<_> = campaign.cash.entries.iter().filter(|e| if above { e.sum > 0.0 } else { e.sum < 0.0 }).collect();
        (picked.iter().map(|e| s(game, S_TIMES).replacen("%d", &e.count.to_string(), 1).replacen("%s", &label(game, e.key), 1)).collect::<Vec<_>>().join("\n"),
         picked.iter().map(|e| if above { format!("^c0{}", s(game, S_PLUS).replacen("%d", &(e.sum as i32).to_string(), 1)) } else {
             format!("^c1{}", s(game, S_MINUS).replacen("%d", &((-e.sum) as i32).to_string(), 1))
         }).collect::<Vec<_>>().join("\n"))
    };
    let (award_names, award_amounts) = entries(true);
    let (penalty_names, penalty_amounts) = entries(false);
    // the icons (success only), in slot order
    let difficulty = campaign.difficulty;
    let variant = if difficulty < NORMAL_DIFFICULTY { 0 } else if difficulty > NORMAL_DIFFICULTY { 2 } else { 1 };
    // the DNA found on the level (FUN_00108360 through 0x83110: its character's name, take12's
    // "Confed Marine", + " DNA"; the DNA canisters the squad took, play_pickups.rs `DnaFound`),
    // else "No DNA Found"
    let dna: Option<u32> = found.name(game);
    let icon = |name: u32| -> Option<u32> {
        if !success {
            return None;
        }
        match name {
            I_ICON_OBJECTIVES => Some(ICON_OBJECTIVES[variant]),
            I_ICON_CASH => (n.earned >= n.max).then_some(ICON_CASH[variant]),
            I_ICON_DNA => dna.map(|_| ICON_DNA),
            _ => None,
        }
    };

    let (root, screen) = root(&mut commands, "end screen", MENU_Z);
    let icons_atlas = game.texture_rgba(ICON12_ATLAS).map(|(w, hgt, px)| images.add(Image::new(
        bevy::render::render_resource::Extent3d { width: w, height: hgt, depth_or_array_layers: 1 }, bevy::render::render_resource::TextureDimension::D2, px,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::default())));
    // which page each item is on (the three buttons' buddy-controls; the rest on every page)
    let pages: Vec<Vec<u32>> = data.items.iter().filter_map(|i| match &i.kind { ItemKind::Button { buddies, .. } => Some(buddies.clone()), _ => None }).collect();
    let page_of = |name: u32| pages.iter().position(|p| p.contains(&name));
    let mut out = EndMenu { open: true, root: Some(root), selector, ..default() };
    for item in &data.items {
        let style = game.menus.styles.get(&item.style).cloned().unwrap_or_default();
        let dy = if MOVED_BY_FAILED.contains(&item.name) { moved } else { 0.0 };
        let nodes: Vec<Entity> = match &item.kind {
            ItemKind::Text(id) => {
                let count = |format: &str, target: i32, step: i32, of: Option<i32>| (format.to_string(), target, step, of);
                let (text, counting) = match item.name {
                    I_TITLE => (s(game, TITLES[title_of(selector)]), None),
                    I_OBJECTIVES => (String::new(), Some(count(&s(game, S_OF), n.done, COUNT_STEP, Some(n.total)))),
                    I_CASH => (String::new(), Some(count(&s(game, S_CASH_OF), n.earned.min(n.max), n.max, Some(n.max)))),
                    I_LOST => (String::new(), Some(count(&s(game, S_COUNT), n.lost, COUNT_STEP, None))),
                    I_DNA => (dna.map_or_else(|| s(game, S_NO_DNA), |d| format!("{}{}", label(game, d), s(game, S_DNA))), None),
                    I_FAILED => (failed.join("\n"), None),
                    I_PRIMARY => (primary_names.clone(), None),
                    I_PRIMARY_STATUS => (primary_status.clone(), None),
                    I_SECONDARY => (secondary_names.clone(), None),
                    I_SECONDARY_STATUS => (secondary_status.clone(), None),
                    I_AWARDS => (s(game, S_PLUS).replacen("%d", &n.awards.to_string(), 1), None),
                    I_PENALTIES => (s(game, S_MINUS).replacen("%d", &n.penalties.to_string(), 1), None),
                    I_AWARD_LIST => (award_names.clone(), None),
                    I_AWARD_AMOUNTS => (award_amounts.clone(), None),
                    I_PENALTY_LIST => (penalty_names.clone(), None),
                    I_PENALTY_AMOUNTS => (penalty_amounts.clone(), None),
                    _ => (s(game, *id), None),
                };
                // (a count starts at its value at 0 s: one line to write its numbers into)
                let text = counting.as_ref().map_or(text, |(format, target, step, of)| count_text(format, counted(0.0, *target, *step), *of));
                let nodes = text_item(&mut commands, screen, data.at, item, &style, &text, None, dy);
                if let (Some((format, target, step, of)), Some(&node)) = (counting, nodes.last()) {
                    out.counts.push(Count { node, format, target, step, of });
                }
                nodes
            }
            ItemKind::Picture { piece: Some(_), .. } => match icon(item.name).and_then(|t| picture(&mut commands, screen, game, &mut images, data.at, item, t)) {
                Some(e) => {
                    commands.entity(e).insert(Visibility::Hidden);
                    out.icons.push(e);
                    vec![e]
                }
                None => vec![],
            },
            ItemKind::Legend { button, label: word } => {
                let word = if item.name == I_LEGEND_A { s(game, A_WORDS[selector]) } else { s(game, *word) };
                legend(&mut commands, screen, &icons_atlas, game, data.at, item, &style, *button, &word)
            }
            _ => vec![],
        };
        if let Some(p) = page_of(item.name) {
            out.pages[p].extend(nodes);
        }
    }
    for p in 1..3 {
        for &e in &out.pages[p] {
            commands.entity(e).insert(Visibility::Hidden);
        }
    }
    out.presses = read_presses();
    *menu = out;
    // 0x106ef0: the cutscene bit; on success the results saved (the status line: todo/28-tutorial/
    // take12's three lines, kept as the take has them, whatever is written: its "Saving..."
    // 358.4-360.4 s is the code's 0x7ee90 (1 s) and FUN_0007ba50 (0.5 s), the half second held to 1 s
    // while "Saving Campaign..." waits behind it: FUN_000fdfa0's cut, play_mission.rs `CUT_SECS`, #740)
    // and, at FUN_00106d10's end, the session's mission end (0x7ec40): the campaign saved for the next
    // mission's first zone (play_campaign_saves.rs `mission_end`, #741), then, only when it wrote
    // (0x7ece3), the DNA unlocks (FUN_0007ba50, play_unlocks.rs); none for a level no mission's zone is
    // (no mission to end: an empty level would read as the last mission's end and mark the campaign
    // finished); FUN_001092e0: the end camera, the letterbox in at once, a 1 s fade from black
    script::set_cutscene(true);
    if success {
        // (Reloaded's own: the mission's end save keeps the character in control as the last played,
        // unless it is a joined extra marine: then the mission's leader stays, so the next mission
        // starts as tex)
        campaign.controlled(player.kind);
        // (#742: the mission's result goes into the campaign's flags before its end saves them:
        // the best and max scores, then the medals this difficulty earned, the DNA and the
        // no-loss run; FUN_00106d10's save at 0x7ec40 follows it)
        let difficulty = campaign.difficulty;
        campaign.record_mission_results(mode.mission, n.earned, n.max as i32, difficulty, dna.is_some(), n.lost == 0, mode.clock);
        for (text, secs) in [(S_SAVING, 1.0), (S_SAVING, 1.0), (S_SAVING_CAMPAIGN, 1.0)] {
            console.say(&s(game, text), secs);
        }
        let here = game.missions.missions.iter().find(|m| m.id == mode.mission).and_then(|m| m.zones.get(mode.zone)).map(|z| z.file.clone());
        if let Some(here) = here {
            let (_, wrote) = super::super::campaign_saves::mission_end(&mut campaign, &game.missions, &game.default_flags, unlocks.saves(), &here);
            if wrote {
                unlocks.save("the mission's end (0x7ec40, from FUN_00106d10)", mode.clock);
            }
        }
    }
    cutscenes.end_view(mode.end_camera);
    fade.start(1.0, false);
    if mode.log {
        println!("t {:.2}: end screen: {} (selector {selector}): objectives {} / {}, cash ${} / ${} (awards {}, penalties {}), operatives lost {}",
                 mode.clock, s(game, TITLES[title_of(selector)]), n.done, n.total, n.earned, n.max,
                 n.awards, n.penalties, n.lost);
    }
}

/// The title of a selector (0x1073c0): MISSION SUCCESSFUL for 0, SQUAD KILLED for 3, MISSION FAILED
/// for 1 and 2.
fn title_of(selector: usize) -> usize {
    match selector {
        0 => 0,
        3 => 1,
        _ => 2,
    }
}

/// The title the end screen would show for a level-over (the map editor's banner, #616: the end
/// screen itself never opens in a test session): MISSION SUCCESSFUL (selector 0) when
/// `success`, else MISSION FAILED (a level-over is never the squad's death there: #615).
pub(crate) fn level_over_title(game: &bf_viewer::bf::character::Game, success: bool) -> String {
    string(game, TITLES[title_of(if success { 0 } else { 1 })])
}

/// BF_END_PRESS's presses (see the module notes).
fn read_presses() -> Vec<(Press, f32)> {
    let Ok(v) = std::env::var("BF_END_PRESS") else { return vec![] };
    v.split([';', ',']).filter_map(|e| {
        let (b, at) = e.trim().split_once('@')?;
        let b = match b.trim().to_ascii_lowercase().as_str() { "a" => Press::A, "b" => Press::B, "x" => Press::X, "y" => Press::Y, _ => return None };
        Some((b, at.trim().parse().ok()?))
    }).collect()
}

/// The end screen's update (0x107720): its clocks (FUN_001090e0: the icons one every 0.5 s, each
/// with its sound, the numbers counting for 10 s), then the tick while they count, and the clocks
/// to their ends once they're done (see the module notes). Under the box none of it runs and the
/// tick is held.
#[allow(clippy::too_many_arguments)]
fn animate(mut commands: Commands, time: Res<Time<Real>>, game: Res<GameData>, mut sounds: Sounds, mut menu: ResMut<EndMenu>,
           mut texts: Query<&mut fonts::RecordText>, mut vis: Query<&mut Visibility>, mut voices: Query<&mut Voice>, sinks: Query<&AudioSink>,
           mut playback: Query<&mut PlaybackSettings>) {
    if !menu.open {
        return;
    }
    let dt = if std::env::var("BF_CAPTURE").is_ok() { capture_step() } else { time.delta_secs().min(0.1) };
    menu.up += dt;
    let up = menu.up;
    let log = std::env::var("BF_SOUND_LOG").is_ok();
    // the box over it: the update stands (0x1006f0 calls 0x107720 only while the menu's +0x28 bit 1
    // is set, which 0xfe7d0 clears under a box), and the tick with it, as the box's sound pause
    // holds every voice (FUN_001824e0; take10's tick cut 0.11 s after the B), till Back gives the
    // pause back (0x100c00: the code's, no take has a Back)
    let boxed = menu.confirm.is_some();
    if boxed != menu.held {
        menu.held = boxed;
        let how = menu.tick.voice().map(|v| hold(v, boxed, &sinks, &mut playback));
        if log && menu.tick != Tick::Off {
            println!("end screen +{up:5.2} s: the tick {} ({})", if boxed { "held under the box" } else { "goes on after Back" },
                     how.as_deref().unwrap_or("no voice"));
        }
    }
    if boxed {
        return;
    }
    if menu.icons_t < ICONS_FOR {
        menu.icons_t += dt;
    }
    if menu.count_t < COUNT_FOR {
        menu.count_t += dt;
    }
    let shown = ((menu.icons_t / ICON_EVERY) as usize).min(menu.icons.len());
    // each icon's sound as it shows (FUN_001090e0 at 0x109143), on whatever page: a finished count
    // shows them all at once, each with its own
    while menu.heard < shown {
        play(&mut commands, &game.0, &mut sounds, SND_ICON, false, "award icon", up);
        menu.heard += 1;
    }
    for (k, &e) in menu.icons.iter().enumerate() {
        // (an icon on another page than the summary stays hidden: they're all on it)
        if k < shown && menu.page == 0 {
            if let Ok(mut v) = vis.get_mut(e) {
                if *v != Visibility::Inherited {
                    *v = Visibility::Inherited;
                }
            }
        }
    }
    let t = menu.count_t;
    for c in &menu.counts {
        let text = count_text(&c.format, counted(t, c.target, c.step), c.of);
        if let Ok(mut r) = texts.get_mut(c.node) {
            if r.text != text {
                r.text = text;
            }
        }
    }
    // the tick (0x107740 on): made and looping while any number counts, released once none does
    let counting = still_counting(&menu.counts, t);
    let own = game.0.sounds.params(SND_TICK).map_or(1.0, |p| p.volume);
    match menu.tick {
        Tick::Off if counting => {
            menu.tick = Tick::On(play(&mut commands, &game.0, &mut sounds, SND_TICK, true, "count's tick", up));
        }
        Tick::On(v) if !counting => {
            menu.tick = Tick::Released(v, 0.0);
            if log {
                println!("end screen +{up:5.2} s: the numbers are counted: the tick released over {TICK_RELEASE:.3} s");
            }
        }
        Tick::Released(v, gone) => {
            let gone = gone + dt;
            if gone >= TICK_RELEASE {
                if let Some(v) = v {
                    commands.entity(v).try_despawn();
                }
                menu.tick = Tick::Off;
                if log {
                    println!("end screen +{up:5.2} s: the tick's release is over{}", v.map_or(String::new(), |v| format!(": voice {v} despawned")));
                }
            } else {
                if let Some(mut voice) = v.and_then(|v| voices.get_mut(v).ok()) {
                    voice.own = released(own, gone);
                    if log {
                        println!("end screen +{up:5.2} s: the tick's release +{gone:.3} s: own {:.5} ({:+.1} dB)", voice.own,
                                 20.0 * (voice.own / own).log10());
                    }
                }
                menu.tick = Tick::Released(v, gone);
            }
        }
        _ => {}
    }
    // every number done before the clocks' ends: the clocks to their ends (0x10776a), so the icons
    // still to come show on the next update and A, X and Y have no count left to finish
    if !counting && (menu.icons_t < ICONS_FOR || menu.count_t < COUNT_FOR) {
        menu.icons_t = menu.icons_t.max(ICONS_FOR);
        menu.count_t = menu.count_t.max(COUNT_FOR);
    }
}

/// A frame's keys and clicks just pressed, cleared (they stay held): what the end screen took is
/// not also the demo's own.
fn clear_keys_and_clicks(keys: &mut ButtonInput<KeyCode>, mouse: &mut ButtonInput<MouseButton>) {
    let pressed: Vec<KeyCode> = keys.get_just_pressed().copied().collect();
    for k in pressed {
        keys.clear_just_pressed(k);
    }
    let clicked: Vec<MouseButton> = mouse.get_just_pressed().copied().collect();
    for b in clicked {
        mouse.clear_just_pressed(b);
    }
}

/// Take the frame's presses off the game: a key, a click or a pad button just pressed is cleared,
/// so what the end screen took is not also the demo's own (a click's fire, `back_to_menu`).
pub(crate) fn clear_presses(keys: &mut ButtonInput<KeyCode>, mouse: &mut ButtonInput<MouseButton>, pads: &mut Query<&mut Gamepad>) {
    clear_keys_and_clicks(keys, mouse);
    for mut g in pads.iter_mut() {
        let down: Vec<GamepadButton> = g.digital().get_just_pressed().copied().collect();
        for b in down {
            g.digital_mut().clear_just_pressed(b);
        }
    }
}

/// The end screen's and the box's buttons, with their sounds (see the module notes), as soon as
/// the frame's input is in: the frame's presses are theirs.
#[allow(clippy::too_many_arguments)]
fn input(mut commands: Commands, mut menu: ResMut<EndMenu>, mut keys: ResMut<ButtonInput<KeyCode>>, mut mouse: ResMut<ButtonInput<MouseButton>>,
         mut pads: Query<&mut Gamepad>, mut game: ResMut<GameData>, mut images: ResMut<Assets<Image>>, mut mode: ResMut<MissionMode>, current: Res<CurrentMap>,
         mut next: ResMut<NextState<AppState>>, mut vis: Query<&mut Visibility>, mut fade: ResMut<Fade>, mut sounds: Sounds) {
    if !menu.open || menu.root.is_none() {
        return;
    }
    // a choice waits for its fade (Clone Squad's): the menu is gone and takes no press, but the
    // frame's presses are still not the game's: they reach no reader of the game's (a Backspace,
    // a click), with no quit box (#266's review)
    if menu.leaving {
        clear_presses(&mut keys, &mut mouse, &mut pads);
        return;
    }
    let pad = |b: GamepadButton| pads.iter().any(|g| g.just_pressed(b));
    let mut press = if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space]) || pad(GamepadButton::South) {
        Some(Press::A)
    } else if keys.any_just_pressed([KeyCode::Escape, KeyCode::Backspace]) || pad(GamepadButton::East) {
        Some(Press::B)
    } else if keys.just_pressed(KeyCode::KeyR) || pad(GamepadButton::West) {
        Some(Press::X)
    } else if keys.just_pressed(KeyCode::KeyQ) || pad(GamepadButton::North) {
        Some(Press::Y)
    } else {
        None
    };
    // BF_END_PRESS: the next one due
    if press.is_none() && menu.presses.first().is_some_and(|p| menu.up >= p.1) {
        press = Some(menu.presses.remove(0).0);
    }
    // (the frame's presses are the menu's)
    clear_presses(&mut keys, &mut mouse, &mut pads);
    let Some(press) = press else { return };
    let log = mode.log;
    let up = menu.up;
    // the box: A goes on, B back to the end screen, neither with a sound (take10's A at 226.43 s)
    if let Some((node, ask)) = menu.confirm {
        match press {
            Press::A => {
                if log {
                    println!("end screen: {ask:?} accepted");
                }
                menu.open = false;
                let to = if ask == Ask::Quit { Go::Quit } else { Go::ReplayMission };
                go(&mut commands, &mut next, &game.0, &mode, &current.0, to);
            }
            Press::B => {
                commands.entity(node).despawn();
                menu.confirm = None;
                if let Some(Ok(mut v)) = menu.root.map(|r| vis.get_mut(r)) {
                    *v = Visibility::Inherited;
                }
            }
            _ => {}
        }
        return;
    }
    // A's and X's own sound first (0x107514, 0x10785b: e16's alone), and A's select, its button's
    // menu_selection_made once the A is taken (0x1096f0: whatever A does, finish or go on)
    if matches!(press, Press::A | Press::X) {
        play(&mut commands, &game.0, &mut sounds, SND_PRESS, false, "A and X press", up);
    }
    if press == Press::A {
        play(&mut commands, &game.0, &mut sounds, SND_SELECT, false, "A's select", up);
    }
    // A, X and Y finish a count still running first (FUN_001091f0, then FUN_001090e0 with 1 s: the
    // icons still to come show, `animate`); A and X then stop there, Y turns the page all the same
    // (0x1079a5). B doesn't (0x107010)
    let counting = menu.icons_t < ICONS_FOR || menu.count_t < COUNT_FOR;
    if counting && press != Press::B {
        menu.icons_t = ICONS_FOR;
        menu.count_t = COUNT_FOR;
        if log {
            println!("end screen: {press:?} finishes the count");
        }
    }
    match press {
        Press::A | Press::X if counting => {}
        Press::A => {
            let to = match menu.selector { 0 => Go::Continue, 3 => Go::CloneSquad, 2 => Go::ReplayChapter, _ => Go::ReplayMission };
            if log {
                println!("end screen: A: {to:?}");
            }
            if to == Go::CloneSquad {
                // FUN_00085200's case 3 closes the menus (its +0x1c), sets the mode's restart bit and
                // starts the 1 s fade to black (ECX 1) that the restart (FUN_00089da0) waits for:
                // the level stays in play, so take05 shows the end view darken (33.3 to 0.06 mean
                // luma in 1.05 s) with the menu gone. The other choices' fades are never seen in the
                // takes (take12's Continue, take10's Quit: a cut to black in a frame; why is open,
                // play_mission.rs's notes).
                menu.leaving = true;
                if let Some(Ok(mut v)) = menu.root.map(|r| vis.get_mut(r)) {
                    *v = Visibility::Hidden;
                }
                fade.start(CHOICE_FADE, true);
                mode.pending = Some(to);
                if log {
                    println!("end screen: the menu closes and the view fades to black for {CHOICE_FADE} s, then the zone restarts");
                }
            } else {
                menu.open = false;
                go(&mut commands, &mut next, &game.0, &mode, &current.0, to);
            }
        }
        Press::Y => {
            // 0x107960: the next page, with its scroll sound (0x107a08)
            play(&mut commands, &game.0, &mut sounds, SND_PAGE, false, "page scroll", up);
            let (from, to) = (menu.page, (menu.page + 1) % 3);
            for (p, want) in [(from, Visibility::Hidden), (to, Visibility::Inherited)] {
                for &e in &menu.pages[p] {
                    if let Ok(mut v) = vis.get_mut(e) {
                        *v = want;
                    }
                }
            }
            // (the icons are on the summary: shown again with it only once they've come)
            if to == 0 {
                let shown = ((menu.icons_t / ICON_EVERY) as usize).min(menu.icons.len());
                for (k, &e) in menu.icons.iter().enumerate() {
                    if let Ok(mut v) = vis.get_mut(e) {
                        *v = if k < shown { Visibility::Inherited } else { Visibility::Hidden };
                    }
                }
            }
            menu.page = to;
            if log {
                println!("end screen: Y: page {}", to + 1);
            }
        }
        Press::X | Press::B => {
            let ask = if press == Press::B { Ask::Quit } else { Ask::Replay };
            if let Some(node) = confirm_box(&mut commands, &mut game.0, &mut images, if ask == Ask::Quit { S_QUIT_ASK } else { S_RESTART_ASK }) {
                if let Some(Ok(mut v)) = menu.root.map(|r| vis.get_mut(r)) {
                    *v = Visibility::Hidden;
                }
                menu.confirm = Some((node, ask));
                if log {
                    println!("end screen: {press:?}: the box asks {ask:?}");
                }
            }
        }
    }
}

/// The panel's pictures of a 272 x 204 menu at BOX_AT (the message box's and the pause menu's:
/// the picture set h_e78d23b5, the top band, the body and the bottom band, drawn in the item's
/// order, each piece at its place and size in its own colour and alpha).
pub(crate) fn pictures(commands: &mut Commands, screen: Entity, game: &mut Game, images: &mut Assets<Image>, data: &GameMenu) {
    for item in &data.items {
        let ItemKind::Picture { set, .. } = &item.kind else { continue };
        for pc in game.menus.pictures.get(set).cloned().unwrap_or_default() {
            let Some((w, hgt, px)) = game.texture_rgba(pc.texture) else { continue };
            let image = images.add(Image::new(bevy::render::render_resource::Extent3d { width: w, height: hgt, depth_or_array_layers: 1 },
                                              bevy::render::render_resource::TextureDimension::D2, px,
                                              bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::default()));
            let corner = BOX_AT + item.at + pc.at;
            let size = if pc.stretched { pc.size } else { Vec2::new(w as f32, hgt as f32) };
            let tint = Color::srgba_u8(pc.color[0], pc.color[1], pc.color[2], pc.color[3]);
            commands.spawn((hud::at(corner.x, corner.y, size.x, size.y), ImageNode { flip_y: !pc.flipped, ..ImageNode::new(image) }.with_color(tint), ChildOf(screen)));
        }
    }
}

/// The message box (h_0ec41ef2 at BOX_AT): its frame (the picture set h_e78d23b5), "Attention",
/// the question (the string `question`, which the menu system's +0x38 is given as its message:
/// the end screen's two, and the pause menu's five, play_pause_menu.rs), A Accept and B Back.
/// Returns its root node.
pub(crate) fn confirm_box(commands: &mut Commands, game: &mut Game, images: &mut Assets<Image>, question: u32) -> Option<Entity> {
    let data: GameMenu = game.menus.menus.get(&BOX_MENU).cloned()?;
    let (root, screen) = root(commands, "end screen box", MENU_Z + 1);
    let icons_atlas = game.texture_rgba(ICON12_ATLAS).map(|(w, hgt, px)| images.add(Image::new(
        bevy::render::render_resource::Extent3d { width: w, height: hgt, depth_or_array_layers: 1 }, bevy::render::render_resource::TextureDimension::D2, px,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::default())));
    let question = string(game, question);
    // the pictures first, then the texts and legends
    pictures(commands, screen, game, images, &data);
    for item in &data.items {
        let style = game.menus.styles.get(&item.style).cloned().unwrap_or_default();
        match &item.kind {
            ItemKind::Text(_) => {
                // "Title" has no style, so it keeps the item constructor's colours (FUN_000ee640:
                // +0x2d normal 0xffe6b4b4) and has no shadow (its +0x94 stays 0, FUN_0010a420 draws
                // none). The menu's colours are four bytes R, G, B, A in memory (the style parser
                // copies a `color-normal`'s four bytes as they come, FUN_0019a780;
                // FUN_0010a420 swaps R and B for the text renderer), so the dword is (180, 180, 230):
                // the lavender the pause menu's takes measure, 175-178 181-182 239-241 (todo/40 spec
                // 6: take01 27.0 s, take05 8.0 s, take06 10.0 s, whose OPTIONS title reads 3 higher),
                // with no shadow in the frames (take01 27.0 s zoomed). It was the menus' light
                // blue with a black shadow, a guess (#226). The body font at 16 points. The question
                // is in its style's normal colour, not a static text's disabled grey (take10 at
                // 215 s: 153 209 251; the code sets its text: read from the footage)
                let (text, style, colours) = if item.name == h("Title") {
                    (string(game, S_ATTENTION), MenuStyle { font: Some((0, 16.0)), color: Some([180, 180, 230, 255]), edge: None, ..default() }, None)
                } else {
                    let normal = style.color.map(|c| vec![Color::srgba_u8(c[0], c[1], c[2], c[3])]);
                    (question.clone(), style, normal)
                };
                text_item(commands, screen, BOX_AT, item, &style, &text, colours, 0.0);
            }
            ItemKind::Legend { button, label } => {
                let word = string(game, *label);
                legend(commands, screen, &icons_atlas, game, BOX_AT, item, &style, *button, &word);
            }
            _ => {}
        }
    }
    Some(root)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// take12's cash counting from 0 to 2040 of 5040 (504 a second) and take05's down to -3000.
    #[test]
    fn counts_as_the_takes() {
        assert_eq!(counted(0.1, 2040, 5040), 50);
        assert_eq!(counted(4.0, 2040, 5040), 2016);
        assert_eq!(counted(5.0, 2040, 5040), 2040);
        assert_eq!(counted(0.2, -3000, 5040), -100);
        assert_eq!(counted(10.0, -3000, 5040), -3000);
        // the objectives: 20 a 10 s, so 2 by 1 s
        assert_eq!(counted(0.6, 2, 20), 1);
        assert_eq!(counted(1.0, 2, 20), 2);
    }

    /// The tick stops once every number is counted (FUN_00107e90's flags): take12's cash, $2040 of
    /// $5040, is done at 4.048 s of the count (two objectives by 1 s), take05's $-3000 at 5.952 s;
    /// with nothing to count it never starts.
    #[test]
    fn the_tick_stops_when_the_numbers_are_counted() {
        let count = |target: i32, step: i32| Count { node: Entity::PLACEHOLDER, format: String::new(), target, step, of: None };
        let take12 = [count(2, COUNT_STEP), count(2040, 5040), count(0, COUNT_STEP)];
        assert!(still_counting(&take12, 0.1));
        assert!(still_counting(&take12, 4.04), "the cash at 2036");
        assert!(!still_counting(&take12, 4.05), "the cash at 2040");
        let take05 = [count(0, COUNT_STEP), count(-3000, 5040), count(0, COUNT_STEP)];
        assert!(still_counting(&take05, 5.95));
        assert!(!still_counting(&take05, 5.96));
        assert!(!still_counting(&[count(0, COUNT_STEP), count(0, 5040), count(0, COUNT_STEP)], 0.0));
    }

    /// The tick's release: its own volume at the stop, down linearly in dB to -60 dB at 0.192 s
    /// (take12's -28.6 dB 0.095 s after its stop is -29.7 here), and no lower after.
    #[test]
    fn the_tick_releases_over_its_fade_out() {
        let db = |gone: f32| 20.0 * released(1.0, gone).log10();
        assert!((TICK_RELEASE - 0.192).abs() < 1e-6);
        assert_eq!(released(0.5, 0.0), 0.5);
        assert!((db(0.095) + 29.7).abs() < 0.1, "{}", db(0.095));
        assert!((db(TICK_RELEASE) + 60.0).abs() < 1e-3);
        assert!((db(1.0) + 60.0).abs() < 1e-3);
    }

    /// The menu's presses are taken off the game, also while a choice waits for its fade (Clone
    /// Squad's: #266's review): a Backspace just pressed (what `back_to_menu` reads in `Update`)
    /// and a click are no longer just pressed once cleared, and the key stays held.
    #[test]
    fn the_menus_presses_are_taken_off_the_game() {
        let mut keys = ButtonInput::<KeyCode>::default();
        let mut mouse = ButtonInput::<MouseButton>::default();
        keys.press(KeyCode::Backspace);
        keys.press(KeyCode::Enter);
        mouse.press(MouseButton::Left);
        assert!(keys.just_pressed(KeyCode::Backspace));
        clear_keys_and_clicks(&mut keys, &mut mouse);
        assert!(!keys.just_pressed(KeyCode::Backspace) && !keys.just_pressed(KeyCode::Enter) && !mouse.just_pressed(MouseButton::Left));
        assert!(keys.pressed(KeyCode::Backspace), "the key is still down");
    }
}
