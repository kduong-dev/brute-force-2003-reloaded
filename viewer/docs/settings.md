# Settings (#506, the first ticket of the settings epic #8)

`src/bin/play_settings.rs`. One resource, `Settings`, holds every value the player can change; a file
keeps them from one run to the next; the `BF_*` hooks that existed before it still win. This ticket is
the store, the file, the hooks and the change notification. **The OPTIONS screen (#507, [menu.md](menu.md)
"OPTIONS", `play_settings_menu.rs`) changes the four audio volumes and the Gameplay tab's six rows now**
(`aim_invert`, `look_sensitivity`, `mouse_sensitivity`, `first_person`, `hud`, `help_line`: #510), a change
saved at once, and **the volumes are live (#508, [play/sounds-and-test-hooks.md](play/sounds-and-test-hooks.md)
"The sound classes")**; video (#509), controls (#511), the languages (#512, #513) and
the pause menu's SETTINGS row (#514) are the epic's next tickets: each reads and writes its keys
through what is here, and adds its rows to the OPTIONS screen's `TABS`. The research behind the epic is in the git-ignored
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
| `BF_TEST_*`, `BF_MENU_*`, `BF_END_*` | the hooks that press buttons, steer the player or drive a menu (`BF_TEST_GOTO`, `BF_TEST_PAUSE`, `BF_MENU_PRESS`, `BF_END_PRESS`, ...) |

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

## The settings

22 keys in five sections (the settings screen's tabs: audio, video, gameplay, controls and language), in `Settings`
and the `settings!` list (`KEYS`: the order the file lists them). The range is a guard against a typo in a file; the screens' sliders stay inside it by
themselves. "Read now" is what the demo does with it today; the others are read by the ticket named.

| Key | Type, range | Default | Where the default comes from | Read by |
|---|---|---|---|---|
| **audio** | | | | |
| `master` | 0 to 1 | 1.0 | the demo's own: the game has no master volume (its sound classes' volumes are set straight, FUN_0007b710). Every voice plays at its own volume times its class's slider times this; **the menus' sounds and the movies take this one only** | **now**: every voice (`play_sound_classes.rs` `Mix::gain`), live; written by the OPTIONS screen's Master Volume (`play_settings_menu.rs`, a row the demo adds: its text is the demo's) |
| `sound_effects` | 0 to 1 | 1.0 | the game's Sound FX Volume, `soundfx-volume` of the console's global data (default-global-bfdata.xmb h_f1bc02da, FUN_001a48e0); in the game it also sets speech and the ambience (the classes 0, 3 and 2: FUN_00104d10), here speech has its own. **The ambience beds are in this class** (decision 3, below) | **now**: the sound classes `sfx` (0) and `ambient` (2), live; written by the OPTIONS screen's Sound Effects Volume |
| `music` | 0 to 1 | 1.0 | the game's Music Volume, `music-volume` (h_05376a1b, FUN_001a48e0): the class 1, the music-bank tracks of Type `music` and the front end's music | **now**: the sound class `music` (1), live; written by the OPTIONS screen's Music Volume (#507); hook `BF_MUSIC_VOLUME` |
| `speech` | 0 to 1 | 1.0 | the demo's own (taken out of Sound FX, decision 3): the game's class 3, which its Sound FX slider also sets | **now**: the sound class `speech` (3), live; written by the OPTIONS screen's Speech Volume (a row the demo adds) |
| **video** | | | | |
| `window_mode` | `"windowed"`, `"borderless"`, `"fullscreen"` | `"windowed"` | the demo's own; the game drew on a TV | #509 |
| `resolution` | `"1280x720"` | `"1280x720"` | the demo's own: bevy's default window, which the demo opens at today | #509 |
| `monitor` | a number or `"auto"` | `"auto"` | the demo's own: where the system puts the window | **now**: the window's creation (`play_background.rs` `window`); hook `BF_WINDOW_MONITOR` |
| `vsync` | true / false | true | bevy's default (`PresentMode::AutoVsync`) | #509 |
| `frame_cap` | whole number | 0 (none) | the demo's own: today's is none | #509 |
| `brightness` | 0 to 2 | 1.0 | the demo's own: the game's gamma ramp is the identity (FUN_00068340 calls FUN_00067d90 with 1.0), no option changes it | #509 (settles the range) |
| **gameplay** | | | | |
| `aim_invert` | true / false | false | the game's `aim-invert-enabled` of the profile (profile-default.xmb h_e33245af, FUN_001a3030; true in profile-inverted.xmb) | **now**: the mouse's look (`play.rs` `read_input`) and the turret gun's; written by the pause menu's AIMING and the OPTIONS screen's (#507, `play_settings_menu.rs`); hook `BF_AIM_INVERT` |
| `look_sensitivity` | 0 to 1 | 0.5 | the game's Look Sensitivity, the profile's `aim-sensitivity` (h_097a1c2e); the pad's look factor is this plus 0.5 (FUN_001e7a40) | written by the OPTIONS screen's Look Sensitivity (#510, the game's words, the number beside it the pad's factor x0.5 to x1.5); **it is the pad's: nothing turns the view by it until the pad's play lands (#154)**, the mouse has `mouse_sensitivity` (`BF_PAUSE_LOG`'s look line prints the factor) |
| `mouse_sensitivity` | 0.05 to 10 | 1.0 | the demo's own (decision 4): a factor on the mouse look's 0.004 radians a pixel | **now**: the mouse's look (`play.rs` `read_input`) and the turret gun's, every frame, so a change acts at the next mouse move; written by the OPTIONS screen's Mouse Sensitivity (#510: twenty-one steps, x0.1 to x10, x1 in the middle) |
| `first_person` | true / false | false | the demo's own (#268: P toggles the view, which starts off) | **now**: the view the demo starts in and, when the setting changes, the view at once (`play_first_person.rs` `FirstPerson`'s creation and `toggle`); P still toggles the view in play and leaves the setting alone; `BF_FIRST_PERSON` decides the start over it; written by the OPTIONS screen's First-Person View (#510) |
| `hud` | true / false | true | the demo's own: it is drawn, unless `BF_NO_HUD` | **now**: where `BF_NO_HUD` is read (`play_hud.rs` `no_hud`, asked once for a level as it starts and kept in `HudOff`: the HUD is all there or all away for the level, so a change comes with the next level), and `BF_NO_HUD` still wins; the Squad Command menu and the item list are made with it off (only `BF_NO_HUD` takes them away), and a turret's controls line stays (its three rings go: #478); written by the OPTIONS screen's HUD (#510) |
| `help_line` | true / false | false | the demo's own: H toggles it, hidden at the start | **now**: the controls panel's start state (`play_testmap.rs` `spawn_test_map`) and at once when it changes (`play.rs` `read_input`); the panel is the test map's (`--test`), so this changes something there only; written by the OPTIONS screen's Help Line (#510) |
| `subtitles` | true / false | false | the demo's own: off (#382's acceptance; the movies' subtitles are always on, the game's) | #382 reads it; **no row yet**: it waits until #382 has subtitles to show (#510, the product owner's decision 5) |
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
* **AIMING** (`aim_invert`): the pause menu's spinner (`play_pause_menu.rs`) starts from it and, when the
  menu closes on A, writes it (`apply_aim`) **if the player moved the spinner off the choice the menu opened
  with** (`Menu::aim_to_apply`: it used to compare with the setting as it stood at the close, and wrote the
  opening choice over a change made from outside while the menu was up, which #514's OPTIONS from the pause
  menu would do); the OPTIONS screen's Gameplay tab has the same row, writing it at once (#510): **one value
  for the two screens**. The mouse look and the turret gun read it every
  frame. **It survives a restart** (it was kept for the run only: `AimInvert` was a resource of its own,
  and is now a plain value type the menu keeps its choice in).
* **The mouse look's sensitivity** (`mouse_sensitivity`, #510): `Settings::mouse_turn()` is the mouse look's
  0.004 radians a pixel (`MOUSE_TURN`, which was a constant in `play.rs` `read_input` and another in
  `play_turret_gun.rs`) times the setting, read every frame by both, over the scope's zoom as before. At the
  default (x1) it is the same f32 to the bit, so a run on the defaults turns as it always did. The
  pad's Look Sensitivity (`look_sensitivity`) is the game's slider: its factor is the value + 0.5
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
* **The window's monitor** (`monitor`): `main` makes the primary window from it (`background::window`),
  where `BF_WINDOW_MONITOR` was read before. A `monitor` in the file opens the window on that monitor
  (a player's run: `BF_BACKGROUND` reads no file).

## Test hooks

| Hook | Does |
|---|---|
| `BF_SETTINGS=<file>` | read and write that file instead of the player's, in any run (a test run too); copy a test's file fresh before each run, as a run writes it when a value changes. `none`: no file, nothing written, the test run's English defaults. **An agent's run with none of the test-run markers must set `BF_SETTINGS=none`** (the table above) |
| `BF_SETTINGS_LOG=1` | print each key's value and its source (`default`, `file line n`, `hook BF_...`) as the demo starts, then each change and each write with the run's time (the clock below) |
| `BF_TEST_SETTINGS=<key>=<value>@<s>[;...]` | set those values that many seconds into the run, through `ResMut<Settings>` as a screen would: `music=0.3@2;aim_invert=true@5`. The way to try a key's change, the notification and the saving before a screen exists. A test hook: a run with it is a test run (no player's file). The seconds are **`BF_TEST_PAUSE`'s clock** (`RunClock` is `pause_menu::real_dt`, the clock of `BF_TEST_PAUSE` and `BF_PAUSE_LOG`): real time, the capture's steps under `BF_CAPTURE`, and nothing while the LOADING cover is up or a capture warms up. **That clock runs in a level (a `BF_MAP` run, or a capture of one) and stands at 0 while a capture is in the front end** (`BF_MENU_PRESS` with `BF_CAPTURE` and no `BF_MAP`): the capture's warm-up (`WARMUP` in play.rs, 60 frames) is only counted down by a level, so in the front end `BF_TEST_SETTINGS` changes timed past 0 don't happen until a level has warmed up (checked: `master=0.5@0;speech=0.2@1;music=0.3@2` with `BF_MENU_FRAMES=80` makes only the first, at `t 0.00`; a front-end capture that goes through the campaign menus and a briefing into the tutorial has the clock running from the level on, below). In a level a change lands in the same captured frame every run and the logs' times line up (the AIMING flip that `BF_TEST_PAUSE="...;a@8"` makes is `t 8.07` in both). A change is made in the first frame whose clock has reached its time. The OPTIONS screen (#507) didn't need one: its captures drive it with `BF_MENU_PRESS` (holds too: `right@9.0:3.0`) and read the values back with `BF_SETTINGS_LOG`, whose times then stand at `t 0.00`, the lines' order telling |
| `BF_MUSIC_VOLUME=<0-1>` | the `music` setting (as before) |
| `BF_SOUND_LOG=1`, `BF_SOUND_PROBE=1` | #508: each voice's line says how its gain was made (`[class ambient (2): own 0.80 x sound_effects 0.50 x master 1.00 = gain 0.40]`), a change of the sliders prints the voices it moved, and the probe starts one silent voice of each class and prints the sink volumes ([play/sounds-and-test-hooks.md](play/sounds-and-test-hooks.md) "The sound classes") |
| `BF_WINDOW_MONITOR=<n>` | the `monitor` setting (as before) |
| `BF_AIM_INVERT=<0/1>` | the `aim_invert` setting (new): the pause menu's AIMING starts as that says |
| `BF_PAUSE_LOG=1` | with `BF_TEST_PAUSE`'s `look:<px>` (#510): `t 1.47: look 100 px down: pitch -0.400, AIMING STANDARD, mouse x1 (0.00400 rad a pixel), pad look x1.00`: the pitch the push gave, AIMING, Mouse Sensitivity and the radians a pixel it came to, and the pad's look factor (Look Sensitivity + 0.5) |
| `BF_FIRST_PERSON=1` / `body` | the first-person view's start, over the `first_person` setting; any other value starts out of it |
| `BF_NO_HUD=1` | no HUD, over the `hud` setting (it is either one that turns it off) |

## How it was checked

The commands set `BF_DATA_DIR`, and `APPDATA` to a folder of the test's own (never the real one).
`<fake>` is that folder with a player's file in it: `[audio] music = 0.3` and `master = loud`,
`[gameplay] aim_invert = true` and `frobnicate = 7`, `[video] monitor = 1`.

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
    the pause menu's own change, `Menu::aim_to_apply`). An old test was widened:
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
    * **AIMING and a change from outside** (`BF_MAP=e34 BF_SCRIPT=off BF_PAUSE_LOG=1
      BF_TEST_PAUSE="look:100@1.5;esc@3;a@6;look:100@8" BF_TEST_SETTINGS="aim_invert=true@4.5"`): the pause
      menu opened with AIMING STANDARD, the setting went INVERTED at 4.5 s under it, and A at 6 s
      closed it with the setting still INVERTED (the next push of 100 px moved the view +0.4, the other way:
      `pitch 0.000, AIMING INVERTED`; the first version compared the menu's choice with the setting as it
      stood at the close, so by its code it wrote the opening choice back over the change). The menu's own
      change still applies (`esc@3;down@4;down@5;right@6;a@7`: "AIMING is now INVERTED", the next push
      the other way).
  * **A slider off its grid, by the OPTIONS screen** ([menu.md](menu.md): `look_sensitivity = 0.33`,
    `mouse_sensitivity = 1.05` in a scratch file, one right and one left on each): the file has `0.35` /
    `1.2` after the rights and `0.3` / the default (a comment) after the lefts; the first build wrote
    `0.38000003`.
