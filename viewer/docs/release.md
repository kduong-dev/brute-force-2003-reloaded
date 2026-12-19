# The release: the zip, the exe, the version and the log (#765, of the release epic #44)

`tools/package.ps1` (the zip), `tools/package/README.txt` (the player's README), `viewer/Cargo.toml`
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

The zip, `BruteForceReloaded-v0.1.0-windows-x64.zip`, holds one folder and four files, and none of the
game's:

```
BruteForceReloaded\
  BruteForceReloaded.exe   bf_play.exe, named for the project when it is packed
  README.txt               the player's README: what Reloaded needs, the quick start, the movies, the
                           controls, where things are kept, how to report a bug
  LICENSE.txt              the project's MIT licence (LICENSE)
  CHANGELOG.md             the release notes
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
2. checks that `tools/package/README.txt`, `LICENSE` and `CHANGELOG.md` are there;
3. builds `cargo build --release --locked --bin bf_play` (`-Target` adds `--target`: a Windows x64 one,
   `x86_64-pc-windows-msvc` or `-gnu`), and takes the exe's path from cargo's JSON messages;
4. checks the exe is a Windows program, not a console one (the PE optional header's Subsystem is 2,
   `IMAGE_SUBSYSTEM_WINDOWS_GUI`);
5. reads the exe's imports (the import and delay-load directories' DLL names), prints them, and fails if
   one says the C runtime is linked as DLLs: the Visual C++ runtime's `VCRUNTIME*` and `MSVCP*` (the
   Visual C++ Redistributable's, which a fresh Windows doesn't have), the Universal CRT's
   `api-ms-win-crt-*` sets (Windows 10 and 11 have those, but an exe imports them only with the dynamic
   MSVC C runtime, `VCRUNTIME140.dll` with them: the static one is off; #765's review), or MinGW's
   `libgcc_s*`, `libwinpthread*` or `libstdc++*`. **For the release workflow (#766):** a `RUSTFLAGS`
   variable set in CI replaces the `.cargo/config.toml`'s `+crt-static` (cargo takes one or the other),
   and this check is what stops that exe; keep `RUSTFLAGS` unset there, or put
   `-C target-feature=+crt-static` in it;
6. writes the zip with .NET's `ZipArchive`, each file as `BruteForceReloaded/<name>` (forward slashes:
   Windows PowerShell 5.1's `Compress-Archive` writes backslashes, which other unzippers keep in the name);
7. reads the zip back and fails unless it holds exactly the four files; prints them, the zip's size and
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
  runtime (step 5 above). Not built here: this machine has no MSVC linker (no Visual Studio), so CI is
  its first build.
* **GNU** (`x86_64-pc-windows-gnu`, the developers' toolchain here and every build slot's): nothing to
  do. Rust links mingw's runtime pieces (libgcc_eh, libpthread) statically, and the exe imports only
  Windows' own DLLs, `msvcrt.dll` among them (checked with `objdump -p`: "How it was checked"). The
  config's MSVC table doesn't touch a GNU build, so the dev builds and their sccache keys are as before.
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
  (`%APPDATA%\BruteForceReloaded\`);
* the file opened is kept for the pages that send the player to what Reloaded said (`said_where`, #833):
  the first-run setup's and the import's words for an error Reloaded didn't expect say "said in
  logs\latest.log beside bf_play.exe" (the file the run opened, `latest-<pid>.log` included, beside the
  exe by the exe's own name, or its whole path under `%LOCALAPPDATA%`) where a debug build says "on the
  console", and nothing of where when a release run has no log file ([setup.md](setup.md), "An error
  Reloaded didn't expect").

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
