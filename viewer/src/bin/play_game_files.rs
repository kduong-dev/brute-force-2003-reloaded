//! The game's files at the start (#762, viewer/docs/game-files.md): `check`, which `main` makes
//! before anything is read, and the screen a player gets when the files aren't there.
//!
//! Where they're looked for is the lib's (bf_viewer::game_dir: BF_DATA_DIR, `game\data` beside the
//! exe, then the developers' places). When no place has them:
//!  * **a run with no screen for a player** (a test run, play_settings.rs `test_run`: BF_CAPTURE,
//!    BF_BACKGROUND, the BF_TEST_* and BF_MENU_* hooks ...; a run that starts a map straight away,
//!    BF_MAP, `--test` or `--edit`; the prompt sheet) prints what is missing on the console and exits
//!    with 1, before its window opens;
//!  * **a player's run** (the front end first, no test marker) opens its window as always, and when
//!    the boot thread finds no files (play_menu.rs `start_boot`), `finish_boot` puts this screen in
//!    the boot screen's place: the message in Bevy's default font (the game's fonts are in
//!    common.tgz) on black, on the console too, until Esc or the window's close.
//!
//! A data folder that's there but doesn't read (`Game::load` fails) is said the same way, a test run
//! exiting with 1 where it finds out (`main`, or `finish_boot` for the front end's). A copy that has
//! common.tgz and lacks another part Reloaded reads (default.xbe, the sound banks, the English
//! voices, the levels: `game_dir::gaps`) starts, with a line on the console for each.
//!
//! No system of its own: `finish_boot` (Update, in the boot state) puts the screen up and reads Esc
//! on it (`wait`), so every schedule's order is the one Reloaded had without it (BF_SCHEDULE_DUMP,
//! play_determinism.rs).
//!
//! Test hook: `BF_MISSING_SHOT=<file.png>` puts the screen up in a test run too (with BF_BACKGROUND,
//! so an agent's run doesn't take the focus), saves it once it's laid out and quits: a run of the
//! front end (play_menu.rs `wanted`: no BF_MAP, and no BF_CAPTURE or other map hook unless with
//! BF_MENU_PRESS) and no files (BF_DATA_DIR naming a folder without them, or the exe copied to a
//! folder that has none). It doesn't make a run a test run of its own, so a player-style
//! run (BF_SETTINGS=none) can save its screen.

use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy::text::LineBreak;
use bf_viewer::game_dir::{self, Kind, Trouble};

use super::settings;

/// `BF_MISSING_SHOT`: the file the missing-data screen is saved to, after which the run quits.
pub const SHOT_HOOK: &str = "BF_MISSING_SHOT";
/// The screen's frame `BF_MISSING_SHOT` saves: its text is laid out and drawn by then (Reloaded's
/// own margin, as play_menu.rs `shot`'s for BF_MENU_SHOT).
const SHOT_FRAME: u32 = 10;
/// The screen's frame a `BF_MISSING_SHOT` run quits at: 20 after the shot, for its read-back (the
/// menu's BF_MENU_SHOT waits the same, play_menu.rs `shot`).
const SHOT_QUIT: u32 = 30;
/// Where the message starts from the left of the front end's 640 x 480 screen (play_menu.rs `SCREEN`,
/// scaled to the window by `fit`): Reloaded's own layout.
const LEFT: f32 = 40.0;
/// Where the message starts from the screen's top: Reloaded's own layout.
const TOP: f32 = 36.0;
/// The message's width (640 - 2 x `LEFT`): its sentences and paths wrap there.
const WIDTH: f32 = 560.0;
/// The space between two lines of the message (640 x 480 units): Reloaded's own.
const GAP: f32 = 7.0;
/// A path's and a place's indent (640 x 480 units): Reloaded's own.
const INDENT: f32 = 16.0;
/// The quit line under the message (Reloaded's own words).
const QUIT: &str = "Press Esc, or close this window, to quit.";

/// The screen is up (`show`): the frames it has been up for.
#[derive(Resource)]
struct Shown {
    frames: u32,
}

/// A line's look: its size (640 x 480 units: Bevy's default font, FiraMono, at 12 fits about 77
/// letters in `WIDTH`, and the title's 48 at 18), its colour, its indent and where it may break.
/// The colours are the front end's (menu.md): a selected word's 215 236 251 for the title, the
/// descriptions' 153 209 251 for the sentences, white for the paths, and a grey of Reloaded's own
/// (120 140 155) for the details. Paths and places break at any letter (a path has no spaces to
/// break at), sentences between words; a path and a place are indented, so a line they wrap onto is
/// too.
fn style(kind: Kind) -> (f32, Color, f32, LineBreak) {
    let grey = Color::srgb_u8(120, 140, 155);
    match kind {
        Kind::Title => (18.0, Color::srgb_u8(215, 236, 251), 0.0, LineBreak::WordBoundary),
        Kind::Text => (12.0, Color::srgb_u8(153, 209, 251), 0.0, LineBreak::WordBoundary),
        Kind::Path => (12.0, Color::WHITE, INDENT, LineBreak::AnyCharacter),
        Kind::Note => (11.0, grey, 0.0, LineBreak::AnyCharacter),
        Kind::Place => (11.0, grey, INDENT, LineBreak::AnyCharacter),
    }
}

/// Whether this run shows a player the screen when the files aren't there: a run of the front end
/// (`menu_first`, play.rs `main`) that isn't a test run (play_settings.rs `test_run`), or one with
/// BF_MISSING_SHOT. Anything else has no screen to wait on: it says what is missing and exits.
pub fn screen_wanted(menu_first: bool) -> bool {
    menu_first && (std::env::var_os(SHOT_HOOK).is_some() || settings::test_run(&settings::Env::current()).is_none())
}

/// `main`'s check, before anything is read: a run that can't find the files and has no screen for a
/// player (`screen_wanted`) says what is missing and exits with 1; a player's run goes on (its boot
/// finds the same and shows it). A copy that's found but lacks a part says which, a line each.
pub fn check(menu_first: bool) {
    match game_dir::find() {
        Ok(data) => {
            for gap in game_dir::gaps(&data) {
                eprintln!("game files: the copy in {} has no {}: Reloaded goes on without {}", game_dir::shown(&data.join("..")), gap.name, gap.without);
            }
        }
        Err(missing) if !screen_wanted(menu_first) => fail(&Trouble::Missing(missing)),
        Err(_) => {}
    }
}

/// Says `trouble` on the console and ends the run with 1 (`std::process::exit`: a test run waits on
/// nothing).
pub fn fail(trouble: &Trouble) -> ! {
    trouble.print();
    std::process::exit(1)
}

/// The trouble of a data folder that's there and didn't read, `error` being `load_game`'s.
pub fn unreadable(error: String) -> Trouble {
    Trouble::Unreadable { data: super::data_dir(), error }
}

/// The screen, on `screen` (play_menu.rs `Ui::screen`, the front end's 640 x 480 scaled to the window;
/// the boot screen's pictures taken off it first), a line of text each (`Trouble::lines`, then
/// `QUIT`); and the message on the console.
pub fn show(world: &mut World, screen: Entity, trouble: &Trouble) {
    trouble.print();
    let panel = world.spawn((Node {
        position_type: PositionType::Absolute, left: Val::Px(LEFT), top: Val::Px(TOP), width: Val::Px(WIDTH),
        flex_direction: FlexDirection::Column, row_gap: Val::Px(GAP), ..default()
    }, ChildOf(screen))).id();
    for (kind, text) in trouble.lines().into_iter().chain([(Kind::Note, QUIT.to_string())]) {
        let (size, colour, indent, breaks) = style(kind);
        world.spawn((Text::new(text), TextFont { font_size: size, ..default() }, TextColor(colour), TextLayout::new_with_linebreak(breaks),
                     Node { margin: UiRect::left(Val::Px(indent)), ..default() }, ChildOf(panel)));
    }
    world.insert_resource(Shown { frames: 0 });
}

/// While the screen is up (each frame, from play_menu.rs `finish_boot`): Esc quits, and with
/// BF_MISSING_SHOT the screen is saved at `SHOT_FRAME` and the run quits at `SHOT_QUIT`. False when
/// it isn't up.
pub fn wait(world: &mut World) -> bool {
    let Some(mut shown) = world.get_resource_mut::<Shown>() else { return false };
    shown.frames += 1;
    let frames = shown.frames;
    if world.get_resource::<ButtonInput<KeyCode>>().is_some_and(|k| k.just_pressed(KeyCode::Escape)) {
        world.send_event(AppExit::Success);
    }
    if let Some(file) = std::env::var_os(SHOT_HOOK) {
        if frames == SHOT_FRAME {
            world.spawn(Screenshot::primary_window()).observe(save_to_disk(std::path::PathBuf::from(file)));
        } else if frames >= SHOT_QUIT {
            world.send_event(AppExit::Success);
        }
    }
    true
}
