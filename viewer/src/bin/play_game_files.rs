//! The game's files at the start (#762, viewer/docs/game-files.md): `check`, which `main` makes
//! before anything is read (a player's run looks on the boot's thread instead, #872), and what a player's
//! run does when the files aren't there or don't read: the
//! first-run setup (#801, play_setup.rs, viewer/docs/setup.md), which copies them from the player's disc
//! (#763's import, viewer/docs/import.md) in the place of #762's message.
//!
//! Where they're looked for is the lib's (bf_viewer::game_dir: BF_DATA_DIR, the folder a setup chose,
//! `game\data` beside the exe, then the developers' places). When no place has them:
//!  * **a run with no screen for a player** prints what is missing on the console and exits with 1,
//!    before its window opens: a run that leaves the player's folders alone (play_settings.rs
//!    `private_run`: a test run, with BF_CAPTURE, BF_BACKGROUND, the BF_TEST_* and BF_MENU_* hooks
//!    ...; BF_SETTINGS set, as an agent's sound or input check sets it; a BF_EDITOR_* hook), a run
//!    that starts a map straight away (BF_MAP, `--test` or `--edit`), and the prompt sheet;
//!  * **a player's run** (the front end first, none of those) opens its window as always, and when
//!    the boot thread finds no files (play_menu.rs `start_boot`), `finish_boot` puts the setup up in the
//!    boot screen's place (`show`), the message on the console too. Once its copy has put the files in,
//!    the boot runs again in the same run (`Screen::Boot`), the setup staying up until it has read them;
//!    no restart (the product owner's choice, #763).
//!
//! A data folder that's there but doesn't read (`Game::load` fails) is said the same way, a test run
//! exiting with 1 where it finds out (`main`, or `finish_boot` for the front end's), a player's run
//! getting the setup, which copies the files again. A copy that has common.tgz and lacks another part
//! Reloaded reads (default.xbe, the sound banks, the English voices, the levels: `game_dir::gaps`)
//! starts, with a line on the console for each.
//!
//! An image named on the command line (an .iso dropped on the exe) puts the setup up as the boot starts,
//! the image checked at once (`import_first`); with the game's files there already, its first page
//! offers Play now, which starts the boot with them (`Screen::Start`; a test run going on by itself takes
//! it when the image is refused, as #763's review had it: the player isn't held on a refusal).
//! With BF_DATA_DIR set the setup copies nothing (that run reads only the folder the hook names): it says
//! the trouble, and Quit.
//!
//! When the boot's thread stops without an answer (an error Reloaded didn't expect, #1027), the setup puts
//! up a page that says so with the error's words, and Quit (`stopped`); a run with no screen exits with 1.
//!
//! No system of its own: `finish_boot` (Update, in the boot state) puts the setup up and runs it
//! (`wait`), so every schedule's order is the one Reloaded had without it (BF_SCHEDULE_DUMP,
//! play_determinism.rs).
//!
//! Test hooks (the setup's own are in play_setup.rs, viewer/docs/setup.md):
//!  * `BF_MISSING_SHOT=<file.png>` puts the setup up whatever else marks the run (it is a test run
//!    marker itself, play_settings.rs `TEST_HOOKS`, so the player's settings are left alone; with
//!    BF_BACKGROUND an agent's run doesn't take the focus), saves its first page once it's laid out
//!    (`SHOT_FRAME`) and quits (`SHOT_QUIT`). It needs a run of the front end (play_menu.rs `wanted`: no
//!    BF_MAP, and no BF_CAPTURE or other map hook unless with BF_MENU_PRESS) and no files (no BF_DATA_DIR,
//!    BF_GAME_DIR naming a folder without them, or the exe copied to a folder that has none), or files
//!    that don't read. A run with neither has no setup to save, and would never quit: it says so and exits
//!    with 1 (`check` for a run that doesn't start on the front end, `files_read` once the front end's
//!    boot has read the files). A disc given before it quits (BF_TEST_DROP) holds the quit off.
//!  * `BF_TEST_DROP=<path>` (play_import.rs `DROP_HOOK`), `BF_TEST_SETUP` and `BF_TEST_PICK` (play_setup.rs
//!    `SETUP_HOOK`, `PICK_HOOK`) put the setup up the same way, in any run of the front end; a run with no
//!    setup to drive says so and exits with 1 (`check`, `files_read`).
//!  * `BF_IMPORT_SHOTS=<folder>` (play_setup.rs `SHOTS_HOOK`): the setup saved as it goes. A run whose
//!    setup copied the files quits once the boot has read them (as with BF_TEST_SETUP), unless BF_MENU_SHOT
//!    is set, whose menu shot ends it.

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use bf_viewer::game_dir::{self, Trouble};

use super::import;
use super::settings;
use super::setup;

/// `BF_MISSING_SHOT`: the file the setup's first page is saved to, after which the run quits.
pub const SHOT_HOOK: &str = "BF_MISSING_SHOT";
/// The setup's frame `BF_MISSING_SHOT` saves, and the first a BF_IMPORT_SHOTS shot or a BF_TEST_SETUP step
/// is taken at: its page is laid out and drawn by then (a fit with a margin: #762's screen's 10th frame
/// came out black now and then on a busy machine, as did #801's page that says the files didn't read at its
/// 10th and 14th frames once, drawn at its 16th: viewer/docs/setup.md).
pub const SHOT_FRAME: u32 = 20;
/// The setup's frame a `BF_MISSING_SHOT` run quits at: 20 after the shot, for its read-back (the menu's
/// BF_MENU_SHOT waits the same, play_menu.rs `shot`).
pub const SHOT_QUIT: u32 = 40;
/// The hooks that put the setup up in a test run of the front end, and that have nothing to do in a run
/// whose files are there and read (`shown_in`, `check`, `files_read`): BF_MISSING_SHOT, BF_TEST_DROP,
/// BF_TEST_SETUP and BF_TEST_PICK.
const SETUP_HOOKS: [&str; 4] = [SHOT_HOOK, import::DROP_HOOK, setup::SETUP_HOOK, setup::PICK_HOOK];

/// What `wait` found, for play_menu.rs `finish_boot` (and what play_setup.rs `run` says to play_menu.rs
/// `change_folder` over the menu: `Off` there is the setup done).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    /// no setup: the boot goes on as it would
    Off,
    /// the setup is up, and the boot has nothing to do
    Up,
    /// a copy has just put the files in and Play was pressed: the boot is to run again, behind the setup
    Boot,
    /// the boot runs again behind the setup: `finish_boot` asks it, as at the start
    Booting,
    /// the game's files are there, and the player plays with them (an image named first that wasn't
    /// imported, or the first page's "Play now"): the boot is to start, as with no image named
    Start,
}

/// Whether this run shows a player the setup when the files aren't there (`shown_in`, in the process's
/// environment, with an image named first on the command line: play_import.rs `named`).
pub fn screen_wanted(menu_first: bool) -> bool {
    shown_in(menu_first, import::named().is_some(), &settings::Env::current())
}

/// Whether a run in `env` shows the setup: a run of the front end (`menu_first`, play.rs `main`) that
/// doesn't leave the player's folders alone (play_settings.rs `private_run`: a test run, BF_SETTINGS set,
/// a BF_EDITOR_ hook; #762's review: an agent's sound or input check sets BF_SETTINGS=none and nobody
/// watches its window), or one with a hook that drives the setup (`SETUP_HOOKS`) or an image to import
/// named first (`importing`, #763). Anything else has no setup to wait on: it says what is missing and
/// exits.
fn shown_in(menu_first: bool, importing: bool, env: &settings::Env) -> bool {
    menu_first && (importing || SETUP_HOOKS.iter().any(|h| env.get(h).is_some()) || settings::private_run(env).is_none())
}

/// `main`'s check, before anything is read: a run that can't find the files and has no setup for a
/// player (`screen_wanted`) says what is missing and exits with 1; a copy that's found but lacks a part
/// says which (`say_gaps`). A player's run doesn't look here: its boot's thread does (play_menu.rs
/// `boot_thread`), which puts the setup up and says the gaps, as a game folder on a network share that
/// can't be reached holds a look some 21 s, with no window yet (#872). A run with a hook that drives the
/// setup (`SETUP_HOOKS`) that doesn't start on the front end has no setup: it says so and exits with 1
/// (#762's review: it would never quit).
pub fn check(menu_first: bool) {
    if !menu_first {
        for hook in SETUP_HOOKS {
            if std::env::var_os(hook).is_some() {
                eprintln!("{hook}: the first-run setup is the front end's, and this run doesn't start on it (BF_MAP, BF_PROMPT_SHEET or another hook of play_menu.rs `wanted`): no setup");
                std::process::exit(1);
            }
        }
    }
    if screen_wanted(menu_first) {
        return;
    }
    match game_dir::find() {
        Ok(data) => say_gaps(&data),
        Err(missing) => fail(&Trouble::Missing(missing)),
    }
}

/// A line on the console for each part the copy in `data` lacks (`game_dir::gaps`): Reloaded goes on
/// without it.
pub fn say_gaps(data: &Path) {
    for gap in game_dir::gaps(data) {
        eprintln!("game files: the copy in {} has no {}: Reloaded goes on without {}", game_dir::shown(&data.join("..")), gap.name, gap.without);
    }
}

/// The front end's boot has read the files (play_menu.rs `finish_boot`, before the setup is taken down):
/// a run with a hook that drives the setup (`SETUP_HOOKS`) and no setup (the files were there) says so
/// and exits with 1 rather than sit in the front end (#762's review), but for BF_TEST_SETUP's and
/// BF_TEST_PICK's in a run that drives the menu (BF_MENU_PRESS), whose OPTIONS' Game Folder puts the setup
/// up later (#801, play_setup.rs `open_change`); a run whose setup copied the files in, with
/// BF_IMPORT_SHOTS or BF_TEST_SETUP, quits, unless BF_MENU_SHOT is to save the menu. Asked here, once
/// they've read, and not in `check`, where they're only found: a copy that's there but doesn't read gets
/// the setup.
pub fn files_read(world: &mut World) {
    if setup::up(world) {
        let driven = [setup::SHOTS_HOOK, setup::SETUP_HOOK].iter().any(|h| std::env::var_os(h).is_some());
        if setup::copied(world) && driven && std::env::var_os("BF_MENU_SHOT").is_none() {
            println!("setup: the boot has read the copied files in {}: done", game_dir::shown(&game_dir::data_dir()));
            std::process::exit(0);
        }
        return;
    }
    let menu_driven = std::env::var_os("BF_MENU_PRESS").is_some();
    for hook in SETUP_HOOKS {
        let later = menu_driven && (hook == setup::SETUP_HOOK || hook == setup::PICK_HOOK);
        if std::env::var_os(hook).is_some() && !later {
            eprintln!("{hook}: the game's files in {} are there and read: no first-run setup", game_dir::shown(&game_dir::data_dir()));
            std::process::exit(1);
        }
    }
}

/// Says `trouble` on the console and ends the run with 1 (`std::process::exit`: a test run waits on
/// nothing).
pub fn fail(trouble: &Trouble) -> ! {
    trouble.print(import::offered().as_deref());
    std::process::exit(1)
}

/// The trouble of a data folder that's there and didn't read, `error` being `load_game`'s.
pub fn unreadable(error: String) -> Trouble {
    Trouble::Unreadable { data: super::data_dir(), error }
}

/// The setup for `trouble` (what the boot found), on `screen` (play_menu.rs `Ui::screen`, the front end's
/// 640 x 480 scaled to the window; the boot screen's pictures taken off it first), and the message on the
/// console, naming `offered`, the folder an import writes into (`import::offered`, which the boot's thread
/// looks up with the trouble, #872). Up already (the boot run again after a copy found trouble), it goes back
/// to its first page with the trouble; a test run going on by itself says it and exits with 1
/// (play_setup.rs `open`).
pub fn show(world: &mut World, screen: Entity, trouble: &Trouble, offered: Option<&Path>) {
    trouble.print(offered);
    setup::open(world, screen, Some(trouble), None);
}

/// The boot's thread stopped without its answer, `why` being its error's words (#1027, play_menu.rs `hear`):
/// said on the console (a release build's log), then the setup's page that says so, with Quit (play_setup.rs
/// `stopped`). A run with no screen for a player (`screen_wanted`) exits with 1.
pub fn stopped(world: &mut World, screen: Entity, why: &str) {
    eprintln!("startup: the thread that reads the game's files stopped without an answer: {why}");
    if !screen_wanted(true) {
        std::process::exit(1);
    }
    setup::stopped(world, screen, why);
}

/// The setup with the image `source` named first on the command line (play_import.rs `named`), checked
/// at once, on `screen` as `show` has it, before the boot reads anything; `present`, the folder of the copy
/// the boot's thread found, when there is one (#872).
pub fn import_first(world: &mut World, screen: Entity, source: PathBuf, present: Option<PathBuf>) {
    setup::open(world, screen, None, Some((source, present)));
}

/// Takes the setup down (the boot has read the files: play_menu.rs `finish_boot`, as the menu goes in).
pub fn take_down(world: &mut World) {
    setup::close(world);
}

/// While the setup is up (each frame, from play_menu.rs `finish_boot`): its frame (play_setup.rs `run`),
/// and what the boot is to do.
pub fn wait(world: &mut World) -> Screen {
    setup::run(world)
}

#[cfg(test)]
mod tests {
    use super::settings::Env;
    use super::*;

    /// The setup is a player's: the front end first in a run that leaves nothing alone for an agent or a
    /// tool (not a test run, no BF_SETTINGS, no BF_EDITOR_ hook: play_settings.rs `private_run`), or any run
    /// of the front end with a hook that drives it (BF_MISSING_SHOT, BF_TEST_DROP, BF_TEST_SETUP,
    /// BF_TEST_PICK) or an image named first (#763); a run that starts a map never has it. #762's review:
    /// an agent's BF_SETTINGS=none run (a sound or input check) says what is missing and exits.
    #[test]
    fn whose_screen() {
        let shown = |menu_first, vars: &[(&str, &str)]| shown_in(menu_first, false, &Env::of(vars, Some("C:/app/BruteForceReloaded")));
        assert!(shown(true, &[]), "a player's run");
        assert!(shown(true, &[("BF_MUTE", "1"), ("BF_NO_HUD", "1"), ("BF_SETTINGS", " ")]), "switches that aren't markers, BF_SETTINGS empty");
        let private = [("BF_SETTINGS", "none"), ("BF_SETTINGS", "C:/t/settings.toml"), ("BF_EDITOR_TOOL", "0.3,scenery"), ("BF_CAPTURE", "c:/caps"),
                       ("BF_BACKGROUND", "1"), ("BF_MENU_PRESS", "a@0.5"), ("BF_TEST_GOTO", "0,0,0,0"), ("BF_STATE_LOG", "s.log"),
                       (setup::SHOTS_HOOK, "shots"), (setup::WINGET_HOOK, "fake.cmd")];
        for var in private {
            assert!(!shown(true, &[var]), "{var:?}");
            for hook in SETUP_HOOKS {
                assert!(shown(true, &[var, (hook, "x")]), "{var:?} with {hook}");
            }
            assert!(shown_in(true, true, &Env::of(&[var], None)), "{var:?} with an image named first");
        }
        assert!(shown(true, &[(SHOT_HOOK, "s.png")]), "{SHOT_HOOK} alone, itself a test run's marker");
        assert!(shown(true, &[(setup::SETUP_HOOK, "enter")]), "BF_TEST_SETUP alone, a test run's marker");
        assert!(!shown(false, &[]), "a map straight away");
        assert!(!shown(false, &[(SHOT_HOOK, "s.png")]), "a map straight away, with {SHOT_HOOK} too");
        assert!(!shown_in(false, true, &Env::of(&[], None)), "a map straight away imports on the console (play_import.rs `first_on_console`)");
    }
}
