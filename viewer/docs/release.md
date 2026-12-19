# The release: the zip, the exe, the version and the log (#765, of the release epic #44)

`tools/package.ps1` (the zip), `tools/package/README.txt` (the player's README),
`tools/package/about.toml` and `tools/package/notices/` (the third-party notices, #817), `viewer/Cargo.toml`
(the release profile), `.cargo/config.toml` (the MSVC target's C runtime), `viewer/build.rs` (no icon in
a release build) and in bf_play `src/bin/play_release.rs` (the version's words and the log file),
`src/bin/play_background.rs` (the window's title), `src/bin/play_menu.rs` and
`src/bin/play_setup_look.rs` (where the version shows). What a player downloads, and what the exe in it
calls itself. The product owner's decisions behind it (2026-12-13, #44): the player's disc image is
imported on first run into a folder beside the exe ([import.md](import.md)); Windows x64 only for the
first release; the release exe has no console window and writes its log to a file; releases are named
"Brute Force Reloaded vX.Y.Z (alpha)" (0.x); ffmpeg isn't bundled. Publishing a release from a tag is
the CI ticket's (#766), and the release notes are `CHANGELOG.md` (#767, "The changelog" below).

## For a player

The zip, `BruteForceReloaded-v0.1.0-windows-x64.zip`, holds one folder and five files, and none of the
game's:

```
BruteForceReloaded\
  BruteForceReloaded.exe   bf_play.exe, named for the project when it is packed
  README.txt               the player's README: what Reloaded needs, the quick start, the movies, the
                           controls, where things are kept, how to report a bug
  LICENSE.txt              the project's MIT licence (LICENSE)
  CHANGELOG.md             the release notes
  THIRD-PARTY-NOTICES.txt  the licences of the crates, the code Bevy carries from other projects, the
                           font and the runtime built into the exe, made when the zip is ("The
                           third-party notices" below)
```

* Unzip it somewhere the player can write, such as `C:\Games`: not under `C:\Program Files`, and not
  in Documents, which OneDrive may sync (the import puts over 3 GB beside the exe, in `game\`:
  [game-files.md](game-files.md)). The log goes in `logs\` there too.
* Start `BruteForceReloaded.exe`: no console window opens, only the game's, titled **Brute Force
  Reloaded**. The exe isn't signed, so SmartScreen may stop it the first time ("More info", then "Run
  anyway"). It needs a DirectX 12 or Vulkan GPU (wgpu's primary backends on Windows).
* The first run has no game files: the first-run setup's pages take the player from the disc image to
  the game ([setup.md](setup.md); import.md). Their bottom-right corner says the version, **v0.1.0
  (alpha)**; so does the title screen's, under the copyright line.
* The log, for bug reports: `logs\latest.log` beside the exe, and the run before's in
  `logs\previous.log` ("The log" below; `logs\latest-<pid>.log` when the last one couldn't be moved
  aside).

The exe keeps the name `bf_play` in the source and in every build (the docs, the scripts and the agents'
runs name it), and `tools/package.ps1` renames it in the zip. Nothing at run time depends on the exe's
name: the lookup goes by the exe's folder (`game_dir.rs`), and the messages that name the exe ask the
system for it (`game_dir::exe_name`, so they say `BruteForceReloaded.exe` in the zip).

## Building the zip

```
powershell -ExecutionPolicy Bypass -File tools\package.ps1 [-OutDir <folder>] [-Target <triple>]
```

It can be started from any folder: it runs cargo in `viewer\` (`Push-Location`), because cargo reads its
`.cargo\config.toml` files from the folder it starts in and the folders above it, not from
`--manifest-path`. Started from the repository's root before #765's review, cargo missed
`viewer\.cargo\config.toml`, built cold into `viewer\target` under "XBE Mod" and failed in the GNU
dlltool on the space; started outside the repository it missed the root config's static C runtime as
well. From `viewer\` both apply, and `CARGO_TARGET_DIR`, when set, still names the target folder (a
worktree sets it to its build slot, CLAUDE.md). The script:

1. resolves `-OutDir` from the folder it was started in, then (in `viewer\`) reads the version
   (viewer/Cargo.toml's, by `cargo metadata`) and cargo's target folder, which it prints; the zip goes in
   `-OutDir`, by default `package\` in the target folder, outside the repository;
2. checks that `tools/package/README.txt`, `LICENSE`, `CHANGELOG.md` and `tools/package/about.toml` are
   there;
3. writes `THIRD-PARTY-NOTICES.txt` in cargo's target folder with cargo-about, for the target it is about
   to build (`-Target`, or the toolchain's own: rustc's host), and stops if cargo-about isn't 0.9.3, fails,
   or warns ("The third-party notices" below); this comes before the build, so that a licence problem
   stops it in a minute;
4. builds `cargo build --release --locked --bin bf_play` (`-Target` adds `--target`: a Windows x64 one,
   `x86_64-pc-windows-msvc` or `-gnu`), and takes the exe's path from cargo's JSON messages; if cargo put
   the exe in another target's folder (a config's `build.target`), it stops: the notices are the wrong
   target's;
5. checks the exe is a Windows program, not a console one (the PE optional header's Subsystem is 2,
   `IMAGE_SUBSYSTEM_WINDOWS_GUI`);
6. reads the exe's imports (the import and delay-load directories' DLL names), prints them, and fails if
   one says the C runtime is linked as DLLs: the Visual C++ runtime's `VCRUNTIME*` and `MSVCP*` (the
   Visual C++ Redistributable's, which a fresh Windows doesn't have), the Universal CRT's
   `api-ms-win-crt-*` sets (Windows 10 and 11 have those, but an exe imports them only with the dynamic
   MSVC C runtime, `VCRUNTIME140.dll` with them: the static one is off; #765's review), or MinGW's
   `libgcc_s*`, `libwinpthread*` or `libstdc++*`. **For the release workflow (#766):** a `RUSTFLAGS`
   variable set in CI replaces the `.cargo/config.toml`'s `+crt-static` (cargo takes one or the other),
   and this check is what stops that exe; keep `RUSTFLAGS` unset there, or put
   `-C target-feature=+crt-static` in it;
7. writes the zip with .NET's `ZipArchive`, each file as `BruteForceReloaded/<name>` (forward slashes:
   Windows PowerShell 5.1's `Compress-Archive` writes backslashes, which other unzippers keep in the name);
8. reads the zip back and fails unless it holds exactly the five files; prints them, the zip's size and
   its SHA-256, and writes the zip's path as its output (for the release workflow, #766).

Tested on Windows PowerShell 5.1 (this machine's; it has no PowerShell 7): nothing in it is 5.1's alone,
but PowerShell 7 is untested. The release build is a build of its
own (a profile of its own, every crate optimised and linked with LTO): a cold one took 12 minutes here
(beside other agents' builds), and one after a change to Reloaded's code about 6 (the lib and bf_play
again, and the LTO link).

### The release profile (`viewer/Cargo.toml`)

* `strip = true`: no symbols in the exe (a release build has no debug info anyway: the dev profile's
  line tables are the dev profile's). A panic still names its file and line in the log, without a
  backtrace's function names.
* `lto = "thin"`: thin LTO across the crates; the default opt-level 3 throughout (the dev profile builds
  our crate at 2).
* No console window (play.rs `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`): any
  build without debug assertions, so `cargo run --release` has none either; a debug build, `cargo run`'s
  and every agent's and test's, keeps the console.
* Bevy's default features listed by hand, all but `tonemapping_luts` (#817): its three tone-mapping
  lookup tables aren't built into the exe ("The tone-mapping tables left out" below). It is the
  dependency's setting, so every build has it, debug ones too.
* No icon (build.rs): the exe's icon is the game's splash_screen picture (play/README.md, "The exe's and
  the window's icon"), and a release carries none of the game's files, so a release build leaves it out
  whether `decompiled/` is there or not: a package made here and one made by CI on a machine without
  `decompiled/` are the same exe. The build script returns before it names `BF_DATA_DIR` (the picture's
  second place), so a release build doesn't depend on that variable either: packing with it set and
  without is one build, not two. The window keeps Windows' default icon. An icon of Reloaded's own would
  need a picture the project owns (not decided).

### The C runtime

* **MSVC** (`x86_64-pc-windows-msvc`, the release workflow's toolchain, #766): the committed
  `.cargo/config.toml` at the repository's root gives that target `-C target-feature=+crt-static`, so the
  exe links the C runtime statically and starts on a fresh Windows, which has no Visual C++
  Redistributable (`vcruntime140.dll`). C code a build script compiles with the cc crate gets `/MT` to
  match (cc reads the target feature); of the crates that use cc, blake3 alone builds on Windows, and
  there it assembles `.asm` files, which need no C runtime. It applies to every MSVC build, debug ones
  included. A `RUSTFLAGS` variable replaces it (cargo takes the variable or the config's flags, never
  both), so CI must not set one without it: `tools/package.ps1` fails an exe that imports the dynamic C
  runtime (step 6 above). Not built here: this machine has no MSVC linker (no Visual Studio), so CI is
  its first build.
* **GNU** (`x86_64-pc-windows-gnu`, the developers' toolchain here and every build slot's): nothing to
  do. Rust links mingw's runtime pieces (libgcc_eh, libpthread) statically, and the exe imports only
  Windows' own DLLs, `msvcrt.dll` among them (checked with `objdump -p`: "How it was checked"). The
  config's MSVC table doesn't touch a GNU build, so the dev builds and their sccache keys are as before.
  What of MinGW-w64's and GCC's runtime ends up in the exe, and the notices MinGW-w64 asks for with it,
  are in "The third-party notices" below.
* The machine-specific `viewer/.cargo/config.toml` (the target folder outside "XBE Mod", for the GNU
  dlltool's space bug) stays per machine and ignored; the root one holds only what every checkout shares.
  cargo reads both when it starts inside the repository (from `viewer\`, the root one too), a key in
  the nearer file winning over the same key in the root's, but arrays, `rustflags` among them, joined
  from both. Started outside the repository (`--manifest-path` alone), cargo reads neither of them,
  only the machine-wide `%CARGO_HOME%\config.toml` (this machine's sccache setting).

## The log

`src/bin/play_release.rs` `start_log`, the first thing `main` does. In a release build on Windows:

* both standard handles (`SetStdHandle`, `STD_OUTPUT_HANDLE` and `STD_ERROR_HANDLE`) go to
  **`logs\latest.log` beside the exe**: Reloaded's own lines (`println!`, `eprintln!`), Bevy's log (its
  `LogPlugin` writes to stderr: the GPU, the window, warnings) and a panic's message. std looks the handle
  up at every write, so everything after the call lands there;
* the file starts with one line, `Brute Force Reloaded v0.1.0 (alpha): the log of a run started
  2026-12-18 21:30:05 UTC`;
* the run before's log is renamed `logs\previous.log` (over the one before it), so a crash's log
  survives one start after it. No log is ever opened over another (`create_new`): when `latest.log` is
  still there after the rename (refused: a program holds `previous.log` open, say), the run writes
  `logs\latest-<pid>.log` beside it (`own_log`, the process's id), the last run's log left whole. A
  second Reloaded started while one runs doesn't make one: std opens the log with `FILE_SHARE_DELETE`
  and its rename replaces a file that is open, so the second run renames the first's `latest.log` to
  `previous.log` while the first still writes it, and writes its own `latest.log` (a third at once
  would replace that `previous.log`: #825 checked `open`'s steps in a scratch program, three logs held
  open);
* `NO_COLOR=1` is set first, so Bevy's log writes no ANSI colour codes into the file (bevy_log 0.16 reads
  it as its plugin is built);
* once the file is open, whatever handles the parent passed are replaced, a pipe or a file included: a
  parent that stops reading a pipe would block the game on it, and a pipe that closes would make
  `println!` panic;
* beside the exe because the player's copy of the game is there (`game\`), the folder Reloaded writes
  by design, so a bug report names one folder. If that folder can't be written (an exe under
  `C:\Program Files`), the log goes to `%LOCALAPPDATA%\BruteForceReloaded\logs\` (Reloaded's
  machine-local folder, the thumbnails' cache's, play_thumbs.rs), except in a run that leaves the
  player's folders alone (play_settings.rs `private_run`: a test run, `BF_SETTINGS` set). A run with no
  log file keeps the handles its parent gave it, so its lines go where they would have gone (an agent's
  pipe; nowhere, for a run Explorer started). It never touches the settings file or the saves
  (`%APPDATA%\BruteForceReloaded\`).

**`--import` on a command prompt** is the exception (play_import.rs `console`, import.md): its lines are
for the console it was typed on. Its output and its errors each stay where the parent sends them when
that is a file or a pipe (`> out.txt`, `2> err.txt`, `| more`); the one that isn't goes to the parent's
console, which the exe attaches to (`AttachConsole(ATTACH_PARENT_PROCESS)` and its `CONOUT$`), starting
on a fresh line, as a console program's would. Attaching may point the standard handles at the console,
so the ones the parent sent to a file or pipe are set back after it (#765's review). With no console (a
shortcut's run) the one sent to a file or pipe takes both, and with neither the log file does. A shell
doesn't wait for a Windows program, so the player's README gives a Command Prompt's (cmd.exe's)
`start /wait BruteForceReloaded.exe --import "<image.iso>"` and PowerShell's `Start-Process -Wait
.\BruteForceReloaded.exe '--import "<image.iso>"'`, which keep the prompt until the import ends
(`start /wait` is cmd's alone: in PowerShell `start` is `Start-Process`, which has no `/wait`).

A debug build, and a release build elsewhere than Windows, keeps its console and writes no file
(`start_log` returns at once; its Windows part is compiled in every Windows build, so a debug build checks
it).

## The window's title and the version

* The window's title is **Brute Force Reloaded** (`play_background.rs` `TITLE`; the game's "Brute Force"
  before), in every build: Windows' title bar, the taskbar, Alt-Tab, and the log's "Creating new window
  Brute Force Reloaded".
* The version's words, **v0.1.0 (alpha)** (`play_release.rs` `VERSION`): "v", `CARGO_PKG_VERSION`
  (viewer/Cargo.toml's `version`, which the `v*` tag must match, #766) and the stage the product owner
  gave the 0.x releases. Shown:
  * on the first-run setup's pages (#801, which took the place of the game files' screen), in the
    bottom-right corner where the title has it: right-aligned at 600, its top at 444 on the 640 x 480
    screen (`play_menu.rs` `VERSION_CORNER`), in the title's colour for it (153 209 251 at alpha 200)
    with a black shadow, in the pages' Segoe UI at 11.5 (`play_setup_look.rs` `draw`, `VERSION_COLOR`,
    `VERSION_SIZE`: the game's fonts are in `common.tgz`, the file the setup is there to copy;
    setup.md, "The look");
  * on the title screen, in the same corner (`play_menu.rs` `VERSION_CORNER`, 600 and 444), under the
    copyright line and drawn as it is: the game's body font at its 8.5 cap, its colour (153 209 251 at
    alpha 200), outlined. The title alone: the main menu has none;
  * as the log's first line, and as `--import`'s first line on the console ("Brute Force Reloaded
    v0.1.0 (alpha): importing the disc's files", `play_import.rs` `said_start`: #765's review). The
    import's manifest, `import.toml`, keeps the crate's version alone (`reloaded = "0.1.0"`,
    `import.rs` `VERSION`), a value for a later Reloaded to read rather than words for the player.

## The changelog (#767)

`CHANGELOG.md`, at the repository's root and in the zip beside the exe, is the release notes, in
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/)'s layout; the versions are SemVer's, and the
0.x ones are alphas (the product owner's naming, #44):

* `## [Unreleased]` on top gathers what merges after a release. A release moves it under
  `## [X.Y.Z] - <date>` and updates the link references at the bottom (`[X.Y.Z]:` the release's tag
  page, `[Unreleased]:` the compare from that tag to `HEAD`).
* An entry is grouped by area under `### Added` (`#### <area>`: getting the game in, the front end,
  the campaign ... the editor, the test tools), each line naming the issues it closes (`#N`); what is
  Reloaded's own, not the game's, says so. `### Known issues` says what a player meets that isn't done,
  the discs first: only the PAL disc is supported (the product owner's words on #767).
* 0.1.0's entry cites every issue closed as done, each once: the 424 of the release epic's survey
  (the git-ignored `todo/44-release/closed-issues.md`) and the 29 done since, to #800 (2026-12-18;
  #765, this release's packaging, among them). The 21 closed without being done (the survey's 20, and
  #773 since) are left out.
* At each release: the version in `viewer/Cargo.toml` (the tag must match it, #766), the changelog's
  entry and its date, and the root README's Download section (the zip's name).

## How it was checked

#765's build (GNU toolchain, build slot 4), every run with `BF_MUTE=1 BF_BACKGROUND=1`:

* `cargo build --bins`: no warnings. `cargo test -q`: the 261 library tests (2 ignored) and bf_play's
  1560 (1 ignored) pass, play_release.rs's 4 among them (the version's words, the log's places, the
  header's date against known days, the rename to `previous.log` in a scratch folder).
* `tools/package.ps1 -OutDir <scratch>`: the cold release build took 12 min 07 s, and the one after a
  change 5 min 52 s. The zip, 32,333,147 bytes (30.8 MB), held `BruteForceReloaded/` with
  `BruteForceReloaded.exe` (95,582,208 bytes), `README.txt` (5,445), `LICENSE.txt` (1,083) and
  `CHANGELOG.md`, and nothing else; the script reads it back and fails on any other list. A cargo build
  that fails stops it ("cargo build failed with 1"). With 0.1.0's changelog in (#767: 20,150 bytes) the
  zip is 32,341,936 bytes, packed in 8 s on the build already made.
* The exe: Subsystem 2 (Windows GUI) where the debug exe's is 3 (console); `objdump -p` lists only
  Windows' own DLLs (ADVAPI32, KERNEL32, USER32, msvcrt, ntdll, combase, ole32, oleaut32, shell32, gdi32,
  imm32, dwmapi, uxtheme, uiautomationcore, opengl32, d3dcompiler_47, pdh, powrprof, psapi,
  bcryptprimitives and two api-ms-win-core sets: no libgcc or libwinpthread); its resources are a
  manifest alone, no icon.
* The zip unzipped into a scratch folder, its exe run from another (no `CARGO_MANIFEST_DIR`):
  * `BF_MAP=sdm_e34`, 90 frames captured, `BF_DATA_DIR` at the developers' copy: nothing on its standard
    output or error (both redirected to files by the shell: replaced), `logs\latest.log` beside the exe
    (44,601 bytes) with the header line, Reloaded's own lines (`map sdm_e34: collision ...`) and Bevy's
    (the GPU, "Creating new window Brute Force Reloaded"), and no ESC byte in it. The debug exe on the
    same hooks prints to its console as before (Bevy's lines in colour), writes no `logs\`, and its 90
    frames are the release exe's, 0 differing (`capture_diff.py frames`);
  * a second run (`BF_MENU_SCREEN=title BF_MENU_SHOT`): `previous.log` is the first run's log byte for
    byte; the title's shot has "v0.1.0 (alpha)" in its bottom-right corner, under the copyright line;
  * `BF_GAME_DIR` at an empty folder with `BF_MISSING_SHOT`: the game files' screen with the version in
    its corner, and the console's message in the log naming `BruteForceReloaded.exe --import
    <image.iso>`;
  * `--import` with no image: its line ("name the disc image to import") in the shell's `2>` file, and
    through a pipe, exit 2, the log untouched;
  * `--import "D:\Emulators\Xbox\ISO\Brute Force.iso"` (the PAL image, only read) into a scratch
    `BF_GAME_DIR`, `BF_FFMPEG` naming no file: the disc said as Europe (PAL), supported and tested, 173
    files (1.17 GB) copied in 79 s (beside a build), the movies' message, exit 0, its lines in the shell's
    `>` file; then `BF_MAP=sdm_e34` on that copy alone: 90 frames, the same as the first run's (0
    differ). The scratch copy was deleted after;
  * started as Explorer starts it (PowerShell's `Start-Process`, ShellExecute, no standard handles): no
    child process (a console program would have its `conhost.exe`), its one window titled "Brute Force
    Reloaded" (and winit's hidden event window), 60 frames, exit 0, the log written.

After #765's review (the script run in `viewer\`, the imports check, `latest-<pid>.log`, the handles
set back after `AttachConsole`):

* `cargo build --bins`: no warnings; `cargo test -q`: 261 and 1560 pass as before, `the_rename` now
  with the refused rename (`previous.log` a folder: `latest.log` left whole, `latest-<pid>.log` written).
* Where cargo puts the build, with `CARGO_TARGET_DIR` unset and a `viewer\.cargo\config.toml` naming
  build slot 4 (the worktree's own, git-ignored, for the test): `cargo metadata --manifest-path
  viewer\Cargo.toml` started in the repository's root or in a scratch folder says `viewer\target` (the
  review's blocker), started in `viewer\` it says the slot. `tools\package.ps1` started in the
  repository's root ("cargo's target folder: .../bf_slot4", the release rebuilt there in 5 min 15 s)
  and in a scratch folder with `-OutDir pkg_rel` (the slot again, the build fresh, the zip in the
  scratch folder's `pkg_rel\`). The zip: 32,316,322 bytes, its four files and no other (the exe
  95,413,760 bytes, `README.txt` 6,042, `LICENSE.txt` 1,083, `CHANGELOG.md` 20,349).
* The imports check, its lines cut out of the script and run on other exes: python.exe (an MSVC build
  with the dynamic C runtime) fails on `VCRUNTIME140.dll` and five `api-ms-win-crt-*` sets; the release
  and debug `bf_play.exe` pass. The release exe's list is the 22 DLLs `objdump -p` gave.
* The packed exe (95,413,760 bytes) on `BF_MAP=sdm_e34`: nothing on its standard output or error,
  `logs\latest.log` with the header and no ESC byte, 90 frames the same as the first round's (0
  differ). A second run moved it to `previous.log`; with `previous.log` made a folder, a third run left
  `latest.log` byte for byte and wrote `latest-35536.log`.
* `--import` on a console of its own (cmd.exe started with `CREATE_NO_WINDOW`: a real console with no
  window on screen; its text read back with PowerShell's `RawUI.GetBufferContents`), an image that
  isn't there so nothing is copied: `start /wait` and `Start-Process -Wait` put all the lines on the
  console; with `> c2_out.txt` the output's lines went to the file and the errors' to the console, and
  with `2> c3_err.txt` the other way round; no log file was written. The exe from before the review,
  on the same `> c2_out.txt`, left the file empty and put every line on the console: attaching had
  pointed the redirected handle at the console, which the fix sets back.

Not checked here:

* a Windows account or machine without Rust, MinGW or Visual Studio (#765's acceptance asks for one):
  this machine has all of them on PATH, so a DLL found only there wouldn't show (`objdump -p` above
  says the exe asks for Windows' own DLLs alone);
* the MSVC build and its static C runtime: no MSVC linker here; the release workflow (#766) is its
  first build, and `tools/package.ps1`'s imports check its first test;
* `--import` in a console window a person types in (the windowless console above is the same console
  API, but not Windows Terminal's or conhost's window), and PowerShell 7;
* the log's `%LOCALAPPDATA%` fallback in a run: only a player's run uses it, and an agent's run never
  is one (it would read the product owner's settings file); `places`' test covers the order.

## The third-party notices (#817)

`THIRD-PARTY-NOTICES.txt`, in the zip beside the exe, carries the licences of everything built into the
exe that isn't Reloaded's own, as those licences ask of a binary copy (MIT's "the above copyright notice
and this permission notice shall be included", Apache-2.0's, the BSD licences' "reproduce ... in the
documentation", MinGW-w64's runtime notice). It isn't committed: `tools/package.ps1` makes it at every
package, from the `Cargo.lock` it builds and for the target it builds, so it always matches the exe in
the zip (step 3 of "Building the zip"). It has five parts:

1. **the crates**: every crate the exe is built from, its version and its licence (its Cargo.toml's
   expression, or about.toml's clarification). They are bf_viewer's normal dependencies for the target,
   proc-macros included, build and dev dependencies left out: 321 for `x86_64-pc-windows-gnu` and 320 for
   `-msvc` at this commit, the same lists `cargo tree -e normal --target <target>` gives;
2. **the licence texts**, each distinct text once, with the crates it covers: a crate's own licence file
   where it ships one (with its copyright lines), else the licence's standard SPDX text, marked so, with
   the crates' authors from their Cargo.toml (for GNU 18 crates under MIT, among them accesskit, gilrs,
   naga and taffy, whose crates ship no MIT file, wgpu-hal, which ships only a link to one, and
   windows_x86_64_gnu, whose `license-mit` the scan's patterns miss; 4 under Apache-2.0, among them
   constant_time_eq, whose copy has no copyright line to add; 2 under MIT-0, 1 each under CC0-1.0 and
   Zlib). A crate that offers a choice is used under the first licence of about.toml's `accepted` it
   offers: MIT, then the BSD licences, then Apache-2.0;
3. **Fira Mono**, Bevy's default font: bevy_text builds `FiraMono-subset.ttf` (Fira Mono Medium 3.206)
   into the exe through its `default_font` feature, one of Bevy's default features (viewer/Cargo.toml
   lists them), and Reloaded draws its own text with it where the font it asks for isn't there
   (setup.md). Its licence, OFL-1.1, is `assets/fonts/FiraMono-LICENSE` in Bevy's repository (v0.16.1),
   which Bevy's CREDITS.md names for the font and which the bevy_text crate doesn't ship: a word-for-word
   copy is `tools/package/notices/fira_mono_license.hbs`. Its first line, "Digitized data copyright (c)
   2012-2015, The Mozilla Foundation and Telefonica S.A.", is the copyright the font itself carries (its
   name table, ID 0, with the copyright sign for "(c)");
4. **code Bevy carries from other projects** (`tools/package/notices/bevy_third_party.hbs`): Bevy's
   crates hold shaders written elsewhere, which the exe carries as source text (Bevy builds its plugins'
   shaders in whether a camera uses them or not). Each one whose licence asks for a notice with a binary
   has it, word for word as Bevy reproduces it in its source or as the project's licence file has it (at
   the commit Bevy names, where it names one): Eric Bruneton's and INRIA's (the atmosphere), AMD's two
   (the sharpening, from FidelityFX Super Resolution 2; the depth downsampling, from the FidelityFX SDK),
   Intel's XeGTAO and CDRIN's SSRT3 (the ambient occlusion), Playdead's (the temporal anti-aliasing),
   MJP's BakingLab (the ACES fit), Embark Studios' kajiya (Somewhat Boring Display Transform), Tomasz
   Stachowiak's Tony McMapface (its lookup function) and ray march (the screen-space reflections),
   Tailwind Labs' (a colour palette of bevy_color's that nothing uses) and the W3C's (the names of the
   keys and the mouse cursors). Then SMAA and mikktspace, credited (their licences ask for no notice in a
   binary), and AgX, whose code is in the exe with no licence found ("What Bevy carries from other
   projects" below);
5. **the Rust standard library and the toolchain's runtime**: a paragraph on the standard library (MIT OR
   Apache-2.0, its own notices in the toolchain's `share/doc/rust/COPYRIGHT-library.html`), then the
   target's: for **GNU**, GCC's runtime library (GPL-3.0-or-later with the GCC Runtime Library Exception
   3.1, which asks for no notice) and the MinGW-w64 runtime, whose `COPYING.MinGW-w64-runtime.txt`
   (MinGW-w64 v14.0.0, `tools/package/notices/mingw_w64_runtime.hbs`) asks to go with every program
   linked with it; for **MSVC**, a line saying the static C runtime is Microsoft's, under the Visual
   Studio and Windows SDK terms.

### How it is made

* **cargo-about 0.9.3** (Embark Studios), installed once on the machine that packs:

  ```
  cargo install cargo-about --locked --features cli --version 0.9.3
  ```

  Its binary needs the `cli` feature (without it, cargo builds the library and installs nothing).
  package.ps1 stops, with this command, when cargo-about is missing or another version: the licence scan
  and the template data are cargo-about's, so another version can write another file.
* **`tools/package/about.toml`**: `accepted`, the licences a crate may be used under, in order of
  preference (no copyleft one); build and dev dependencies left out; Reloaded's own crate left out
  (`private.ignore`, with `publish = false` in viewer/Cargo.toml, which nothing else reads); and the
  clarifications below.
* **`tools/package/notices/`**, the handlebars templates: `x86_64-pc-windows-gnu.hbs` and
  `x86_64-pc-windows-msvc.hbs`, one per target, which package.ps1 picks by name; `notices.hbs`, the body
  both share (parts 1 to 3, part 4's heading and the standard library's paragraph);
  `bevy_third_party.hbs`, part 4; and the two licence files word for word. Triple braces throughout:
  the output is plain text, so nothing is HTML-escaped.
* The command package.ps1 runs (from `viewer\`, with full paths, writing into cargo's target folder);
  by hand, from the repository's root in PowerShell, for the GNU target, with the file outside the
  repository:

  ```
  cargo about --color never generate --locked --fail -c tools/package/about.toml -m viewer/Cargo.toml --target x86_64-pc-windows-gnu -n x86_64-pc-windows-gnu -o "$env:TEMP\THIRD-PARTY-NOTICES.txt" tools/package/notices
  ```

  then it rewrites the file with Windows line ends (the zip's other text files have them; the templates'
  and the crates' licence files mix both), in UTF-8 without a byte-order mark, as cargo-about wrote it.
  The file goes in cargo's target folder, and the zip takes it from there. It takes from a few seconds to
  under a minute (the scan reads every file of every crate) and gives the same file every time: two runs
  compared byte for byte, and templates with Windows line ends (a checkout's, with `core.autocrlf`) give
  the same file as with Unix ones once package.ps1 has rewritten the line ends.
* package.ps1 stops when cargo-about exits with an error **or writes anything to its error stream**,
  which it does only to warn: a licence `accepted` doesn't list ("failed to satisfy license
  requirements", naming the crate), a crate with no licence it can read (`--fail`), a clarification whose
  file no longer has its checksum, a crate about.toml names that isn't in the build. Any of those would
  leave a crate's terms out of the notices or wrong.
* cargo-about reads the crates through `cargo metadata`, which wants every crate of `Cargo.lock`
  downloaded, the other platforms' too, where a build downloads only its own: on a fresh machine the
  first run downloads them (hence `--locked`, not `--frozen` or `--offline`).
* **For the release workflow (#766, not landed):** the job runs package.ps1, which makes the notices in
  the same run as the build, from the same `Cargo.lock`; it needs cargo-about installed first (the
  command above, about 2 minutes, or a cached `~/.cargo/bin/cargo-about.exe`).

### When it needs a person

The file is made at every package; nothing to commit or regenerate by hand. A change in the crates can
stop package.ps1, and then:

* **a licence `accepted` doesn't list**: read the crate's licence. A permissive one (a BSD, ISC, Zlib or
  Unicode variant) goes in `accepted`; where it goes in the order matters only to a crate that offers a
  choice. One that asks for more than a notice (MPL-2.0's source for the files it covers, LGPL, GPL) is
  the product owner's decision before the release: never add it to make the warning go away.
* **a clarification's file changed** (a crate's new version: "failed to validate all files specified in
  clarification"): check the new file still says what the clarification says, and put its SHA-256 in
  about.toml: `(Get-FileHash -Algorithm SHA256 <file>).Hash.ToLower()` for a whole file. Get-FileHash
  can't hash part of a file, and cargo-about 0.9.3's own `clarify --subsections` can't either: it keeps
  one `!` of its `!!` separator on the end text (`clarify.rs`, `&s[pos + 1..]`), so it never finds it.
  For a part (lewton's, cut by `end`), these lines give the hash cargo-about checks, that of the text
  from `start` (or the file's top) to the end of the `end` text, as UTF-8 (they give lewton's checksum):

  ```
  $t = [IO.File]::ReadAllText('<file>'); $e = "OTHER DEALINGS IN THE`nSOFTWARE."
  $part = $t.Substring(0, $t.IndexOf($e, [StringComparison]::Ordinal) + $e.Length)
  -join ([Security.Cryptography.SHA256]::Create().ComputeHash([Text.Encoding]::UTF8.GetBytes($part)) | ForEach-Object { $_.ToString('x2') })
  ```

  (with a `start`, the part begins at `$t.IndexOf(<start>)` instead of 0).
* **any change to `Cargo.lock`**: a clarification holds for every version of its crate, and its `license`
  replaces what the crate's Cargo.toml says. A new version whose files keep their checksum but whose
  licence changed would go in under the old expression with no warning, so compare each clarified
  crate's `license` (`cargo metadata --format-version 1 --manifest-path viewer/Cargo.toml`, its
  `packages`) with about.toml's. At this commit they are the same but for gilrs's and regex-syntax's,
  which about.toml extends on purpose (`AND Zlib`, `AND Unicode-DFS-2016`; gilrs's Cargo.toml writes
  `Apache-2.0/MIT`).
* **a crate about.toml names left the build** ("config found for a crate not present in the graph"):
  remove its clarification.
* **an upgrade of Bevy**: check its default font is still Fira Mono in bevy_text, and its licence file
  at that version (`fira_mono_license.hbs`, and the version named in `notices.hbs`). Search the new
  version's crates (each in its own folder of cargo's registry, `bevy_*-<version>\src`, .wgsl and .rs
  files) for `Redistributions in binary form`, `Copyright`, `licen`, `based on`, `ported from`,
  `adapted from`, `copied from`, `taken from` and a `By <name>` credit, and check what they name against
  part 4 ("What Bevy carries from other projects" below): a new piece needs its licence read, and its
  notice in `bevy_third_party.hbs` if it asks for one in a binary. Check viewer/Cargo.toml's list of
  Bevy's features against the new version's `default` (all of it but `tonemapping_luts`), and that no
  camera asks for a tone mapping with a table: Bevy logs "... tonemapping requires the
  `tonemapping_luts` feature" for one, and it draws magenta.
* **another MinGW-w64** (another GNU toolchain than WinLibs' GCC 16.2.0 with MinGW-w64 14.0.0): its
  `COPYING.MinGW-w64-runtime.txt` against `mingw_w64_runtime.hbs`.
* **another cargo-about**: `AboutVersion` in package.ps1 and the commands here; make both targets'
  files with both versions and compare them.

### The clarifications (`tools/package/about.toml`)

A clarification gives a crate's licence and its licence files by path and SHA-256; the crate is then
read from those files alone. Each fixes what the scan misses (checked by reading each crate's files,
2026-12-19):

| Crates | Why |
|---|---|
| windows-rs's 13 (windows, windows-core, windows-sys, windows-targets ... in every version in the lock) | their files are `license-mit` and `license-apache-2.0`, which the scan's file patterns don't match: without this the notices had MIT's standard text, without "Copyright (c) Microsoft Corporation." (windows_x86_64_gnu and windows_x86_64_msvc are left out, as each is in one target's build only: a clarification for a crate not in the build warns) |
| dpi | its MIT file is libm's notice, for the code it takes from libm, read at 0.76 confidence, under the scan's 0.8 |
| libm | one file with the MIT licence, the Apache-2.0 text and the copyrights of the code it ports from musl and CORE-MATH (and the Sun, FreeBSD, Cephes and Arm authors musl names) |
| lewton | both licences in one file: its MIT part, up to the MIT text's end |
| glam | its code ported from DirectXMath, Realtime Math and GLM, whose MIT notices are in `ATTRIBUTION.md` |
| gilrs | it builds SDL_GameControllerDB's mappings into the exe (build.rs, `src/mapping`), under zlib (`SDL_GameControllerDB/LICENSE`): added as `AND Zlib` |
| regex-syntax | its Unicode tables come with the Unicode data licence (`src/unicode_tables/LICENSE-UNICODE`): added as `AND Unicode-DFS-2016` |
| blake3 | its files are `LICENSE_A2`, `LICENSE_A2LLVM` and `LICENSE_CC0`, which the scan doesn't take: without this the notices had Apache-2.0's standard text, without "Copyright 2019 Jack O'Connor and Samuel Neves" (#817's review) |
| moxcms, pxfm | each source file starts with the whole BSD licence, which the scan took for licence texts: 27 of their .rs files went in whole. Their `LICENSE.md` alone |

### The licences in the build (#817's review)

At this commit's `Cargo.lock`, the GNU target's 321 crates are used under MIT (296), Apache-2.0 (14:
accesskit_winit, approx, blake3, codespan-reporting, constant_time_eq, cpal, dpi, glutin_wgl_sys, hound,
ktx2, self_cell, spirv, unicode-linebreak, winit), Zlib (6: bevy_mikktspace, const_panic, foldhash,
gilrs, slotmap, typewit), BSD-3-Clause (3: moxcms, ogg, pxfm), MIT-0 (3), CC0-1.0, ISC (libloading),
Unicode-3.0 (unicode-ident) and Unicode-DFS-2016 (regex-syntax); five are under two at once (dpi:
Apache-2.0 and MIT; bevy_mikktspace and gilrs: Zlib and MIT; unicode-ident and regex-syntax: their
Unicode licence and MIT). The MSVC target's 320 are the same less windows_x86_64_gnu and
winapi-x86_64-pc-windows-gnu, plus windows_x86_64_msvc (all MIT). The notices' own count in part 2 is
higher (MIT 304): cargo-about counts a crate once per text, and a few carry two different notices under
one licence (tracing-core's own and the spin code's it includes, glam's and its ports', rfd's two).
Every crate states a licence. None is under the MPL-2.0, the LGPL or the GPL alone. The crates whose
licence isn't MIT, Apache-2.0, a BSD, ISC, Zlib, Unicode or OFL:

* encase, encase_derive, encase_derive_impl: **MIT-0** (MIT No Attribution: no condition at all);
* hexf-parse: **CC0-1.0** (a public-domain dedication: no condition);
* blake3 (CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception) and constant_time_eq (CC0-1.0 OR
  MIT-0 OR Apache-2.0): used under Apache-2.0;
* self_cell (**Apache-2.0 OR GPL-2.0-only**): used under Apache-2.0; the GPL is only the other choice;
* aho-corasick, byteorder, byteorder-lite, memchr, termcolor, winapi-util (Unlicense OR MIT) and adler2
  (0BSD OR MIT OR Apache-2.0): used under MIT.

Outside the crates: GCC's runtime library is GPL-3.0-or-later WITH GCC-exception-3.1 (the exception lets a
program linked with it be distributed under the program's own terms when its code was compiled by GCC or
by a compiler not based on GCC, as rustc's LLVM is, and asks for no notice), and the MinGW-w64 runtime is
under its own BSD-style licence with the notices its file lists (getopt's ISC-style one, the NetBSD
Foundation's BSD-2-Clause, gdtoa's (Lucent), Sun's, musl's MIT, and a note on the Cephes code), all
carried word for word. The LGPL that file names is for some header and IDL files MinGW-w64 imported from
Wine; this build compiles no C against them (its only C or assembly is blake3's four `.S` files, which
include no header). The font is OFL-1.1.

### What Bevy carries from other projects (#817's review)

cargo-about reads crates' licence files, not their sources, and Bevy's crates carry work of other
projects inside their sources, mostly shaders that the exe holds as text. The build's 47 Bevy crates
(0.16.1, bevy_color 0.16.2) were searched (each crate's own folder in cargo's registry, `src`, .wgsl and
.rs files) for `Redistributions in binary form`, `Copyright`, `licen`, `MIT`, `Apache`, `BSD`, `zlib`,
`public domain`, `based on`, `ported from`, `adapted from`, `copied from`, `taken from`, `derived from`,
`inspired by`, `originally`, `credit` and a `By <name>` credit, every hit read, and each upstream's
licence read in its repository (at the commit Bevy names, where it names one), 2026-12-19:

| What | Where in Bevy | From, and its licence | In the notices |
|---|---|---|---|
| Precomputed Atmospheric Scattering | bevy_pbr `src/atmosphere/bruneton_functions.wgsl` | Eric Bruneton's code (2017) and the INRIA original (2008): BSD-3-Clause, both notices in the file | part 4, both notices |
| Robust Contrast Adaptive Sharpening | bevy_core_pipeline `src/contrast_adaptive_sharpening/robust_contrast_adaptive_sharpening.wgsl` | AMD's FidelityFX Super Resolution 2 (`ffx_fsr1.h` at ea97a11): MIT, its notice in the file | part 4 |
| Single Pass Downsampler | bevy_core_pipeline `src/experimental/mip_generation/downsample_depth.wgsl` | AMD's FidelityFX SDK, SPD 2.1 (d7531ae): MIT (the SDK's `LICENSE.txt`) | part 4 |
| XeGTAO | bevy_pbr `src/ssao/ssao.wgsl` | Intel's XeGTAO 1.30 (0d177ce): MIT | part 4 |
| SSRT3 | bevy_pbr `src/ssao/ssao.wgsl` | CDRIN's SSRT3: MIT | part 4 |
| temporal reprojection | bevy_core_pipeline `src/taa/taa.wgsl` (three functions) | Playdead's `temporal`: MIT | part 4 |
| the ACES fit | bevy_core_pipeline `src/tonemapping/tonemapping_shared.wgsl` | Stephen Hill's fit as MJP's BakingLab has it: MIT | part 4 |
| Somewhat Boring Display Transform | the same file | Tomasz Stachowiak's `neutral_tonemap`, from kajiya's `assets/shaders/inc/tonemap.hlsl` (Embark Studios; Bevy's port keeps its HLSL `#if 0` branch): MIT OR Apache-2.0 | part 4, kajiya's MIT licence |
| Tony McMapface's lookup | the same file (the function; its table is left out, below) | Tomasz Stachowiak's tony-mc-mapface (909e51c): MIT OR Apache-2.0 | part 4, its MIT licence |
| the screen-space reflections' ray march | bevy_pbr `src/ssr/raymarch.wgsl` | Tomasz Stachowiak's `raymarch.hlsl` gist: MIT OR Apache-2.0, the notice in the file | part 4, the notice and MIT's text |
| Tailwind's colours | bevy_color `src/palettes/tailwind.rs` | Tailwind CSS 3.4.1: MIT, its notice in the file | part 4. Nothing uses them, so none is in the exe (constants go in only where used) |
| the names of the keys and the cursors | bevy_input `src/keyboard.rs`, bevy_window `src/system_cursor.rs` | two W3C specifications, through winit and cursor-icon: the W3C licence and short notices, in the files | part 4, both files' notices |
| SMAA | bevy_core_pipeline `src/smaa/` (the shader and its two tables) | Jorge Jimenez and others: MIT with "no requirement that the copyright notice and permission be included in binary distributions" | part 4, a credit |
| mikktspace | bevy_mikktspace `src/generated.rs` | Morten S. Mikkelsen's C: zlib, which asks for no notice in a binary | part 2 (the crate's Zlib) and a credit in part 4 |
| AgX | bevy_core_pipeline `src/tonemapping/tonemapping_shared.wgsl` | a port of Liam Collod's AgXc (`obs/obs-script/AgX.hlsl`, MrLixm/AgXc), after Troy Sobotka's AgX: **no licence found** in either repository (AgXc at 898198e and now, sobotka/AgX, AgX-S2O3), nor in Bevy's pull request that brought it (#7594) | part 4, a credit that says so. In the exe as shader text whatever the cameras use |
| the AgX and Blender Filmic tables | bevy_core_pipeline `src/tonemapping/luts/` | AgX's; Blender's Filmic, whose colour configuration names an `ocio-license.txt` that Blender's repository doesn't have at v2.80, v2.93.0, v3.0.0 or v3.6.0: **no licence found** | left out of the exe (below) |
| Tony McMapface's table | the same folder | tony-mc-mapface: MIT OR Apache-2.0 | left out with the other two (the same feature) |

Read and left out: references to papers, talks and blog posts for an idea or a formula (the temporal
anti-aliasing's, the capsule and torus meshes', parallax mapping's, the gizmos' lines, cone culling,
Blender's compositor formulas for the colour grading, a serde helper from a GitHub comment): no code of
theirs to carry. bevy_render's GPU profiling code copied from wgpu-profiler is behind its
`tracing-tracy` feature, which isn't on. Bevy's examples and tests aren't built into the exe. A
mention of a crate in the build (offset-allocator, glam) is covered by that crate's licence in part 2.
Checked in the debug `bf_play.exe`: every shader above is in it as text (its notice or credit line
found in the exe's bytes), and no Tailwind colour name.

### The tone-mapping tables left out (#817)

Bevy's `tonemapping_luts` feature, one of its default features, builds three lookup tables into the exe
(bevy_core_pipeline `src/tonemapping/luts/`): Tony McMapface's, AgX's and Blender's Filmic, the last two
with no licence found (above). The product owner's decision (2026-12-19): leave the feature out.
viewer/Cargo.toml lists Bevy 0.16.1's default features by hand, less that one, plus `ktx2` and `zstd`,
which it turned on besides the tables: `cargo tree -e normal --target x86_64-pc-windows-gnu` with
features shows the same 321 crates before and after, and only `tonemapping_luts` gone (from bevy,
bevy_internal and bevy_core_pipeline; bevy's `default` too). The exe no longer holds the tables' 680,955
bytes (the three .ktx2 files; `luts/info.txt` beside them says where each came from): the debug
`bf_play.exe` has two KTX2 images where it had five, SMAA's two left.

Without the tables Bevy puts a one-pixel magenta placeholder in their place, and a camera that asks for
Tony McMapface, AgX or Blender's Filmic draws magenta and logs "TonyMcMapFace tonemapping requires the
`tonemapping_luts` feature" (or AgX's, BlenderFilmic's). The cameras:

* **bf_play and bf_level**: none asks for one. The main camera (play.rs, the level's and the test
  floor's), the thumbnails' (play_thumbs.rs) and bf_level's take `level_scene::console_look()`,
  Tonemapping::None; the heat vision's (play_vengar.rs) has None of its own; the 2D cameras (the menus,
  the briefing, the demos launcher, the test world's) have None as Bevy requires it of a Camera2d. A
  camera with None still has the AgX table bound (Bevy's `get_lut_bindings`), now the placeholder, but
  its shader never reads it.
* **bf_viewer and glb_viewer** (developer tools, not in the zip) had Bevy's default for a Camera3d, Tony
  McMapface. They now ask for Somewhat Boring Display Transform (`CAMERA_TONEMAPPING` in each), which
  needs no table and, of the tone mappings that need none, came closest to Tony McMapface (measured
  with the tables still on): on bf_viewer's first frame of Brutus (`BF_FRAMES=1 BF_NO_HUD=1`, the
  pixels that don't vary between runs) 0.66 levels in 255 off on average, against 3.6 for
  ReinhardLuminance, 3.7 for Reinhard, 5.7 for ACES and 6.6 for None; on glb_viewer's Brutus (his first
  pose, the animation paused by a hook made for the measurement and removed) 2.6 rms with 99.9% of the
  pixels within 6 levels, against None's 2.3 rms and 30 levels at 99.9% (None clips the highlights)
  and Reinhard's 4.0 rms. To the eye the two pictures are the same; it is a change all the same, as no
  tone mapping without a table is Tony McMapface.

### Not covered

* Notices inside the source files of crates other than Bevy's: cargo-about takes whole licence files
  only, and part 4 comes from reading Bevy's crates (the sweep above), not the other crates' sources.
  winit and cursor-icon carry the same W3C notices as bevy_input and bevy_window (part 4 has them).
* The Rust standard library's own dependencies one by one: the paragraph points to the toolchain's
  `COPYRIGHT-library.html` (1.4 MB, every platform's) instead of copying it.
* Licence files the crates keep for their tests or documentation (crossbeam-channel's
  `LICENSE-THIRD-PARTY`, for its tests ported from Go; ttf-parser's and fontdb's test fonts; winit's
  and petgraph's pictures; cosmic-text's fonts, which it doesn't build in): none of that is in the exe.
* The MSVC file is made and read here, but no MSVC build exists yet (no MSVC linker on this machine):
  #766's first package is the first exe it goes with.

### How it was checked

#817's branch (GNU toolchain, build slot 1):

* MinGW-w64's and GCC's code in a GNU exe: `nm` on the debug `bf_play.exe` (its symbols are kept) lists
  libgcc's unwinder (`_Unwind_RaiseException` ...) and integer helpers (`__udivti3`, `___chkstk_ms`),
  MinGW-w64's start-up (`__tmainCRTStartup`, `_pei386_runtime_relocator`), TLS callbacks and math
  (libmingwex's `acos`, `exp2`, `log1p` ...), and no `pthread_*`: winpthreads is on the link line but
  none of its code is used. The release exe is stripped, so it was read in the debug one.
* Both targets' files made with the command above: no warning; 321 and 320 crates, each list the same as
  `cargo tree -e normal --target <target>`; 137 licence texts; no text taken from a source file after
  the moxcms and pxfm clarifications; every clarified crate under its file (Microsoft's copyright, the
  libm and musl copyrights, glam's three ports, Sam Lantinga's zlib notice, the Unicode licence). Two runs
  byte for byte the same.
* `rustc --print link-args` for the GNU target: `-lgcc_eh`, `-l:libpthread.a`, `-lmingw32`, `-lmingwex`,
  `-lmsvcrt` ... (the `nm` above shows what of them is used).
* `tools/package.ps1` end to end (GNU toolchain, release build): the notices written before the build
  (317,096 bytes, 321 crates), then the zip, `BruteForceReloaded-v0.1.0-windows-x64.zip`, 32,621,677
  bytes (31.1 MB), with the five files: `BruteForceReloaded.exe` 96,292,352 bytes, `README.txt` 6,925,
  `LICENSE.txt` 1,083, `CHANGELOG.md` 7,436, `THIRD-PARTY-NOTICES.txt` 317,096. Unzipped: the notices
  have Windows line ends only (6,685 lines), no byte-order mark, 20 characters outside ASCII (copyright
  signs, and a name with Polish letters), and the same text as cargo-about's own output but for line
  ends.
* With libm's clarification checksum changed by hand, package.ps1 stopped before the build with
  cargo-about's warning ("failed to validate all files specified in clarification for crate libm") and
  made no zip.
* The templates and about.toml with Windows line ends, as a Windows checkout has them: the same file.
* `cargo build --bins` (with `publish = false` in viewer/Cargo.toml): no warning.

#817's review round (2026-12-19, build slot 1, with main merged at 9fa2c61b), every run of Reloaded with
`BF_MUTE=1 BF_BACKGROUND=1`:

* Both targets' files made with the command above (`-o` in a scratch folder): no warning; 321 and 320
  crates as before; blake3 under its own `LICENSE_A2`, with "Copyright 2019 Jack O'Connor and Samuel
  Neves"; part 4 rendered exactly as `bevy_third_party.hbs` has it, in both. Part 4 was put together by
  a script from the Bevy crates' files (their comment marks taken off) and the licence files fetched from
  each project's repository, then read through.
* `tools/package.ps1` end to end (GNU toolchain, release build, the feature left out): the notices
  written before the build (355,928 bytes, 321 crates), then the zip, 32,072,473 bytes (30.6 MB), with
  the five files: `BruteForceReloaded.exe` 95,559,680 bytes, `README.txt` 7,201, `LICENSE.txt` 1,083,
  `CHANGELOG.md` 7,464, `THIRD-PARTY-NOTICES.txt` 355,928. Unzipped: the notices have Windows line ends
  only (7,433 lines), no byte-order mark, and part 4 in them; the characters outside ASCII are the
  copyright and registered signs, the curly quotes of AMD's FidelityFX SDK licence and a name with
  Polish letters.
* The exe's bytes (the debug `bf_play.exe`, against the same tree built with the tables on, and the
  zip's release exe): two KTX2 images where there were five; every part 4 shader's notice or credit
  line still in it; no Tailwind colour name; Bevy's "tonemapping requires the `tonemapping_luts`
  feature" text now in it, and in none of the runs' logs below.
* Captures, this branch's debug `bf_play.exe` against main's (`bf_main/bf_play_107f46d.exe`), compared
  with `tools/capture_diff.py frames` and pixel by pixel:
  * the front end (`BF_MENU_PRESS="a@0.5;down@1.0;down@1.5;down@2.0;a@2.5;down@3.5;down@4.0;down@4.5"
    BF_MENU_FRAMES=90`: the main menu, down to OPTIONS and into its AUDIO rows): 90 frames, none differs;
  * the title and the demos launcher (`BF_MENU_SCREEN=title` and `demos`, `BF_MENU_SHOT_FRAME=150`): the
    launcher the same; the title the same in a pair of runs, where START's echo, which moves from one run
    to the next in either build, stood in the same place;
  * the campaign path through the briefing into the first map (menu.md's recipe with `start@30.0` added,
    `BF_MENU_FRAMES=700 BF_CAPTURE_FRAMES=45`): the menus' 493 frames and the briefing's 3,436 the same
    (the loading screen's frames after them vary in number from run to run, as the reading takes real
    time); of the map's 45, two differ by one pixel each (frame 23 at (1062, 570) by 11 levels, frame 29
    at (844, 398) by 1), each on the edge where two polygons meet. Main's exe run twice gives the same
    frames, and this tree built with the tables on gives main's frames exactly, so the feature change is
    what moves them, though no camera there reads a table. Giving the game's images the asset indices
    they had (two images added after Bevy's plugins, a hook made for the test and removed) didn't change
    them. Not traced further; a guess: the order Bevy draws two meshes in where their depths tie, which
    can follow the GPU resources made before them;
  * sdm_e34 with `BF_TEST_GOTO=0,0,0,-20 BF_TEST_FIRE=1` (the shots and their impacts), 200 frames, and
    `--test`, 150 frames: none differs.
* bf_viewer (`BF_FRAMES=1 BF_NO_HUD=1`) and glb_viewer (`BF_SCREENSHOT`) with the tables out, their
  windows hidden by a hook made for the check and removed: Brutus as before, no magenta, no error in
  their logs.
* `cargo build --bins`: no warning. `cargo test --lib`: 264 passed, 2 ignored, as before the change.
