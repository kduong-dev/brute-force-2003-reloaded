# Settings (#506, the first ticket of the settings epic #8)

`src/bin/play_settings.rs`. One resource, `Settings`, holds every value the player can change; a file
keeps them from one run to the next; the `BF_*` hooks that existed before it still win. This ticket is
the store, the file, the hooks and the change notification. **No screen changes a setting yet**: the
OPTIONS screen (#507), live audio (#508), video (#509), gameplay (#510), controls (#511), the
languages (#512, #513) and the pause menu's SETTINGS row (#514) are the epic's next tickets, and each
reads and writes its keys through what is here. The research behind the epic is in the git-ignored
`todo/settings-epic/` (`leads.md`, `notes.md`); the product owner's decisions (2026-12-06) are in #8
and #506.

## Where a value comes from

The first of these that has one:

1. **a `BF_*` hook** of that setting (below: `BF_MUSIC_VOLUME`, `BF_WINDOW_MONITOR`, `BF_AIM_INVERT`);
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

A hook's value is **never written to the file** unless the run itself changes that key: the file keeps
what the file said (`SettingsFile::saved`), so running once with `BF_MUSIC_VOLUME=0.1` doesn't change
the next run. A key a hook holds and the screen then changes is written with the screen's value.

## The file

* **Where**: `%APPDATA%\BruteForceReloaded\settings.toml` on Windows (`Roaming`), `$XDG_CONFIG_HOME` or
  `~/.config` under the same folder name elsewhere. In the user's folder, not beside `bf_play.exe`, so
  that a clean build doesn't lose it (the product owner's decision 12). A base that isn't an absolute
  path gives no file at all: it never lands in whatever folder the demo started in.
* **Read** once, before the window is made (`settings::load` at the top of `main`). **No file** gives
  the defaults and writes nothing until a value changes (the folder and the file are made then).
* **Format**: the part of TOML the settings need, read by the module (not by a TOML crate, whose parser
  stops at its first bad line). One `key = value` a line; `[section]` lines are the settings screen's
  tabs and only for the reader; `#` starts a comment (outside quotes); numbers (written with a decimal
  point, `1.0`), `true` / `false` (`on`, `off`, `yes`, `no`, `1`, `0` are read too), quoted words
  (`"fullscreen"`, `"1280x720"`, `"auto"`). A BOM, CRLF line ends, spaces, quotes round a number and `-`
  for `_` are all fine. **A key is found by its name wherever it stands**, so a later build can move one
  to another tab without losing the player's value.

  ```toml
  # Brute Force Reloaded settings. The demo writes this file when a setting changes, and reads it
  # when it starts; edit it while the demo is closed. ...

  [audio]
  master = 1.0
  sound_effects = 1.0
  music = 1.0
  speech = 1.0

  [video]
  window_mode = "windowed"
  resolution = "1280x720"
  monitor = "auto"
  ...
  ```
* **A bad line costs its key only and never stops the demo.** Each line that can't be used gives one
  warning on the console naming the file, the line number and the line (`settings: <file>, line 3:
  `music = loud`: not a number; the default stays`), and its key keeps its default, or the value an
  earlier line gave it. That covers a value that isn't one, a line that isn't `key = value`, a
  `[section` with no `]`, and a key this build doesn't have (dropped when the demo next saves). A
  number outside its range is kept inside it, with a warning (`mouse_sensitivity = 50` is read as 10).
  Empty files, binary text and a 100,000-character line are tested as well.
* **Written** on a change, in the frame it is made (`Res<Settings>::is_changed`, then the values that
  differ from the last frame's are found): at once if the last write was a second or more ago,
  otherwise when that second is up, so **at most once a second and the last change is never lost**
  (`WRITE_EVERY`); and once more as the demo ends (`AppExit`, in `Last`). The text goes to a temporary
  file in the same folder (`settings.toml.<pid>.tmp`), is flushed to the disk (`sync_all`) and
  renamed over the old one, so a crash in the middle leaves the old file whole; the temporary file
  doesn't stay if anything fails. A write that fails (a read-only folder, a full disk) is said once on
  the console and tried again a second later; the demo goes on.
* The whole file is written from the settings, so a line a player added (a comment, a section
  order) doesn't survive a save: the header says so.

## Test runs never touch the player's file (#240)

A capture has to repeat, and an agent's run must not read or change what the product owner plays with.
So **a test run has no settings file**: it runs on the defaults (which are the same on every machine:
English, the system's language isn't asked) and writes nothing. A run is a test run when any of these is
set:

| Variable | Why |
|---|---|
| `BF_CAPTURE` (any value, even empty) | frames saved |
| `BF_BACKGROUND` (anything but `0`) | the run beside someone at the PC ([play/running-in-the-background.md](play/running-in-the-background.md)) |
| `BF_AUTOPILOT`, `BF_SCREENSHOT` | the autopilot steers the player; a screenshot is a capture |
| `BF_TEST_*`, `BF_MENU_*`, `BF_END_*` | the hooks that press buttons, steer the player or drive a menu (`BF_TEST_GOTO`, `BF_TEST_PAUSE`, `BF_MENU_PRESS`, `BF_END_PRESS`, ...) |

`BF_MAP`, `BF_MUTE`, `BF_NO_HUD`, `BF_MUSIC_VOLUME` and `BF_WINDOW_MONITOR` are not test hooks: a run with
only those is the player's (and keeps its file), as a player running with a map set is. **`BF_SETTINGS=<file>`
names a file to read and write instead, in any run, test runs included** (a test that needs a setting
puts its file there); **`BF_SETTINGS=none`** gives the defaults and writes nothing in any run. The log's
first line says which it is (`no file (a test run: BF_CAPTURE is set, so the player's file is left alone):
the defaults, and nothing is written`).

A test run with no file and no log adds no system to the app at all (`install`), so its schedules are the
ones it had before settings existed: the capture of a build with this module is the capture of the build
without (checked, below).

## The settings

22 keys in five sections (the settings screen's tabs: audio, video, gameplay, controls and language), in `Settings`
and the `settings!` list (`KEYS`: the order the file lists them). The range is a guard against a typo in a file; the screens' sliders stay inside it by
themselves. "Read now" is what the demo does with it today; the others are read by the ticket named.

| Key | Type, range | Default | Where the default comes from | Read by |
|---|---|---|---|---|
| **audio** | | | | |
| `master` | 0 to 1 | 1.0 | the demo's own: the game has no master volume (its sound classes' volumes are set straight, FUN_0007b710) | #508 |
| `sound_effects` | 0 to 1 | 1.0 | the game's Sound FX Volume, `soundfx-volume` of the console's global data (default-global-bfdata.xmb h_f1bc02da, FUN_001a48e0); in the game it also sets speech and the ambience, here speech has its own | #508 |
| `music` | 0 to 1 | 1.0 | the game's Music Volume, `music-volume` (0x05376a1b, FUN_001a48e0); the demo plays a music track at the sound's own volume times this | **now**: the level's music and the front end's music, when they start; hook `BF_MUSIC_VOLUME`; live changes #508 |
| `speech` | 0 to 1 | 1.0 | the demo's own (taken out of Sound FX, decision 3) | #508 |
| **video** | | | | |
| `window_mode` | `"windowed"`, `"borderless"`, `"fullscreen"` | `"windowed"` | the demo's own; the game drew on a TV | #509 |
| `resolution` | `"1280x720"` | `"1280x720"` | the demo's own: bevy's default window, which the demo opens at today | #509 |
| `monitor` | a number or `"auto"` | `"auto"` | the demo's own: where the system puts the window | **now**: the window's creation (`play_background.rs` `window`); hook `BF_WINDOW_MONITOR` |
| `vsync` | true / false | true | bevy's default (`PresentMode::AutoVsync`) | #509 |
| `frame_cap` | whole number | 0 (none) | the demo's own: today's is none | #509 |
| `brightness` | 0 to 2 | 1.0 | the demo's own: the game's gamma ramp is the identity (FUN_00068340 calls FUN_00067d90 with 1.0), no option changes it | #509 (settles the range) |
| **gameplay** | | | | |
| `aim_invert` | true / false | false | the game's `aim-invert-enabled` of the profile (profile-default.xmb h_e33245af, FUN_001a3030; true in profile-inverted.xmb) | **now**: the mouse's look (`play.rs` `read_input`) and the turret gun's; written by the pause menu's AIMING; hook `BF_AIM_INVERT` |
| `look_sensitivity` | 0 to 1 | 0.5 | the game's Look Sensitivity, the profile's `aim-sensitivity` (h_097a1c2e); the pad's look factor is this plus 0.5 (FUN_001e7a40) | #510, the pad's play #154 |
| `mouse_sensitivity` | 0.05 to 10 | 1.0 | the demo's own (decision 4): a factor on the mouse look's 0.004 radians a pixel | #510 |
| `first_person` | true / false | false | the demo's own (#268: P toggles the view, which starts off) | #510 |
| `hud` | true / false | true | the demo's own: it is drawn, unless `BF_NO_HUD` | #510 |
| `help_line` | true / false | false | the demo's own: H toggles it, hidden at the start | #510 |
| `subtitles` | true / false | false | the demo's own: off (#382's acceptance; the movies' subtitles are always on, the game's) | #510 |
| **controls** | | | | |
| `trigger_setup` | `"default"`, `"lefty"` | `"default"` | PROFILE OPTIONS' Trigger Setup (h_e760c6e6): the profile's `trigger-invert-enabled` (h_0f3499e2) false | #511, the pad's play #154 |
| `thumbstick_setup` | `"default"`, `"lefty"`, `"legacy"`, `"legacy-left"` | `"default"` | PROFILE OPTIONS' Thumbstick Setup (h_e8e32532): the profile's `stick-invert-enabled` (h_160d7ccc) and `legacy-stick-enabled` (h_e4cd4901) both false | #511, the pad's play #154 |
| `vibration` | true / false | true | PROFILE OPTIONS' Controller Vibration (h_17cb3b5a): the profile's `vibration-enabled` (h_f189231f) true | #511 shows it; the rumble itself is #149's |
| **language** | | | | |
| `text_language` | `"en"`, `"de"`, `"es"`, `"fr"`, `"it"` | the Windows language if the game has it, else `"en"` (always `"en"` in a test run) | the game took the console's dashboard language once at start-up (XGetLanguage, FUN_001ea2e0), and ships exactly these five (the folders and suffixes, FUN_001eb060 and 0x1eb090); decision 6 | #512 |
| `voice_language` | the same | as `text_language` | a setting of its own, decision 6 | #513 |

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
  reads back and counts the keys (22: change it with the list). A new *kind* of value is a `Value`
  (`show` and `parse`).
* **A hook for a setting** is `, hook "BF_NAME"` on its entry: the variable's value is read as the file's
  text would be (`BF_AIM_INVERT=1` or `true`), and an unusable one is a warning that leaves the file's
  value.

## What reads the settings now

* **The music volume** (`music`, hook `BF_MUSIC_VOLUME`; it was a constant 0.5 with that hook in
  `play.rs`): the level's music (`play.rs` `spawn_music`, which the test map's music picker also
  uses), the sound-triggers' music voices (`play_sound_triggers.rs` `voices`: `scale`, then the
  trigger's own volume) and the front end's music (`play_menu.rs` `open_menu`: its sound entry's
  own volume 0.5, `MUSIC_OWN_VOLUME`, h_fa71a2f8's `volume`, times the setting). **At the default 1.0
  a level's music plays at twice the volume it did** (the old 0.5 was the demo's, from its first
  version; the game's Music Volume is 1 and the sound's own volume applies on top, decision 3), and
  the menu's music is as loud as before (0.5 x 1.0). Read when a track starts: the live change is #508's.
* **AIMING** (`aim_invert`): the pause menu's spinner (`play_pause_menu.rs`) starts from it and, when the
  menu closes on A, writes it (`apply_aim`); the mouse look and the turret gun read it. **It survives
  a restart** (it was kept for the run only: `AimInvert` was a resource of its own, and is now a
  plain value type the menu keeps its choice in).
* **The window's monitor** (`monitor`): `main` makes the primary window from it (`background::window`),
  where `BF_WINDOW_MONITOR` was read before. A `monitor` in the file opens the window on that monitor
  (a player's run: `BF_BACKGROUND` reads no file).

## Test hooks

| Hook | Does |
|---|---|
| `BF_SETTINGS=<file>` | read and write that file instead of the player's, in any run (a test run too); `none`: no file, nothing written |
| `BF_SETTINGS_LOG=1` | print each key's value and its source (`default`, `file line n`, `hook BF_...`) as the demo starts, then each change and each write with the run's time (the clock below) |
| `BF_TEST_SETTINGS=<key>=<value>@<s>[;...]` | set those values that many seconds into the run, through `ResMut<Settings>` as a screen would: `music=0.3@2;aim_invert=true@5`. The way to try a key's change, the notification and the saving before a screen exists. A test hook: a run with it is a test run (no player's file). The seconds are **the run's clock since the LOADING cover went** (`RunClock`: real time, the capture's steps under `BF_CAPTURE`, nothing while the cover is up or a capture warms up): the clock of `BF_TEST_PAUSE` and `BF_PAUSE_LOG` (`pause_menu::real_dt`), so a change lands in the same captured frame every run and the logs' times line up (the AIMING flip that `BF_TEST_PAUSE="...;a@8"` makes is `t 8.07` in both). A change is made in the first frame whose clock has reached its time |
| `BF_MUSIC_VOLUME=<0-1>` | the `music` setting (as before) |
| `BF_WINDOW_MONITOR=<n>` | the `monitor` setting (as before) |
| `BF_AIM_INVERT=<0/1>` | the `aim_invert` setting (new): the pause menu's AIMING starts as that says |

## How it was checked

The commands set `BF_DATA_DIR`, and `APPDATA` to a folder of the test's own (never the real one).
`<fake>` is that folder with a player's file in it: `[audio] music = 0.3` and `master = loud`,
`[gameplay] aim_invert = true` and `frobnicate = 7`, `[video] monitor = 1`.

* **Build and tests**: `cargo build --bins` has no errors or warnings. `cargo test`: 127 tests pass in the
  library and 648 in the demo (15 of them new, `settings::tests`: every default writes and reads back
  and no name is twice; the defaults are the ones this page lists; a file written from changed values
  reads back as them; a bad line costs its key only, with one warning naming the line, and the lines
  round it count; nothing in a file crashes, empty to binary to 100,000 characters; a hook beats the
  file and the file the default, and the source says which; the file is the player's only in a player's
  run, in each way there is to be a test run, and `BF_SETTINGS` and `none` in any; the language default
  is the system's but not in a test run; a hook's value is not saved; writes are once a second, whole,
  and the last wins; a write that fails leaves the old file whole and no temporary file; the test hook
  parses; a change is seen by a reader's `is_changed` and saved while the demo runs, through a real
  `App`; the demo's end writes what waits; a run with no file adds no system).
* **A player's run reads the file and says what is wrong with it** (`APPDATA=<fake> BF_MAP=sdm_e34
  BF_DUMP_HITPOINTS=1 BF_SETTINGS_LOG=1`, which stops after the load: no window, so no test hook is
  set):
  ```
  settings: <fake>\BruteForceReloaded\settings.toml, line 4: `master = loud`: not a number; the default stays
  settings: <fake>\BruteForceReloaded\settings.toml, line 8: `frobnicate = 7`: no setting named `frobnicate`; ignored
  settings: the player's file <fake>\BruteForceReloaded\settings.toml (found)
  settings: audio.master = 1.0 (default)
  settings: audio.music = 0.3 (file line 3)
  settings: video.monitor = 1 (file line 11)
  settings: gameplay.aim_invert = true (file line 7)
  ```
  The same run with `BF_MUSIC_VOLUME=0.1 BF_AIM_INVERT=0` says `audio.music = 0.1 (hook BF_MUSIC_VOLUME)` and
  `gameplay.aim_invert = false (hook BF_AIM_INVERT)`, the monitor still from the file. With
  `BF_BACKGROUND=1` it says `no file (a test run: BF_BACKGROUND is set, so the player's file is left
  alone): the defaults, and nothing is written` and every value is `(default)`; with
  `BF_SETTINGS=none`, `no file (BF_SETTINGS=none)`.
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
