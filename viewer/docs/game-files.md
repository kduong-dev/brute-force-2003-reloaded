# The game's files: where Reloaded finds them (#762, the first ticket of the release epic #44)

`src/game_dir.rs` (the lookup, in the lib) and `src/bin/play_game_files.rs` (bf_play's check, and when
the first-run setup comes up: #801, [setup.md](setup.md)). Reloaded reads the original game's own files
and ships none of them: it needs a copy of the disc. This page says where bf_play, bf_level and bf_viewer
look for that copy, the folder layout beside the exe that a player's copy has (which the import fills
from the player's disc image, #763:
[import.md](import.md); its last parts, the movies' conversion, #764, and the Game Demos launcher's, #790, fill
`converted\`), and what Reloaded does
when the files aren't there. Before #762 the three binaries had a lookup
each, which went through `CARGO_MANIFEST_DIR` (set only by `cargo run`), so a standalone exe found the
data only when started from the right folder. What Reloaded reads at runtime, file by file, is in the
git-ignored `todo/44-release/leads.md` §2.

## The layout beside the exe

Reloaded's own (#762). A folder `game` beside the exe holds the disc's files in the disc's own layout,
and what is made from them once (or the folder the player chose at the first-run setup, #801, laid out
the same way: "The order" below):

```
<the exe's folder>\
  bf_play.exe
  game\
    BruteForceReloaded.ico     the setup's icon file (#849), written on Play from the game's picture
    default.xbe                the disc's (the P8 bump maps' normal palette, the boot screen's pictures)
    data\common.tgz            and every other data\*.tgz: the levels (56 in all on the PAL disc)
    data\sounds\               the *.xwb banks (the levels' sounds, the music)
    data\ml-sounds\en\         the English *-en.tgz banks (the voices, the menu's music)
    converted\movies\<name>\   a movie's frames (0001.jpg ...) and its audio.wav (menu.md, briefing.md)
    converted\demos\           the Game Demos launcher: cdx.inx, ui\, media\, videos\<stem>\ (menu.md)
```

* The release's zip names the exe `BruteForceReloaded.exe` (tools/package.ps1, #765,
  [release.md](release.md)), and its run writes `logs\` beside it too; nothing here depends on the exe's
  name.
* `game\` is the disc's root, so `data\` sits beside `default.xbe` as on the disc: the bump maps'
  palette is read from `<data>\..\default.xbe` (`bf/character.rs` `Game::load`), and the boot screen's
  pictures (`bf/boot_screen.rs`, menu.md "Starting up", #381).
* Of the disc's data folder Reloaded reads the `.tgz` files, `sounds\` and `ml-sounds\en\`. A copy of the
  whole `data\` folder works too: the rest (`movies\`, `movies-pal\`, the other languages) is never read.
* `converted\` holds what is made from the disc: `converted\movies\<name>\`, laid out as a developer's
  `decompiled\movies\<name>\` (menu.md "Background" and "Starting up", briefing.md "Converting the
  movies"), and `converted\demos\`, the title's Game Demos launcher, laid out as a developer's
  `decompiled\demos\` (#790: its config `cdx.inx`, its pictures, font and sounds in `ui\`, the previews
  in `media\`, the videos' frames in `videos\<stem>\`; menu.md "Game Demos"). The boot screen's
  pictures are read from `default.xbe` itself (#381), so `converted\` has no `boot\`.
* #763's import writes `game\` and its manifest, `game\import.toml` ([import.md](import.md)): a player
  drops the disc's image on the window, or copies the files by hand. Its last part (#764) converts the
  disc's movies with the player's ffmpeg into `game\converted\movies\` (import.md "The movies"; a
  developer's `tools/convert_movies.py` makes the same folders), then (#790) the Game Demos launcher's
  files into `game\converted\demos\` (import.md "The Game Demos launcher"; a developer's
  `tools/convert_demos.py`).

## The order

The data folder is the first of these with `common.tgz` in it (`game_dir::Lookup::places`, `find`):

1. **`BF_DATA_DIR`**, as it is. A run that names a folder means that one: without `common.tgz` in it the
   run says so (below) and looks no further, though another place has the files. Empty is unset.
2. **The player's copy:** the folder the first-run setup put it in, when that isn't `game` beside the
   exe (#801, `Source::Chosen`: the saves' install file's `[game-files] folder`, read as bf_play starts,
   play_saves.rs `start`, before `--import`, which writes there, and set for the run's lookup,
   `game_dir::choose`; [setup.md](setup.md), "Where the choice is kept"; OPTIONS' Game Folder changes it,
   setup.md "OPTIONS' Game Folder"), then **`game\data` beside the exe** (`std::env::current_exe`'s folder); or,
   instead of both, the folder **`BF_GAME_DIR`** names (#763: where a test's import writes, and then
   plays from). bf_level and bf_viewer have no saves, so no chosen folder: `game` beside their exe.
3. **`..\Brute Force\data` beside the crate**, by `CARGO_MANIFEST_DIR`. It is read as the run starts:
   `cargo run` sets it, and a release exe, which isn't run by cargo, carries nothing of the machine it was
   built on.
4. **`Brute Force\data`, then `..\Brute Force\data`, under the working folder.**

3 and 4 are the developers' layout (the disc copied to `Brute Force\` beside the repository's README),
the lookup as it was before #762, with the same paths: `cargo run` in the main checkout finds the data
by 3, a git worktree by `BF_DATA_DIR`.

A **converted file** (a movie's frames and sound, the launcher's config: `game_dir::converted`) is
looked for in the same order, each file on its own (the first place that has that file):
`..\converted` beside BF_DATA_DIR's folder, then `..\..\decompiled` (a worktree's BF_DATA_DIR names the
main checkout's `Brute Force\data`, whose `decompiled\` is two up), then `converted` in the setup's
folder, then `game\converted` beside the exe, then `..\decompiled` beside the crate, then `decompiled` and `..\decompiled` under the working
folder. Before #762 the front end looked beside the crate and under the working folder first and beside
BF_DATA_DIR last; in the developers' layout those are one folder, so the files found are the same. Once a
run has found its copy, they are looked for from that copy's place on, not in the places before it, which
have no copy (#1026): the copy's own `converted` folder, there or not yet, then those of the later places
that are there.

**What a look found is kept for the run** (#1026, `game_dir::Kept`). A look at a network folder that can't
be reached holds its thread some 21 s (#872), and Windows keeps that failure only so long: 70 s later a
look takes as long again. So a run looks before its window is up or on a thread of its own (play_menu.rs
`boot_thread`), and what the window's thread asks afterwards (`found`, `data_dir`, `converted`) is the
answer kept. It is kept for the lookup that gave it, and dropped when the setup chooses a folder
(`choose`), the one chosen before too, so the next call looks again: OPTIONS' Game Folder may have just
copied the files into the folder the install file names, which had none when the run started, so the run
took another copy, and the last page says that one may be deleted. A look that finds no files is not kept.
The import fills `game\` while Reloaded runs. It copies `common.tgz` last (and takes it away first when it
has anything to write), so a folder is found once its copy is whole, never half way through (import.md,
"The copy").

## When they aren't there

When no place has `common.tgz` (or `BF_DATA_DIR` names a folder without it):

* **A run with no screen for a player** says what is missing on the console and exits with 1, before its
  window opens (within a second: it is the first thing `main` does after the settings). That is every
  run that leaves the player's folders alone (play_settings.rs `private_run`, as the saves, the editor's
  maps and the thumbnails' cache ask it): a test run (`test_run`: `BF_CAPTURE`, `BF_BACKGROUND`,
  `BF_DETERMINISTIC`, the `BF_TEST_*`, `BF_MENU_*`, `BF_END_*` and `BF_RESULTS_*` hooks, `BF_AUTOPILOT`, `BF_SCREENSHOT`,
  `BF_STATE_LOG`, `BF_MISSING_SHOT`), a run with `BF_SETTINGS` set (an agent's sound or input check sets
  `BF_SETTINGS=none`, and nobody watches its window: #762's review) and one with a `BF_EDITOR_*` hook.
  It is also a run that starts a map straight away (`BF_MAP`, `--test`, `--edit`, any hook of the front
  end's `wanted`) and the prompt sheet (`BF_PROMPT_SHEET`). bf_level and bf_viewer always do this
  (`game_dir::require`): they have no screen of their own. The setup's test hooks (`BF_MISSING_SHOT`,
  `BF_TEST_DROP`, `BF_TEST_SETUP`, `BF_TEST_PICK`) are the exception: they put the setup up in a test run
  of the front end, to drive it (setup.md, "Test hooks").
* **A player's run** (the front end first, none of those) opens its window as always: `main` doesn't look
  for the files for it (`check` returns; #872, a network folder that can't be reached holds a look some 21 s,
  with no window yet). Its boot's thread (play_menu.rs `boot_thread`) finds the same, reads the boot screen's
  pictures, and says what it found, then what it read (`BootSays::Looked`, `Read`): `start_boot` waits up to
  250 ms for the first (`LOOK_WAIT`: a folder on a disk answers in milliseconds, so the pictures are in the
  first frame), and after a second without it the boot screen says what it waits for ([setup.md](setup.md) "A
  folder that can't be reached"). `finish_boot` puts **the first-run setup** up in the
  boot screen's place (#801, [setup.md](setup.md)): its pages lead the player from choosing the disc and
  the folder to the copy and the game, in the front end's 640 x 480 scaled to the window, in Windows' own
  fonts (the game's are in `common.tgz`), with Reloaded's version ("v0.1.0 (alpha)") in the bottom-right
  corner, where the title has it and in its colour (play_menu.rs `VERSION_CORNER`, drawn by
  play_setup_look.rs `draw`; #765, [release.md](release.md)). The message below goes to the console too. The release has no console
  (#765: what it would say goes to `logs\latest.log` beside the exe), so the setup is how a player learns
  it. (#762's screen, before it, put the message up in Bevy's default font, FiraMono, whose 95 ASCII
  letters left a path's others out; the setup falls back to it only when Windows' fonts aren't there.)

The message (`game_dir::Trouble::lines`, Reloaded's own words; on the console, and on the setup's page
when `BF_DATA_DIR` is set) says:

* **bf_play's, with no `BF_DATA_DIR`** (#763): "Brute Force Reloaded needs the game's files", then **"Drop
  your Brute Force disc image (.iso) on this window."** (a PC can't open an Xbox disc, so the import
  leads, [import.md](import.md)); that Reloaded plays the original Brute Force (Xbox, 2003) from the
  player's own copy of the disc and copies the files it needs out of the image (1.17 GB), once, into
  `game\` beside the exe (its whole path); and, smaller, that copying `default.xbe` and the data folder
  from the disc into that folder by hand works too. The console has its own line in the drop line's place
  ("Import your Brute Force disc image (.iso): drop it on Reloaded's window, or run  bf_play.exe --import
  <image.iso>"), and **the folders looked in**, with why (beside the exe, BF_GAME_DIR, beside the source:
  cargo run, under the working folder), **on the console only** (`Kind::Console`, `Kind::Place`): they
  don't help a player, who can't act on them (#763's lead). A cargo build's exe without `BF_GAME_DIR`
  has the copy-by-hand message instead (the import doesn't write beside it: import.md, "Where it writes").
* **bf_level's and bf_viewer's**, which have no import: to copy `default.xbe` and the data folder from the
  disc into `game\` beside the exe (its whole path), so that `game\data\common.tgz` (its whole path) is
  there; which parts of the data folder are read; and every folder looked in, with why.
* with `BF_DATA_DIR` naming a folder without `common.tgz`: that folder, and to point the variable at a
  copy's data folder or leave it unset to use the copy in `game\` beside the exe. No import is offered:
  that run reads the folder the hook names.

The setup takes the disc image (or a folder the disc was copied into) by Browse or by a drop on the
window, checks it, lets the player choose the folder the files go in (`game\` beside the exe at first),
and copies them there; once the files are in, its Play runs the boot again in the same run and the menu
comes in (no restart). A refused image or folder has its words on its page. An image named on the command
line (an `.iso` dropped on the exe) puts the setup up with it as the boot starts; with the files there
already, its first page offers Play now. When the install file names a folder and the files aren't in
it (a drive unplugged, the folder moved), the first page names that folder and what is wrong, with Look
again (#801's review). All of it is in [setup.md](setup.md), and the import under it in
[import.md](import.md), "On the screen: the setup".

A data folder that's there but **doesn't read** (`Game::load` fails: a broken `common.tgz`) is said the
same way, "Brute Force Reloaded can't read the game's files", with the folder and the error's words: a
run with no screen for a player exits with 1 where it finds out (in `main` for a map, in `finish_boot`
for the front end), a player's run gets the setup, whose first page says so ("The game's files need
copying again", the folder and the error's words): a copy into that folder is fresh, every file copied
again (import.md, "The repair").

A copy that has `common.tgz` but lacks another part Reloaded reads starts as before, with a line on the
console for each part (`game_dir::gaps`, play_game_files.rs `say_gaps`: from `check` in a run with no screen
for a player, from the boot's thread in a player's): `default.xbe` beside the data
folder (the bump maps' palette and the boot screen), `data\sounds\` (the levels' sounds and music), `data\ml-sounds\en\` (the
voices and the menu's music), and the levels (no `.tgz` but `common.tgz`):
`game files: the copy in <folder> has no data\sounds\: Reloaded goes on without the levels' sounds and
music`. Each loader still says what it didn't find, as before. A whole copy prints nothing.

**The boot's thread stopping with an error** (a bug, #1027) is none of these: the setup puts up a page that
says so with the error's words, and Quit ([setup.md](setup.md), "An error Reloaded didn't expect"), and a run
with no screen for a player exits with 1.

The schedule is the one Reloaded had without it: the setup is put up and run (its input, the drops and
the import's progress read) by `finish_boot` (an exclusive system already in `Update`'s boot chain),
with no system of its own. OPTIONS' Game Folder puts it up over the menu through play_menu.rs
`change_folder`, the one system it adds (setup.md, "Input").

## Test hooks

* `BF_DATA_DIR=<folder>`: the data folder (the one `common.tgz` is in), over every other place. A git
  worktree has no `Brute Force\` of its own: it sets this to the main checkout's (CLAUDE.md).
* `BF_MISSING_SHOT=<file.png>`: puts the first-run setup up whatever else marks the run (so with
  `BF_BACKGROUND=1` an agent's run doesn't take the focus), saves its first page at the setup's 20th frame
  and quits at its 40th (#801: #762's screen saved at its 10th and quit at its 30th, and its 10th came out
  black now and then). It is a test run's marker itself (play_settings.rs `TEST_HOOKS`, settings.md), so the player's
  settings file is never read or written. It needs a run of the front end (play_menu.rs `wanted`: no
  `BF_MAP`, and no `BF_CAPTURE` or other map hook unless with `BF_MENU_PRESS`) and no files
  (`BF_DATA_DIR` naming a folder without them, or the exe copied to a folder where nothing is), or files
  that don't read (the setup's "need copying again" page). Without either it has no screen to save and would never
  quit, so it says so and exits with 1 (#762's review): a run that doesn't start on the front end at
  once (play_game_files.rs `check`), the front end's once its boot has read the files (`files_read`, a
  few seconds in). A disc given before its quit (`BF_TEST_DROP`, below) holds the quit off.
* `BF_GAME_DIR=<folder>` (#763, `game_dir::GAME_HOOK`): the folder of a player's copy in place of the
  setup's chosen folder and `game\` beside the exe, as the lookup's second place and as the folder the
  import writes. A test imports into a scratch folder with it (or with the exe copied into one), never
  beside a build slot's exe. Empty is unset.
* `BF_TEST_DESKTOP=<folder>` and `BF_TEST_REPLACE=yes|no` (#849, `play_setup.rs` `DESKTOP_HOOK`,
  `REPLACE_HOOK`): where the setup's last-page Play puts the desktop shortcut (never the real
  desktop in a test) and the answer to its replace question: [setup.md](setup.md), "Test hooks".
* `BF_TEST_DROP=<path>` and `BF_IMPORT_SHOTS=<folder>` (#763): an image dropped on the setup, and the
  setup saved as it goes: [import.md](import.md), "Test hooks". The setup's own (`BF_TEST_SETUP`,
  `BF_TEST_PICK`, `BF_TEST_WINGET`, `BF_TEST_FREE`, `BF_TEST_SETUP_FAIL`) and `BF_SAVES_DIR` for the chosen folder:
  [setup.md](setup.md), "Test hooks".

## How it was checked

#801's checks of the setup in this screen's place, of a chosen folder found by the next start, and of a
normal start against main's exe, are in [setup.md](setup.md), "How it was checked".

#763's checks of the screen with the import, and of a run on an imported copy, are in
[import.md](import.md), "How it was checked": the new message on the screen and the console, and the
captures and schedules of runs on an imported `game\` against main's exe (0 frames differ).

#762's build against main's 19c1ae6 exe, every run with `BF_MUTE=1`:

* `cargo build --bins`: no warnings. `cargo test -q`: the 196 library tests (2 ignored) and bf_play's
  1399 (1 ignored) pass. `game_dir`'s 7 (the order, the first place with the file, BF_DATA_DIR over the
  rest, the message with and without the cargo-run place and with no folder twice, the converted files,
  the gaps, the unreadable message) each make their places in a scratch folder of their own, so they
  pass with and without a `Brute Force\` beside the checkout.
* **The layout beside the exe.** The exe copied into an empty scratch folder with `game\` beside it (the
  main checkout's `Brute Force\default.xbe` and `data\`, and `decompiled\movies\menuBack\` as
  `game\converted\movies\menuBack\`), started from `C:\` with no `BF_DATA_DIR` or `CARGO_MANIFEST_DIR`:
  `BF_MAP=sdm_e34 BF_TEST_GOTO=0,0,0,-20 BF_TEST_FIRE=1 BF_CAPTURE_FRAMES=60 BF_BACKGROUND=1` reaches
  sdm_e34, and its 60 frames are main's run with `BF_DATA_DIR`'s, frame for frame
  (`python tools/capture_diff.py frames`: 0 differ). The front end's run (`BF_MENU_PRESS=a@0.5
  BF_MENU_FRAMES=60`: the title, A, the main menu over its movie from `game\converted`): 0 of 60 differ
  too. bf_level (`BF_SCRIPT_CHECK=1`: 179 scripts read, 0 not) and bf_viewer (`--dump brutus 0 0`) read
  the same copy from there.
* **The developers' runs are as before.** Those two runs with `BF_DATA_DIR` (a worktree's way), and the
  map's with `CARGO_MANIFEST_DIR` at the main checkout's `viewer\` and no `BF_DATA_DIR` (what `cargo run`
  there sets), against main's exe with the same hooks: 0 of 60 frames differ in each. With
  `BF_SCHEDULE_DUMP=1` every schedule's order is main's: the map run's 745 `SCHED` lines and the front
  end's 673 are the same, each system at the same index.
* **No files, a test run.** The exe copied into an empty folder and started from `C:\` with no
  `BF_DATA_DIR`: with `BF_MAP`, with `BF_BACKGROUND` alone (the front end's path), with `BF_CAPTURE`,
  with `BF_MENU_PRESS` and with `BF_PROMPT_SHEET`, each prints the message and exits with 1 before a
  window opens, in about a tenth of a second (PowerShell's `Measure-Command`: 98 ms with `BF_MAP`, 113 to
  169 ms on the front end's path, where main's exe took 2.1 to 3.3 s, its window opened first).
  `BF_DATA_DIR` naming an empty folder prints the BF_DATA_DIR message. A data folder whose `common.tgz`
  isn't gzip prints the four gap lines and "can't read the game's files ... invalid gzip header", exit 1:
  at once with `BF_MAP`, after the window opens (about 1.8 s) on the front end's path, where
  `finish_boot` finds out. bf_level and bf_viewer with no files: the message, exit 1. `cargo run` in a
  git worktree with no `BF_DATA_DIR`: the message, with the worktree's `Brute Force\data` among the
  places (beside the source: cargo run). The first start of a freshly copied exe took about 18 s before
  any of Reloaded ran (most likely the virus scan of a new 455 MB file); the times are of the starts
  after it.
* **No files, the screen.** The exe in an empty folder, started from `C:\` with `BF_SETTINGS=none`,
  `BF_MUTE=1` and no other hook, on the first round's gate (no test marker): the window opened with the
  message, still up when it was grabbed at 10 s (it waits for Esc), and the run was then killed. That
  run exits now (below). `BF_MISSING_SHOT` with `BF_BACKGROUND=1` saved the three messages' screens (no
  files, BF_DATA_DIR naming an empty folder, the unreadable copy), each quitting by itself at its 30th
  frame.

**After #762's review** (the gate `private_run`, `BF_MISSING_SHOT` a test run's marker that exits
without a screen to save, the notes' line break), merged with main e843d65 (#739's unlocks) and checked
against main's e843d65 exe:

* `cargo build --bins`: no warnings. `cargo test -q`: the 196 library tests (2 ignored) and bf_play's
  1408 (1 ignored) pass, among them `whose_screen` (play_game_files.rs: a player's run has the screen;
  `BF_SETTINGS` set, a `BF_EDITOR_*` hook and each kind of test run don't, unless with
  `BF_MISSING_SHOT`; a run that starts a map never does) and play_settings.rs's markers with
  `BF_MISSING_SHOT` among them.
* **No files** (the exe in an empty folder, from `C:\`): `BF_SETTINGS=none BF_MUTE=1` and nothing else
  prints the message and exits with 1 in 0.2 s, before a window opens (197 and 204 ms, timed in Git
  Bash with its own start-up in it; `BF_MAP` 213 ms, `BF_BACKGROUND` alone 194 ms). A player's run
  with no hook at all wasn't started: it reads the player's settings file, which an agent's run
  mustn't. The gate is `whose_screen`'s, and the screen is the one `BF_MISSING_SHOT` saves.
* **`BF_MISSING_SHOT`** with `BF_BACKGROUND=1`: with no files the screen is saved and the run exits
  with 0 in 1.7 s, after #739's `unlocks: common's default-global-gameflags.xmb couldn't be read`
  line (its plugin reads `common.tgz` as the app is built, and goes on without it); with
  `CARGO_MANIFEST_DIR` set the screen has the cargo-run note, now broken between words; a `common.tgz`
  that isn't gzip gives the "can't read" screen. With the main checkout's files, the front end's run
  exits with 1 in 5.5 s, once its boot has read them ("are there and read: no missing-data screen to
  save"), and with `BF_MAP` too at once (203 ms: "doesn't start on it").
* **Captures** with `BF_DATA_DIR`, as in the first round, against main's e843d65 exe: the map run and
  the front end's, 0 of 60 frames differ in each, and the 745 and 673 `SCHED` lines are main's.
