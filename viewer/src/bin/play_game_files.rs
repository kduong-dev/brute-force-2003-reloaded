//! The game's files at the start (#762, viewer/docs/game-files.md): `check`, which `main` makes
//! before anything is read, and the screen a player gets when the files aren't there, which takes a
//! disc image dropped on it and imports the files from it (#763, viewer/docs/import.md).
//!
//! Where they're looked for is the lib's (bf_viewer::game_dir: BF_DATA_DIR, `game\data` beside the
//! exe, then the developers' places). When no place has them:
//!  * **a run with no screen for a player** prints what is missing on the console and exits with 1,
//!    before its window opens: a run that leaves the player's folders alone (play_settings.rs
//!    `private_run`: a test run, with BF_CAPTURE, BF_BACKGROUND, the BF_TEST_* and BF_MENU_* hooks
//!    ...; BF_SETTINGS set, as an agent's sound or input check sets it; a BF_EDITOR_* hook), a run
//!    that starts a map straight away (BF_MAP, `--test` or `--edit`), and the prompt sheet;
//!  * **a player's run** (the front end first, none of those) opens its window as always, and when
//!    the boot thread finds no files (play_menu.rs `start_boot`), `finish_boot` puts this screen in
//!    the boot screen's place: the message in Bevy's default font (the game's fonts are in
//!    common.tgz) on black, on the console too, until Esc or the window's close.
//!
//! A data folder that's there but doesn't read (`Game::load` fails) is said the same way, a test run
//! exiting with 1 where it finds out (`main`, or `finish_boot` for the front end's). A copy that has
//! common.tgz and lacks another part Reloaded reads (default.xbe, the sound banks, the English
//! voices, the levels: `game_dir::gaps`) starts, with a line on the console for each.
//!
//! **The import on the screen** (#763; the import is bf_viewer::import's, its ways in play_import.rs):
//! the screen's message leads with "Drop your Brute Force disc image (.iso) on this window" (#763's
//! lead: a PC can't open an Xbox disc; the folders looked in are said on the console only), and a file
//! or folder dropped on the window (Bevy's `FileDragAndDrop::DroppedFile`) is imported into the folder
//! it names (play_import.rs `target`) on a thread, the screen showing what it is and how the copy goes:
//! the disc's lines, a bar, the file being copied. Once the files are in, the boot runs again in the
//! same run (`Screen::Boot`: play_menu.rs `finish_boot`, which reads the DNA unlocks again too,
//! play_unlocks.rs `reload`), the screen staying up until it has read them; no restart (the product
//! owner's choice, #763). A refused image, or a copy that stops, puts the refusal's words up with the
//! drop line under them, and the screen takes a drop again. An image named on the command line (an
//! .iso dropped on the exe) puts this screen up as the boot starts, importing it (`import_first`); when
//! it doesn't import and the game's files are there already, the screen goes and the boot starts with
//! them, the refusal said on the console only (`Screen::Start`, #763's review: the player isn't held on
//! it).
//! With BF_DATA_DIR set the screen takes no drop: that run reads the folder the hook names.
//!
//! **The movies** (#764, play_import.rs, bf_viewer::movies): once the files are in, the screen shows the
//! movies' conversion (the bar by the frames, the movie being converted), then the Game Demos
//! launcher's (#790, bf_viewer::demos: the bar by its videos' frames). When they weren't all
//! converted (no ffmpeg, a movie or a part that didn't convert), a player's run waits on the words
//! with "Press Enter to continue without the movies." (or without the launcher, or both: play_import.rs
//! `Converted::go_on`; `Shown::waits`, `go_on`), and takes the image again (which converts them once
//! ffmpeg is there); a test run goes on at once.
//!
//! No system of its own: `finish_boot` (Update, in the boot state) puts the screen up and runs it
//! (`wait`: the drops, Esc, the import's progress), so every schedule's order is the one Reloaded
//! had without it (BF_SCHEDULE_DUMP, play_determinism.rs).
//!
//! Test hooks:
//!  * `BF_MISSING_SHOT=<file.png>` puts the screen up whatever else marks the run (it is a test run
//!    marker itself, play_settings.rs `TEST_HOOKS`, so the player's settings are left alone; with
//!    BF_BACKGROUND an agent's run doesn't take the focus), saves it once it's laid out and quits. It
//!    needs a run of the front end (play_menu.rs `wanted`: no BF_MAP, and no BF_CAPTURE or other map
//!    hook unless with BF_MENU_PRESS) and no files (BF_DATA_DIR naming a folder without them, or the
//!    exe copied to a folder that has none), or files that don't read. A run with neither has no
//!    screen to save, and would never quit: it says so and exits with 1 (`check` for a run that
//!    doesn't start on the front end, `files_read` once the front end's boot has read the files). An
//!    import dropped before it quits (BF_TEST_DROP) holds the quit off.
//!  * `BF_TEST_DROP=<path>` (play_import.rs `DROP_HOOK`) drops that image on the window at the
//!    screen's `DROP_FRAME`, as Explorer would; a run with no screen to drop on says so and exits
//!    with 1 (`check`, `files_read`).
//!  * `BF_IMPORT_SHOTS=<folder>` (`SHOTS_HOOK`) saves the screen as the import goes, into that folder:
//!    `01-screen.png` as it comes up, then one as the image is checked, at a quarter, half and three
//!    quarters of the copy, as the movies' conversion starts and half way through it (`movies`,
//!    `movies-50`: #764), as the Game Demos launcher's starts and half way through its videos
//!    (`demos`, `demos-50`: #790), and as it ends (`done`, `refused`, `stopped`). A run whose import is
//!    refused or stops quits `SHOTS_QUIT` frames after that shot, with 1; one whose import is done
//!    quits once the boot has read the files, unless BF_MENU_SHOT is set, whose menu shot ends it.
//!    A test run marker (play_settings.rs `TEST_HOOKS`).
//!  * `BF_TEST_IMPORT_WAIT=<frames>` (`WAIT_HOOK`, #764): a test run waits on an import whose movies
//!    weren't all converted as a player's run does (the "Press Enter" line), and Enter is pressed that
//!    many frames into the wait, so the wait and its way on are seen (with BF_IMPORT_SHOTS' `done` shot
//!    and BF_MENU_SHOT's menu). A `BF_TEST_` hook, so a test run (play_settings.rs `TEST_PREFIXES`).
//!
//! A test run (play_settings.rs `private_run`) whose import is refused or stops, without
//! BF_IMPORT_SHOTS, says why and exits with 1: nobody watches its window.

use std::path::{Path, PathBuf};

use bevy::ecs::event::EventCursor;
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy::text::LineBreak;
use bevy::window::{FileDragAndDrop, PrimaryWindow};
use bf_viewer::game_dir::{self, Kind, Trouble};

use super::import::{self, End, Running, Status};
use super::settings;

/// `BF_MISSING_SHOT`: the file the missing-data screen is saved to, after which the run quits.
pub const SHOT_HOOK: &str = "BF_MISSING_SHOT";
/// `BF_IMPORT_SHOTS`: the folder the screen is saved to as an import goes (the module notes).
pub const SHOTS_HOOK: &str = "BF_IMPORT_SHOTS";
/// `BF_TEST_IMPORT_WAIT=<frames>` (#764): a test run's screen waits on an import whose movies weren't all
/// converted, as a player's does, and Enter is pressed that many frames into the wait (the module
/// notes).
const WAIT_HOOK: &str = "BF_TEST_IMPORT_WAIT";
/// The screen's frame `BF_MISSING_SHOT` saves: its text is laid out and drawn by then (Reloaded's
/// own margin, as play_menu.rs `shot`'s for BF_MENU_SHOT). BF_IMPORT_SHOTS' first shot too.
const SHOT_FRAME: u32 = 10;
/// The screen's frame a `BF_MISSING_SHOT` run quits at: 20 after the shot, for its read-back (the
/// menu's BF_MENU_SHOT waits the same, play_menu.rs `shot`).
const SHOT_QUIT: u32 = 30;
/// The screen's frame `BF_TEST_DROP` drops its image on (Reloaded's own): after the first shots
/// (`SHOT_FRAME`), so they show the screen as a player finds it.
const DROP_FRAME: u32 = 20;
/// The frames between two of BF_IMPORT_SHOTS' shots, and from an event to its shot (Reloaded's own:
/// a rebuilt panel is laid out and drawn by then).
const SHOTS_GAP: u32 = 4;
/// The frames after BF_IMPORT_SHOTS' last shot a run quits at, or its boot starts at: 20, for the
/// shot's read-back, as `SHOT_QUIT`'s.
const SHOTS_QUIT: u32 = 20;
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
/// The import's bar's height (640 x 480 units): Reloaded's own.
const BAR_HEIGHT: f32 = 8.0;
/// The bar's empty part: a dark blue of Reloaded's own, under the front end's text blue.
const BAR_TRACK: Color = Color::srgb(35.0 / 255.0, 52.0 / 255.0, 66.0 / 255.0);
/// The bar's full part: the descriptions' 153 209 251 (menu.md), as the screen's sentences.
const BAR_FILL: Color = Color::srgb(153.0 / 255.0, 209.0 / 255.0, 251.0 / 255.0);
/// The quit line under the message (Reloaded's own words).
const QUIT: &str = "Press Esc, or close this window, to quit.";
/// Where Reloaded's version (#765, play_release.rs `VERSION`) sits on the screen: its top (640 x 480
/// units), its right edge the message's (`LEFT` + `WIDTH`, 600). Reloaded's own layout, the title's
/// corner too (play_menu.rs `VERSION_CORNER`).
const VERSION_TOP: f32 = 444.0;

/// What `wait` found, for play_menu.rs `finish_boot`.
pub enum Screen {
    /// no screen: the boot goes on as it would
    Off,
    /// the screen is up, and the boot has nothing to do
    Up,
    /// an import has just put the files in: the boot is to run again, behind the screen
    Boot,
    /// the boot runs again behind the screen: `finish_boot` asks it, as at the start
    Booting,
    /// the image named first didn't import, and the game's files are there: the screen is gone, and the
    /// boot is to start, as with no image named
    Start,
}

/// BF_IMPORT_SHOTS' shots (`SHOTS_HOOK`): where they go and which are to come.
struct Shots {
    /// the folder
    dir: PathBuf,
    /// the shots saved so far (the next's number is one more)
    count: u32,
    /// the events shot so far, or waiting for theirs (an event is shot once)
    seen: Vec<&'static str>,
    /// the events waiting for their shot, in order
    waiting: std::collections::VecDeque<&'static str>,
    /// the screen's frame the next shot may be saved at
    next: u32,
    /// the frame the last shot was saved at
    last: Option<u32>,
    /// the frame a run whose import was refused or stopped quits at
    quit: Option<u32>,
}

impl Shots {
    /// No shots yet, into `dir`.
    fn new(dir: PathBuf) -> Shots {
        Shots { dir, count: 0, seen: Vec::new(), waiting: Default::default(), next: 0, last: None, quit: None }
    }

    /// An event the run is to shoot (once), `SHOTS_GAP` frames from `frame` at the soonest.
    fn note(&mut self, event: &'static str, frame: u32) {
        if !self.seen.contains(&event) {
            self.seen.push(event);
            self.waiting.push_back(event);
            self.next = self.next.max(frame + SHOTS_GAP);
        }
    }

    /// Whether every shot is saved, and read back (`SHOTS_QUIT` frames after the last).
    fn settled(&self, frame: u32) -> bool {
        self.waiting.is_empty() && self.last.is_none_or(|l| frame >= l + SHOTS_QUIT)
    }
}

/// The screen is up (`show`, `import_first`): what it says, the import it runs, and its frames.
#[derive(Resource)]
struct Shown {
    /// the frames it has been up for
    frames: u32,
    /// the front end's screen it is on (play_menu.rs `Ui::screen`)
    screen: Entity,
    /// the panel of lines, rebuilt when they change
    panel: Option<Entity>,
    /// what the panel shows: its lines, whether with the bar, its last line
    laid: (Vec<(Kind, String)>, bool, &'static str),
    /// the bar's full part and the progress line under it, while the panel has them
    bar: Option<(Entity, Entity)>,
    /// what the boot found, when no import runs (None for an image named first)
    trouble: Option<Trouble>,
    /// the folder the trouble's message offers to import into (play_import.rs `offered`), read once
    offered: Option<PathBuf>,
    /// the import, once one is dropped (kept when it ends: its words stay up)
    import: Option<Running>,
    /// the import has put the files in and the boot runs again (`Screen::Booting`)
    booting: bool,
    /// Esc pressed while the import ran: the run quits once it has stopped
    quitting: bool,
    /// whether the screen waits for Enter when the import's movies (#764) or the Game Demos launcher
    /// (#790) weren't all converted: a
    /// player's run (play_settings.rs `private_run`), or one with BF_TEST_IMPORT_WAIT, read once; another
    /// test run goes on at once
    waits: bool,
    /// BF_TEST_IMPORT_WAIT's frames: Enter pressed that many frames into the wait
    press: Option<u32>,
    /// the frame the wait started at, once it has
    held_from: Option<u32>,
    /// Enter pressed on that wait: the game starts without what wasn't converted
    go_on: bool,
    /// an import on this screen has put the files in (ended done), so the copy that didn't read, the
    /// trouble the screen came up with, is stale: no later drop copies every file again, even after one
    /// that failed (`take_drop`; #764's review)
    copied: bool,
    /// the window's drops read so far
    drops: EventCursor<FileDragAndDrop>,
    /// BF_IMPORT_SHOTS'
    shots: Option<Shots>,
}

/// A line's look: its size (640 x 480 units: Bevy's default font, FiraMono, at 12 fits about 77
/// letters in `WIDTH`, and the title's 48 at 18), its colour, its indent and where it may break.
/// The colours are the front end's (menu.md): a selected word's 215 236 251 for the title and the call
/// to drop an image (#763, a size between the title's and the sentences'), the descriptions' 153 209
/// 251 for the sentences, white for the paths, a grey of Reloaded's own (120 140 155) for the details
/// and an amber of Reloaded's own (240 200 110) for a warning (#763: a disc Reloaded isn't tested with).
/// Paths break at any letter (a path has no spaces to break at), sentences between words, and a note
/// between words or, in a word too long for a line (an error's words can hold a path), inside it
/// (#762's review: the cargo-run note broke mid-word); a path is indented, so a line it wraps onto is
/// too. The font, FiraMono-subset.ttf, has the 95 characters from U+0020 to U+007E only: a path's other
/// letters don't show on the screen (the console has them). The console's own lines aren't shown
/// (`Kind::on_screen`).
fn style(kind: Kind) -> (f32, Color, f32, LineBreak) {
    let grey = Color::srgb_u8(120, 140, 155);
    match kind {
        Kind::Title => (18.0, Color::srgb_u8(215, 236, 251), 0.0, LineBreak::WordBoundary),
        Kind::Drop => (15.0, Color::srgb_u8(215, 236, 251), 0.0, LineBreak::WordBoundary),
        Kind::Text => (12.0, Color::srgb_u8(153, 209, 251), 0.0, LineBreak::WordBoundary),
        Kind::Warn => (12.0, Color::srgb_u8(240, 200, 110), 0.0, LineBreak::WordBoundary),
        Kind::Path => (12.0, Color::WHITE, INDENT, LineBreak::AnyCharacter),
        Kind::Note | Kind::Console => (11.0, grey, 0.0, LineBreak::WordOrCharacter),
        Kind::Place => (11.0, grey, INDENT, LineBreak::AnyCharacter),
    }
}

/// Whether this run shows a player the screen when the files aren't there (`shown_in`, in the
/// process's environment, with an image named first on the command line: play_import.rs `named`).
pub fn screen_wanted(menu_first: bool) -> bool {
    shown_in(menu_first, import::named().is_some(), &settings::Env::current())
}

/// Whether a run in `env` shows the screen: a run of the front end (`menu_first`, play.rs `main`)
/// that doesn't leave the player's folders alone (play_settings.rs `private_run`: a test run,
/// BF_SETTINGS set, a BF_EDITOR_ hook; #762's review: an agent's sound or input check sets
/// BF_SETTINGS=none and nobody watches its window), or one with BF_MISSING_SHOT, BF_TEST_DROP or an
/// image to import named first (`importing`, #763: the import is on the screen). Anything else has
/// no screen to wait on: it says what is missing and exits.
fn shown_in(menu_first: bool, importing: bool, env: &settings::Env) -> bool {
    menu_first && (importing || env.get(SHOT_HOOK).is_some() || env.get(import::DROP_HOOK).is_some() || settings::private_run(env).is_none())
}

/// `main`'s check, before anything is read: a run that can't find the files and has no screen for a
/// player (`screen_wanted`) says what is missing and exits with 1; a player's run goes on (its boot
/// finds the same and shows it). A copy that's found but lacks a part says which, a line each. A
/// BF_MISSING_SHOT or BF_TEST_DROP run that doesn't start on the front end has no screen to save or to
/// drop on: it says so and exits with 1 (#762's review: it would never quit).
pub fn check(menu_first: bool) {
    if !menu_first {
        for hook in [SHOT_HOOK, import::DROP_HOOK] {
            if std::env::var_os(hook).is_some() {
                eprintln!("{hook}: the game files' screen is the front end's, and this run doesn't start on it (BF_MAP, BF_PROMPT_SHEET or another hook of play_menu.rs `wanted`): no screen");
                std::process::exit(1);
            }
        }
    }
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

/// The front end's boot has read the files (play_menu.rs `finish_boot`, before the screen is taken
/// down): a BF_MISSING_SHOT or BF_TEST_DROP run that had no screen (the files were there) says so and
/// exits with 1 rather than sit in the front end (#762's review); a BF_IMPORT_SHOTS run whose import
/// put the files in quits, unless BF_MENU_SHOT is to save the menu. Asked here, once they've read, and
/// not in `check`, where they're only found: a copy that's there but doesn't read gets its screen.
pub fn files_read(world: &mut World) {
    let imported = world.get_resource::<Shown>().is_some_and(|s| s.import.is_some());
    if imported {
        if std::env::var_os(SHOTS_HOOK).is_some() && std::env::var_os("BF_MENU_SHOT").is_none() {
            println!("{SHOTS_HOOK}: the boot has read the imported files in {}: done", game_dir::shown(&game_dir::data_dir()));
            std::process::exit(0);
        }
        return;
    }
    for hook in [SHOT_HOOK, import::DROP_HOOK] {
        if std::env::var_os(hook).is_some() {
            eprintln!("{hook}: the game's files in {} are there and read: no game files' screen", game_dir::shown(&game_dir::data_dir()));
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

/// The screen with `trouble` (what the boot found), on `screen` (play_menu.rs `Ui::screen`, the front
/// end's 640 x 480 scaled to the window; the boot screen's pictures taken off it first), and the
/// message on the console. Up already (the boot run again after an import found trouble), it says
/// this instead, and takes a drop again. A test run whose import's boot found trouble says it and
/// exits with 1 (`fail`).
pub fn show(world: &mut World, screen: Entity, trouble: &Trouble) {
    if let Some(mut shown) = world.remove_resource::<Shown>() {
        if watched().is_none() {
            fail(trouble);
        }
        trouble.print(import::offered().as_deref());
        shown.trouble = Some(trouble.clone());
        shown.import = None;
        shown.booting = false;
        world.insert_resource(shown);
        return;
    }
    trouble.print(import::offered().as_deref());
    put_up(world, screen, Some(trouble.clone()), None);
}

/// The screen with the import of `source` (an image named first on the command line, play_import.rs
/// `named`) running, on `screen` as `show` has it, before the boot reads anything.
pub fn import_first(world: &mut World, screen: Entity, source: PathBuf) {
    put_up(world, screen, None, Some(Running::start(source, false)));
}

/// Puts the screen up: its resource (`Shown`), the panel built on its first frame (`wait`).
fn put_up(world: &mut World, screen: Entity, trouble: Option<Trouble>, running: Option<Running>) {
    let shots = std::env::var_os(SHOTS_HOOK).map(|dir| Shots::new(PathBuf::from(dir)));
    let press = std::env::var(WAIT_HOOK).ok().and_then(|v| v.trim().parse::<u32>().ok());
    let waits = press.is_some() || settings::private_run(&settings::Env::current()).is_none();
    world.insert_resource(Shown { frames: 0, screen, panel: None, laid: (Vec::new(), false, QUIT), bar: None, trouble, offered: import::offered(),
                                  import: running, booting: false, quitting: false, waits, press, held_from: None, go_on: false,
                                  copied: false, drops: EventCursor::default(), shots });
}

/// Takes the screen down (the boot has read the files: play_menu.rs `finish_boot`, as the menu goes
/// in); its import, done, goes with it.
pub fn take_down(world: &mut World) {
    if let Some(shown) = world.remove_resource::<Shown>() {
        gone(world, shown);
    }
}

/// The screen's panel taken off the window, and the screen's resource dropped (its import, ended, with it).
fn gone(world: &mut World, shown: Shown) {
    if let Some(Ok(panel)) = shown.panel.map(|p| world.get_entity_mut(p)) {
        panel.despawn();
    }
}

/// Whether someone may be watching the screen: None for a test run (play_settings.rs `private_run`)
/// without BF_IMPORT_SHOTS, whose import's refusal or stop ends it with 1. Else why it waits.
fn watched() -> Option<&'static str> {
    if std::env::var_os(SHOTS_HOOK).is_some() {
        return Some(SHOTS_HOOK);
    }
    settings::private_run(&settings::Env::current()).is_none().then_some("a player's run")
}

/// While the screen is up (each frame, from play_menu.rs `finish_boot`): Esc quits (with an import
/// running, once it has stopped); a drop starts an import (BF_TEST_DROP's at `DROP_FRAME`); the
/// panel says what the import has said; BF_MISSING_SHOT saves the screen at `SHOT_FRAME` and quits at
/// `SHOT_QUIT` (no import dropped), BF_IMPORT_SHOTS saves its shots. What the boot is to do.
pub fn wait(world: &mut World) -> Screen {
    let Some(mut shown) = world.remove_resource::<Shown>() else { return Screen::Off };
    let screen = run(world, &mut shown);
    if matches!(screen, Screen::Start) {
        gone(world, shown);
    } else {
        world.insert_resource(shown);
    }
    screen
}

/// `wait`'s frame, the screen's resource out of the world.
fn run(world: &mut World, shown: &mut Shown) -> Screen {
    shown.frames += 1;
    let frames = shown.frames;
    if world.get_resource::<ButtonInput<KeyCode>>().is_some_and(|k| k.just_pressed(KeyCode::Escape)) {
        match &shown.import {
            Some(r) if r.status().end.is_none() => {
                println!("import: Esc: stopping");
                r.stop();
                shown.quitting = true;
            }
            _ => {
                world.send_event(AppExit::Success);
            }
        }
    }
    if frames == DROP_FRAME {
        if let Some(path) = std::env::var_os(import::DROP_HOOK) {
            let window = world.query_filtered::<Entity, With<PrimaryWindow>>().iter(world).next().unwrap_or(Entity::PLACEHOLDER);
            world.send_event(FileDragAndDrop::DroppedFile { window, path_buf: PathBuf::from(path) });
        }
    }
    let dropped: Vec<PathBuf> = world.get_resource::<Events<FileDragAndDrop>>().map(|events| shown.drops.read(events).filter_map(|e| match e {
        FileDragAndDrop::DroppedFile { path_buf, .. } => Some(path_buf.clone()),
        _ => None,
    }).collect()).unwrap_or_default();
    if let Some(source) = dropped.into_iter().next() {
        take_drop(shown, source);
    }
    let status = shown.import.as_ref().map(Running::status);
    let end = status.as_ref().and_then(|s| s.end.clone());
    if shown.quitting && end.is_some() {
        world.send_event(AppExit::Success);
    }
    // (#764, #790: the movies or the launcher weren't all converted, and a player's run waits on the
    // words: Enter goes on)
    let held = matches!(&end, Some(End::Done(_, converted)) if !converted.complete()) && shown.waits && !shown.go_on && !shown.booting;
    // (BF_TEST_IMPORT_WAIT's Enter, its frames counted from the wait's start: a drop taken on the wait
    // starts it again)
    shown.held_from = if held { Some(shown.held_from.unwrap_or(frames)) } else { None };
    let pressed = shown.press.zip(shown.held_from).is_some_and(|(n, from)| frames >= from + n);
    if held && (pressed || world.get_resource::<ButtonInput<KeyCode>>().is_some_and(|k| k.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]))) {
        println!("import: Enter{}: the game starts without what wasn't converted", if pressed { format!(" ({WAIT_HOOK})") } else { String::new() });
        shown.go_on = true;
    }
    // (the image named first didn't import, and the files are there: the boot starts with them, the
    // refusal on the console only, as the import's thread said it there; #763's review)
    if shown.trouble.is_none() && !shown.booting && !shown.quitting && matches!(end, Some(End::Failed { .. })) {
        if let Ok(data) = game_dir::find() {
            println!("import: {} wasn't imported; the game's files in {} are there, so Reloaded starts with them",
                     shown.import.as_ref().map_or_else(String::new, |r| game_dir::shown(&r.source)), game_dir::shown(&data));
            return Screen::Start;
        }
    }
    lay_out(world, shown, status.as_ref());
    if let Some(file) = std::env::var_os(SHOT_HOOK) {
        if frames == SHOT_FRAME {
            world.spawn(Screenshot::primary_window()).observe(save_to_disk(PathBuf::from(file)));
        } else if frames >= SHOT_QUIT && shown.import.is_none() {
            world.send_event(AppExit::Success);
        }
    }
    let settled = shoot(world, shown, status.as_ref());
    match end {
        Some(End::Failed { .. }) if shown.shots.is_none() && watched().is_none() => {
            eprintln!("import: a test run with no {SHOTS_HOOK}: nobody to read the screen, so it ends here");
            std::process::exit(1);
        }
        Some(End::Done(_, converted)) if !shown.booting && settled && (converted.complete() || !shown.waits || shown.go_on) => {
            shown.booting = true;
            Screen::Boot
        }
        _ if shown.booting => Screen::Booting,
        _ => Screen::Up,
    }
}

/// A file or folder dropped on the window: imported, unless an import runs or the files are in (the
/// boot runs again), or BF_DATA_DIR is set (that run reads only the folder it names). A copy that is
/// there and doesn't read is imported fresh (every file copied again: bf_viewer::import `plan`) when
/// it is the folder the import fills. An import whose movies weren't all converted, waiting on its
/// words, takes the image again (#764): it copies nothing and converts the movies, once ffmpeg is there.
fn take_drop(shown: &mut Shown, source: PathBuf) {
    let running = shown.import.as_ref().is_some_and(|r| match r.status().end {
        None => true,
        Some(End::Failed { .. }) => false,
        Some(End::Done(_, converted)) => converted.complete(),
    });
    if running || shown.booting {
        println!("import: {} dropped while an import runs: not taken", game_dir::shown(&source));
        return;
    }
    if std::env::var_os(game_dir::DATA_HOOK).is_some_and(|v| !v.is_empty()) {
        println!("import: {} dropped, but {} is set: this run reads only the folder it names, so nothing is imported", game_dir::shown(&source), game_dir::DATA_HOOK);
        return;
    }
    // (a copy that didn't read is imported fresh, until an import on this screen has put the files in:
    // the trouble the screen came up with is stale then, so a drop on the movies' wait copies nothing,
    // nor does a drop after one that failed, #764's review)
    shown.copied |= shown.import.as_ref().is_some_and(|r| matches!(r.status().end, Some(End::Done(..))));
    let fresh = !shown.copied && match (&shown.trouble, import::target()) {
        (Some(Trouble::Unreadable { data, .. }), Ok(target)) => same_folder(data, &target.join(game_dir::DATA)),
        _ => false,
    };
    println!("import: {} dropped on the window{}", game_dir::shown(&source), if fresh { ": the copy there doesn't read, so every file is copied again" } else { "" });
    if let Some(shots) = &mut shown.shots {
        shots.seen.retain(|e| *e == "screen");
    }
    shown.import = Some(Running::start(source, fresh));
}

/// Whether two paths name one folder, as the messages show them (`game_dir::shown`), in any case.
fn same_folder(a: &Path, b: &Path) -> bool {
    game_dir::shown(a).eq_ignore_ascii_case(&game_dir::shown(b))
}

/// The panel's lines now: the import's (play_import.rs `lines`) once one is dropped, else the
/// trouble's (`Trouble::lines`, offering the import: play_import.rs `offered`); whether with the bar;
/// the last line.
fn lines_now(shown: &Shown, status: Option<&Status>) -> (Vec<(Kind, String)>, bool, &'static str) {
    match (&shown.import, status) {
        (Some(r), Some(s)) => {
            // (the bar while it copies or converts, #764: the summaries say the rest once it's done)
            let working = s.end.is_none();
            let last = if !working { QUIT } else if s.converting() || s.converting_demos() { import::STOPS_MOVIES } else { import::STOPS };
            (import::lines(r, s, shown.waits), working && s.bar().is_some(), last)
        }
        _ => (shown.trouble.as_ref().map_or_else(Vec::new, |t| t.lines(shown.offered.as_deref())), false, QUIT),
    }
}

/// Builds the panel when what it says changes (a line each, `style`; the bar and the progress line
/// under them while the import copies; the last line), and moves the bar.
fn lay_out(world: &mut World, shown: &mut Shown, status: Option<&Status>) {
    let laid = lines_now(shown, status);
    if shown.panel.is_none() || laid != shown.laid {
        if let Some(Ok(old)) = shown.panel.take().map(|p| world.get_entity_mut(p)) {
            old.despawn();
        }
        let panel = world.spawn((Node {
            position_type: PositionType::Absolute, left: Val::Px(LEFT), top: Val::Px(TOP), width: Val::Px(WIDTH),
            flex_direction: FlexDirection::Column, row_gap: Val::Px(GAP), ..default()
        }, ChildOf(shown.screen))).id();
        for (kind, text) in laid.0.iter().filter(|(k, _)| k.on_screen()) {
            line(world, panel, *kind, text.clone());
        }
        shown.bar = laid.1.then(|| {
            let track = world.spawn((Node { width: Val::Percent(100.0), height: Val::Px(BAR_HEIGHT), margin: UiRect::top(Val::Px(GAP)), ..default() },
                                     BackgroundColor(BAR_TRACK), ChildOf(panel))).id();
            let fill = world.spawn((Node { width: Val::Percent(0.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(BAR_FILL), ChildOf(track))).id();
            (fill, line(world, panel, Kind::Text, String::new()))
        });
        line(world, panel, Kind::Note, laid.2.to_string());
        // (Reloaded's version in the screen's bottom-right corner, #765: play_release.rs)
        let version = line(world, panel, Kind::Note, super::release::VERSION.into());
        world.entity_mut(version).insert(Node { position_type: PositionType::Absolute, right: Val::Px(0.0), top: Val::Px(VERSION_TOP - TOP), ..default() });
        shown.panel = Some(panel);
        shown.laid = laid;
    }
    if let (Some((fill, text)), Some((share, said))) = (shown.bar, status.and_then(Status::bar)) {
        if let Some(mut node) = world.get_mut::<Node>(fill) {
            node.width = Val::Percent(share * 100.0);
        }
        if let Some(mut t) = world.get_mut::<Text>(text) {
            if t.0 != said {
                t.0 = said;
            }
        }
    }
}

/// A line of the panel (`style`).
fn line(world: &mut World, panel: Entity, kind: Kind, text: String) -> Entity {
    let (size, colour, indent, breaks) = style(kind);
    world.spawn((Text::new(text), TextFont { font_size: size, ..default() }, TextColor(colour), TextLayout::new_with_linebreak(breaks),
                 Node { margin: UiRect::left(Val::Px(indent)), ..default() }, ChildOf(panel))).id()
}

/// BF_IMPORT_SHOTS' frame (the module notes): the events seen, a shot saved when one is due, the quit
/// after a refusal's or a stop's. Whether every shot is saved and read back (always, without the hook).
fn shoot(world: &mut World, shown: &mut Shown, status: Option<&Status>) -> bool {
    let frames = shown.frames;
    let Some(shots) = &mut shown.shots else { return true };
    if frames == SHOT_FRAME {
        shots.note("screen", frames);
    }
    if let Some(s) = status {
        if !s.report.is_empty() {
            shots.note("checked", frames);
        }
        if let Some(p) = &s.progress {
            for (at, event) in [(0.25, "copy-25"), (0.5, "copy-50"), (0.75, "copy-75")] {
                if p.share() >= at && s.end.is_none() {
                    shots.note(event, frames);
                }
            }
        }
        // (#764: as the conversion starts, and half way)
        if let Some(m) = s.movie.as_ref().filter(|_| s.converting()) {
            shots.note("movies", frames);
            if m.share() >= 0.5 {
                shots.note("movies-50", frames);
            }
        }
        // (#790: as the launcher's starts, and half way through its videos)
        if let Some(d) = s.demo.as_ref().filter(|_| s.converting_demos()) {
            shots.note("demos", frames);
            if d.share() >= 0.5 {
                shots.note("demos-50", frames);
            }
        }
        match &s.end {
            Some(End::Done(..)) => shots.note("done", frames),
            Some(End::Failed { refused: true, .. }) => shots.note("refused", frames),
            Some(End::Failed { .. }) => shots.note("stopped", frames),
            None => {}
        }
    }
    if frames >= shots.next {
        if let Some(event) = shots.waiting.pop_front() {
            shots.count += 1;
            let file = shots.dir.join(format!("{:02}-{event}.png", shots.count));
            let _ = std::fs::create_dir_all(&shots.dir);
            println!("{SHOTS_HOOK}: frame {frames}: {}", file.display());
            world.spawn(Screenshot::primary_window()).observe(save_to_disk(file));
            shots.next = frames + SHOTS_GAP;
            shots.last = Some(frames);
            if matches!(event, "refused" | "stopped") {
                shots.quit = Some(frames + SHOTS_QUIT);
            }
        }
    }
    if shots.quit.is_some_and(|q| frames >= q) {
        println!("{SHOTS_HOOK}: the import didn't put the files in: the run ends with 1");
        std::process::exit(1);
    }
    shots.settled(frames)
}

#[cfg(test)]
mod tests {
    use super::settings::Env;
    use super::*;

    /// The screen is a player's: the front end first in a run that leaves nothing alone for an agent or
    /// a tool (not a test run, no BF_SETTINGS, no BF_EDITOR_ hook: play_settings.rs `private_run`), or
    /// any run of the front end with BF_MISSING_SHOT, BF_TEST_DROP or an image named first (#763); a run
    /// that starts a map never has it. #762's review: an agent's BF_SETTINGS=none run (a sound or input
    /// check) says what is missing and exits.
    #[test]
    fn whose_screen() {
        let shown = |menu_first, vars: &[(&str, &str)]| shown_in(menu_first, false, &Env::of(vars, Some("C:/app/BruteForceReloaded")));
        assert!(shown(true, &[]), "a player's run");
        assert!(shown(true, &[("BF_MUTE", "1"), ("BF_NO_HUD", "1"), ("BF_SETTINGS", " ")]), "switches that aren't markers, BF_SETTINGS empty");
        let private = [("BF_SETTINGS", "none"), ("BF_SETTINGS", "C:/t/settings.toml"), ("BF_EDITOR_TOOL", "0.3,scenery"), ("BF_CAPTURE", "c:/caps"),
                       ("BF_BACKGROUND", "1"), ("BF_MENU_PRESS", "a@0.5"), ("BF_TEST_GOTO", "0,0,0,0"), ("BF_STATE_LOG", "s.log"), (SHOTS_HOOK, "shots")];
        for var in private {
            assert!(!shown(true, &[var]), "{var:?}");
            assert!(shown(true, &[var, (SHOT_HOOK, "s.png")]), "{var:?} with {SHOT_HOOK}");
            assert!(shown(true, &[var, (import::DROP_HOOK, "D:/bf.iso")]), "{var:?} with {}", import::DROP_HOOK);
            assert!(shown_in(true, true, &Env::of(&[var], None)), "{var:?} with an image named first");
        }
        assert!(shown(true, &[(SHOT_HOOK, "s.png")]), "{SHOT_HOOK} alone, itself a test run's marker");
        assert!(!shown(false, &[]), "a map straight away");
        assert!(!shown(false, &[(SHOT_HOOK, "s.png")]), "a map straight away, with {SHOT_HOOK} too");
        assert!(!shown_in(false, true, &Env::of(&[], None)), "a map straight away imports on the console (play_import.rs `first_on_console`)");
    }

    /// BF_IMPORT_SHOTS' shots: an event once, the next shot `SHOTS_GAP` frames on, settled
    /// `SHOTS_QUIT` frames after the last.
    #[test]
    fn the_shots() {
        let mut s = Shots::new("shots".into());
        assert!(s.settled(0));
        s.note("checked", 10);
        s.note("checked", 11);
        assert_eq!((s.waiting.len(), s.next), (1, 14));
        assert!(!s.settled(14));
        s.waiting.clear();
        s.last = Some(14);
        assert!(!s.settled(20) && s.settled(14 + SHOTS_QUIT));
    }
}
