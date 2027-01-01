# Settings (#506, the first ticket of the settings epic #8)

`src/bin/play_settings.rs`. One resource, `Settings`, holds every value the player can change; a file
keeps them from one run to the next; the `BF_*` hooks that existed before it still win. This ticket is
the store, the file, the hooks and the change notification. **The OPTIONS screen (#507, [menu.md](menu.md)
"OPTIONS", `play_settings_menu.rs`) changes the four audio volumes, the Video tab's six rows and the Gameplay
tab's six rows now**
(AIMING, Look Sensitivity, `mouse_sensitivity`, `first_person`, `hud`, `help_line`: #510), **the CONTROLS tab's Flight and Hover Assist choices (#1006), and GAME FILES'
Check for Updates** (#770; the first-run setup's last page has it as a tick box), a change
saved at once (**AIMING and Look Sensitivity are the player profile in force's options since #744**, kept in
the profiles' save files, not here: "The profile's options" below and [saves.md](saves.md) "Player profiles"), and **the volumes are live (#508, [play/sounds-and-test-hooks.md](play/sounds-and-test-hooks.md)
"The sound classes")**; **the Video tab (#509, below: "The Video tab") sets the window, VSync, a frame cap and
the 3D view's brightness**; **the pause menu's SETTINGS row (#514, [play/pause-menu.md](play/pause-menu.md)
"The items", `play_pause_settings.rs`) opens the same OPTIONS screen over the paused game**, so every row
below can be changed in play too (see "From the pause menu"); the remaining control bindings (#511) and the languages (#512, #513)
are the epic's next tickets: each reads and writes its keys
through what is here, and adds its rows to the OPTIONS screen's `TABS`. The research behind the epic is in the git-ignored
`todo/settings-epic/` (`leads.md`, `notes.md`); the product owner's decisions (2026-12-06) are in #8
and #506.

Flight (#1006) was checked in the pause menu on e34. Three tab advances opened CONTROLS,
and Right changed Rifle aim to Classic at 7.07 s in the settings log. Tests cover restoring the
default on this tab and saving and rereading Classic. A second run moved down one row and
switched Hover Assist off at 7.07 s. The settings round trip includes this switch.

## Where a value comes from

The first of these that has one:

1. **a `BF_*` hook** of that setting (below: `BF_MUSIC_VOLUME`, `BF_WINDOW_MONITOR`, `BF_BRIGHTNESS`;
   `BF_AIM_INVERT` is the player profiles' since #744: play_profiles.rs);
2. **the file's line** for it;
3. **the default** (`Settings::default`; each field's doc comment says where its default comes from:
   the game's data with the hash or function address, or "the demo's own").

`BF_SETTINGS_LOG=1` prints it for every key as the demo starts (and each later change and write, with the
run's time):

```
settings: the player's file C:\Users\...\AppData\Roaming\BruteForceReloaded\settings.toml (found)
settings: audio.master = 1.0 (file line 7)
settings: audio.music = 0.1 (hook BF_MUSIC_VOLUME)
settings: gameplay.aim_invert = false (default)
...
settings: t 8.07: gameplay.aim_invert false -> true
settings: t 8.07: wrote C:\Users\...\settings.toml
```

(a log from before #744, when AIMING was the key `gameplay.aim_invert`; it is the profile's now.)

A hook's value is **never written to the file** unless the run itself changes that key: the file keeps
what the file said (`SettingsFile::saved`), so running once with `BF_MUSIC_VOLUME=0.1` doesn't change
the next run. A key a hook holds and the screen then changes is written with the screen's value.

## The file

* **Where**: `%APPDATA%\BruteForceReloaded\settings.toml` on Windows (`Roaming`), `$XDG_CONFIG_HOME` or
  `~/.config` under the same folder name elsewhere. In the user's folder, not beside `bf_play.exe`, so
  that a clean build doesn't lose it (the product owner's decision 12). A base that isn't an absolute
  path gives no file at all: it never lands in whatever folder the demo started in.
* **Read** once, before the window is made (`settings::load` at the top of `main`). **No file** gives
  the defaults and writes nothing until a value changes (the folder and the file are made then). At most
  1 MiB of a file is read (`MAX_FILE`: past it the rest is ignored, the cut line goes, and the demo says
  so; a settings file is a few hundred bytes). **UTF-16** (Notepad's "Unicode", marked FF FE or FE FF) is
  decoded, and the demo says it was UTF-16 (it is written as UTF-8 when a value next changes: reading
  alone never rewrites the file); anything else is read as UTF-8, a bad byte reading as U+FFFD, so the
  line it is on is a bad line and the others count. A file that is there but **can't be read** (a folder
  in its place, no permission, another program holding it open with no sharing: os error 32) gives the
  defaults, and **that run never writes the file**: it knows nothing of what the file holds, so its first
  change would replace the player's file with only that key (a lock that is gone by then is the likely
  way). Its place becomes "no file" (`Place::unreadable`): the log's first line says `no file (the
  player's file <file> is there but couldn't be read: <what the system said>; it is left as it is): the
  defaults, and nothing is written` (instead of "not there yet"), and the first warning on the console
  says `couldn't read <file>: <what the system said>; the defaults are used, and the file is left as it
  is (nothing is written this run)`. This run's changes are not kept; the next start reads the file as it
  was.
* **Format**: the part of TOML the settings need, read by the module (not by a TOML crate, whose parser
  stops at its first bad line). One `key = value` a line; `[section]` lines are the settings screen's
  tabs and only for the reader; `#` starts a comment (outside quotes); numbers (written with a decimal
  point, `1.0`), `true` / `false` (`on`, `off`, `yes`, `no`, `1`, `0` are read too), quoted words
  (`"fullscreen"`, `"1280x720"`, `"auto"`). A BOM, CRLF line ends, spaces, quotes round a number and `-`
  for `_` are all fine. **A key is found by its name wherever it stands**, so a later build can move one
  to another tab without losing the player's value.
* **Only a key that differs from its default is written as a line; the rest are comments** (`# music
  = 1.0`: take the `#` off to set it). "Its default" is the run's own (`SettingsFile::defaults`): the
  system's language for the two language keys in a player's run, English in a test run. So the first
  save, made by changing the music volume, doesn't pin `text_language = "en"` on a player whose system
  is German, and a default that a later build changes (or a changed system language) still reaches a
  player who never changed that key. A value the file gives that is the default is a comment at the
  next save, and is still that value.

  ```toml
  # Brute Force Reloaded settings. The demo reads this file when it starts and writes it when a
  # setting changes (all of it: a comment of your own doesn't stay); edit it while the demo is closed.
  # One `key = value` a line. A setting at its default is a comment (`# music = 1.0`): take the # off to
  # set it. ... Delete the file to go back to the defaults.

  [audio]
  # master = 1.0
  # sound_effects = 1.0
  music = 0.3
  # speech = 1.0

  [video]
  # window_mode = "windowed"
  # resolution = "1280x720"
  monitor = 1
  ...
  ```
* **A bad line costs its key only and never stops the demo.** Each line that can't be used gives one
  warning on the console naming the file, the line number and the line (cut at 80 characters:
  `settings: <file>, line 3: `music = loud`: not a number; the default stays`), and its key keeps its
  default, or the value an earlier line gave it. That covers a value that isn't one, a line that isn't
  `key = value`, a `[section` with no `]` (or with no name), and a key this build doesn't have (below).
  A number outside its range is kept inside it, with a warning (`mouse_sensitivity = 50` is read as 10).
  **At most 20 warnings are said for a file, then "and N more"** (`MAX_WARNINGS`), so a file of junk
  doesn't fill the console; the good lines after them count. Empty files, binary text and a
  100,000-character line are tested as well.
* **A key this build doesn't have is kept**: it is warned about once (`no setting named `x` in this
  build (a newer build's?): its line is kept as it is`), its line is held with its section (`Extra`) and
  **written back as it was** at the next save, after the known keys of that section (from before any
  section: at the top; a section only a newer build has: at the end, under its own line). So running an
  older build doesn't wipe a newer build's keys from the player's file. A value that goes over several
  lines isn't kept whole (no setting has one). The comments a player wrote and the order of the sections
  don't survive a save (the header says so).
* **Written** on a change, in the frame it is made (`Res<Settings>::is_changed`, then the values that
  differ from the last frame's are found): at once if the last write was a second or more ago,
  otherwise when that second is up, so **at most once a second, and the last change is never lost on a
  normal exit** (`WRITE_EVERY`); a crash or a kill loses what waited, a second's worth at most. The demo
  writes once more as it ends (`AppExit`, in `Last`). The text goes to a temporary file in the same
  folder (`settings.toml.<pid>.tmp`), is flushed to the disk (`sync_all`) and renamed over the old one,
  so a crash in the middle leaves the old file whole; the temporary file doesn't stay if anything
  fails, and **the next start removes the ones a crash left** (`remove_stale_temps`: `<name>.<number>.tmp`
  of another process, a minute old or more). A write that fails (a read-only folder, a full disk) is
  said once on the console and tried again a second later; the demo goes on.

## Test runs never touch the player's file (#240)

A capture has to repeat, and an agent's run must not read or change what the product owner plays with.
So **a test run has no settings file**: it runs on the defaults (which are the same on every machine:
English; `Env::current` asks the system for its language, and a test run ignores the answer) and writes
nothing. A run is a test run when any of these is set:

| Variable | Why |
|---|---|
| `BF_CAPTURE` (any value, even empty) | frames saved |
| `BF_BACKGROUND` (anything but `0`) | the run beside someone at the PC ([play/running-in-the-background.md](play/running-in-the-background.md)) |
| `BF_DETERMINISTIC` (anything but `0`: play_determinism.rs `wanted`) | a run made to repeat |
| `BF_STATE_LOG` (set at all: `digest::enabled`) | the determinism checks' state log |
| `BF_AUTOPILOT`, `BF_SCREENSHOT` | the autopilot steers the player; a screenshot is a capture |
| `BF_MISSING_SHOT` (set at all) | the first-run setup's first page saved, in the missing-data screen's place ([game-files.md](game-files.md), #762, #801) |
| `BF_IMPORT_SHOTS` (set at all) | the first-run setup's pages saved as the copy goes ([setup.md](setup.md), #763, #801) |
| `BF_PROMPT_SHEET` (set at all) | the key and mouse prompt sheet drawn to a file (#459): a tool's run, which reads no saves either (#801's review) |
| `BF_TEST_*`, `BF_MENU_*`, `BF_END_*`, `BF_RESULTS_*` | the hooks that press buttons, steer the player or drive a menu (`BF_TEST_GOTO`, `BF_TEST_PAUSE`, `BF_MENU_PRESS`, `BF_END_PRESS`, `BF_RESULTS_PRESS`, ...) |

`BF_MAP`, `BF_MUTE`, `BF_NO_HUD`, `BF_MUSIC_VOLUME` and `BF_WINDOW_MONITOR` are not test hooks: a run with
only those is the player's (and keeps its file), as a player running with a map set is. **An agent's run
with none of the markers above must set `BF_SETTINGS=none`**: nothing marks it a test run, so it would
read (and, if a value changed, write) the player's file. **`BF_SETTINGS=<file>`
names a file to read and write instead, in any run, test runs included** (a test that needs a setting
puts its file there, **a fresh copy of it for each run**: a run writes it when a value changes);
**`BF_SETTINGS=none`** writes nothing in any run and gives the same plain defaults as a test run:
English, not the system's language. The log's first line says which it is (`no file (a test run:
BF_CAPTURE is set, so the player's file is left alone): the defaults, and nothing is written`).

A test run with no file and no log adds no system to the app at all (`install`), so its schedules are the
ones it had before settings existed: the capture of a build with this module is the capture of the build
without (checked, below).

**The player's other folders** follow a wider rule, `settings::private_run`: a test run (`test_run`, the table
above), a run with a `BF_EDITOR_*` hook (it drives the map editor), or one with `BF_SETTINGS` set to
anything (`none` too: the agent's run above that has none of the markers) leaves them alone. Three folders
ask it: the thumbnails' disk cache (#521, play_thumbs.rs), the map editor's maps folder (#188,
play_editor_maps.rs `folder`: `maps` under the settings file's folder, `user_folder`, unless `BF_MAPS_DIR`
names another; the rule was the thumbnails' own before #188's review, and the maps folder's had missed
`BF_SETTINGS`) and the saves folder (#738, play_saves.rs: `saves` under the same folder, unless
`BF_SAVES_DIR` names another; [saves.md](saves.md)). The missing-data screen asks it too (#762,
[game-files.md](game-files.md)): such a run, with no game files, says what is missing on the console and
exits rather than wait on a screen nobody watches. So does the check for a newer release (#770,
[menu.md](menu.md) "A newer release"): such a run never asks GitHub, unless `BF_UPDATE_CHECK=1`. A map file and a save file are written as the settings
file is (`write_atomically`: beside it, then renamed over it); the saves read their files with this module's
`read_file` too (UTF-16, the 1 MiB limit), and take its words and rules for a bad line, a later build's key and
a file that can't be read.

## The settings

21 keys in five sections (the settings screen's tabs: audio, video, gameplay, language and game_files, the
last OPTIONS' GAME FILES tab: #770), in `Settings`
and the `settings!` list (`KEYS`: the order the file lists them). The five player profile options that were
keys until #744 (`aim_invert`, `look_sensitivity`, and the controls section's `trigger_setup`,
`thumbstick_setup`, `vibration`) are `Settings::profile` now, beside the keys: "The profile's options" below. The range is a guard against a typo in a file; the screens' sliders stay inside it by
themselves. "Read now" is what the demo does with it today; the others are read by the ticket named.

| Key | Type, range | Default | Where the default comes from | Read by |
|---|---|---|---|---|
| **audio** | | | | |
| `master` | 0 to 1 | 1.0 | the demo's own: the game has no master volume (its sound classes' volumes are set straight, FUN_0007b710). Every voice plays at its own volume times its class's slider times this; **the menus' sounds and the movies take this one only** | **now**: every voice (`play_sound_classes.rs` `Mix::gain`), live; written by the OPTIONS screen's Master Volume (`play_settings_menu.rs`, a row the demo adds: its text is the demo's) |
| `sound_effects` | 0 to 1 | 1.0 | the game's Sound FX Volume, `soundfx-volume` of the console's global data (default-global-bfdata.xmb h_f1bc02da, FUN_001a48e0); in the game it also sets speech and the ambience (the classes 0, 3 and 2: FUN_00104d10), here speech has its own. **The ambience beds are in this class** (decision 3, below) | **now**: the sound classes `sfx` (0) and `ambient` (2), live; written by the OPTIONS screen's Sound Effects Volume |
| `music` | 0 to 1 | 1.0 | the game's Music Volume, `music-volume` (h_05376a1b, FUN_001a48e0): the class 1, the music-bank tracks of Type `music` and the front end's music | **now**: the sound class `music` (1), live; written by the OPTIONS screen's Music Volume (#507); hook `BF_MUSIC_VOLUME` |
| `speech` | 0 to 1 | 1.0 | the demo's own (taken out of Sound FX, decision 3): the game's class 3, which its Sound FX slider also sets | **now**: the sound class `speech` (3), live; written by the OPTIONS screen's Speech Volume (a row the demo adds) |
| **video** | | | | |
| `window_mode` | `"windowed"`, `"borderless"`, `"fullscreen"` | `"windowed"` | the demo's own; the game drew on a TV | **now**: the window's creation (a saved fullscreen is made borderless and switched to once the monitors are known) and the Video tab's Window Mode row (#509); not applied under `BF_BACKGROUND` or `BF_CAPTURE` |
| `resolution` | `"1280x720"` | `"1280x720"` | the demo's own: bevy's default window, which the demo opens at today | **now**: a window's logical size, or the video mode's size in fullscreen (the monitor's own in borderless: the file keeps the last size picked for the window); the Video tab's Resolution row (#509); **a window the player pulls to another size is saved quietly** (`window_position` below); hook `BF_WINDOW_SIZE`. **Each side is at least 640 x 480**, the game's own size (the device's present parameters, FUN_0006a750): a smaller size (a hand-edited `100x50`) is raised to it, with a warning |
| `monitor` | a number or `"auto"` | `"auto"` | the demo's own: where the system puts the window | **now**: `"auto"` is the Video tab's Monitor row's first choice, **AUTO** (the product owner's decision of 2026-12-07): the monitor the window is on, and at the next start the one it was last on (`window_position` says where); a number is a monitor picked on the row, a pin (its numbers count from 1, the file's from 0) that follows the window when the player drags it to another monitor. Read by the window's creation (`play_background.rs` `window`) and the start (`play_video.rs` `Video::start`); hook `BF_WINDOW_MONITOR` |
| `window_position` | `"x,y"` or `"auto"` | `"auto"` | the demo's own: where the system puts the window | **now, and not a row**: the window's top left on the desktop in physical pixels (negative on a monitor left of or above the main one). **Remembered by the demo** (the product owner's decision of 2026-12-07): a window the player moves or pulls by hand is saved quietly, with no box, once it has been still for a second or as the demo ends, only while it is windowed and never in a test run; a borderless or fullscreen window on `"auto"` leaves a place on its monitor here. A windowed window is **made at it** (`video::window`, before it shows: a change made after it shows is what the background mode's window can't take), and the first frame checks that the place is on a monitor (and on the pinned one): if not, the window is centred on its monitor with a warning and the file keeps the place, so it comes back with the monitor. Not read in a dry run (`BF_BACKGROUND`, `BF_CAPTURE`) or with `BF_WINDOW_MONITOR` set. **A place more than 1,000,000 pixels from the origin either way is refused** with a warning (`settings::MAX_PLACE`: a typo, no desktop is that big, and the sums made with a place stay far from the end of an `i32`; the default stays) |
| `vsync` | true / false | true | bevy's default: `PresentMode::Fifo`, the window's own (`Window::default`'s, so a run with VSync on presents as it did before the tab). **The ticket's "AutoVsync" is not the same mode**: it takes `FifoRelaxed` where the graphics card has it (a late frame is shown at once, which tears) and `Fifo` where not; the demo keeps `Fifo` | **now**: the window's present mode, at once (`play_video.rs` `present`: on `Fifo`, off `AutoNoVsync`); the Video tab's VSync row (#509); never in a capture |
| `frame_cap` | whole number | 0 (none) | the demo's own: today's is none | **now**: the frame limiter (`play_video.rs` `limit`), at once; the Video tab's Frame Cap row (#509: OFF, 30, 60, 90, 120, 144, 240); hook `BF_FRAME_CAP`; never in a capture. **A number from 1 to 29 is refused** with a warning (the key keeps its default or an earlier line's value): 30 is the row's lowest and the console's own frame rate (FUN_00068340), and at 2 a second the menus couldn't be used to put it back (the demo's choice). **The game's PAL 25** (the same function sets 25 on a PAL console without the 60 Hz flag) **is deliberately not offered** (the product owner's decision of 2026-12-07): it was the television's rate, not a pace a player on a monitor picks |
| `brightness` | 0 to 2 | 1.0 | the demo's own: the game's gamma ramp is the identity (FUN_00068340 calls FUN_00067d90 with 1.0), no option changes it | **now**: the 3D view's brightness pass (`play_brightness.rs`), at once; the Video tab's Brightness slider (#509: 0% to 200%, 100% as drawn); hook `BF_BRIGHTNESS` |
| **gameplay** | | | | |
| `mouse_sensitivity` | 0.05 to 10 | 1.0 | the demo's own (decision 4): a factor on the mouse look's 0.004 radians a pixel | **now**: the mouse's look (`play.rs` `read_input`) and the turret gun's, every frame, so a change acts at the next mouse move; written by the OPTIONS screen's Mouse Sensitivity (#510: twenty-one steps, x0.1 to x10, x1 in the middle) |
| `classic_flight` | true / false | false | Reloaded's Flight choice (#1006) | OPTIONS / CONTROLS. Rifle aim by default, Classic when true. Applies on the next flight frame to helicopters and large ships. The settings round trip checks the non-default choice. |
| `hover_assist` | true / false | true | Reloaded flight (#1006) | OPTIONS / CONTROLS. On release Rifle aim levels the nose when enabled and holds the last pitch when disabled. Independent of the Classic layout. |
| `first_person` | true / false | false | the demo's own (#268: P toggles the view, which starts off) | **now**: the view the demo starts in and, when the setting changes, the view at once (`play_first_person.rs` `FirstPerson`'s creation and `toggle`); P still toggles the view in play and leaves the setting alone; `BF_FIRST_PERSON` decides the start over it; written by the OPTIONS screen's First-Person View (#510) |
| `hud` | true / false | true | the demo's own: it is drawn, unless `BF_NO_HUD` | **now**: where `BF_NO_HUD` is read (`play_hud.rs` `no_hud`, asked once for a level as it starts and kept in `HudOff`: the HUD is all there or all away for the level, so a change comes with the next level), and `BF_NO_HUD` still wins; the Squad Command menu and the item list are made with it off (only `BF_NO_HUD` takes them away), and a turret's controls line stays (its three rings go: #478); written by the OPTIONS screen's HUD (#510) |
| `help_line` | true / false | false | the demo's own: H toggles it, hidden at the start | **now**: the controls panel's start state (`play_testmap.rs` `spawn_test_map`) and at once when it changes (`play.rs` `read_input`); the panel is the test map's (`--test`), so this changes something there only; written by the OPTIONS screen's Help Line (#510) |
| `subtitles` | true / false | false | the demo's own: off (#382's acceptance; the movies' subtitles are always on, the game's) | #382 reads it; **no row yet**: it waits until #382 has subtitles to show (#510, the product owner's decision 5) |
| **language** | | | | |
| `text_language` | `"en"`, `"de"`, `"es"`, `"fr"`, `"it"` | the Windows language if the game has it, else `"en"` (always `"en"` in a test run) | the game took the console's dashboard language once at start-up (XGetLanguage, FUN_001ea2e0), and ships exactly these five (the folders and suffixes, FUN_001eb060 and 0x1eb090); decision 6 | #512 |
| `voice_language` | the same | as `text_language` | a setting of its own, decision 6 | #513 |
| **game_files** | | | | |
| `check_updates` | true / false | true | Reloaded's own (#770: the ticket's default) | **now**: whether Reloaded asks GitHub once a run for a newer release, which the title then names under its version (`play_update.rs`, [menu.md](menu.md) "A newer release"): read every frame until the check has started, so turning it on asks at once (once a run), and by the title's line, which turning it off takes away; the check waits until the boot has read the game's files and no first-run setup is up; **never asked in a test run** (`private_run`: "The player's other folders" above) unless `BF_UPDATE_CHECK=1`. Written by the OPTIONS screen's Check for Updates (GAME FILES tab, an ON / OFF spinner), and by the first-run setup's last page's tick box, Check for new releases when Reloaded starts, at each press (#834: before, only as its Play finished the setup; the check still waits until the setup is done) ([setup.md](setup.md) "The pages", 6) |

### The profile's options (#744)

`Settings::profile` (a `saves::ProfileOptions`) holds the options of the player profile in force
([saves.md](saves.md) "Player profiles", `play_profiles.rs`): set as Reloaded starts from the last profile
(DEFAULT without one), and by every choice of a profile after; while PROFILE OPTIONS edits another profile from
OPTIONS' list (#771), that one's, until the page closes. They are not keys: the profile's own save file
keeps a made profile's, and DEFAULT's and INVERTED's are the game's (common's profile-default.xmb and
profile-inverted.xmb). Their names and words in a profile's file are the ones the keys had:

| Option | Type, range | DEFAULT's | Where it comes from | Read by |
|---|---|---|---|---|
| `aim_invert` | true / false | false (INVERTED's true) | the game's `aim-invert-enabled` of the profile (profile-default.xmb h_e33245af, FUN_001a3030) | **now**: the mouse's look (`play.rs` `read_input`), the turret gun's and the vehicles' cameras; the OPTIONS screen's AIMING (Gameplay tab) and PROFILE OPTIONS' AIMING; `BF_AIM_INVERT` over it for a run (play_profiles.rs) |
| `look_sensitivity` | 0 to 1 | 0.5 | the game's Look Sensitivity, the profile's `aim-sensitivity` (h_097a1c2e); the pad's look factor is this plus 0.5 (FUN_001e7a40) | the OPTIONS screen's Look Sensitivity (#510, the number beside it the pad's factor x0.5 to x1.5) and PROFILE OPTIONS' slider; the right stick uses this factor for rifle-aim flight (#1006), the mouse has `mouse_sensitivity` (`BF_PAUSE_LOG`'s look line prints the factor) |
| `trigger_setup` | `"default"`, `"lefty"` | `"default"` | PROFILE OPTIONS' Trigger Setup (h_e760c6e6): the profile's `trigger-invert-enabled` (h_0f3499e2) | PROFILE OPTIONS shows and sets it; the pad's play #154 |
| `thumbstick_setup` | `"default"`, `"lefty"`, `"legacy"`, `"legacy-left"` | `"default"` | PROFILE OPTIONS' Thumbstick Setup (h_e8e32532): the profile's `stick-invert-enabled` (h_160d7ccc) and `legacy-stick-enabled` (h_e4cd4901) | PROFILE OPTIONS; the pad's play #154 |
| `vibration` | true / false | true | PROFILE OPTIONS' Controller Vibration (h_17cb3b5a): the profile's `vibration-enabled` (h_f189231f) | PROFILE OPTIONS; the rumble itself is #149's |

**The OPTIONS screen's two rows follow the profile's rule** (`play_settings_menu.rs` `store`, play_profiles.rs
`ProfileParams::options_changed`): on a made profile a change goes into its record and is saved at once
("Saving..." on the status line, once while it shows); on a built-in AIMING swaps DEFAULT and INVERTED, the
last profile saved, silently, and Look Sensitivity is refused with the error sound (a built-in holds the game's
options alone: Reloaded's own rule, the product owner may want it otherwise). The Gameplay tab's X puts the two
back with the rule too.

**An older settings.toml's five lines** are read as Reloaded starts and said (`` `aim_invert` is a player
profile's option since #744, not a setting ``), and **stay in the file**, written back as they are (`Extra`),
until the profiles' start has what they said. The start takes `aim_invert = true` (its last line that reads,
as a key's last line wins) as INVERTED when there is no last profile yet, and saves it as the last profile,
so a player who had inverted aiming keeps it; the other four are said on the console and not kept (DEFAULT
and INVERTED can't hold them, and a made profile has its own). The file drops the lines and is due
(`drop_moved`) once that save has written, or at the start when nothing needed carrying (no `aim_invert =
true`, or a last profile already there). A run that can't write it keeps INVERTED for itself and leaves the
lines for a later run (#744's review): an install file that can't be read, a write that fails, or a run that
reads the settings file but has no saves folder (one with a `BF_EDITOR_*` hook alone, or `BF_SAVES_DIR=none`:
[saves.md](saves.md) "Test runs never touch the saves"). A test run reads no settings file unless
`BF_SETTINGS` names one, so none of this happens in one.

The Windows language is `GetUserDefaultUILanguage`'s primary language id (English 0x09, German 0x07,
Spanish 0x0a, French 0x0c, Italian 0x10: winnt.h); off Windows, the two letters of `LC_ALL`,
`LC_MESSAGES` or `LANG`. It only fills the two language keys' defaults for a player's run; the file's
line, once there is one, wins.

## Using it, and adding a setting

* **Reading**: `settings: Res<Settings>` in any system (`settings.music`). **The change notification is
  Bevy's own**: `settings.is_changed()` is true in the frame a writer touched `ResMut<Settings>`, so a
  system that has to react to a change (a volume slider moved, a language chosen) runs on it; one that
  only reads at its start (the level's music when it starts) needs nothing. Writing a value that is the
  same marks the resource changed too, which only costs the saver one comparison of the values: nothing
  is written when none differs.
* **Writing**: `mut settings: ResMut<Settings>`, assign the field. The file follows within a second.
* **A new setting** is one entry in the `settings!` list in its tab: `name: Type = default` with its doc
  comment (the default's source and who reads it), then optionally `, range LO..=HI` and `, hook
  "BF_NAME"`. The struct field, `Default`, the file's line, the log, the hook, the range check and the
  saving all come from that line; the test `every_default_round_trips` checks the default writes and
  reads back and counts the keys (19: change it with the list). A new *kind* of value is a `Value`
  (`show` and `parse`).
* **A hook for a setting** is `, hook "BF_NAME"` on its entry: the variable's value is read as the file's
  text would be (`BF_BRIGHTNESS=1.5`), and an unusable one is a warning that leaves the file's
  value.

## What reads the settings now

* **The four volumes** (`master`, `sound_effects`, `music`, `speech`; #508, `play_sound_classes.rs`).
  Every voice the demo starts carries a `Voice { class, own }`, the class from its sound entry's
  `Type` (speech 3, ambient 2, music 1, anything else sound effect 0: FUN_0017aa00) and `own` its own
  volume, and **plays at `own x its class's slider x master`**: sound effects and ambience under
  `sound_effects`, music under `music`, speech under `speech`; the menus' sounds (the front end's, the
  pause menu's) and the movies under `master` alone, the front end's music under `music`. A slider
  moved on the OPTIONS screen (or by `BF_TEST_SETTINGS`) changes the sinks of the voices already
  playing within the frame (`revolume`, `PostUpdate`); a voice that starts after it starts at the new
  volume. **At the defaults (all 1.0) a voice plays at its own volume.** **The level's ambience beds
  are Sound FX now** (they scaled with `music` until #508): the 48 music-bank entries of Type
  `ambient` move to `sound_effects`, deathmatch keeps them, and `BF_NO_MUSIC` mutes the music class
  only (the product owner's decisions, 2026-12-06): on the test map it leaves m04_a's mix without its
  music track and the bed plays (the music picker's own "off" is a switch of the picker's and stops
  the whole mix, the bed too). `BF_MUSIC_VOLUME` is
  the `music` setting's hook as before. `play.rs`'s `AMBIENCE_VOLUME` (0.8, a bed's own volume under
  the music in the picker's and the fallback's mix: the demo's own) is a bed's `own`, no slider
  among it.
* **AIMING** (`Settings::profile.aim_invert`, the profile in force's since #744: "The profile's options"
  above): **set on the OPTIONS screen's Gameplay tab** (#510's AIMING row, which changes it at once under the
  profile's rule), in the front end and in play from the pause menu's SETTINGS (#514), and on PROFILE OPTIONS
  (a new profile's, and any made one's from OPTIONS' PROFILE tab, #771). **The pause menu's
  own AIMING row is gone since #760** (the product owner's decision of 2026-12-13, which reverses their
  decision 10 of 2026-12-06 to keep the game's row; [play/pause-menu.md](play/pause-menu.md) "The items"):
  from #40 to #760 its spinner started from the setting and wrote it when the menu closed by anything but B
  (`apply_aim`, if the player had moved the spinner off the choice the menu opened with: `Menu::aim_to_apply`),
  and #514's SETTINGS kept a moved spinner before it opened the screen; all of that went with the row, so the
  screen's row is the one writer. The mouse look and the turret gun read it every frame (`AimInvert` is the
  plain value type they make of it, `pitched` the look's pitch), so a change made from the pause menu acts at
  the first look after its close. **It survives a restart** (it was kept for the run only: `AimInvert` was a
  resource of its own): in settings.toml from #510 to #744, in the profile since (a made profile's file, or
  the last profile when it is DEFAULT or INVERTED).
* **The mouse look's sensitivity** (`mouse_sensitivity`, #510): `Settings::mouse_turn()` is the mouse look's
  0.004 radians a pixel (`MOUSE_TURN`, which was a constant in `play.rs` `read_input` and another in
  `play_turret_gun.rs`) times the setting, read every frame by both, over the scope's zoom as before. At the
  default (x1) it is the same f32 to the bit, so a run on the defaults turns as it always did. The
  pad's Look Sensitivity (`Settings::profile.look_sensitivity`, the profile's since #744) is the game's slider: its factor is the value + 0.5
  (`Settings::pad_look()`, FUN_001e7a40's into the input object's +0xc), which the pad's play will
  multiply the right stick's turn by (0x133885: #154). **Look Sensitivity is for the pad: nothing reads it
  until #154, so moving it changes nothing in play today;** the mouse's own slider is Mouse Sensitivity.
* **The camera and HUD toggles** (#510): `first_person` is the first-person view's start and, when it
  changes, its state at once (`FirstPerson` is made from it in `FromWorld`, and `toggle` sets the view
  when the setting differs from the last it saw, before its pause check, so a change made under a menu
  is in force when it closes); `BF_FIRST_PERSON=1` / `body` / any other value decides the start over
  the setting. `hud` is read where `BF_NO_HUD` is, by `hud::no_hud(&Settings)`, **once for a level, as it
  starts**: the radar, bars, weapon box and messages (`setup_hud`), the targeting marker and the title card
  ask it themselves then, and `setup_hud` keeps the answer in `hud::HudOff` for what is made or drawn
  later in the level (the cash display's nodes at the level's first popup, the special-use ring at its
  first countdown, the scope's pass, the test map's controls panel, the turret's three rings at the
  take-over), which read that and not the setting.
  So **the HUD is all there or all away for a level and a change of the setting comes with the next
  one** (`BF_TEST_SETTINGS="hud=false@3"` leaves a running level's HUD alone). **The Squad Command menu and
  the item list are made with the setting off** (only `BF_NO_HUD` takes them away): they pause the game,
  so a hold of a member's key or of Tab opens them as a menu to be seen, not a readout the setting
  hides. The item box shows only with the open list then (`play_itembox.rs` `box_level`: its alpha is the
  list's opening). **A turret's controls line ("[A] to disconnect", "[Y] to reprogram") stays with the
  setting off**, as the other hint lines and the use prompt do (the product owner's choice at #478's
  review); the turret's three rings go with it ([play/turrets.md](play/turrets.md) "Turrets 4").
  `help_line` is `Player::show_help`'s start (`spawn_test_map`) and sets it at once when it
  changes (`read_input`'s first lines); H toggles it in play and leaves the setting alone.
* **The window** (`window_mode`, `resolution`, `monitor`, `window_position`; #509, `play_video.rs`, [play/running-in-the-background.md](play/running-in-the-background.md)):
  `main` makes the primary window from them (`video::window`: a window of the saved size at the saved place,
  or on the saved monitor (`background::window` placing it) if it has none, or borderless on the monitor for
  borderless and for fullscreen), so it shows as the player left it, with no flash of the default window; it
  can't be pulled below 640 x 480 (`WindowResizeConstraints`, set as the window is made). The Video tab changes
  it later ("The Video tab" below). `BF_WINDOW_MONITOR` still decides the monitor over the file (and a saved
  place isn't used then), and `BF_WINDOW_SIZE` the size.
* **VSync** (`vsync`): the primary window's present mode, at once (`video::present`): on is `PresentMode::Fifo`
  (the window's own default, so a run that never touches the row is as it was), off `AutoNoVsync`. Not in a
  capture.
* **The frame cap** (`frame_cap`): a limiter of the demo's own in `Last`, after everything else drew
  (`video::limit`), at once when the setting changes; 0 is none and costs nothing. Not in a capture.
* **Brightness** (`brightness`): a render-graph pass over the 3D view (`play_brightness.rs`) that raises each
  channel's stored value to 1 / gamma, gamma = 1.7 to the power (brightness - 1); after the glare and the Vengar
  view, before the scope's frame, so the HUD and the menus are as they were; only a camera whose setting isn't
  1 has the pass, so the default picture is the demo's own to the pixel.
* **Check for Updates** (`check_updates`, #770, `play_update.rs`): its `PreUpdate` system starts the check the
  first frame it finds the setting on once the boot has read the game's files with no first-run setup up, once a
  run (never in a test run, `private_run`), so a player who turns it on in OPTIONS has GitHub asked at once; the
  title's line about a newer release shows only while it is on. Off, nothing is asked and the log says so once
  ([menu.md](menu.md) "A newer release"). The first-run setup's last page has it as a tick box, each press of
  which is kept here at once, however the setup is then left (`play_setup.rs` `keep_updates`, #834); nothing is
  asked while the setup is up ([setup.md](setup.md)).

## The Video tab (#509)

The OPTIONS screen's VIDEO tab has six rows ([menu.md](menu.md) "OPTIONS"): Window Mode, Resolution, Monitor,
VSync, Frame Cap and Brightness, each with a description line of the demo's own. The first three are **tried**
and the other three **apply at once**; every other change of the screen applies and is saved at once, and
Back only leaves (the product owner's rule), so these three are the screen's one question.

* **Window Mode** (WINDOWED, BORDERLESS, FULLSCREEN), **Resolution** (a window's sizes that have room on the
  monitor, in logical pixels: 640 x 480, 800 x 600, 1024 x 768, 1280 x 720, 1280 x 960, 1366 x 768, 1600 x 900,
  1600 x 1200, 1920 x 1080, 2560 x 1440, 3840 x 2160, those no bigger than the monitor and 80 pixels shorter
  than it (`WINDOW_MARGIN`: the title bar and the taskbar; so a 2560 x 1440 window isn't offered on a 2560 x 1440
  monitor, borderless is that), the saved size in its place if it is none of them; fullscreen: the sizes of the
  monitor's video modes from 640 x 480 up, each once; borderless: the monitor's own, nothing to pick) and **Monitor**
  (**AUTO** first, the default, then the monitors by number from 1 and the system's name, `1: DISPLAY2`; AUTO can be
  picked again after a monitor, round the row's end: the product owner's decision of 2026-12-07). **Left and Right only
  stage** the choice (`Video::staged`): the window doesn't move and nothing is saved. A mode change brings Resolution
  back to the size that mode last had (a window's and a fullscreen's are kept apart), another monitor
  gives a window that fits it. The description line says what the staged choice is (AUTO: "the monitor the window
  is on") and, as a second line, what A does.
* **A on any of the three** applies the three rows' choice to the window (`Video::request`) and puts up the
  message box h_0ec41ef2 with the title "Attention", **"Keep these settings?"** and "The old ones come back in
  15 s." counting down by the second (`keep_box`: the pause menu's confirm box, `play_endmenu.rs`
  `confirm_box`, redrawn in the front end's screen), the legends A Accept and B Back. **A keeps** the change:
  only then do the three go into `Settings`, which the file saves (so a crash with a window the player can't see
  leaves the file as it was). **B or the countdown's end puts the old window back** (the old mode, size and
  monitor, in the same groups, and the rows as they were). **A choice the window shows already has nothing to
  try, so A keeps it at once with no box** (`Requested::Saved`, the select sound): AUTO for the monitor the window is
  on, a monitor by number the window is on, or AUTO again after a monitor; the settings take it as a kept change
  does. With nothing staged, A gives the error sound. X (reset) puts the tab's three immediate settings back at once and stages the
  window's three at their defaults, asking as A does if they differ from the window (and keeping at once a default the
  window shows already). **Back with a choice staged
  and never tried drops it** (`Video::forget_staged`, called by the screen's `leave`): the rows show the window
  as it is when the screen opens again, so FULLSCREEN is never shown for a window that is still a window.
  PROFILE OPTIONS' page doesn't (#771): its A and B go back to SELECT PROFILE's list, not out of OPTIONS.
  **AUTO stays "auto" in the file** (`Video::write_to`; it is a choice, not a monitor): a window kept on a monitor
  picked on the row is saved with that monitor, and a borderless or fullscreen window kept on AUTO is saved with
  `monitor = "auto"` and a `window_position` on the monitor it was confirmed on (the window's last place as a window if
  that is on the monitor, else the monitor's top left), so the next start opens it there and not on the primary
  monitor. (The round before saved the monitor's number for a window kept on AUTO, which made AUTO a choice the row
  could not keep.)
* **A window the player moves or resizes** (`watch`, `Video::track`): while the window is windowed, no box is up
  and no step is queued, the state follows the window's own logical size, the monitor its centre is on and its
  place (a pixel's difference isn't a change: bevy cuts a logical size to physical pixels, so 110% hands one
  back a pixel short). So after a drag or a pulled edge **the rows show the window as it is** (when nothing was
  staged; a choice staged and not tried stays staged), A has nothing to try instead of moving the window to the
  middle of the monitor it is on, and **B and the countdown bring the old window back where it was**: its monitor,
  its place (`Pending::at`, put back with `Step::At` instead of centring it) and the size the player had pulled
  it to. A Monitor row on a monitor follows the window to the monitor it is dragged to (the pin moves). A window moved to
  another monitor keeps the size the state had unless it is more than a pixel off (the rounding isn't a resize). The OPTIONS
  screen is made again from this at most four times a second while an edge is pulled (`MARK_EVERY`: each frame of a pull
  remade it before), and once more when the pull stops. A window with no place (a window minimised is off every monitor) stays
  on the monitor it was last on, not the primary one. Not in a dry run, and not while the demo changes the window itself.
* **What the player did to the window is remembered** (the product owner's decision of 2026-12-07; `Video::remembered`,
  `remember`, `flush_on_exit`): a window moved or pulled by hand (or put elsewhere by a kept change) goes into the
  settings quietly, with no box: its size (`resolution`), its place (`window_position`) and, with the Monitor row on a monitor,
  that monitor (under AUTO the place says where the window is). **Once the window has been still for a second**
  (`REMEMBER_AFTER`, so a drag writes nothing while it goes on; the file is written at most once a second as well) **or as the
  demo ends** (a close within the second of a drag is saved: `flush_on_exit` runs before the file's last write). Only while the
  window is windowed, the player's to move (no box up, nothing queued) and the file says windowed (the demo's own fallback
  window, a fullscreen the monitors couldn't give, leaves the file as it is), and **never in a test run, a capture or the
  background mode** (`plugin` asks for it only when `settings::test_run` says no). The first place seen after the start is
  the window's as it starts, not a move (`track` saves nothing for what it finds at that frame either: a window whose centre
  is on the second monitor, its title bar on the pinned first, has the state follow the centre and the file isn't rewritten
  for it): a window the start centred (a saved place off every monitor, a size that didn't fit) doesn't overwrite the file's
  place. **A change the player keeps is not the start** (`Video::keep`): the place the demo put the window at is saved a
  second after it, so a switch to WINDOWED kept in a session that started borderless or fullscreen leaves the window's
  place in the file and not the home place the borderless window had (the first version opened such a window in the
  monitor's top left corner at the next start). Nothing is saved while a change is being tried: the box up or its steps
  queued (a request in the same frame as the second's end can't save the tried window). **A pin on a monitor that isn't
  connected stays** (the window the start put on the first monitor is the demo's, and the pin comes back with the
  monitor: the place and size are saved, the pin is not moved to the monitor the window happens to be on); a pin on a
  monitor that is there follows the window as above.
* **VSync** (ON / OFF), **Frame Cap** (OFF, 30, 60, 90, 120, 144, 240; a file's other number is listed in its
  place) and **Brightness** (a slider, 0% to 200% in tens, 100% as drawn in the middle, ten segments lit) change
  the setting and take effect at once, with no box.
* **How the window changes** (`plan`, `Step`): a change is a list of steps on the primary `Window` component, in
  groups `SETTLE_FRAMES` (3) frames apart, which bevy_winit turns into winit calls in `Last`: the mode, and the
  move to another monitor, first; the size, and the window's centring on its monitor, after. So a window
  leaving fullscreen gets its size once the system has restored it, and one that goes to a monitor of another
  DPI is moved before it is resized. A fullscreen mode is the monitor's video mode of that size at its current
  refresh rate if it has one, else its highest; the monitor is given to bevy by its entity (bevy_winit
  panics for a fullscreen window whose monitor it can't find, so nothing asks for a monitor `Monitor` hasn't
  listed).
* **At the start**: the window is made from the three settings before it shows. A saved fullscreen is made
  borderless and switched to the first frame the monitors are known. **The monitors aren't known when the window
  is made** (bevy_winit makes the `Monitor` entities as the event loop starts, after the `Window` is built), so a
  saved window bigger than its monitor is made at its saved size, shows oversized for the frames before the
  first `Update` and is fitted by that frame's steps (`Video::start` plans from the size the window was made at,
  not from the fitted one: it once left the window as big as it was made). A window made hidden and shown once
  fitted would avoid the flash, but it changes every start and can't be tried without a focused window. **A monitor that isn't connected, or a
  fullscreen size that isn't one of the monitor's modes, gives a window on the first monitor with a warning**
  (the console and `BF_VIDEO_LOG`: `video: warning: monitor 5 isn't connected (1 found): a window on the
  first monitor instead`); the file is left as it was, so the setting comes back with the monitor, and the
  rows show the window that was made. **A windowed window is made at its remembered place** (`window_position`, in
  `Window::position` as the window is made), and the first frame checks that the place is on a monitor (the point
  32 pixels in and 16 down from its top left, `title_point`: the corner of a window against a monitor's edge can be a few
  pixels off it) and on the pinned one (by that point or by the window's centre, which is what the state and the pin follow
  the window by: a window dragged until its centre crossed to the second monitor, its title bar still on the first, is kept
  where it is when the pin says the second): if not, a warning (`video: warning: the remembered window place (9000, 9000)
  isn't on any monitor: the window is centred instead`) and the window is centred on its monitor, the file keeping the place.
  A place more than 1,000,000 pixels from the origin (`settings::MAX_PLACE`) is refused when the file is read, and the sums made
  with a place saturate, so a hand-edited `"2147483647,0"` is a warning and the default, not a panic.
  **A borderless or fullscreen window on AUTO is made borderless on the primary monitor** (the monitors aren't known) and
  the first frame opens it on the monitor that place is on, so it shows on the primary monitor for the frames before (the
  window made on the monitor it will be on would need the monitors before the window, which bevy_winit doesn't have);
  on a pinned monitor it is made there (`MonitorSelection::Index`).
* **Never under `BF_BACKGROUND` or `BF_CAPTURE`** (winit hides a window that `play_background.rs` showed
  behind its back if its mode changes: [play/running-in-the-background.md](play/running-in-the-background.md)):
  the rows, the box and the countdown run on the state alone, the window isn't touched, and `BF_VIDEO_LOG`
  says `not applied to the window: BF_BACKGROUND (the state is as if it were)`. A capture gets neither VSync nor
  the frame cap, so its frames are the build's own (#240).
* **`BF_VIDEO_LOG=1`** prints the monitors the system lists (name, size, scale, refresh rate, the video modes'
  sizes), what is applied and why (`applying fullscreen 1920x1080 on monitor 0 (\\.\DISPLAY2) because the
  player confirmed the Video tab's Window Mode, Resolution and Monitor (was windowed 1280x720 ...); asking to
  keep them for 15 s`), the answer (`kept: the player pressed A`, `reverted to ...: the player pressed B` or
  `the countdown ran out`), the window the player moved or pulled by hand (`the window was moved or resized by
  hand: ...`) and what is saved of it (`remembered for the next start: windowed 1500x850 on wherever it is, at (300, 200)`: "wherever it is" is the Monitor row on AUTO),
  the warnings, and once a second the frames drawn (`15 frames in 1.00 s (cap 30, vsync on)`), from which a cap is
  read off.

## From the pause menu (#514)

The pause menu's SETTINGS row (Reloaded's own, before QUIT, in the place the game's AIMING had until #760 took
that row off: [play/pause-menu.md](play/pause-menu.md) "The items") opens **the same OPTIONS screen** over the
paused game: one screen, two hosts. `play_settings_menu.rs`
keeps the screen (its page, `options::input`, `options::build`, the `options::Frame` of colours and clocks) and
the front end's `play_menu.rs` and the pause menu's `play_pause_settings.rs` each give it a place, keys and a
clock: the front end its 640 x 480 screen and the menu clock, the paused game the pause menu's root over the
window and the pause menu's own clock (real time, the capture's steps under `BF_CAPTURE`), which runs while the
game's is held. Back returns to the pause menu with SETTINGS selected. The game stays paused the whole time, its
sound too; the screen's sounds are menu voices and play.

**The HUD is hidden while the screen is up** (the product owner's decision of 2026-12-13: through the panel the
health bars, the weapon box, the radar, the item box and e34's title card showed). The frozen game shows through
the panel, nothing of the HUD does: its roots, the title card, Flint's targeting marker, a turret's or a hummer's
HUD, the scope's frame and Flint's overlay. Back gives each part back as it was, so the pause menu shows over the
HUD as before; the status line isn't the HUD's and stays (play_pause_settings.rs `hide_hud`,
`hud::HudHidden::settings`; [play/pause-menu.md](play/pause-menu.md) "The HUD goes under the screen").

Every change is applied and saved at once, as in the front end (decision 2), and acts:

| Rows | When it shows in the paused game |
|---|---|
| the four volumes | at once in every sink, the paused world's voices too: they resume at the new level, the menu's own sounds have it at once |
| Window Mode, Resolution, Monitor | A tries them and asks "Keep these settings?", whose 15 s countdown runs under the pause (real time) |
| VSync, Frame Cap, Brightness | at once (the frozen 3D view darkens or lightens under the screen) |
| AIMING, Look Sensitivity, Mouse Sensitivity | with the next look after the menu closes (read every frame by `read_input`) |
| First-Person View | taken at once; the view switches in the first frame of play after the close (the camera stands with the clock) |
| HUD | with the next level, as its description says |
| Help Line | in a later `--test` session: it is the test map's controls panel, which takes the setting as that map starts, and the pause menu doesn't open in a test session |

No row needs a restart, so no description changed. Aiming is this screen's GAMEPLAY row alone since #760 (the pause
menu's own AIMING spinner, which was the same value, then `Settings::aim_invert`, and kept a moved choice as SETTINGS
opened, is gone; the value is the profile's since #744, and the row follows the profile's rule): SETTINGS, the GAMEPLAY tab (E twice from AUDIO, `tab_next`), AIMING, Left or Right, Back, and the look
after the close turns the other way.

## Test hooks

| Hook | Does |
|---|---|
| `BF_SETTINGS=<file>` | read and write that file instead of the player's, in any run (a test run too); copy a test's file fresh before each run, as a run writes it when a value changes. `none`: no file, nothing written, the test run's English defaults. **An agent's run with none of the test-run markers must set `BF_SETTINGS=none`** (the table above) |
| `BF_SETTINGS_LOG=1` | print each key's value and its source (`default`, `file line n`, `hook BF_...`) as the demo starts, then each change and each write with the run's time (the clock below) |
| `BF_TEST_SETTINGS=<key>=<value>@<s>[;...]` | set those values that many seconds into the run, through `ResMut<Settings>` as a screen would: `music=0.3@2;first_person=true@5` (keys only: the profile's options aren't keys since #744, so `aim_invert=...` is warned about as no setting; `BF_AIM_INVERT` sets AIMING for a run, the settings screen changes it in one). The way to try a key's change, the notification and the saving before a screen exists. A test hook: a run with it is a test run (no player's file). The seconds are **`BF_TEST_PAUSE`'s clock** (`RunClock` is `pause_menu::real_dt`, the clock of `BF_TEST_PAUSE` and `BF_PAUSE_LOG`): real time, the capture's steps under `BF_CAPTURE`, and nothing while the LOADING cover is up or a capture warms up. **That clock runs in a level (a `BF_MAP` run, or a capture of one) and stands at 0 while a capture is in the front end** (`BF_MENU_PRESS` with `BF_CAPTURE` and no `BF_MAP`): the capture's warm-up (`WARMUP` in play.rs, 60 frames) is only counted down by a level, so in the front end `BF_TEST_SETTINGS` changes timed past 0 don't happen until a level has warmed up (checked: `master=0.5@0;speech=0.2@1;music=0.3@2` with `BF_MENU_FRAMES=80` makes only the first, at `t 0.00`; a front-end capture that goes through the campaign menus and a briefing into the tutorial has the clock running from the level on, below). In a level a change lands in the same captured frame every run and the logs' times line up (the pause menu's AIMING flip that `BF_TEST_PAUSE="...;a@8"` made before #760 was `t 8.07` in both). A change is made in the first frame whose clock has reached its time. The OPTIONS screen (#507) didn't need one: its captures drive it with `BF_MENU_PRESS` (holds too: `right@9.0:3.0`) and read the values back with `BF_SETTINGS_LOG`, whose times then stand at `t 0.00`, the lines' order telling |
| `BF_MUSIC_VOLUME=<0-1>` | the `music` setting (as before) |
| `BF_SOUND_LOG=1`, `BF_SOUND_PROBE=1` | #508: each voice's line says how its gain was made (`[class ambient (2): own 0.80 x sound_effects 0.50 x master 1.00 = gain 0.40]`), a change of the sliders prints the voices it moved, and the probe starts one silent voice of each class and prints the sink volumes ([play/sounds-and-test-hooks.md](play/sounds-and-test-hooks.md) "The sound classes") |
| `BF_WINDOW_MONITOR=<n>` | the `monitor` setting (as before); a saved `window_position` isn't used with it set |
| `BF_WINDOW_SIZE=<w>x<h>` | the `resolution` setting (#509): the window's size at its creation, in any run, `BF_BACKGROUND` and `BF_CAPTURE` too: the way to see the front end, a briefing, a level and the editor at 1920x1080 or a 4:3 size in a run that never changes its window (the captures are that size). Each side is at least 640 x 480: a smaller size is raised to it, with a warning (`BF_WINDOW_SIZE=100x50` captures at 640 x 480) |
| `BF_FRAME_CAP=<n>` | the `frame_cap` setting (#509): frames a second, 0 none; the limiter isn't installed under `BF_CAPTURE`. A number from 1 to 29 is refused with a warning (the cap stays off) |
| `BF_BRIGHTNESS=<0 to 2>` | the `brightness` setting (#509): the 3D view's brightness pass from the first frame, in a capture too (`1` leaves the pass out: the frames are the default's) |
| `BF_VIDEO_LOG=1` | #509: the monitors, what the Video tab applies and why, the answers to its question, the warnings of a window that fell back, and once a second `<n> frames in <s> s (cap, vsync)` (the cap's measurement); see "The Video tab" |
| `BF_AIM_INVERT=<0/1>` | AIMING over the player profile in force, for the run (play_profiles.rs since #744; the `aim_invert` setting's hook from #506 to #744): the look and the OPTIONS screen's AIMING row start as that says, through the run's choices of a profile, until a profile screen changes AIMING; never saved ([saves.md](saves.md) "Player profiles") |
| `BF_PAUSE_LOG=1` | with `BF_TEST_PAUSE`'s `look:<px>` (#510): `t 1.47: look 100 px down: pitch -0.400, AIMING STANDARD, mouse x1 (0.00400 rad a pixel), pad look x1.00`: the pitch the push gave, AIMING, Mouse Sensitivity and the radians a pixel it came to, and the pad's look factor (Look Sensitivity + 0.5) |
| `BF_FIRST_PERSON=1` / `body` | the first-person view's start, over the `first_person` setting; any other value starts out of it |
| `BF_NO_HUD=1` | no HUD, over the `hud` setting (it is either one that turns it off) |

## How it was checked

**The recipes below that read or set `aim_invert`, `look_sensitivity` or the controls section are from before
#744**, which moved those five out of the file into the player profiles ("The profile's options"): on today's
build their file lines are read and said, and dropped once the profiles have what they said, `BF_TEST_SETTINGS`
doesn't take them, and
`BF_AIM_INVERT` is the profiles' hook. How #744 was checked is in [saves.md](saves.md) "Player profiles".

The commands set `BF_DATA_DIR`, and `APPDATA` to a folder of the test's own (never the real one).
`<fake>` is that folder with a player's file in it: `[audio] music = 0.3` and `master = loud`,
`[gameplay] aim_invert = true` and `frobnicate = 7`, `[video] monitor = 1`.

**The pause menu's AIMING recipes below are #506's to #514's**: `esc@4;down@5;down@6;right@7;a@8` and the
like flipped the pause menu's own AIMING row, which #760 took off. Since then two downs from RESUME GAME reach
SETTINGS (RESTART CHAPTER where it shows), where Right does nothing and A opens the settings screen (or the
chapter's box), and the logs' "AIMING is now INVERTED", "AIMING kept" and "opened on ... AIMING INVERTED" are
gone. Aiming is set on the settings screen now; the same
check, `BF_MAP=e34 BF_SCRIPT=off BF_SETTINGS=<file> BF_SETTINGS_LOG=1 BF_PAUSE_LOG=1
BF_TEST_PAUSE="look:100@1.5;esc@3;row:settings@3.5;a@4;tab_next@4.5;tab_next@5;right@6;b@7;esc@8.5;look:100@9.5"`,
logs the first push `pitch -0.400, AIMING STANDARD` and the push after the close `pitch 0.000, AIMING INVERTED`
(#760, whose run logged `gameplay.aim_invert false -> true` and wrote the file; since #744 AIMING is the
profile's, "The profile's options" above, so DEFAULT is swapped for INVERTED and no settings file is written;
with the mouse instead of the keys in [play/pause-menu.md](play/pause-menu.md) "How it was checked").

* **Build and tests**: `cargo build --bins` has no errors or warnings. `cargo test`: 127 tests pass in the
  library and 657 in the demo (24 of them new, `settings::tests`: every default writes and reads back
  and no name is twice; the defaults are the ones this page lists; a file written from changed values
  reads back as them, and one written from the defaults is all comments; only a key that differs from
  the run's defaults is a line (a German system's first save pins no language); a key this build
  doesn't have is warned about and written back in its section, from before any section at the top and
  a section of its own last, and what was written reads and writes back the same; a bad line costs its
  key only, with one warning naming the line, and the lines round it count; at most 20 warnings and
  "and N more", a long line cut; UTF-16 either way round, a bad UTF-8 byte and a file past 1 MiB;
  nothing in a file crashes, empty to binary to 100,000 characters; a hook beats the file and the file
  the default, and the source says which; the file is the player's only in a player's run, in each way
  there is to be a test run (`BF_DETERMINISTIC` and `BF_STATE_LOG` too), and `BF_SETTINGS` and `none`
  in any; the language default is the system's but not in a test run or under `BF_SETTINGS=none`; a
  hook's value is not saved; writes are once a second, whole, and the last wins; a write that fails
  leaves the old file whole and no temporary file; the test hook parses; a change is seen by a reader's
  `is_changed` and saved while the demo runs, through a real `App`; the demo's end writes what waits; a
  run with no file adds no system; what the start finds on the disk: no file, a UTF-16 file that isn't
  rewritten until a value changes, a bad byte, a big file, a folder in the file's place; a file that
  couldn't be read is never written by that run (a folder in its place, and on Windows a lock held while
  the demo starts and gone by the first change); the stale temporary files go and no other file does; a
  test's scratch folder goes when the test panics, which a failed test left behind before).
* **A player's run reads the file and says what is wrong with it** (`APPDATA=<fake> BF_MAP=sdm_e34
  BF_DUMP_HITPOINTS=1 BF_SETTINGS_LOG=1`, which stops after the load: no window, so no test hook is
  set):
  ```
  settings: <fake>\BruteForceReloaded\settings.toml, line 4: `master = loud`: not a number; the default stays
  settings: <fake>\BruteForceReloaded\settings.toml, line 8: `frobnicate = 7`: no setting named `frobnicate` in this build (a newer build's?): its line is kept as it is
  settings: the player's file <fake>\BruteForceReloaded\settings.toml (found)
  settings: audio.master = 1.0 (default)
  settings: audio.music = 0.3 (file line 3)
  settings: video.monitor = 1 (file line 11)
  settings: gameplay.aim_invert = true (file line 7)
  ```
  The same run with `BF_MUSIC_VOLUME=0.1 BF_AIM_INVERT=0` says `audio.music = 0.1 (hook BF_MUSIC_VOLUME)` and
  `gameplay.aim_invert = false (hook BF_AIM_INVERT)`, the monitor still from the file. With
  `BF_BACKGROUND=1` it says `no file (a test run: BF_BACKGROUND is set, so the player's file is left
  alone): the defaults, and nothing is written` and every value is `(default)`; so with `BF_STATE_LOG=1`
  or `BF_DETERMINISTIC=1` on their own (`BF_DETERMINISTIC=0` is not a marker: it reads the file); with
  `BF_SETTINGS=none`, `no file (BF_SETTINGS=none)`.
* **What the start finds** (the same run, with a fake `APPDATA` of its own for each): **a folder where
  `settings.toml` should be** says first `couldn't read <file>: Access is denied. (os error 5); the
  defaults are used, and the file is left as it is (nothing is written this run)` and the log's first line
  `no file (the player's file <file> is there but couldn't be read: Access is denied. (os error 5); it is
  left as it is): the defaults, and nothing is written`, not "not there yet". **A UTF-16 file** (FF FE, `[audio] music = 0.25 [language] text_language = "fr"`)
  says `saved as UTF-16 (little endian); read as such, and written as UTF-8 when a value changes`, is
  read (`audio.music = 0.25 (file line 2)`) and is not rewritten (still starts FF FE). **60 junk lines
  then `music = 0.4`**: warnings for lines 1 to 20, then `and 40 more`, and `audio.music = 0.4 (file
  line 61)`. **Stale temporary files**: `settings.toml.4242.tmp` (an hour old) is gone after the start,
  while `settings.toml.4243.tmp` (5 s old) and `other.toml.4242.tmp` stay.
* **A file that couldn't be read is never written** (the review's data loss: another program has the file
  open with no sharing while the demo starts, os error 32, and has let go when the first change is made;
  the run knew only the defaults and wrote the changed key over what the player had). A copy of `<fake>`'s
  file is held by a PowerShell process (`FileShare.None`, 5 s) while `BF_MAP=sdm_e34 BF_CAPTURE_FRAMES=30
  BF_SETTINGS=<copy> BF_SETTINGS_LOG=1 BF_TEST_SETTINGS="master=0.5@1"` starts: the console says
  `couldn't read <copy>: The process cannot access the file because it is being used by another process.
  (os error 32); the defaults are used, and the file is left as it is (nothing is written this run)`, the
  log's first line is `no file (the file BF_SETTINGS names, <copy>, is there but couldn't be read: ...; it
  is left as it is): the defaults, and nothing is written`, `t 1.00: audio.master 1.0 -> 0.5` is made and
  not written, and the copy's SHA-256 and size (137 bytes) are the same after as before, with no temporary
  file beside it. The two unit tests that stand for it fail with the fix taken out (`a_file_held_open_...`
  tries the same lock and release on Windows; `a_file_that_couldnt_be_read_is_never_written` a folder in
  the file's place, on any system, as the player's run, a `BF_SETTINGS` run with the test hook and a run
  that only logs).
* **A newer build's keys are kept** (a copy of `<fake>`'s file as `BF_SETTINGS`, `BF_MAP=sdm_e34
  BF_CAPTURE_FRAMES=30 BF_TEST_SETTINGS="master=0.5@1;speech=0.2@1.5"`): writes at `t 1.00` and `t 2.00`,
  and the file after has `master = 0.5`, `music = 0.3`, `speech = 0.2`, `monitor = 1`, `aim_invert =
  true` as lines, every other key as a comment (`# sound_effects = 1.0`, ...), and `frobnicate = 7`
  where it was, in `[gameplay]` after `# subtitles = false`.
* **The clock while a capture is in the front end** (`BF_MENU_PRESS="a@0.5" BF_MENU_FRAMES=80
  BF_CAPTURE=<dir>`, no `BF_MAP`, `BF_TEST_SETTINGS="master=0.5@0;speech=0.2@1;music=0.3@2"`): only `t
  0.00: audio.master 1.0 -> 0.5` happens; the changes at 1 and 2 s never do. The same hook in a level
  capture (`BF_CAPTURE` with no `BF_MENU_PRESS` runs the default map) makes all three, at `t 0.00`,
  `1.00` and `2.00`. **A front-end capture that goes on into a level has the clock running there**: the
  campaign path of [mission.md](mission.md) (`BF_MENU_PRESS="a@0.5;a@2.0;a@4.7;a@7.3;a@12.5;a@15.7;a@18.3;
  a@27.8;start@30.5" BF_MOVIES_SKIP=4,7,10 BF_CAPTURE_FRAMES=45`, 526 menu frames, 150 briefing frames and
  45 of the tutorial) with `BF_TEST_SETTINGS="master=0.5@0;speech=0.2@0.5;music=0.3@1.5;vsync=false@100"`
  logs `t 0.00` (the master, at the start) and then, after `map tutorial: ...` was loaded, `t 0.53`
  (speech) and `t 1.53` (music), with the writes at `t 0.00`, `1.00` and `2.00`; `vsync` at 100 s never
  comes.
* **The player's file is untouched by a test run**: with `<fake>` in place, `BF_MUTE=1 BF_BACKGROUND=1
  BF_CAPTURE=<dir> BF_MAP=sdm_e34 BF_SETTINGS_LOG=1 BF_PAUSE_LOG=1
  BF_TEST_PAUSE="esc@4;down@5;down@6;right@7;a@8" BF_TEST_SETTINGS="music=0.3@2;aim_invert=false@9"`
  (the pause menu's AIMING flipped, and two settings changed through the hook): the log says
  `no file (a test run: BF_CAPTURE is set ...)`, lists each change (`t 2.00: audio.music 1.0 -> 0.3`,
  `t 8.07: gameplay.aim_invert false -> true`) and no write; the file's SHA-256, its modification time
  and its folder's listing are the same after as before. The same with `BF_SETTINGS=none`, and with
  `BF_BACKGROUND` alone. The regression runs below used `<fake>` and an empty folder as `APPDATA`; the
  file is byte for byte the same after them and the empty folder is still empty.
* **No change, no file**: a run with `BF_SETTINGS=<a file that isn't there>` and no change writes nothing
  (the file isn't made); the first change makes the folder and the file (`t 2.00: wrote ...`).
* **Writes, at most once a second**: `BF_SETTINGS=<file> BF_SETTINGS_LOG=1 BF_CAPTURE_FRAMES=160` and
  `BF_TEST_SETTINGS="music=0.01@2.0;music=0.02@2.4;..."` (a change every 0.4 s, 40 entries; the run
  ended after the 26th, at 12.0 s): 11 writes, one at each whole second from 2.00 to 12.00 s, each
  taking all the changes since the last (two or three at once after the first); the file ends
  `music = 0.26`. And `"music=0.5@2;music=0.4@2.4;music=0.3@11.2;music=0.2@11.6"`: writes at 2.00, 3.00
  (the 2.40 change waited for it), 11.20 (at once: the last write was long ago) and 12.13, as the run
  ends, 0.07 s before the throttle's 12.20: the file ends `music = 0.2`.
* **AIMING survives a restart**: a run flips the pause menu's AIMING to INVERTED (`BF_SETTINGS=<file>
  BF_TEST_PAUSE="esc@4;down@5;down@6;right@7;a@8"`): the log says `t 8.07: gameplay.aim_invert false ->
  true` and `wrote` (the pause log's `AIMING is now INVERTED` is `t 8.07` too), and the file has `aim_invert = true`. A second run on that file
  (`BF_TEST_PAUSE=esc@2 BF_PAUSE_LOG=1`) opens the pause menu at "AIMING: INVERTED" (the log: `opened on
  Resume (4 rows: [Resume, Restart, Aiming, Quit]), AIMING INVERTED`; frames 50 and 59 of a 60-frame
  capture show the INVERTED row, and the same run on a file with `aim_invert = false` shows STANDARD),
  and a mouse push of 100 px (`BF_TEST_PAUSE=look:100@2`) gives `pitch 0.400, AIMING INVERTED` where the
  false file gives `pitch -0.400, AIMING STANDARD`. `BF_AIM_INVERT=0` over the true file gives `pitch
  -0.400, AIMING STANDARD`, and what a hook holds is not written (the file keeps `aim_invert = true`,
  while a change of another key in the same run is).
* **The music volume** (`BF_MAP=sdm_e34 BF_MUTE=1 BF_SOUND_LOG=1`: the sound-trigger's voice line for
  `caspian_action20`, which says what would have played): main's build `vol 0.47` (the sound's own 0.95
  times the old constant 0.5); this build `vol 0.95` at the default, `0.47` with `BF_MUSIC_VOLUME=0.5`,
  `0.28` with a `BF_SETTINGS` file's `music = 0.3`, and `0.09` with that file and `BF_MUSIC_VOLUME=0.1`
  (the hook wins). Not heard: the demo's sound is muted in agents' runs, and the front end's music
  (`0.5 x music`, the same as before at the default) has no log.
* **The volumes, live (#508)**. Nothing is heard in an agent's run (`BF_MUTE`), so the checks are the log's
  lines, rodio's own sink volumes and one run on the speakers at a whisper.
  * **Build and tests**: `cargo build --bins` has no errors or warnings; `cargo test`: 127 tests pass
    in the library and 695 in the demo, 13 of them new or renamed: `sound_classes::tests` (9: the
    two type hashes are the game's, a type gives the game's class, a voice takes its entry's class,
    `own x slider x master`, the defaults leave a voice at `own`, the log's words, a sink is set only
    when it differs, a new voice starts at its gain, the probe's voices are silent), `menu::options`
    (2: a slider for each volume, the panel by the row's slot) and `demo_music` (2, renamed).
  * **Each voice's class and gain** (`BF_MAP=tutorial BF_MUTE=1 BF_BACKGROUND=1 BF_SOUND_LOG=1
    BF_SETTINGS=none BF_TEST_SETTINGS="master=0.5@0;sound_effects=0.8@0;music=0.6@0;speech=0.4@0"
    BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=240`; then with `BF_TEST_GOTO=44,91,34.4,94.3
    BF_TEST_FIRE=1`, and with `BF_TEST_GOTO=44,91,44,91 BF_TEST_SPEAK="1.0,me,05410be5"`, 90
    frames): the sound-trigger voices say `amb_estu_01 ... music (tutorial.xwb ...) [class ambient
    (2): own 1.00 x sound_effects 0.80 x master 0.50 = gain 0.40]` (**a bed of the music bank is
    Sound FX**), `tutorial_01 ... [class music (1): own 0.80 x music 0.60 x master 0.50 = gain
    0.24]` and `dxmi_bratton_m00038 ... [class speech (3): own 1.00 x speech 0.40 x master 0.50 =
    gain 0.20]`; the world's sounds `sound 06606610 vol 1.00 ... [class sfx (0): own 1.00 x
    sound_effects 0.80 x master 0.50 = gain 0.40]` (and the entries at 0.55: gain 0.22); the
    chatter `sound 05410be5 vol 1.00 (the voice of tex: chatter) [class speech (3): ... gain
    0.20]`. No voice was left without a class (`untagged`'s warning never printed).
  * **Live, in rodio's volumes** (`BF_MAP=tutorial BF_TEST_GOTO=44,91,44,91 BF_SOUND_PROBE=1
    BF_MUTE=1 BF_BACKGROUND=1 BF_SOUND_LOG=1 BF_SETTINGS=none BF_TEST_SETTINGS="sound_effects=0.5@2;
    music=0.25@3;speech=0.5@4;master=0.5@5;sound_effects=1@6;master=1@7" BF_CAPTURE_FRAMES=150`):
    the probe's six silent voices start at sink volume 1.000; a change of a slider is in its
    classes' sinks by the end of its own frame (`revolume` runs in `PostUpdate`; the probe reads in
    `Update`, so the line after the change shows it) and in no other (`sound_effects 0.5`: sfx and ambient 0.500;
    `music 0.25`: music 0.250; `speech 0.5`: speech 0.500); `master 0.5` moves all six (sfx 0.250,
    music 0.125, ambient 0.250, speech 0.250, menu and movie 0.500: the product of the sliders,
    the menu's and the movie's by master alone); `sound_effects 1` puts sfx and ambient to 0.500,
    `master 1` all six to 1.000, 0.250, 1.000, 0.500, 1.000, 1.000.
  * **Live, on the speakers** (the same without `BF_MUTE`, with `BF_TEST_SETTINGS="master=0.002@0;
    music=0.5@2;sound_effects=0.25@3;speech=0.5@4"`, `BF_TEST_SPEAK`, 200 frames; master 0.002 so
    that nothing is loud): the trigger voices that were playing are moved: `trigger voice 3
    h_f5862d3f: music 0.0016 -> 0.0008` (the music's 0.8 own times 0.002, then times 0.5), the beds
    `ambient 0.0020 -> 0.0005` at `sound_effects 0.25`, and the voices that start later start at
    the new gain (`volcano_erupt_2 ... [class ambient (2): ... x sound_effects 0.25 x master 0.00
    ...]`, the dialog's `dxmi_bratton_m00003 [class speech (3): own 1.00 x speech 0.50 ...]`). The
    sink volume itself is read by the probe above; this run is that real trigger voices take it
    too. Not heard.
  * **The front end and the pause menu** (`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=<a copy of a file
    with master 0.5, sound_effects 0.8, music 0.6, speech 0.4> BF_SETTINGS_LOG=1 BF_SOUND_LOG=1
    BF_MENU_PRESS="a@0.5;down@1.0;down@1.5;down@2.0;a@2.5;down@4.0;down@5.0;down@6.0;right@7.0;
    up@8.0;left@8.5" BF_MENU_FRAMES=170`): the music `menu music [class music (1): own 0.50 x music
    0.60 x master 0.50 = gain 0.15]`, every menu sound `menu sound: e8ace091 vol 0.75 [class menu:
    own 0.75 x master 0.50 = gain 0.38]` (the change sound `1dffc5a1` 0.85 gives 0.43); the
    OPTIONS screen's own `right` on Speech Volume then logs `sound classes: master 0.50,
    sound_effects 0.80, music 0.60, speech 0.45` and its `left` on Music `... music 0.55 ...`, and the
    file ends with those values. The pause menu (`BF_TEST_PAUSE="esc@3;down@4;b@5"`) says `sound
    ed2b5e99 vol 0.75 (the pause menu's own) [class menu: own 0.75 x master 0.50 = gain 0.38]`.
  * **No regression** (`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_CAPTURE_FRAMES=90`, main's build
    `bf_play_08cef6d.exe` against this one, `python tools/capture_diff.py frames`): the tutorial
    (`BF_TEST_GOTO=44,91,34.4,94.3`), sdm_e34 (`BF_TEST_GOTO=-44.4,15.5,-44.4,16.3`) and a front-end
    run (`BF_MENU_PRESS="a@0.5;down@1.0;down@1.5;a@2.0;b@3.0" BF_MENU_FRAMES=90`): **0 of 90 frames
    differ in each**.
  * **The review's fixes** (log lines, and the test map's bed). The test map (`--test`, `BF_MUTE=1
    BF_SOUND_LOG=1`) logs `test tools: music of m04_a: music test_casp1_amb01 x1.00 [...],
    ambience amb_shad_04 x0.80 [class ambient (2): ...]`; with `BF_NO_MUSIC=1` the same line has the
    bed alone (30 frames the same as without). The campaign path to a briefing (the recipe of the
    clock bullet above, muted, `BF_SOUND_LOG=1 BF_MOVIES_LOG=1`) logs `briefing sound: Campaign_Intro
    [class movie: own 1.00 x master 0.50 = gain 0.50] (BF_MUTE: not played)` before each reel's
    `briefing: t ... starts`. `setup`'s fallback mix (a level whose sound-triggers play none of its
    bank) is reached with tracks by no level tried (the arenas, the squad deathmatch maps, e01, e05,
    e06, e10, e13, e16, e23, e40 and the first m-levels: their triggers play the bank, and mp2, mp3
    and mp6 have no tracks), so it was run with a temporary switch that forced it (taken out again):
    sdm_e40 logs `music: creepy_estuary_mutant_01 [class music (1): own 1.00 x music 1.00 x master
    1.00 = gain 1.00] (not played: BF_MUTE)` and `ambience: light_bird_bed_1 [class ambient (2): own
    0.80 x sound_effects 1.00 x master 1.00 = gain 0.80] (not played: BF_MUTE)`, and with
    `BF_DEATHMATCH=1` the music line ends `(not played: no music here)`; unmuted, the same lines
    without the ending (the sliders shown are those at the level's start, before a
    `BF_TEST_SETTINGS` change lands).
* **The monitor** (`BF_MAP=sdm_e34 BF_MUTE=1 BF_BACKGROUND=1 BF_CAPTURE_FRAMES=400`, the window's
  rectangle read with `FindWindow` / `GetWindowRect` on this PC, whose main monitor is 0 and left
  monitor 1; the window is 1296 x 759 with its frame): no setting (26, 26); `BF_WINDOW_MONITOR=1`
  (-1920, 360), the left monitor's centre; a `BF_SETTINGS` file with `monitor = 1` the same; with
  `monitor = 0` (640, 360), the main monitor's; that file's `monitor = 1` with `BF_WINDOW_MONITOR=0`
  (640, 360): the hook wins.
* **No regression** (`BF_MUTE=1 BF_BACKGROUND=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=90`, main's build at
  `494f291` against this one, `python tools/capture_diff.py frames`): `BF_MAP=tutorial`, `e34` and
  `sdm_e34`, each with an empty `APPDATA` and with `<fake>`: **0 of 90 frames differ in every
  comparison** (main against this build with no file, main against this build with a player's file,
  and this build with no file against this build with the file: max mean difference 0.0000). With
  `BF_SETTINGS_LOG=1` as well (which does add the settings' system): the tutorial's 90 frames are still the
  same as main's.
* **The Gameplay tab's rows and what reads them (#510)** (`BF_MUTE=1 BF_BACKGROUND=1`, the scratch
  `BF_SETTINGS` files copied fresh for each run, or `BF_SETTINGS=none`; the build was slot 2's):
  * **Build and tests**: `cargo build --bins` has no errors or warnings; `cargo test`: 127 tests pass in the
    library and 723 in the demo, **10 of them new** (713 in the demo on main). Seven came with the rows:
    `menu::options`'s six (the Gameplay tab's six rows each on their own setting, Mouse Sensitivity's steps by
    ratio with x1 in the middle and the ends holding, Look Sensitivity's number the pad's factor, every
    sensitivity word fitting the value's box, the ON / OFF spinners, X on the Gameplay tab and no other)
    and `settings`'s one (`Settings::mouse_turn` is `MOUSE_TURN` to the bit at the default, and the pad's
    factor is independent of the mouse's). Three came after the review:
    `hud::tests::the_hud_is_off_by_the_hook_or_the_setting` (`BF_NO_HUD` or the setting),
    `itembox::tests::the_box_with_the_hud_off_comes_with_the_list` (the item box's level with the HUD
    off) and `pause_menu::tests::the_menu_writes_aiming_only_for_its_own_move` (AIMING written only for
    the pause menu's own change, `Menu::aim_to_apply`; removed with the row by #760). An old test was widened:
    `menu::options::tests::the_slider_steps_by_twentieths_and_stops_at_its_ends` (a step from 0.33 goes to
    0.35 or 0.30, not to 0.38000003), and the mouse slider's new test also holds a file's factor between
    two steps (x1.05, x0.05): it stands between them, shows as itself and steps to the table's next.
  * **The mouse look's factor** (`BF_MAP=sdm_e34 BF_SCRIPT=off BF_PAUSE_LOG=1 BF_TEST_PAUSE="look:100@1.5"
    BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=30`, a file at each of these): the pitch moves by the push x 0.004
    x the factor, and the other way with `aim_invert = true`: x1 `-0.400` / `+0.400`; x0.1 `-0.040` /
    `+0.040`; x0.5 `-0.200`; x2.5 `-1.000` / `+1.000`; x10 with 20 px `-0.800` / `+0.800`. The log's line
    says it: `look 100 px down: pitch -0.200, AIMING STANDARD, mouse x0.5 (0.00200 rad a pixel), pad
    look x0.75` (`look_sensitivity = 0.25`; 0.0, 0.5 and 1.0 give x0.50, x1.00 and x1.50).
  * **A change in play acts at the next move** (`BF_TEST_PAUSE="look:50@1.5;look:50@3.5;look:50@5.5"
    BF_TEST_SETTINGS="mouse_sensitivity=2.5@2.5;aim_invert=true@4.5"`): the three pushes give `-0.200`,
    `-0.700` (x2.5: +0.5) and `-0.200` (inverted: -0.5 the other way).
  * **AIMING is one value** (`BF_MAP=e34 BF_SCRIPT=off`, `mouse_sensitivity = 2.0` in the file,
    `BF_TEST_PAUSE="look:100@2;esc@4;down@5;down@6;right@7;b@8;esc@10;down@11;down@12;right@13;a@14;look:50@17"`
    `BF_PAUSE_LOG=1`): `pitch -0.800, AIMING STANDARD, mouse x2`, the pause menu's B drops the change,
    its A keeps it ("AIMING is now INVERTED"), the file has `aim_invert = true` after, and the next push
    of 50 px moves the view the other way (`pitch -0.400, AIMING INVERTED`: +0.4 from -0.8).
  * **The rows, saved** (`BF_MENU_SCREEN=options BF_MENU_PICK=2 BF_MENU_PRESS=<the keys> BF_SETTINGS=<new
    file> BF_SETTINGS_LOG=1`: down to a row, right to change it): the file made has `first_person = true`,
    `hud = false`, `help_line = true`, and the mouse sensitivity put back by two lefts is the default's
    comment again.
  * **The view, by capture** (`BF_MAP=sdm_e34 BF_TEST_GOTO=-44.4,15.5,-44.4,16.3 BF_CAPTURE_FRAMES=45`,
    `python tools/capture_diff.py frames`): the HUD setting off gives the frames of `BF_NO_HUD=1`
    (0 of 45 differ) and with both the same; against the default 45 differ (mean 2.35); `BF_NO_HUD=1`
    in main's build `bf_play_98553ee.exe` and this build: 0 differ. The First-Person View setting gives
    the frames of `BF_FIRST_PERSON=1` (0 differ; that hook in main's build and this one: 0), and with
    `BF_FIRST_PERSON=0` over a `first_person = true` file the default's (0 differ: the hook decides the
    start). The help line (`--test`, the same level): the default hint "H: help" at the bottom, the
    setting `help_line = true` the controls panel from the first frame, and `BF_TEST_SETTINGS="help_line=true@1.0"`
    from frame 14 on (the panel appearing at the change); with the HUD off neither the hint nor the
    panel; the default in main's build and this one: 0 of 45 differ.
  * **No regression** (`BF_SETTINGS=none`, 90 frames, main's build `bf_play_98553ee.exe` against this one):
    the tutorial (`BF_TEST_GOTO=44,91,34.4,94.3`) and sdm_e34 (`BF_TEST_GOTO=-44.4,15.5,-44.4,16.3`), and
    each with no hook: **0 of 90 frames differ in all four**, after the review's changes as well.
  * **The HUD setting and the menus that pause the game (the review's round)** (`BF_MAP=e34` staged as
    [squad/squad-command-menu.md](squad/squad-command-menu.md) has it, `BF_TEST_GOTO=-83.39,-82.79,-70.8,-79.5,27
    BF_TEST_GO_AT=999 BF_TEST_NO_HOSTILES=1 BF_TRIGGER_FIRE=trigger_letterbox204,12,0.05`, a file with
    `hud = false` against `BF_SETTINGS=none`):
    * **The Squad Command menu** (`BF_TEST_COMMAND="2:hawk:0.4;6:back" BF_SQUAD_MENU_LOG=1`, 105 frames):
      the hold of Hawk's key opens it with the setting off (`t=2.20 squad menu: sel 00001 open true`) and
      it draws, the dim, the ring of orders and the legend, over a view with no radar, bars or weapon box;
      closed again by BACK at 6.13 s. It used to open and pause the game with nothing drawn. With the setting
      on, the same menu over the HUD.
    * **The item list** (`BF_TEST_ITEM_INPUT=2.0:tab:2.5 BF_ITEM_LOG=1`, 90 frames): the list opens at 2.2 s
      ("the list opens (B held 0.267 s), the game paused") and draws with the setting off, the item box
      coming with it (its alpha is the list's opening: nothing before the hold, the box and the list
      together after) and the radar and bars still away.
    * **`BF_NO_HUD=1` is as it was**: the menus stay away, and main's build and this one give the same frames
      (0 of 105 for the squad menu, 0 of 90 for the item list). The setting off against `BF_NO_HUD=1`:
      the same frames until the menu opens (the list: 39 of 90 differ, from frame 33).
    * **Decided once a level** (`BF_MAP=tutorial BF_TEST_GOTO=57.5,68.22,57.5,70
      BF_TRIGGER_FIRE="trigger_score510,TIMER_PULSE,1" BF_CASH_LOG=1`, 60 frames, the cash display's first
      popup at 1 s): `BF_TEST_SETTINGS="hud=false@0.5"` before the popup gives the plain run's 60 frames
      (0 differ: the HUD stays whole and the "+3000" popup is made and shown, which a setting read at
      the popup would have left out), and the plain run against main's build is 0 differ as well. The
      test map's panel and hint follow the same `HudOff` (`--test BF_MAP=sdm_e34
      BF_TEST_GOTO=-44.4,15.5,-44.4,16.3`, 45 frames: the same change at 0.5 s: 0 of 45 frames differ from
      the plain run, and `hud = false` from the start differs in all 45). The special-use ring and the
      scope's pass read it too: that was checked by reading the code; no countdown or scope was staged
      under a mid-level change (**untested**).
    * **AIMING and a change from outside** (#510's review, before #760 took the pause menu's AIMING row
      off; `BF_MAP=e34 BF_SCRIPT=off BF_PAUSE_LOG=1
      BF_TEST_PAUSE="look:100@1.5;esc@3;a@6;look:100@8" BF_TEST_SETTINGS="aim_invert=true@4.5"`): the pause
      menu opened with AIMING STANDARD, the setting went INVERTED at 4.5 s under it, and A at 6 s
      closed it with the setting still INVERTED (the next push of 100 px moved the view +0.4, the other way:
      `pitch 0.000, AIMING INVERTED`; the first version compared the menu's choice with the setting as it
      stood at the close, so by its code it wrote the opening choice back over the change). The menu's own
      change still applied (`esc@3;down@4;down@5;right@6;a@7`: "AIMING is now INVERTED", the next push
      the other way). **Since #760** the menu writes no setting at all: the first recipe gives the same
      `pitch 0.000, AIMING INVERTED` after A on RESUME GAME closes it (checked on #760's build), and the
      second's two downs reach SETTINGS, where Right does nothing and A opens the settings screen; the
      menu's way to aiming is that screen's GAMEPLAY row, the recipe at the start of this section.
  * **A slider off its grid, by the OPTIONS screen** ([menu.md](menu.md): `look_sensitivity = 0.33`,
    `mouse_sensitivity = 1.05` in a scratch file, one right and one left on each): the file has `0.35` /
    `1.2` after the rights and `0.3` / the default (a comment) after the lefts; the first build wrote
    `0.38000003`.
* **The Video tab (#509)** (`BF_MUTE=1 BF_BACKGROUND=1`, `BF_SETTINGS=none` or a fresh scratch file; **no focused window was
  opened**: under `BF_BACKGROUND` the window is never changed, so what the window does is covered by unit tests on a fake
  windowing system and by the log, and what a real monitor does is a hand check, below). The build was slot 1's.
  * **Build and tests** (to the first review's round; the later rounds' tests and the final counts, 127 in the library
    and 793 in the demo, are in the third round's bullet below): `cargo build --bins` has no errors or warnings; `cargo test`: 127 tests pass in the library (the count
    on main's own base: this ticket adds none to the library) and 771
    in the demo, **38 of them new** (30 of them from the first pass, 8 from the review's round, below). `video::tests` (the first
    pass's 23): a monitor's label ("1: DISPLAY2"), the monitors in the order of
    their entities, a window's sizes with room on the monitor (not 2560 x 1440 on a 2560 x 1440 monitor, the saved size
    in its place), the fullscreen sizes once each, the video mode chosen at the monitor's refresh rate or the highest,
    what a choice comes to on the monitors (a bigger window fitted, a missing monitor or mode falling back to a window on
    the first with its note), a window centred on its monitor, a change planned in two groups `SETTLE_FRAMES` apart
    (and one step for borderless and fullscreen), the frame cap's steps (a file's 75 listed in its place), the limiter's
    waits (never ahead, behind by a frame starts again) and, really waiting, ten frames at 50 a second taking 178 to 300 ms,
    the window made from the settings in the part that can't fail, and an app on a fake `Monitor` list and a window
    component, `MinimalPlugins` with manual time: a confirmed change applied in groups, asked about for 15 s, the seconds
    counting down and A keeping it into the settings; B and the countdown's end putting the old window back, the rows and
    the settings as they were; a dry run (`BF_BACKGROUND`, `BF_CAPTURE`) asking and keeping with the window untouched; a
    saved fullscreen switched to at the first frame and a saved window left alone; a saved monitor that is gone starting a
    window on the first one, the file's values left as they were; a change of the settings from outside adopted without a
    box; VSync as the present mode (on `Fifo`, off `AutoNoVsync`); the resource marked only when the screen shows a change
    (nothing in 30 idle frames, 3 to 9 of 30 with the box up, nothing after the answer). `brightness::tests` (1): the
    curve (1 is as drawn, the ends of 0 to 2 a 0.31 and 0.66 for a 0.5 grey, black and white never move, 145% is the
    console's PAL 1.27). `menu::options::tests` (6): the six rows each on their own setting, Brightness's twenty steps
    from 0% to 200% with 100% in the middle, X on the tab, the rows' words (a long monitor name cut to stay between the
    arrows), the descriptions and the box's message, and the box's legends found by their buttons and clicked. Two old
    tests were updated (the tab strip is AUDIO, VIDEO and GAMEPLAY; tab 1 has rows now).
  * **The question, in the front end** (`BF_MENU_PRESS="a@0.5;down@1.5;down@2.0;down@2.5;a@3.0;tab_next@4.0;right@5.0;
    a@5.5;b@9.0;right@10.0;a@10.5;a@13.0;right@14.0;right@14.2;a@15.0" BF_VIDEO_LOG=1 BF_CAPTURE=<dir> BF_MENU_FRAMES=520`: the
    title, the main menu, OPTIONS, the VIDEO tab, Window Mode to BORDERLESS, A): the message box comes up alone over the
    front end's background, "Attention", "Keep these settings?" and "The old ones come back in 15 s." counting 15, 14, 13 ... 1
    (frames of the 15 fps capture, beside the pause menu's own box: the same frame, title and legends A Accept, B Back);
    the log says `applying borderless 2560x1440 on monitor 0 (\\.\DISPLAY2) because the player confirmed ... asking to keep them
    for 15 s`, `not applied to the window: BF_BACKGROUND`, then **B**: `reverted to windowed 1280x720 on monitor 0 ...: the
    player pressed B` and the rows are WINDOWED, 1280 x 720 again; again and **A**: `kept: the player pressed A`, the rows stay
    BORDERLESS, 2560 x 1440 and the description's second line goes back to "A tries ..."; then a change asked for and left
    alone: `reverted to borderless 2560x1440 ...: the countdown ran out`, **15.07 s** after the question (the capture's
    15 steps a second, `t 66.73` to `t 81.80`). A fullscreen asked for and left alone (Window Mode twice, Resolution once
    more, to 3620 x 2036, the monitor's biggest mode): the same, 15.07 s. The box's legends are at (218, 313) and (332, 313),
    110 x 20 each, by the log of the first frame.
  * **Back with a choice staged** (`BF_MENU_PRESS="a@0.5;down@1.5;down@2.0;down@2.5;a@3.0;tab_next@4.0;right@5.0;b@6.5;a@7.5;
    tab_next@8.5" BF_VIDEO_LOG=1 BF_SETTINGS=<a new file>`): Window Mode to BORDERLESS (Resolution 2560 x 1440 with it), Back, OPTIONS
    again and its VIDEO tab: the rows are WINDOWED, 1280 x 720 (the window's), the log says `left the Video tab: the choices that
    were never tried are dropped`, and the file was never made. (Without it the rows kept BORDERLESS for a window that was still a
    window: found in the last pass over the tab.)
  * **The three that apply at once** (`BF_SETTINGS=<a new file> BF_SETTINGS_LOG=1 BF_VIDEO_LOG=1`, the keys down to VSync,
    right; down, right twice; down, right three times; then X): `video.vsync true -> false`; `video.frame_cap 0 -> 30`, `30 -> 60`;
    `video.brightness 1.0 -> 1.1`, `1.2`, `1.3`; the file written with those; X: `vsync false -> true`, `frame_cap 60 -> 0`,
    `brightness 1.3 -> 1.0` and the file all comments again, the staged Window Mode (BORDERLESS) back to WINDOWED with no
    box (it already was what the window showed).
  * **What the start does with a file** (a copy of each as `BF_SETTINGS`, `BF_VIDEO_LOG=1`, `BF_CAPTURE=<dir>` and `BF_MENU_FRAMES=30`, which ends the run: `BF_MENU_FRAMES` counts the capture's frames and does nothing without it; the file was
    the same after each run): `window_mode = "fullscreen"`, `monitor = 5`: `video: warning: monitor 5 isn't connected (1
    found): a window on the first monitor instead`; fullscreen `1234x777`: `1234x777 isn't a video mode of monitor 0: a window on
    the first monitor instead`; a 3840 x 2160 window: `doesn't fit monitor 0 (2560x1440): 1920x1080 instead`; fullscreen 1920 x 1080
    on monitor 0, and borderless: no warning, `not applied to the window: BF_BACKGROUND`. The log's first line lists the
    monitor (`\\.\DISPLAY2 2560x1440 at (0, 0), scale 1, 200 Hz, primary; 270 video modes, fullscreen offers 640x480 ...`).
  * **The frame cap and VSync, measured** (`BF_MAP=sdm_e34 BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_VIDEO_LOG=1`, the
    log's frames a second over 8 s of the run, on a 200 Hz monitor): no cap with VSync on **200 to 201**; `BF_FRAME_CAP=30` **30 or
    31** (a second counted by the frame that crosses it); `BF_FRAME_CAP=60` **59 to 61**; `BF_FRAME_CAP=144` with `BF_TEST_SETTINGS=
    "vsync=false@1"` **142 to 145**; no cap with VSync off 240 to 301.
  * **Brightness** (`BF_MAP=sdm_e34 BF_BRIGHTNESS=0.0 / 0.5 / 1.0 / 1.5 / 2.0 BF_CAPTURE_FRAMES=30`): the 3D view darkens and
    lightens a step each (0.0 nearly black but readable, 2.0 washed toward grey) and the HUD (the bars, the radar, the weapon
    box and the Frag count) is the same in all five; `1.0` is the default's 30 frames to the pixel (0 of 30 differ from
    main's build).
  * **No regression** (`BF_MUTE=1 BF_BACKGROUND=1`, main's build `bf_play_1b715ba.exe` against this one, `python
    tools/capture_diff.py frames`): the tutorial and sdm_e34, 90 frames each, `BF_CAPTURE_FRAMES=90`: **0 of 90 differ in both**;
    sdm_e34 again with `BF_FRAME_CAP=30` and `BF_TEST_SETTINGS="vsync=false@0.5;frame_cap=60@1"` (a capture gets neither): 0 of 90
    differ. The OPTIONS screen (`BF_MENU_PRESS` to AUDIO, 170 frames): the frames before it opens are the same, and the 44 frames
    of the AUDIO tab differ **only in the tab strip**, x 386-618, y 153-179, where VIDEO now stands between AUDIO and
    GAMEPLAY (the crops beside each other: the same panel, rows, bars and description).
  * **The layout at other sizes** (`BF_WINDOW_SIZE=1280x720 / 1920x1080 / 1280x960 / 1024x768`, `BF_CAPTURE`, the capture is that
    size): the OPTIONS screen on the VIDEO tab at all four, nothing cut off, the rows and the description inside the panel
    (the 640 x 480 screen is scaled to the window as before: a 4:3 window shows it whole); a level (sdm_e34) and the map editor
    (`--edit`) at 1920x1080 and 1280x960 with the HUD, the toolbar and the help panel in their places; a briefing (`BF_MOVIES=m00
    BF_MOVIES_AT=40`) at both, its 4:3 box centred with the black bars of a 16:9 window and filling a 4:3 one.
  * **The review's round** (the same hooks; 8 tests more, each put through the bug it is for: with the code of the bug put back the
    tests named failed, and passed again with the fix). A saved window bigger than its monitor ends resized: the window component
    at 1920 x 1080 and centred, not left at 3840 x 2160 (`a_saved_window_bigger_than_its_monitor_is_resized_at_the_start`; with the
    start fitting the size it was made at, as it did, it fails). A window dragged to the second monitor with nothing staged is
    still what the rows show and A has nothing to try; a window pulled to another size is what the Resolution row says, a choice
    staged and not tried stays; B and the countdown bring the window back to its monitor, place and pulled size (three tests; with
    the tracking left out three fail, with B centring the window one fails); a borderless or fullscreen window confirmed on the second
    monitor was saved on it (`monitor = 1`), a window stayed "auto" and one the player gave a monitor kept it (two failed with the old
    `keep`; **the second round's AUTO replaced the first of these**, below); a
    dry run doesn't follow the window; the monitor list is made again only when a `Monitor` is added, changed or removed (a mark put in
    the list stays through idle frames). `settings::tests` (1): a frame cap from 1 to 29 is refused (the default or the earlier line's
    value stays) and a window below 640 x 480 is raised a side at a time, in the file, the hooks and `BF_TEST_SETTINGS`, each with its
    warning. By hand in the demo (`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, `BF_MAP=tutorial`): `BF_FRAME_CAP=2 BF_WINDOW_SIZE=100x50`
    prints `settings: BF_WINDOW_SIZE=100x50: 100x50 is below 640x480, the game's own size (FUN_0006a750), kept at 640x480` and `settings:
    BF_FRAME_CAP=2: 2 frames a second is below 30, the lowest cap the Video tab offers ...; ignored`, and the capture is 640 x 480.
    The start's fallbacks (five files) say what they said, the file unchanged after each; the keep-box sequence of the front end
    gives the same log, the countdown **15.07 s**, and the file after A had `window_mode = "borderless"` and **`monitor = 0`** (the
    monitor it was confirmed on; "auto" before that round; the second round's file is below). Back with a staged choice drops it (above). The tutorial and sdm_e34
    captures against main's build (`python tools/capture_diff.py frames`): **0 of 90 differ** in both, again.
  * **The second review's round** (the product owner's answers of 2026-12-07 and the reviewer's notes; the same hooks; `cargo build
    --bins` has no errors or warnings; `cargo test`: **127 tests in the library** (this bullet first said 128: wrong, the library has 127 `#[test]`s in its
    sources and says 127 once rebuilt, the third round's bullet; the 128 came from a library test program built from other sources in a build
    folder shared between trees) **and 787 in the demo**, 16 more than after the first review's
    round: 14 in `video::tests` and one each in `menu::options::tests` and `settings::tests`, and two of the old ones rewritten for AUTO).
    * **A window the player moves or pulls is remembered** (`video::tests`, on a fake windowing system: two monitors, 2560 x 1440 at
      100% and 1920 x 1080 at 150%): a window dragged to the second monitor writes nothing while it moves (40 moves 50 ms apart), nothing
      0.9 s after the last, and 1.1 s after it its place (`window_position = "2795,100"`), with `monitor` still auto, the size and the mode as
      they were, no box and the rows the window's (and nothing more in the next 1.5 s); the same for a move that stays on one monitor and
      for a pulled edge (1500 x 850 saved after 1.1 s, a pixel's difference not); a pinned monitor follows the window (`monitor = 1`);
      the demo ending saves a move made 0.1 s before at once, and nothing when there is nothing to save, and `settings::save`'s place in
      the schedule sees it (a stand-in in `SaveSet` ahead of the plugin's systems); nothing is remembered in a dry run, a test run, with
      the box up or for a window the start had to put on the first monitor (the file's fullscreen stays), a kept change that put the window
      elsewhere is remembered once the box is gone and B's undo leaves the file as it was; a window is made at its place
      (`WindowPosition::At`) and left there, with the monitor that place is on, and a borderless one on its pinned monitor; a place off
      every monitor (9000, 9000 and -5000, 100) or off the pinned one centres the window on its monitor, warns and leaves the file as it
      was; a dry run reads no place.
    * **AUTO in the Monitor row** (the product owner's decision of 2026-12-07; `video::tests`, `menu::options::tests`): the row goes
      round AUTO, 1, 2 ... and back to AUTO; A on a choice the window shows already (AUTO for the monitor it is on, a monitor by number
      the window is on, AUTO again after a monitor) keeps it at once, no box, the select sound, and `settings.monitor` follows; a monitor
      that moves the window asks and keeps on A as before; with nothing staged A gives the error sound; the row's word is AUTO and its
      description "AUTO: the monitor the window is on (DISPLAY2, 1920 x 1080)." with "Press A to keep the choice made here: the window
      stays as it is." under it; a window kept on AUTO leaves `monitor` auto and, for borderless and fullscreen, a `window_position` on
      the monitor it is on (the window's last place as a window if it is on it, else the monitor's top left), and the start opens such a
      window on that monitor.
    * **The reviewer's notes**: a window moved to the other monitor with bevy's rounded size (1279 x 719) keeps the state's 1280 x 720
      (N1), 1277 x 719 is a resize; every window is made with 640 x 480 as its least size and no greatest (N2); a pull of 100 frames, a
      new size each, marks `Video` 6 to 11 times (a few a second) and once more when it stops, not 100 times (N4); a raised window size
      from `BF_TEST_SETTINGS` says so, as the file's and the hooks' do (N5); a window with no place (minimised) stays on the monitor it
      was last on, not the primary one (N8).
    * **Each test put through its bug** (one change to the code at a time, the tests run, the source put back and compared with `cmp`):
      23 changes, 19 in `play_video.rs`, two in `play_settings.rs` and two in `play_settings_menu.rs`, each **failed the tests made for
      it**: no debounce, no flush as the demo ends, the flush not ordered before the file's last write, the rounded size recorded, no
      throttle, the primary monitor as the fallback, no AUTO in the row, no keeping at once, a choice only the settings differ in not counted, no home place, no monitor from the place at
      the start, no centring of a place off the monitors, a window not made at its place, a window the start put on the first monitor
      remembered, a pin that doesn't follow, no least size, no baseline (a window the start centred overwriting the file's place), a plain
      move not marked, a keep without the home place, the hook's note dropped, a place read as y,x, no AUTO word, the menu not writing
      what was kept. (One of them, a plain move not marked unsaved, was at first caught only by a test for something else: the tests
      dragged to the second monitor, where another path marks it; `a_move_within_a_monitor_is_remembered_too` was added for it.)
    * **By hand in the demo** (`BF_MUTE=1 BF_BACKGROUND=1`, a fresh copy of the file as `BF_SETTINGS` each time, the file unchanged after
      the runs that only start):
      * **The start's fallbacks**: the five files of the first pass say what they said (monitor 5 not connected, a 1234 x 777 that is no
        video mode, a 3840 x 2160 window on a 2560 x 1440 monitor, a fullscreen 1920 x 1080 and a borderless window with no warning);
        a `window_position = "9000,9000"` and a `"300,200"` in a background run change nothing and warn of nothing (a dry run reads no
        place); `window_position = "left"` gives `line 4: `window_position = "left"`: not "auto" or a place like "2700,100"; the default
        stays`; the file the keep below made (borderless, a place) starts as `borderless 1280x720 on wherever it is`.
      * **The Monitor row, in the front end** (`BF_MENU_PRESS="a@0.5;down@1.5;down@2.0;down@2.5;a@3.0;tab_next@4.0;down@5.0;down@5.5;a@6.0;
        right@7.0;a@8.0;left@9.0;a@10.0;right@11.0" BF_CAPTURE BF_MENU_FRAMES=200 BF_VIDEO_LOG=1 BF_SETTINGS_LOG=1`; the frames viewed): the
        row shows **AUTO** with "AUTO: the monitor the window is on (DISPLAY2, 2560 x 1440)." (the one monitor of this machine) and the
        old "A tries ..." line; A with nothing staged does nothing; Right gives `1: DISPLAY2`, "The monitor the game is shown on:
        DISPLAY2, 2560 x 1440." and "Press A to keep the choice made here: the window stays as it is."; A: `video: kept without asking: the
        window shows windowed 1280x720 on monitor 0 (\\.\DISPLAY2) already`, `settings: video.monitor "auto" -> 0`, the file written, the
        second line back to "A tries ..."; Left: AUTO and the keep line; A: `kept without asking ... on wherever it is already`,
        `video.monitor 0 -> "auto"` and the file all comments again; Right once more stages the monitor.
      * **A borderless window kept on AUTO** (`BF_MENU_PRESS="a@0.5;down@1.5;down@2.0;down@2.5;a@3.0;tab_next@4.0;right@5.0;a@5.5;a@8.0"`):
        the box, A at 2.54 s, and the file has `window_mode = "borderless"` and `window_position = "0,0"` (the monitor's top left: a background
        run never has a place of the window's own) with `monitor` a comment, auto. The first pass saved `monitor = 0` here.
      * **The keep box again** (the first pass's sequence, 520 frames): B at 3.53 s reverts, A keeps (the same file), the countdown ran out
        **15.07 s** after the question (`t 51.20` to `t 66.27`) and the rows went back to BORDERLESS.
      * **No regression** (main's build `bf_play_1b715ba.exe` against this one, `BF_SETTINGS=none`, 90 frames, `python tools/capture_diff.py
        frames`): the tutorial (`BF_TEST_GOTO=44,91,34.4,94.3`) and sdm_e34 (`BF_TEST_GOTO=-44.4,15.5,-44.4,16.3`): **0 of 90 differ in both**.
  * **The third review's round** (the re-review of the second round's commit; the same hooks, slot 2's build; `cargo build --bins` has no
    errors or warnings; `cargo test`: **127 tests in the library and 793 in the demo**: 6 more in `video::tests` than after the second round,
    and the settings test of the window's place made longer). Five findings, each with a test that fails without its fix:
    * **A switch to WINDOWED kept in a session that started borderless or fullscreen is remembered** (R1,
      `a_switch_to_windowed_kept_in_a_session_that_started_borderless_is_remembered`, for both modes): such a session never had a window
      of its own to take a first place of, so the first place `watch` saw after the keep, where the demo had centred the window, was taken
      for the window's start and never saved, and the file kept the home place a borderless window leaves, `window_position = "0,0"`: the next
      start opened the window in the top left corner. `Video::keep` now makes the window the demo's from then on (`baselined`). The test: a
      file with borderless (then fullscreen) and the place "0,0", a windowed 1280 x 720 staged, asked, the window centred (640, 360), A, a
      second and a bit after the file has windowed, 1280 x 720, `monitor` auto and the place (640, 360).
    * **A pin on a monitor that isn't connected stays** (R2, `a_pin_on_a_monitor_that_is_not_connected_survives_the_player_moving_the_window`):
      the first move of a window the start had put on the first monitor replaced the pin `monitor = 5` with the monitor the window happened to
      be on, so the monitor's return changed nothing. `remembered` follows the window only with a pin on a monitor that is there; the place
      and the size are written either way (the test: moved to (300, 200) at 1500 x 850, the file has `monitor = 5`, the place and the size, and
      the same when the demo ends with a move 0.1 s old).
    * **The start and the watch agree on where the window is** (R3, `a_remembered_place_whose_centre_is_on_the_pinned_monitor_is_kept`,
      `the_first_frame_the_window_is_watched_saves_nothing`): the start took a remembered place off its title bar's point, while `watch`
      and the pin that follows the window go by the window's centre, so a window dragged until its centre was on the second monitor, with the
      second monitor picked on the row, was centred on the second monitor at the next start. The place is now accepted on the pinned monitor
      by its title bar or by its centre (a 1024 x 600 window at (2300, 100), title bar on the first monitor and centre on the second, with the
      pin on the second: kept at (2300, 100), the file unchanged after the run). And what `watch` finds at the first frame (the state follows
      the centre: monitor 1 for a pin on monitor 0) is the window's start: `track` no longer marks it unsaved before `baselined` (the test: nothing
      written in 60 frames and as the demo ends; a move by hand afterwards is remembered: the place (300, 200), the pin still on monitor 0).
    * **A place at the end of the numbers can't overflow** (R4, `a_place_at_the_end_of_the_numbers_is_off_every_monitor_and_does_not_overflow`,
      `settings::tests`): `window_position = "2147483647,0"` overflowed the title bar's point and the centre in `watch` (a panic in a build with
      overflow checks). Both sums saturate now (a place that far is on no monitor: the window is centred on its monitor, the file keeps it) and
      the key is refused beyond a million pixels from the origin (`settings::MAX_PLACE`: no desktop is that big; the demo's choice) with the
      warning and the default staying, as a frame cap below 30 is: 1000000 and -1000000 are kept, 1000001, 2147483647 and -2147483648 refused.
    * **Nothing is remembered while a change is being tried** (R5, `a_change_being_tried_is_not_saved_as_the_players_window`): `remembered`
      asks again, as `idle` does, that no box is up and no step is queued: a request that comes in after `watch` and before `remember` in the
      same frame left `watching` true for a window that was the tried one, and a change of one group is taken up by `drive` in that frame, so
      the box can be up with nothing queued (the test calls it in both states, and with B's undo queued after the box is gone, the move made
      before all this saved once the steps are done).
    * **Each test put through its bug** (one change to the code at a time, as in the second round; the sources put back and compared with
      `cmp`): 10 changes, eight in `play_video.rs` and two in `play_settings.rs`, each **failed the test made for it and only that one**: `keep`
      not making the window the demo's, a pin on a monitor that isn't there replaced, the start by the title bar only, `track` saving at the
      baseline, the title bar's point and the watch's centre wrapping (each by its own change, the same test), the bound missing and off by
      one, the box not asked in `remembered` and the queue not asked. (The first run did not catch the box: its test had the steps queued as
      well, which said no on its own; the test now empties the queue to leave the box alone, and it is caught.)
    * **A build folder shared between trees can hand cargo another tree's library.** The test run said 135 tests in the library, 134 and
      one ignored, for 127 `#[test]`s in this tree's: the library's test program in the slot had been built from newer sources (`bf/character.rs`
      with eight more tests, a build made before this tree's first one in the slot) and cargo took it as fresh, the files here being older than
      it (my reading: both trees have the same layout, which cargo's fingerprints go by). A `touch` of `src/lib.rs` made it build the library
      from this tree: **127** (the 128 the second round wrote can only have been another tree's program too), and the demo's tests, the
      mutation checks and the captures below are from that build.
    * **By hand in the demo** (`BF_MUTE=1 BF_BACKGROUND=1`, a fresh copy of the file as `BF_SETTINGS` each time):
      * **The start's fallbacks**: the ten files of the second round say what they said (monitor 5 not connected, 1234 x 777 no video mode, a
        3840 x 2160 window on a 2560 x 1440 monitor, fullscreen and borderless with no warning, a place that is a dry run's to ignore, `"left"` refused
        with its line) and the file was the same after each. The machine has two monitors now (DISPLAY2 2560 x 1440 at (0, 0) primary and DISPLAY1 at
        (-2560, 0)), so the log says "2 found". Three more: `window_position = "2147483647,0"` and `"1000001,-1000001"` say `1000000 pixels from the
        desktop's origin: no desktop is that big (the demo's choice); the default stays` and the demo starts as `windowed 1280x720 on wherever it
        is`; `"1000000,-1000000"` says nothing.
      * **The front end** (the second round's sequences, the frames not looked at again: the code of the menu did not change): a borderless
        window kept on AUTO (`a@5.5;a@8.0` after the Window Mode row): the box at 38.07 s, A at 40.60 s, the file has `window_mode = "borderless"` and
        `window_position = "0,0"` with `monitor` auto; the keep box's 520-frame sequence: B at **3.53 s** after the question reverts, A keeps, and the
        countdown ran out **15.07 s** after its question (`t 47.20` to `t 62.27`).
      * **No regression** (main's build `bf_play_1b715ba.exe` against this one, `BF_SETTINGS=none`, 90 frames, `python tools/capture_diff.py
        frames`): the tutorial (`BF_TEST_GOTO=44,91,34.4,94.3`) and sdm_e34 (`BF_TEST_GOTO=-44.4,15.5,-44.4,16.3`): **0 of 90 differ in both**.
  * **Not checked: what a real monitor does.** No window was opened in front of anyone, so the real change of the window's mode,
    size and monitor (windowed, borderless, fullscreen, a second monitor and its DPI), a saved fullscreen at the start, the
    15 s revert on a real window and **everything the player's hand does to a window** are **for the product owner's hands**. What the
    unit tests can't say is winit's own timing (when `Moved` and `Resized` come, which size and place a maximised or minimised window
    reports, what the system does to a window made at a place that is half off its monitor), the file written as the demo is closed, and
    how a window made on a monitor of another DPI keeps its size. The list (#509's report): drag the window, wait a second and start
    again (it opens where it was; `window_position` in the file), quit within a second of a drag, pull an edge and start again (the
    size), drag it to the other monitor with Monitor on AUTO (the file's `monitor` stays auto) and with a monitor picked on the row
    (the pin follows), pick AUTO again after a monitor (kept with no box), keep a borderless and a fullscreen window on the second
    monitor and start again (it opens on it, a flash on the main monitor first), a saved place with its monitor unplugged (centred on
    the first, the warning, the place back with the monitor), minimise and restore with the Video tab open, pull an edge with the OPTIONS
    screen open (it must not flicker) and below 640 x 480 (it stops), the Frame Cap row's lowest 30; and the third round's (the re-review of the round before): a
    switch to WINDOWED kept in a session that started borderless or fullscreen, then quit and start again (it opens centred on its
    monitor, where it was kept, not in the top left corner), the pinned monitor unplugged and the window moved by hand (the
    file's `monitor` stays on the pin, `window_position` and `resolution` follow the window) and the monitor plugged in again (the
    window opens on it), a window dragged until its centre is on the second monitor and its title bar is still on the first, with
    the second monitor picked on the row (it opens where it was left, not centred); and the first pass's: 1280 x 720,
    1920 x 1080 and a 4:3 window, A, B and the countdown, quit and start again in each mode, the window dragged to the other monitor and
    its edge pulled before opening the tab (the rows say what the window is, A does nothing, and B after a try of borderless brings it
    back there). The brightness of the heat camera's figures in the Vengar view isn't changed (a second camera
    draws over the first's picture), and the fit of the brightness curve's base (1.7), of `SETTLE_FRAMES` (3), of the debounce
    `REMEMBER_AFTER` (1 s: the settings file's own write rate) and of `MARK_EVERY` (a quarter of a second) are guesses.
* **From the pause menu (#514)** (`BF_MUTE=1 BF_BACKGROUND=1 BF_PAUSE_LOG=1 BF_SETTINGS_LOG=1`, captures, so no
  settings file; the recipes and frames are in [play/pause-menu.md](play/pause-menu.md) "How it was checked"): on
  sdm_e34 a held Left on Master steps it 1.0 to 0.8 under the pause and each step is in the six paused probe
  voices' sinks in its own frame (`BF_SOUND_PROBE=1`), which resume at it when the menu closes; on e34 Brightness
  100% to 60% darkens the frozen view step by step (its mean luma outside the panel 59.7 to 43.3); the Video tab's
  box counts down over the frozen game and reverts on B and when it runs out; AIMING INVERTED and Mouse
  Sensitivity x1.2 set on the screen give the next look after the close `pitch 0.080, AIMING INVERTED, mouse x1.2`
  (0.48 the other way from the push before); First-Person View and Help Line are set at once, the view switching
  as play resumes (Help Line's panel is the test map's, a later `--test` session's). The front end's OPTIONS against main's exe: 230 of 230 frames the same, the same settings log.
  **The HUD under the screen** (the product owner's decision of 2026-12-13), against the build before it (71f63002) with
  the same hooks: on sdm_e34 and on e34 (its title card up) only the screen's 30 frames differ, the HUD and the card gone
  under the panel; the pause menu's frames before the screen and after its Back, and every frame after the close, are
  the same pictures. **No system of the screen's in the game's schedules** (#514's review): every schedule main has
  keeps main's order (`BF_SCHEDULE_DUMP=1`), each recipe above captures as it did before the move, and e34's fight with
  no menu opened is main's to the frame.

## Pad connections across maps (#863)

A pad plugged in during a map keeps its entity when the map ends. Its GamepadSettings remains
after unplugging, so gilrs can send the reconnect to the same entity on a later map. The map-end
unit test checks both connected and disconnected pad entities.
