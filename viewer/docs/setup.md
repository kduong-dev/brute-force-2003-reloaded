# The first-run setup (#801, of the release epic #44)

`src/bin/play_setup.rs` (the pages, their input and test hooks), `src/bin/play_setup_look.rs` (how they
are drawn), `src/bin/play_game_files.rs` (when the setup comes up), and the import's machinery under it:
`src/bin/play_import.rs` (`Running`, the import's thread: the copy, the movies and the Game Demos
launcher, #763, #764, #790), `src/import.rs` (the disc's check and the folder's survey), `src/movies.rs`
and `src/demos.rs`. Where the chosen folder is kept: `src/bin/play_saves.rs` (`GameFiles`) and
`src/game_dir.rs` (`choose`).

A player who starts Reloaded without the game's files gets a setup of six pages, with Back and Next, in
Reloaded's own words: choose the disc, choose where its files go, get ffmpeg (or go on without it), copy,
play. It takes the place of #762's message and #763's "drop your disc image on this window" screen
([game-files.md](game-files.md), [import.md](import.md)); the import underneath is theirs, unchanged. The
product owner asked for it on 2026-12-18 ("a wizard with friendly UX").

## For a player

1. Start `bf_play.exe`. Without the game's files the setup's first page comes up: what Reloaded needs (an
   image of the Brute Force disc or a folder it was copied into, the European disc, about 3.4 GB, ffmpeg).
2. **Your Brute Force disc:** Browse for the `.iso` (or for the folder the disc was copied into), or drop
   it on the window. The page says at once what it is.
3. **Where the game's files go:** `game` beside `bf_play.exe` at first; Browse for another folder or
   drive. The page says the space needed and free, and refuses a folder that can't be used, with why.
4. **Movies and demos:** whether ffmpeg is on the PC. Without it: install it with winget from the page,
   or by hand, or continue without the movies and the title's DEMOS.
5. **Copying:** one bar, the step, the time left; Cancel stops it, and Copy again goes on from there.
6. **Ready to play:** what was copied, what is missing and how to add it later; Play starts the game.

The next start finds the files in the chosen folder and goes straight to the title. An `.iso` dropped
on `bf_play.exe` itself opens the setup with that disc chosen; `bf_play.exe --import <image>` still
imports on the console (import.md, "The console").

## The pages

The page number and the six squares at the top right are the step (`Page::step`); a page has its words,
its buttons (Browse ..., in the body) and Back and the way on in the row under the panel.

1. **Welcome to Brute Force Reloaded** (`welcome`): what Reloaded is, that the setup copies what it needs
   once, and what is needed: the image or folder, the European (PAL) disc ("Reloaded is made and tested
   with it, and other discs aren't supported yet"), "about 3.4 GB free on a drive: 1.17 GB of the game's
   files, and about 2.2 GB of movies and demos" (the PAL disc's 1,169,186,390 bytes, and the movies' and
   the launcher's planned room, `MOVIES_BYTES` and `DEMOS_BYTES`: the plans' "about 1.60 GB" and "about
   0.64 GB" on #763's console; they come to 1.45 and 0.47 GB), and ffmpeg. Quit and Next.
   * Files that are there but **don't read** (a broken `common.tgz`, game-files.md): "The game's files
     need copying again", the folder and the error first. The copy into that folder is then fresh (every
     file copied again, import.md "The repair").
   * An image **named on the command line** while the files are there: "The game's files are in this
     folder already", and **Play now** in Quit's place (the files as they are), or Next (copy what is
     missing, convert what isn't there).
2. **Your Brute Force disc** (`disc_page`): the chosen disc in a box ("No disc chosen yet"), **Browse for
   an image...** and **Browse for a folder...** (Windows' own dialogs: Windows has no dialog that picks a
   file or a folder, so two buttons), and the check's answer, made on a thread with #763's checks
   (`import::open`, `check`) as soon as a disc is chosen:
   * the PAL disc: "Brute Force, version 7, Europe (PAL): the disc Reloaded is made with." in green, and
     what will be copied (173 files, 1.17 GB, then the movies and the launcher to convert);
   * another Brute Force disc (the Japan/Asia one, a US one): its title, version and region, the import's
     warning in amber, and the way on is **Use it anyway** (the product owner's decision 4 of 2026-12-13
     on #767: warn and continue. #801's text says to refuse "a non-PAL disc"; the two disagree, and this
     follows #767's decision: a question for the product owner);
   * a refusal in the import's own words, in orange: not an Xbox disc image, an Xbox disc but not Brute
     Force ("it is BLiNX: The Time Sweeper (title id 4D530013)"), compressed, part of a split image, a
     folder with no `default.xbe`; then "Choose another image or folder." Next stays off.
3. **Where the game's files go** (`folder_page`): the folder in its box, what it is ("The usual place: a
   folder named game beside Reloaded.", "A new folder, Brute Force, in the one you chose, which holds other
   things.", the one an earlier setup chose), **Browse...** and **Use the usual place** (when the folder
   isn't it). A folder picked that holds other things gets a `Brute Force` folder of its own in it
   (`game_folder_in`: an empty folder, one that doesn't exist yet, or one with a copy in it is used as it
   is). The folder is looked at on a thread (`survey`, for the disc chosen) and the page says:
   * "Space needed: about 3.40 GB (the game's files 1.17 GB, the movies 1.60 GB, the Game Demos launcher
     0.64 GB). Free on the drive: 101.20 GB." (`space_lines`: the import's plan there, with what an
     earlier copy left counted out, and the movies' and launcher's plans), then "Reloaded can write here,
     and the drive has the room." in green;
   * warnings: room for the game's files but not for the movies and demos ("... (about 1.97 GB more):
     free some room, or choose another drive."), and a folder in OneDrive (under `%OneDrive%`,
     `%OneDriveConsumer%` or `%OneDriveCommercial%`: "which would upload the gigabytes, and fetch those it
     keeps online only as Reloaded reads them. A folder outside OneDrive is better.");
   * refusals (`Refusal`), each with what to do, Next off: a folder kept with Reloaded's builds (a cargo
     build's folder, under a target folder or `.cargo`: play_import.rs `with_builds`, import.md "Where it
     writes"); one Windows keeps for installed programs ("Programs can't write under Program Files or the
     Windows folder without an administrator's rights. Choose a folder of your own: in Documents, say, or
     on another drive.", Windows' words under it); another one Windows doesn't let Reloaded write in; a
     drive that isn't there; a file in the way; the folder the disc was copied into; a drive without the
     room for the game's files ("The game's files need 1.24 GB free on the drive (with a little to
     spare), and it has 0.30 GB."). Whether Reloaded can write is tried (`import::can_write`: a probe file
     made and taken away in the folder, or in the nearest folder of its path that is there, so nothing is
     made before the copy).
4. **Movies and demos** (`ffmpeg_page`): why ffmpeg is needed and about how long the conversions take
   ("about 4 more minutes (40 movies, 24 parts of the launcher)", at `FRAME_RATE` and `DEMO_RATE`). ffmpeg
   is looked for as movies.rs `find` does (beside the exe, PATH, the PATH Windows has now, winget's Links
   folder: import.md "The PATH Windows has now"), on a thread.
   * Found: "ffmpeg 7.1-essentials_build-www.gyan.dev is ready (in winget's Links folder):" and its path;
     Next.
   * Not found: what is left out without it (in amber), **Install with winget** (winget in a window of
     its own, where it shows its progress and asks its questions: `winget install --id Gyan.FFmpeg
     --exact --source winget`; the setup installs nothing by itself), **Look again**, the command, and
     ffmpeg.org's way (its `ffmpeg.exe` beside Reloaded, the exe's folder named); the way on is
     **Continue without**. While the page waits it looks again every 3 s (`RECHECK`), so an ffmpeg
     installed meanwhile, by the button or by hand, is found without starting Reloaded again; when winget
     ends without one, the page says so ("winget ended without installing it (exit code 1): its window
     said why."), and when winget isn't there, how to get it.
5. **Copying** (`copy_page`): From and Into, the step ("Step 1 of 3: copying the game's files", "Step 2 of
   3: converting the movies", "Step 3 of 3: converting the Game Demos launcher"), **one bar** over the
   three, the file, movie or part at hand ("294 of 1,169 MB (25%): data\m09_c.tgz, 34 of 173", "mb01, 21
   of 40: 3,576 of 3,982 frames (50% of the movies)"), and the time left ("Working out the time left...",
   then "Less than a minute left", "About a minute left", "About 3 minutes left"). Without ffmpeg there is
   one step and the launcher's parts that need none. **Cancel** (or Esc, B, the window's close) stops it
   as #763's Esc did: the file being copied isn't kept (`.part`), `common.tgz` comes last so the folder
   isn't the game's until the copy is whole, and a movie or launcher part is made under a temporary name,
   so nothing half made is ever read. The page then says what was kept, with Back and **Copy again**
   (which goes on from where it stopped: import.md "Importing again"). A copy that fails says why in the
   import's words, with Back, Copy again and, when the files are in and only a conversion failed, **Play
   without them**.
6. **Ready to play** (`done_page`): "The game's files are in:" and the folder; the copy's summary
   ("Copied 106 files (0.58 GB) in 9.7 s, 59 MB/s; 67 were there already."), the movies' and the
   launcher's; what is missing and how to add it later ("To add them later, install ffmpeg (...), then
   drop your disc image on bf_play.exe: Reloaded copies nothing it has already, and converts them."), and
   where the folder is noted. **Play**: the boot runs again in the same run (play_menu.rs `finish_boot`,
   as after #763's import), the page saying "Starting the game..." with its buttons off until the boot
   has read the files, then the title comes in.

**`BF_DATA_DIR` naming a folder without the files** has no setup: the run reads only that folder, so the
page is the trouble's words ("Brute Force Reloaded can't find the game's files", game-files.md) with
Quit, and no step squares.

### The bar and the time left

The bar is the share of the whole: each step weighs the time it is guessed to take at the fits
(`pace`: the bytes at `COPY_RATE`, 60 MB/s, #763's slowest import here; the movies' frames at
`FRAME_RATE`, 380 a second, #764's on the screen; the launcher's videos' at `DEMO_RATE`, 300 a second,
this setup's run below; `PARTS_TIME`, 3 s, for the launcher's other parts), so it moves at about one
pace through the three, and never goes back. The time left is the step's units left at the rate the
step has gone (after `TIMED_AFTER`, 3 s), and the later steps' at their fits: the movies at the rate
they have timed ffmpeg once they have, the launcher's videos at the slower of that and `DEMO_RATE`.
In the run below the movies went at 468 frames a second and the launcher's videos at about 300: the
movies' rate alone made the time left half way through the movies "about a minute" for 2 min 20 s.

## Where the choice is kept

In the saves' install file, `%APPDATA%\BruteForceReloaded\saves\install.toml` ([saves.md](saves.md)),
its section `[game-files]`:

```toml
[game-files]
folder = "D:\\Games\\Brute Force"
```

* Written as the copy starts (`remember`, before the first file), so a copy that stops is found and
  finished at the next start; written only when the folder isn't `game` beside the exe (choosing the
  usual place again writes the key as a comment, so the section says none).
* Read as bf_play starts (play_saves.rs `start`, in `main` before anything looks for the game's files),
  and the lookup reads that folder before `game` beside the exe (game_dir.rs `choose`; game-files.md
  "The order"). A file the save can't read is said and left alone (saves.md "Reading").
* Beside the saves, not beside the exe: a folder beside the exe would need the exe's folder to be
  writable (it isn't under Program Files), and the install file is the place for what the PC keeps for
  every profile (the deathmatch unlocks are there). Deleting `install.toml` forgets the folder too (its
  header says so): the next start then has the setup again, unless the files are in `game` beside the
  exe.
* `BF_GAME_DIR` still stands for both the folder the setup copies into and the lookup's player folder
  (the chosen folder isn't looked in then). A test run without `BF_SAVES_DIR` has no saves folder: its
  setup's choice holds for that run only, and the Done page says so.
* bf_level and bf_viewer don't read it (no saves there): they look in `game` beside their exe, as before.

## The look

Reloaded's own drawing in the front end's look (play_setup_look.rs): the game's fonts and panel pictures
are in `common.tgz`, the file the setup is there to copy. The panel has the shape of the game's OPTIONS
screen in the menus' footage (menu.md): a light blue title bar with a dark notch at its left, the title
in light letters with a dark edge, a dark blue body, a light blue strip down its right and along its
bottom, the button legend under it ("Enter or (A): choose   Esc or (B): back   Tab, the arrows or the
d-pad: move"). The colours are the front end's blues (the selected word's 215 236 251, the descriptions'
153 209 251), its INFO green for a good check, #763's amber for a warning, and Reloaded's own orange for a
refusal. The text is in Windows' own fonts from `%WINDIR%\Fonts`: Bahnschrift for the title (the nearest
of Windows' to the game's square title letters), Segoe UI for the rest and its semibold for the buttons;
Bevy's default font where a file isn't there. It is drawn on the front end's 640 x 480 screen
(play_menu.rs `Ui::screen`), scaled to the window, so it keeps its shape at any window size. A path is
on a line of its own, broken where the line ends (at any letter: a path has few spaces to break at), so
a sentence beside it doesn't break mid-word.

## Input

* **Keyboard:** Tab and Shift+Tab, or the arrows, move the focus (the arrows by rows: the body's buttons,
  then the bottom row); Enter or Space presses the button in focus; Esc or Backspace is Back (Cancel on
  the copy page, Quit on the first).
* **Pad:** the d-pad moves the focus, A presses, B is Back, START is the page's way on (Next, Use it
  anyway, Continue without, Play).
* **Mouse:** a click presses a button, a hover moves the focus to it (Bevy's `Interaction` on each
  button). The focus starts on what the page asks for first (Browse for a disc when none is chosen,
  Browse when the folder is refused, Install with winget when there's no ffmpeg), else the way on; it
  moves to the way on when a check goes well.
* **Drops:** a file or folder dropped on the window (winit's drop, Bevy's `FileDragAndDrop`) is the
  disc, on any page but the copy page while it copies: it goes to the disc page and is checked.

No system of its own: play_game_files.rs `wait` runs the setup from play_menu.rs `finish_boot` (already
in `Update`'s boot chain) each frame, so every schedule's order is the one Reloaded had without it.

## Test hooks

A test run (play_settings.rs `private_run`) never opens a dialog or runs winget, and without
`BF_TEST_SETUP` the setup goes on by itself (`auto_step`): Browse with `BF_TEST_PICK`'s picks, Next on
each page once it has checked, the copy, then Play, as #763's screen went on with a dropped image; a
refusal or a stop ends the run with 1 (after its shot, with `BF_IMPORT_SHOTS`), unless the files are there
already (an image named first: the game starts with them, #763's review).

* `BF_TEST_SETUP=<step>[;<step>...]` (`SETUP_HOOK`): the pages driven as a player would, a step at a time,
  each once the setup is idle (no check, survey, dialog or winget under way) and 6 frames after the last
  step and after a page is drawn (`STEP_GAP`). The steps: `enter`, `space`, `esc`, `backspace`, `tab`,
  `shift+tab`, `up`, `down`, `left`, `right`; `pad:a`, `pad:b`, `pad:start`, `pad:up`, `pad:down`,
  `pad:left`, `pad:right`; `click:<button>` and `hover:<button>` (the button's `Interaction` set as the
  cursor sets it), the buttons `quit`, `back`, `next`, `play`, `browse-image`, `browse-folder`, `browse`,
  `default`, `install`, `look-again`, `cancel`, `again`; `shot:<name>` (the window saved into
  `BF_IMPORT_SHOTS`' folder as `NN-<name>.png`, 4 frames on); `drop:<path>`; `quit` (once every shot is
  saved). `<step>@<n>` waits for the setup's frame n, and `<step>@<moment>` for a page (`welcome`, `disc`,
  `folder`, `ffmpeg`, `copy`, `done`) or an event: `checked` (the disc's check answered), `surveyed` (the
  folder's), `found` and `no-ffmpeg`, `copy-25`, `copy-50`, `copy-75`, `movies`, `movies-50`, `demos`,
  `demos-50`, `refused`, `stopped`, `failed`, `booting`. A step without `@` waits for the copy to end on
  the copy page; one with a moment fires while it copies. A script that doesn't end in `quit` leaves the
  run on its last page: give it a bound (`timeout`, `BF_MENU_SHOT`).
* `BF_TEST_PICK=<path>[|<path>...]` (`PICK_HOOK`): what each Browse picks in place of Windows' dialog, in
  turn; an empty one is the dialog cancelled. With the picks used up, a test run's Browse does nothing.
* `BF_TEST_WINGET=<program>` (`WINGET_HOOK`): run in winget's place by Install with winget, with winget's
  arguments and no window. A script that puts an ffmpeg in a scratch `%LOCALAPPDATA%`'s
  `Microsoft\WinGet\Links` (set `LOCALAPPDATA` for the run) plays winget's part.
* `BF_TEST_FREE=<bytes>` (import.rs `FREE_HOOK`): the free bytes every room check sees (the folder page's,
  the import's, the movies' and the launcher's), for "not enough room" without filling a drive.
* `BF_IMPORT_SHOTS=<folder>` (`SHOTS_HOOK`, #763's): the window saved as `NN-<name>.png`: at
  `BF_TEST_SETUP`'s `shot:` steps, or, when the setup goes on by itself, at each page and moment
  (`welcome` ... `done`, `refused`, `stopped`, `failed`), 4 frames after it at the soonest (`SHOTS_GAP`),
  the first not before the setup's 20th frame (play_game_files.rs `SHOT_FRAME`). A run whose setup
  copied the files quits once the boot has read them, unless `BF_MENU_SHOT` is set, whose menu shot ends
  it. A test run's marker.
* `BF_TEST_IMPORT_WAIT=<frames>` (`WAIT_HOOK`, #764's): a setup going on by itself waits that many frames
  on its last page before Play.
* `BF_TEST_DROP=<path>` (play_import.rs `DROP_HOOK`, #763's): that image or folder dropped on the window at
  the setup's 30th frame (`DROP_FRAME`), as the window's drop event.
* `BF_MISSING_SHOT=<file.png>` (play_game_files.rs `SHOT_HOOK`, #762's): the setup's first page saved at
  its 20th frame (`SHOT_FRAME`), and the run quit at its 40th unless a disc was given.
* `BF_GAME_DIR=<folder>` (#763's): the folder the setup offers first and copies into, and the lookup's
  player folder, over the one the setup chose. A test copies into a scratch folder with it (or with the
  exe copied into one, or a folder picked with `BF_TEST_PICK`), never beside a build slot's exe (refused
  anyway).
* `BF_SAVES_DIR=<folder>` (saves.md): where a test's setup notes its folder, and where its next run reads
  it. Without it a test run notes nothing.

The setup's first page is drawn by the setup's 10th frame on most runs, but not every time: #762's
screen came out black at its 10th frame now and then, and this setup's "can't read" page was black at
its 10th and 14th frames once on a busy machine (drawn at its 16th), so shots and steps wait for the 20th.

## How it was checked

The branch (on main's d794e78), every run with `BF_MUTE=1 BF_BACKGROUND=1`, the exe copied into scratch
folders (or the build slot's, for the builds refusal), no `BF_DATA_DIR`, `LOCALAPPDATA` pointed at a
scratch folder (so winget's Links folder is the test's), the images in `D:\Emulators\Xbox\ISO\` read
only. No run read or wrote the
product owner's settings or saves: test runs read none, and the runs that noted a folder had
`BF_SAVES_DIR` naming a scratch folder.

* `cargo build --bins`: no warnings. `cargo test -q`: the library's 265 tests (2 ignored) and bf_play's
  1565 (1 ignored) pass. The setup's own: `the_steps` (the script's steps and their errors), `the_keys_and_the_pad` (keys and pad
  to acts), `the_focus_moves` (rows, Tab, disabled buttons), `the_pace` (the bar's share, the time left at
  the rates and fits, the launcher at the slower rate), `the_folder_picked` (a `Brute Force` folder in one
  that holds other things), `the_folders_refused` (a file in the way and a drive that isn't there
  refused by the look, a good folder looked at with nothing made, every refusal's words saying what to do), play_saves.rs `the_game_files_folder_reads_back`, game_dir.rs
  `the_setups_folder` and `choose_sets_the_run_folder`, play_import.rs `kept_with_the_builds`,
  `where_it_writes`, `the_steps`, play_game_files.rs `whose_screen`.
* **Every page** (`BF_TEST_SETUP` with `shot:` steps and `BF_TEST_PICK`): the welcome; the disc page
  empty, with BLiNX's image ("That isn't Brute Force"), the Japan/Asia image (its warning and "Use it
  anyway"), a cancelled pick, the developers' extracted folder (Browse for a folder), the PAL image, Esc
  back to the welcome and on again; the folder page with the usual place, Tab twice (the focus on Back),
  the pad's START to the ffmpeg page; no ffmpeg, Install with winget with a stand-in that ends with 1
  ("winget ended without installing it"), a hover on Look again (the focus moved), the pad's B back to
  the folder page.
* **Refusals and warnings:** the image dropped (`drop:`), then the folders: the build slot's own `game`
  (kept with the builds), `C:\Program Files\Brute Force Reloaded` (installed programs, "Access is
  denied. (os error 5)": this shell isn't elevated), a scratch folder whose ACL denies the user writes
  (icacls), `Q:\Games\Brute Force` (no such drive), a folder holding a text file (its `Brute Force`
  folder made the target), Use the usual place (the slot's again: refused); `BF_TEST_FREE=300000000`
  (no room: 1.24 GB needed, 0.30 GB free); `BF_TEST_FREE=1500000000` with `OneDrive` naming the scratch
  parent (the room and OneDrive warnings together).
* **A whole copy without ffmpeg into a picked folder, Cancel, Copy again, Play** (the PAL image, the
  folder picked by Browse, `BF_SAVES_DIR` a scratch folder): the copy at 25%, Esc half way (the
  "cancelled" page: 67 files kept, no `.part` anywhere), Copy again ("Copied 106 files (0.58 GB) in 9.7 s,
  59 MB/s; 67 were there already."), the Done page with the ffmpeg message, Enter, the title on black.
  `install.toml` then had `[game-files]` with the folder. **The second run** (the same `BF_SAVES_DIR`, no
  other hook but `BF_MENU_SHOT`): no setup, the title from that folder (its boot screen found there), the
  exe's folder still holding only the exe.
* **A whole copy with ffmpeg**, into the usual place (`game` beside a copied exe): no ffmpeg, Install with
  winget with a stand-in that copies imageio-ffmpeg's 7.1 into the scratch Links folder, "ffmpeg ...
  is ready (in winget's Links folder)", Next: the files in 5.0 s (the image in the system's cache), the
  movies in 2 min 7 s (59,432 frames, 468 a second), the launcher in 1 min 5 s (19,731 files), shots at
  copy-50, movies, movies-50, demos, demos-50 and the Done page with both summaries. The title then had
  menuBack and DEMOS (an image named on that exe, below).
* **ffmpeg installed while the page is up:** the ffmpeg page without it, then imageio-ffmpeg's copied into
  the scratch Links folder from outside 15 s in: the page said it was ready 9 s later (its 3 s look, and
  the new exe's first start).
* **Going by itself** (no `BF_TEST_SETUP`, #763's way): `BF_TEST_DROP` of BLiNX's image: the welcome at
  the setup's 20th frame, the drop at its 30th, the disc page with the refusal, exit 1; of the PAL image
  with `BF_GAME_DIR` a scratch folder, `BF_TEST_IMPORT_WAIT=30` and `BF_MENU_SHOT`: every page, the copy
  at 25, 50 and 75%, the launcher's parts that need no ffmpeg, the Done page, "Starting the game..." with
  the buttons off, then the title, exit 0.
* **The other ways in:** `BF_MISSING_SHOT` (the welcome), `BF_DATA_DIR` naming an empty folder (the
  trouble's page with Quit), `BF_GAME_DIR` naming a folder with a `common.tgz` of random bytes ("The
  game's files need copying again", "invalid gzip header"), and the PAL image named on the command line
  of the exe whose `game` was whole ("The game's files are in this folder already", Play now, then the
  title over menuBack with DEMOS).

* **A normal start with the game's files** (`BF_DATA_DIR` naming the main checkout's), against main's
  exe (`C:\Users\Kevin\.cargo\target\bf_main\bf_play_79a7b5b.exe`: main had moved on from d794e78 to
  79a7b5b, #800 merged, and d794e78's copy was gone): the front end (`BF_CAPTURE BF_MENU_PRESS=a@0.5
  BF_MENU_FRAMES=60`, the title then the main menu), the start from the app's first frame
  (`BF_SHOT_EARLY=1 BF_MENU_PRESS=a@2.0 BF_MENU_FRAMES=120`: the boot screen, the title, the menu) and a
  map (`BF_MAP=sdm_e34 BF_TEST_GOTO=0,0,0,-20 BF_TEST_FIRE=1 BF_CAPTURE_FRAMES=60`): 0 of 60, 0 of 120 and
  0 of 60 frames differ (`python tools/capture_diff.py frames`). With `BF_SCHEDULE_DUMP=1` every system
  is at main's index but main's `MatchUpdate 0 match_rules::rounds`, which #800 added and the branch
  hasn't: the setup adds none.

**Not checked:** Windows' own dialogs (no agent run opens one: the Browse buttons were driven by
`BF_TEST_PICK`; `rfd`'s `FileDialog` with the window as its parent is the code path, not seen); a real
`winget install` (nothing is installed on this PC: the stand-in plays it; the command's id is #764's,
checked with `winget show`); a fresh Windows account (`%APPDATA%` without `BruteForceReloaded`); a copy to
another physical drive (the picked folders were on C:, the room check's drive is the folder's own); a
mouse by hand (the hook sets the `Interaction` the cursor sets).
