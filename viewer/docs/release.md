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
the release workflow's (`.github/workflows/release.yml`, #766, "CI and the release workflow" below),
and the release notes are `CHANGELOG.md` (#767, "The changelog" below).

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
* The free space the player's README (`tools/package/README.txt`) and the repository's `README.md`
  ask for, **about 3.4 GB**, is the setup's first page's figure (#846), which is computed
  (`play_setup.rs` `welcome`): the PAL disc's files (`import.rs` `KNOWN`, 1,169,186,390 bytes) plus
  the planned room for the movies and the launcher (`MOVIES_BYTES` 1.60 GB, `DEMOS_BYTES` 0.64 GB),
  3,409,186,390 bytes in all, said to a tenth ([setup.md](setup.md)). The exe (about 0.1 GB) isn't
  in the sum: it is already on the drive when the setup says it, and the game's folder may be on
  another. Change the two READMEs when the sum changes.
* Start `BruteForceReloaded.exe`: no console window opens, only the game's, titled **Brute Force
  Reloaded**. The exe isn't signed, so SmartScreen may stop it the first time ("More info", then "Run
  anyway"). It needs a DirectX 12 or Vulkan GPU with at least 1 GB of video memory (an estimate;
  2 GB is recommended: [gpu-failure.md](gpu-failure.md)).
* The first run has no game files: the first-run setup's pages take the player from the disc image to
  the game ([setup.md](setup.md); import.md). Their bottom-right corner says the version, **v0.1.0
  (alpha)**; so does the title screen's, under the copyright line.
* The log, for bug reports: `logs\latest.log` beside the exe, and the run before's in
  `logs\previous.log` ("The log" below) when the last log could be moved. Concurrent copies
  and copies whose last log is held by another program use `logs\latest-<pid>.log`,
  with a number added if that name already exists.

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
   `IMAGE_SUBSYSTEM_WINDOWS_GUI`), and that its manifest asks for Windows' segment heap ("The manifest"
   below);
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
* Bevy's default features listed by hand, all but `tonemapping_luts` (#817) and
  `bevy_mesh_picking_backend` (#839): the three tone-mapping lookup tables aren't built into the exe
  ("The tone-mapping tables left out" below), nor bevy_picking's mesh ray cast, whose triangle test is
  Scratchapixel's GPL-3.0 code ("Not covered"). It is the dependency's setting, so every build has it,
  debug ones too.
* No icon (build.rs): the exe's icon is the game's splash_screen picture (play/README.md, "The exe's and
  the window's icon"), and a release carries none of the game's files, so a release build leaves it out
  whether `decompiled/` is there or not: a package made here and one made by CI on a machine without
  `decompiled/` are the same exe. The build script returns before it names `BF_DATA_DIR` (the picture's
  second place), so a release build doesn't depend on that variable either: packing with it set and
  without is one build, not two. Since #849 the window doesn't keep Windows' default icon for good:
  once the player's imported files are there, the picture is read from them at run time and becomes
  the window's, taskbar's and Alt-Tab's icon (play/README.md, "The icon from the player's own
  files"; `play_icon.rs`). An icon resource in the exe itself would need a picture the project owns
  (not decided).

### The manifest (`viewer/bf_play.manifest`, #1058)

bf_play's exe carries a manifest in every build, debug and release. Its one line that changes anything is
`heapType`: Windows' segment heap in place of the default one, without which the process is bigger after
every restart of a match ([testtools/memory.md](testtools/memory.md)). Windows 10 2004 and later read it;
an older Windows passes over it and keeps the default heap. The other two lines are MinGW's own manifest's,
which every development build had before: `asInvoker` (no administrator's rights asked for) and
`longPathAware` (paths over 260 characters, where the PC has them switched on). The release exe, an MSVC
build, had no manifest until then.

`viewer/build.rs` (`manifest`) has the linker put it in: MSVC's link.exe by `/MANIFEST:EMBED`, as rustc's
own build does for rustc.exe; a GNU one as the object MinGW's own manifest would come from. When it can't
(no `windres` on the PATH of a GNU build) the build warns and goes on, and `tools/package.ps1` stops a
release whose exe lacks it (step 5 above). `BF_MEM_LOG` says which heap a run has, and a unit test
(`the_exe_has_the_segment_heap`, `play_memory.rs`) fails in an exe without it: the tests' exe is linked as
bf_play's is. The MSVC way isn't built here (this machine has no MSVC linker): GitHub's run is its first
build, and its tests the first check of it.

In a target folder that another checkout built in last, cargo can take that one's build script output for
this one's, and the exe comes out without the manifest (seen on the development PC, whose worktrees share
their target folders): `touch viewer/build.rs` before a worktree's first build in one, as with `src/lib.rs`.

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

## CI and the release workflow (#766, of the release epic #44)

Two workflows in `.github/workflows/`, both on `windows-latest` with the **MSVC** toolchain of Rust 1.99.0
(`1.99.0-x86_64-pc-windows-msvc`: the release zip's target, whose static C runtime the repository's
`.cargo/config.toml` sets; no GNU `dlltool`, which fails on paths with spaces, and the standard
GitHub runners are free for a public repository).

**The Rust version** is pinned to 1.99.0, the one this project's PC builds and tests with. With `stable`,
the public 0.2.1 came out built by Rust 1.101.0 while its tickets had been tested on 1.99.0. To move to a
newer Rust, do it early in a release, never just before one: update the PC (`rustup update`), change the
version in `ci.yml` and `release.yml` (two lines each) and in this section and `building.md`, then build and
test as for any change.

### `ci.yml`

Every push to `main` or a release branch and every pull request, from `viewer/` (where cargo finds the
repository's `.cargo/config.toml`). A push or pull request that changes only documents (`*.md`) starts no
run: nothing compiled or tested here reads one.

The three checks below run side by side as jobs of their own (`build`, `clippy`, `tests`; #1005), each with
its own cache, and one that fails doesn't stop the others. Reloaded's own code is built unoptimised there
(`CARGO_PROFILE_DEV_OPT_LEVEL: '0'`, where the dev profile has 2), as the builds are thrown away; the crates
keep the profile's level. Measured on GitHub: with the crates cached, tests 3 min 49 s, build 3 min 15 s and
clippy 2 min 3 s, so a run takes about 4 minutes, where one job doing all three took 10 to 41. At opt-level 2
the tests alone took 8 min 5 s. With no cache (a new Rust version or changed crates) a run takes 20 to
25 minutes. That each check still fails its run was shown with a commit that had an unused function in
`glb_viewer` and a failing library test: `build` stopped on the first, `tests` on the second.

* `cargo build --bins --locked` with **no warnings**: the step adds `-D warnings` through
  `--config 'target.x86_64-pc-windows-msvc.rustflags=["-C", "target-feature=+crt-static", "-D",
  "warnings"]'` rather than a `RUSTFLAGS` variable, which would replace the config's `+crt-static`
  and turn the static C runtime off (cargo takes the variable or the config, never both); a warning
  fails the build. It builds for the host, which `rustup default` made
  `x86_64-pc-windows-msvc`, with no `--target`: with `--target`, build scripts compile for the host
  without the flags, so a warning in `viewer/build.rs` would pass. `Swatinem/rust-cache` keeps
  cargo's cache between runs, pinned to the commit v2 points to (`v2.9.3`) instead of a moving
  tag. The checkout sets `persist-credentials: false`;
* `cargo clippy --bins --locked -- -W clippy::all`, without `-D warnings` (it would stop clippy at the
  library's first lint, before it reached `bf_play`): **report-only at
  first** (`continue-on-error: true`): the lints show in the log (no problem matcher is
  registered, so they aren't annotations), and the step's failure doesn't fail the job until the
  code is cleaned up;
* `cargo test --locked --lib --bin bf_play` with the same `--config`, one command for both test
  targets: the tests that need no game data. (Two commands in one `pwsh` step would hide the first
  one's failure: GitHub's wrapper ends with `exit $LASTEXITCODE`, the second command's code.) The
  same flags as the build mean a warning in the tests' own code fails too. A fresh clone has no game
  data, and the tests that need it skip themselves (the suite passes on a checkout without
  `Brute Force/` or `decompiled/`, as the workflow's own checkout is; `build.rs` leaves the exe
  without its icon there).

### `release.yml`

On `push: tags: ['v*']` with `permissions: contents: write`, and as a manual **dry run**
(`workflow_dispatch`). The checkout is full history (`fetch-depth: 0`, for the ancestor check) and
sets `persist-credentials: false`. The tag check and the notes come first, before any build:

1. **the tag check** (first): the version is `viewer/Cargo.toml`'s (`cargo metadata`, as
   `package.ps1` reads it). On a tag push the tag must be `v` + that version, and the tagged commit
   must be an ancestor of `origin/main` (`git merge-base --is-ancestor`): a tag on an unmerged
   branch must not publish code, or Reloaded's update check would announce it to players. A manual
   run skips both checks and only reads the version. The event name, tag name and step outputs
   reach the scripts through `env:`, not inside the script text;
2. **the release notes**: the version's section of `CHANGELOG.md`, from `## [X.Y.Z] - YYYY-MM-DD`
   up to the next `## [` heading or link reference, with the heading line itself left out (the
   release title already names the version). The run fails when the version has no section, or an empty one
   (`The changelog`, below, says what a release's entry is). This and the tag check run before the
   build, so either fails in seconds;
3. the toolchain, MSVC at the pinned version; then **cargo-about 0.9.3** (the version `package.ps1` requires),
   built from source on every run with `cargo install cargo-about --locked --features cli --version
   0.9.3 --force`, with no cache: the job holds `contents: write`, so it must not run an exe a
   cache key could have had swapped by a run on `main`;
4. **the package**: `powershell -ExecutionPolicy Bypass -File tools/package.ps1 -OutDir
   <runner temp>\package -Target x86_64-pc-windows-msvc` (the script runs cargo in `viewer/`; the
   checkout on a runner has no `decompiled/`, so the release build has no icon either way). No
   `RUSTFLAGS` variable is set anywhere in the workflow: it would replace the config's
   `+crt-static`, and `package.ps1`'s imports check fails an exe that links the dynamic C runtime.
   The script's report lines are printed to the log, and its last line naming the zip is taken.
   **`SHA256SUMS.txt`** is written beside the zip in the runner's temp folder, `sha256sum`'s format:
   the zip's lower-case SHA-256, two spaces, the zip's file name, one line, UTF-8 without a
   byte-order mark, LF;
5. a **manual run** (`workflow_dispatch`) ends here: it uploads the zip, `SHA256SUMS.txt` and the
   notes as the workflow artifact `BruteForceReloaded-v<version>-dry-run` and publishes nothing;
6. a **tag push** runs `gh release create v<version> <zip> <SHA256SUMS.txt> --prerelease --title
   "Brute Force Reloaded v<version> (alpha)" --notes-file <notes>` with the run's token: the release
   is published at once (not a draft), a pre-release, with the zip and the checksums attached and
   the changelog section as its notes (the product owner's decisions on #44 and #766).

**A `v*` tag publishes at once**, so a test must never push one: the workflow is tested with the
manual dry run. Pushing the first tag is the product owner's call; `v0.1.0` was already
released by hand, so the workflow's first publish is the next version.

### The regression sweep

Before its tag, a release is compared with the last released version: the same scenes played in both
builds with the test hooks, their frames and state logs compared
([testtools/captures.md](testtools/captures.md): captures repeat exactly, so every difference is either
a change the release means to make or a new bug). GitHub can't do it, as the scenes need the game's
files. How much is played depends on the release:

| Release | What is compared |
|---|---|
| a fix release (`0.2.2`) | the areas its tickets touched, and the basics |
| a feature release (`0.3.0`) | everything: the campaign, combat, squad orders, vehicles, the HUD, matches with bots, every menu page, the map editor |
| an urgent fix (`hotfix/`) | the basics |

The basics: the game starts and every menu page opens, a campaign level, a deathmatch and a squad
deathmatch with bots play, and a map is made, saved, loaded and played in the editor.

* **Each difference is explained**, by the ticket that means it or as a bug. A bug found here is fixed
  or its change is left out of the release; the product owner decides on anything else.
* It is run on the release branch with every fix in it. After a later fix only the scenes that fix can
  reach are played again.
* The report is kept in `todo/v<X.Y.Z>-release/` (local only).
* The scenes are still chosen and scripted by the testers; one command for it is #1052.

### How a release is made

0. The regression sweep above has passed on the release branch, and so have the checks on it (CLAUDE.md,
   "Checks after a merge");
1. Bump `viewer/Cargo.toml`'s `version`; move `CHANGELOG.md`'s `## [Unreleased]` entries under
   `## [X.Y.Z] - <date>` and update the link references (`The changelog`, below). The root README
   names no version, so it needs no change; update the version's words if the stage changed;
2. merge to `main`. Note the product owner's yes to this version in `todo/release-yes.md`
   (`vX.Y.Z: yes, <date>, <their words>`): a hook blocks the tag's push without it
   (`.claude/hooks/guard_branches.py`, #1072). Then push the tag: `git tag vX.Y.Z` and
   `git push origin vX.Y.Z` (no manual release step after it);
3. watch the run: the tag check, the notes, the package and the publish. A tag that doesn't match
   the version, isn't on main, or has no changelog section fails before anything is published.

To try the workflow without publishing, run **Release** from the Actions tab (**Run workflow** on
`main`): the artifact holds what the release would carry.

## The log

`src/bin/play_release.rs` `start_log`, the first thing `main` does. In a release build on Windows:

* both standard handles (`SetStdHandle`, `STD_OUTPUT_HANDLE` and `STD_ERROR_HANDLE`) go to
  **`logs\latest.log` beside the exe**: Reloaded's own lines (`println!`, `eprintln!`), Bevy's log (its
  `LogPlugin` writes to stderr: the GPU, the window, warnings) and a panic's message. std looks the handle
  up at every write, so everything after the call lands there;
* the file starts with the version, UTC start time and process ID, for example
  `Brute Force Reloaded v0.1.0 (alpha): the log of a run started 2026-12-18 21:30:05 UTC (PID 1234)`;
  these identify the run for a bug report even when copies start in the same second;
* an inactive `latest.log` is renamed `logs\previous.log` (over the one before), so a crash's
  log survives one start after it. On Windows the open log omits `FILE_SHARE_DELETE`, so a
  concurrent copy cannot rename it. That copy writes `logs\latest-<pid>.log` beside it
  (`own_log`, the process's id). If the name exists from an earlier run with the same id, a
  numbered suffix is added. No log is opened over another (`create_new`). Per-copy logs remain
  until the player removes them. The same fallback applies when another program prevents the
  rename. On a quick restart the old process may still hold its log open, so `previous.log` can
  be older than the immediately preceding run. The first line identifies each file's run.
  #827 checked two and three simultaneous scratch runs, a held log, a crash and a reused ID.
  The copies kept their own logs, and the held log stayed in place;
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
  Reloaded didn't expect"). The editor's status line has less room and uses the short form, "see
  logs\latest.log" or "see latest.log in AppData" (`said_short`, #841, [editor.md](editor.md)).

**`--import` on a command prompt** is the exception (play_import.rs `console`, import.md): its lines are
for the console it was typed on. Its output and its errors each stay where the parent sends them when
that is a file or a pipe (`> out.txt`, `2> err.txt`, `| more`) and the parent launches the exe itself:
PowerShell's `Start-Process -RedirectStandardOutput` (`-RedirectStandardError` for the errors), or a
script that runs the exe. Redirecting doesn't work through cmd's `start`, which doesn't pass the
redirected handles on. The record is the v0.1.0 check in Windows Sandbox (#847):
`cmd /c start /wait BruteForceReloaded.exe --import <iso> > out.txt 2> err.txt` left both files empty
and the output went to the console; launched directly with `Start-Process -RedirectStandardOutput`,
stdout was 3,338 bytes and the exit code 0. The player's README promises no redirection, so its
`start /wait` line (below) is unaffected. A handle that isn't a file or a pipe goes to the parent's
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
* At each release: the version in `viewer/Cargo.toml` (the tag must match it, #766) and the changelog's
  entry and its date. The root README names no version, so a release doesn't change it.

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
   crates hold shaders written elsewhere, which the exe carries as source text (the plugins Reloaded
   adds build their shaders in whether a camera uses them or not), and some Rust (mikktspace's tangents,
   the names of the keys). Each one whose licence asks for a notice with a binary has it, word for word
   as Bevy reproduces it in its source or as the project's licence file has it (at the commit Bevy
   names, where it names one, or else as it was when Bevy took the code): Eric Bruneton's and INRIA's,
   and Epic Games' for Sébastien Hillaire's sky (the atmosphere), AMD's two (the sharpening, from
   FidelityFX Super Resolution 2; the depth downsampling, from the FidelityFX SDK), Simon Rodriguez's
   Rendu and Fyrox's (FXAA), Intel's XeGTAO and CDRIN's SSRT3 (the ambient occlusion), Playdead's and
   MJP's gist (the temporal anti-aliasing, whose shader the release exe leaves out), MJP's BakingLab
   (the ACES fit), Embark Studios' kajiya (Somewhat Boring Display Transform), Tomasz Stachowiak's Tony
   McMapface (its lookup function) and ray march (the screen-space reflections), MJP's shadow mapping
   sample (the thirteen-tap shadow filter, Ignacio Castaño's), Tailwind Labs' (a colour palette of
   bevy_color's that nothing uses) and the W3C's (the names of the keys and the mouse cursors). Then the
   credits: SMAA and mikktspace (their licences ask for no notice in a binary); Filament (the lighting)
   and the torus mesh (which the exe leaves out), under licences whose texts are in part 2; and, with no
   licence found, AgX, NVIDIA's FXAA 3.11 (with the notice its header has) and the parallax mapping,
   whose code is in the exe ("What Bevy carries from other projects" below);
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
* **For the release workflow (#766):** the job runs package.ps1, which makes the notices in
  the same run as the build, from the same `Cargo.lock`; it needs cargo-about installed first (the
  command above, about 2 minutes, or a cached `~/.cargo/bin/cargo-about.exe`, which `release.yml`
  keeps with `actions/cache`).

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
  from the file's top to the end of the first `end` text, as UTF-8 (they give lewton's checksum):

  ```
  $t = [Text.Encoding]::UTF8.GetString([IO.File]::ReadAllBytes('<file>')); $e = "OTHER DEALINGS IN THE`nSOFTWARE."
  $part = $t.Substring(0, $t.IndexOf($e, [StringComparison]::Ordinal) + $e.Length)
  -join ([Security.Cryptography.SHA256]::Create().ComputeHash([Text.Encoding]::UTF8.GetBytes($part)) | ForEach-Object { $_.ToString('x2') })
  ```

  With a `start`, the part runs from the first start text to the end of the first `end` text after it
  (cargo-about looks for the end from the start, and the length counts from there, not from the top):

  ```
  $s = $t.IndexOf('<start>', [StringComparison]::Ordinal)
  $part = $t.Substring($s, $t.IndexOf($e, $s, [StringComparison]::Ordinal) + $e.Length - $s)
  ```

  The file is read as bytes because cargo-about reads it whole (`std::fs::read_to_string`), a UTF-8
  byte-order mark included, and `[IO.File]::ReadAllText` drops the mark: for a file that starts with
  one, ReadAllText's text gives a hash cargo-about won't match. Get-FileHash hashes the bytes, mark and
  all, so a whole file's hash is right either way. (Checked on a test file with a mark, Windows line
  ends and both cuts against the same cut made in Python, 2026-12-19.)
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
  version's crates in the build (`cargo tree` lists them; each in its own folder of cargo's registry,
  .wgsl and .rs files under `src`), as "What Bevy carries from other projects" below did, from the
  repository's root:

  ```
  $f = Get-ChildItem "$env:USERPROFILE\.cargo\registry\src\*\bevy*-<version>\src" -Recurse -Include *.rs,*.wgsl
  $f | Select-String -Encoding utf8 -Pattern 'redistributions in binary form|copyright|licen[cs]|\bMIT\b|apache|\bBSD\b|\bzlib\b|public domain|based on|adapted from|copied from|taken from|inspired|\bcredit|\boriginal(ly)?\b|\bport(s|ed|ing)?\b|\btweak|\bcleaned\b|\bderived\b|\bderivative\b'
  $f | Select-String -Encoding utf8 -CaseSensitive -Pattern '\b[Bb]y [A-Z][a-z]+ [A-Z][a-z]+'
  $l = $f | Select-String -Encoding utf8 -Pattern 'https?://|www\.' | ForEach-Object { ($_.Path -replace '^.*\\(bevy[a-z0-9_]*)-[0-9][^\\]*\\', '$1\' -replace '\\', '/') + ': ' + $_.Line.Trim() } | Sort-Object -Unique -CaseSensitive
  Compare-Object -CaseSensitive (Get-Content -Encoding utf8 tools\package\bevy_links.txt) $l | Where-Object SideIndicator -eq '=>' | ForEach-Object InputObject
  ```

  The second line's words and the third's credit by name are read every time; the last two lines list
  the lines with a link (`https?://` or `www.`, any site) that `tools/package/bevy_links.txt` doesn't
  have, each as its crate's file and the line, without the version or the line number. A crate on a
  patch version of its own needs its folder added to the first line: for 0.16.1 that is
  `bevy_color-0.16.2\src`, and the two give the 47 crates of the build and 971 files: 932 lines of
  words, 22 credits by name and 852 different link lines, the stored list's own (each checked against a
  Python script's search: the same lines; with a line taken out of the stored list, the comparison names
  that line and no other). Read every hit and every new link (most are ordinary words, links to
  documentation, and Bevy's own), and check each piece of code from elsewhere, a shader or Rust (a mesh
  builder, say), against part 4: a new one needs its licence read where its code is, which for a
  tutorial or a gist can be the author's repository under a licence of its own (the capsule's is
  GPL-3.0, below) or the site's terms (LearnOpenGL's code samples are CC BY-NC 4.0), and its notice in
  `bevy_third_party.hbs` if the licence asks for one in a binary. One with no licence, or one that asks
  for more than a notice (GPL, a Creative Commons NC, ND or SA licence), is the product owner's decision
  before the release. Then write the new list over the old (UTF-8, no byte-order mark):
  `[IO.File]::WriteAllLines("$PWD\tools\package\bevy_links.txt", [string[]]$l)`. The first search,
  without the links and `original`, `port`, `tweak`, `cleaned` and `derived`, missed FXAA's credits (a
  gist link, "Cleaned version", "Tweaks by"); the second, with the code hosts' links only and
  `inspired by`, missed the UV sphere's ("Largely inspired from" songho.ca), LearnOpenGL's bloom and
  Catlike Coding's threshold (links to their articles). What of a piece the zip's exe holds is in the
  release build, not the debug one, which keeps code nothing calls: search the zip's exe for a line of a
  shader, and for Rust read the symbols of a release build that keeps them
  (`cargo rustc --release --bin bf_play -- -C strip=none` in `viewer\`, then `nm --demangle` on the
  exe), a type's own methods as well as its traits' (the sphere's `uv` and `ico` are its own: a count of
  `MeshBuilder::build` missed them). Check viewer/Cargo.toml's list of Bevy's features against the new
  version's `default` (all of it but `tonemapping_luts` and `bevy_mesh_picking_backend`), and that no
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
`inspired by`, `originally`, `credit` and a `By <name>` credit, and then, when a review found that this
had missed FXAA's credits, for every link to a code host (github.com, gist.github.com,
raw.githubusercontent.com, gitlab.com, bitbucket.org, shadertoy.com, sourceforge.net, codeberg.org,
godbolt.org, pastebin.com: 223 lines, 112 of them linking outside Bevy's own) and for `original`,
`port`, `tweak`, `cleaned` and `derived`: 1,166 lines in the 971 files. A second review found that this
still missed code whose source is named only in words or by a link to another kind of site: the UV
sphere's ("Largely inspired from" songho.ca), LearnOpenGL's bloom and Catlike Coding's soft threshold.
So the last search took `inspired` and every line with a link (`https?://` or `www.`), whatever the
site: 936 lines (852 different, linking 122 sites), every one read, with the code around each that could
be someone else's. The command under "When it needs a person" makes both: the words (932 lines, and 22
credits by name) and the list of the link lines, which `tools/package/bevy_links.txt` keeps so that an
upgrade reads only the links that are new. Every hit was read, and each upstream's licence read where
its code is (in its repository at the commit Bevy names, where it names one, or else as it was when Bevy
took the code; on its site for an article), 2026-12-19:

| What | Where in Bevy | From, and its licence | In the notices |
|---|---|---|---|
| Precomputed Atmospheric Scattering | bevy_pbr `src/atmosphere/bruneton_functions.wgsl` | Eric Bruneton's code (2017) and the INRIA original (2008): BSD-3-Clause, both notices in the file | part 4, both notices |
| the sky's multiple scattering and lookup-table mappings | bevy_pbr `src/atmosphere/` (`multiscattering_lut.wgsl`; `functions.wgsl`'s `unit_to_sub_uvs` and `sub_uvs_to_unit`) | Sébastien Hillaire's UnrealEngineSkyAtmosphere, the project accompanying his 2020 paper, which `atmosphere/mod.rs` links: MIT, "Copyright (c) 2020 Epic Games, Inc." Bevy's pass has its structure (64 threads, two shared arrays, the halving sums, the geometric series) and its two sub-UV formulas word for word | part 4 |
| a Shadertoy link in the atmosphere's documentation | bevy_pbr `src/atmosphere/mod.rs` (`slSXRW`, a link with no text that uses it) | **not read**: Shadertoy wouldn't give the shader to a script here | open ("Not covered") |
| Robust Contrast Adaptive Sharpening | bevy_core_pipeline `src/contrast_adaptive_sharpening/robust_contrast_adaptive_sharpening.wgsl` | AMD's FidelityFX Super Resolution 2 (`ffx_fsr1.h` at ea97a11): MIT, its notice in the file | part 4 |
| Single Pass Downsampler | bevy_core_pipeline `src/experimental/mip_generation/downsample_depth.wgsl` | AMD's FidelityFX SDK, SPD 2.1 (d7531ae): MIT (the SDK's `LICENSE.txt`) | part 4 |
| FXAA | bevy_core_pipeline `src/fxaa/fxaa.wgsl` (its plugin is always added) | a port of Simon Rodriguez's (kosua20) rewrite in Rendu (`fxaa.frag`, the same since 2021; MIT, 2017) with mrDIMAS's tweaks in Fyrox (`fxaa_fs.glsl` at 9897b38, the version of Bevy's port; MIT, whose LICENSE.md then named no holder): 46 of the shader's 59 comments are Fyrox's and 42 Rendu's. Both come from NVIDIA's FXAA 3.11 by Timothy Lottes, whose header (kosua20's gist is a copy) says "ALL RIGHTS RESERVED" and gives **no licence**; a search of NVIDIA's GitHub organisations found no copy under one | part 4: Rendu's and Fyrox's notices; NVIDIA's notice under "No licence found" |
| XeGTAO | bevy_pbr `src/ssao/ssao.wgsl` | Intel's XeGTAO 1.30 (0d177ce): MIT | part 4 |
| SSRT3 | bevy_pbr `src/ssao/ssao.wgsl` | CDRIN's SSRT3: MIT | part 4 |
| temporal reprojection | bevy_core_pipeline `src/taa/taa.wgsl` (three functions) | Playdead's `temporal`: MIT | part 4. Reloaded doesn't add Bevy's temporal anti-aliasing (it isn't one of Bevy's default plugins), so the release exe doesn't hold this shader, only the debug one |
| the history's Catmull-Rom sampling | bevy_core_pipeline `src/taa/taa.wgsl` (lines 120-140) | MJP's gist c83b8c0f (`SampleTextureCatmullRom`), "licensed under the MIT license" of his gists (gist bc503b0b, "Copyright (c) 2019 MJP") | part 4; not in the release exe, as above |
| the bloom's downsampling and upsampling | bevy_core_pipeline `src/bloom/bloom.wgsl` (`sample_input_13_tap`, `karis_average`, `sample_input_3x3_tent`; its plugin is always added) | "Physically Based Bloom" (2022), Alexander Christensen's guest article on Joey de Vries's LearnOpenGL: Bevy's WGSL keeps its GLSL's thirteen samples `a` to `m`, its weights, its Karis average and its first pass's five groups line for line, and says so ("This implementation matches the LearnOpenGL article"). LearnOpenGL's About page: "All code samples, unless explicitly stated otherwise, are licensed under the terms of the CC BY-NC 4.0 license", credited with Joey de Vries's name, the site or the article, and his Twitter handle | part 4, a credit with the licence's link; its non-commercial term is met, as Reloaded is free (the product owner's decision, below) |
| the bloom's soft threshold | the same file (`soft_threshold`) and `src/bloom/settings.rs` (the knee's four values) | Catlike Coding's Bloom tutorial (Jasper Flick), section 3.4. The site's tutorial licence page: the tutorials' code is under MIT-0, "You do not have to include a license file" | none needed |
| the ACES fit | bevy_core_pipeline `src/tonemapping/tonemapping_shared.wgsl` | Stephen Hill's fit as MJP's BakingLab has it: MIT | part 4 |
| Somewhat Boring Display Transform | the same file | Tomasz Stachowiak's `neutral_tonemap`, from kajiya's `assets/shaders/inc/tonemap.hlsl` (Embark Studios; Bevy's port keeps its HLSL `#if 0` branch): MIT OR Apache-2.0 | part 4, kajiya's MIT licence |
| Tony McMapface's lookup | the same file (the function; its table is left out, below) | Tomasz Stachowiak's tony-mc-mapface (909e51c): MIT OR Apache-2.0 | part 4, its MIT licence |
| the screen-space reflections' ray march | bevy_pbr `src/ssr/raymarch.wgsl` | Tomasz Stachowiak's `raymarch.hlsl` gist: MIT OR Apache-2.0, the notice in the file | part 4, the notice and MIT's text |
| the thirteen-tap shadow filter | bevy_pbr `src/render/shadow_sampling.wgsl` (`sample_shadow_map_castano_thirteen`) | Ignacio Castaño's 2013 post for The Witness, which gives no licence and names MJP's shadow mapping sample ("OptimizedPCF", its `SampleShadowMapOptimizedPCF`, "The method used in The Witness") as where its code is: TheRealMJP/Shadows, MIT, "Copyright (c) 2016 MJP" | part 4, the Shadows sample's notice |
| parallax mapping | bevy_pbr `src/render/parallax_mapping.wgsl` ("Code derived from") | Igor Dykhta's tutorial "Parallax Occlusion Mapping in GLSL" (Sun and Black Cat, 2013, read in the Internet Archive's copy Bevy links; the site says "© 2007-2014"): **no licence found** | part 4, a credit that says so |
| the lighting's formulas and listings | bevy_pbr `src/render/pbr_lighting.wgsl` and the files around it (30 links to the document, in ten files) | Romain Guy's and Mathias Agopian's "Physically Based Rendering in Filament" (`docs_src/src_markdeep/Filament.md.html` in google/filament): Apache-2.0, no NOTICE file. Its GLSL listings (punctual lights, clear coat, energy compensation) are what the WGSL follows | part 4, a credit; Apache-2.0's text in part 2 |
| the SSAO's Hilbert-curve table | bevy_pbr `src/ssao/mod.rs` (`hilbert_index`; in the exe, inlined in `SsaoPipelines::from_world`) | cites the Shadertoy shader `3tB3z3`, but its code is XeGTAO's `HilbertIndex` (`Source/Rendering/Shaders/XeGTAO.h` at 0d177ce: the same names and steps), which XeGTAO takes "From https://www.shadertoy.com/view/3tB3z3 - except we're using R2 here": MIT, Intel. The Shadertoy page states no licence (the product owner read it); the function is the textbook Hilbert-curve index (the `xy2d` of the curve's Wikipedia article) | part 4, named in XeGTAO's entry (the product owner's decision, 2026-12-19) |
| the torus mesh | bevy_mesh `src/primitives/dim3/torus.rs` (only in the debug exe: nothing makes a torus, and the release exe has no code of it) | the Apparat engine's tutorial (2013); Bevy's change a3241b4 (2021) took it as "MIT licensed torus generation code" from github.com/SEilers/Apparat, which is gone | part 4, a credit; MIT's text in part 2 |
| the capsule mesh | bevy_mesh `src/primitives/dim3/capsule.rs` (only in the debug exe: nothing makes a capsule mesh, and the release exe has none of the builder's code, only Bevy's reflection of the type, its name and fields) | "adapted from" Jeremy Behreandt's tutorial on Medium, which refused a script here: "Making a Capsule Mesh via Script in Five 3D Environments", as his repository behreajj/CreateCapsule names it ("Associated with the tutorial"). The repository holds the tutorial's code and is under **GPL-3.0**, from its first commit (2020-09-04), and Bevy's builder follows it line for line (its `capsule.gd`'s names: `vert_offset_north_hemi`, `theta_cartesian`, `rho_theta_cartesian`, `s_texture_cache`, and its comments). Bevy's review of the change (#1223) weighed the torus's and the icosphere's sources' licences, not this one | none: not in the release exe. Making a capsule mesh in Reloaded would put it in: **the product owner's decision first** ("Not covered") |
| the UV sphere | bevy_mesh `src/primitives/dim3/sphere.rs` (`SphereMeshBuilder::uv`, "Largely inspired from") | songho.ca's OpenGL sphere tutorial (Song Ho Ahn), which the builder follows line for line; its licence not read | none needed: Reloaded's two editor markers (a light's bulb, a placed effect's marker) made UV spheres and now make icospheres (hexasphere's, part 2), so nothing calls `uv` and the release exe has none of its code (its symbols; the debug exe keeps it) |
| the mesh ray cast's triangle test | bevy_picking `src/mesh_picking/ray_cast/intersections.rs` (`ray_triangle_intersection`, "Source:" Scratchapixel's Möller-Trumbore lesson) | the lesson's code, Scratchapixel's `raytri.cpp` (scratchapixel/scratchapixel-code at 1158dcc, 2022): Bevy's function is its Möller-Trumbore branch line for line, comments and all. That file's header: "Copyright (C) 2012 www.scratchapixel.com", under "the GNU General Public License ... either version 3 of the License, or (at your option) any later version": **GPL-3.0-or-later**. The file today (a26943c, 2024) has other code, under "CC BY-NC-ND 4.0". The algorithm is Möller's and Trumbore's (their 1997 paper) | none: **removed by #839**, the product owner's decision (below): the editor's selection has a Möller-Trumbore test of Reloaded's own (`src/bin/play_editor_ray.rs`), written from the 1997 paper, in place of Bevy's `MeshRayCast`, and nothing else calls the mesh ray cast, so the release exe has none of its code: #839's symbol check found no symbol of bevy_picking's `mesh_picking` in it, where main's 03481730 had 167 (`ray_intersection_over_mesh`, `ray_mesh_intersection`'s closures, `MeshRayCast::cast_ray`; "How it was checked"). viewer/Cargo.toml leaves the feature out too (`bevy_mesh_picking_backend`), so it isn't built at all; turning that on again would be the way back ("Not covered") |
| a serde helper for arrays | bevy_math `src/primitives/serde.rs` ("based on this github comment") | MikailBag's comment on serde issue 1937 (2021): no licence | none: in neither exe (generic code nothing instantiates; no symbol of it) |
| Tailwind's colours | bevy_color `src/palettes/tailwind.rs` | Tailwind CSS 3.4.1: MIT, its notice in the file | part 4. Nothing uses them, so none is in the exe (constants go in only where used) |
| Oklab's conversions | bevy_color `src/oklaba.rs` | Björn Ottosson's Oklab post: "The code is available in public domain ... It is also available under an MIT licensee if you for some reason can't or don't want to use public domain software" | none needed (public domain) |
| the names of the keys and the cursors | bevy_input `src/keyboard.rs`, bevy_window `src/system_cursor.rs` | two W3C specifications, through winit and cursor-icon: the W3C licence and short notices, in the files | part 4, both files' notices |
| SMAA | bevy_core_pipeline `src/smaa/` (the shader and its two tables) | Jorge Jimenez and others: MIT with "no requirement that the copyright notice and permission be included in binary distributions" | part 4, a credit |
| mikktspace | bevy_mikktspace `src/generated.rs` | Morten S. Mikkelsen's C: zlib, which asks for no notice in a binary | part 2 (the crate's Zlib) and a credit in part 4 |
| AgX | bevy_core_pipeline `src/tonemapping/tonemapping_shared.wgsl` | a port of Liam Collod's AgXc (`obs/obs-script/AgX.hlsl`, MrLixm/AgXc), after Troy Sobotka's AgX: **no licence found** in either repository (AgXc at 898198e and now, sobotka/AgX, AgX-S2O3), nor in Bevy's pull request that brought it (#7594) | part 4, a credit that says so. In the exe as shader text whatever the cameras use |
| the AgX and Blender Filmic tables | bevy_core_pipeline `src/tonemapping/luts/` | AgX's; Blender's Filmic, whose colour configuration names an `ocio-license.txt` that Blender's repository doesn't have at v2.80, v2.93.0, v3.0.0 or v3.6.0: **no licence found** | left out of the exe (below) |
| Tony McMapface's table | the same folder | tony-mc-mapface: MIT OR Apache-2.0 | left out with the other two (the same feature) |

Read and left out: references to papers, talks, specifications and articles for an idea or a formula, no
code of theirs to carry: the temporal anti-aliasing's papers and talks, Jimenez's 2014 shadow filter
from his slides, Inside's chromatic aberration from its talk, clustered shading (Persson's sphere
refinement), Valve's ambient cubes and screen-space dither, the fog formulas (Microsoft's, Catlike
Coding's, Inigo Quilez's), the colour conversions after Wikipedia, Bruce Lindbloom and the HWB paper,
Blender's compositor formulas for the colour grading, the spline matrices, Brian Karis's firefly
reduction (its code in Bevy is LearnOpenGL's, above), the area lights' papers, Khronos's glTF
specifications. Of the links the last search read, the same: the soft shadows', screen-space
reflections' and depth of field's techniques, the volumetric fog's ray march through the shadow map
(Alexandre Pestana's post), the Henyey-Greenstein phase (the PBR book, Scratchapixel) and Beer's law,
the multiple-scattering and Frostbite image-lighting formulas, the octahedral normals (JCGT), the R1 and
R2 sequences, the interleaved gradient noise, the alpha-to-coverage sharpening (Ben Golus), the
lightmaps' bicubic weights (GPU Gems 2), the multi-bounce occlusion fit, the plane, frustum and box
tests (gdbooks, LearnOpenGL's Frustum Culling: the textbook test, in glam's types), the circumcentre,
Gram-Schmidt, the binomial coefficient, the linear remap, the disk sampling, easing and ellipse formulas
(MathWorld, Wolfram Alpha), the focal length (a Photography Stack Exchange answer), the schedule graph's
algorithms (the papers of Habib, Morvan and Rampon, of Johnson, and of Pearce), the gizmos' lines and
their thinness fade (wwwtyro's and Freya Holmér's), and three short formulas whose names follow their
source's (formulas too, #817's last review agreed): the spot lights' cone test (Bart Wronski's post,
seven lines, no licence found), the Reinhard tone mappings (64.github.io's post, a line each, no licence
found) and the PCG hash (three lines, from the paper "Hash Functions for GPU Rendering" as Nathan Reed's
post gives it, under CC BY 4.0). The volumetric fog's ray march is left out on the same grounds, the
product owner's decision (2026-12-19): the shader names Scratchapixel's volume rendering lesson as half
its approach ("[1]"), and the lesson's code (`raymarch-chap3.cpp`, scratchapixel-code at 1158dcc,
"Copyright (C) 2022 www.scratchapixel.com") is GPL-3.0-or-later, but what Bevy's loop shares with it is
formulas, Beer's law, the single-scattering product (the light, its attenuation, the density, the
scattering, the phase, the transmittance, the step) and the 0.001 cut-off, with two descriptive names
(`sample_attenuation`, `light_attenuation`), in a shader that is otherwise Bevy's (the shadow cascades,
the density texture, the ambient light, the point and spot lights): no notice. The rest of the links are
to documentation, specifications, Bevy's own pages and issues, and the tests' made-up addresses.

Not in the exe: bevy_render's GPU profiling code copied from wgpu-profiler (behind `tracing-tracy`,
which is off), bevy_tasks' vendored edge-executor (built only without `async_executor`, which is on),
the meshlet code that cites meshoptimizer, METIS and The Forge (behind bevy_pbr's `meshlet`, off), the
serde helper above, and Bevy's examples and tests. Code from a crate in the build (offset-allocator,
glam, petgraph's graph map and Tarjan's algorithm in bevy_ecs, encase's MaxCapacityArray, hashbrown,
Rust's own `Layout` code in bevy_ecs's `BlobVec`) is covered by that crate's licence in part 2 (Rust's
in part 5); never_say_never's trick in bevy_ecs is types, no code; the macro-counting trick of the
Little Book of Rust Macros in bevy_reflect is a macro, of which the exe holds only the numbers it
counts. Checked in the exes (the zip's release exe and the debug `bf_play.exe` by their bytes, and the
symbols of the debug exe and of a release build that keeps them): every shader above is in the release
exe as text (its notice or credit line, or a line of it, found in the bytes) but the temporal
anti-aliasing's, and no Tailwind colour name. The debug exe keeps code nothing calls, and the release
build drops it: the debug exe has the temporal anti-aliasing's shader and all twenty of bevy_mesh's mesh
builders (`build` among its symbols for the torus and the capsule too). Of those builders the release
exe has the rectangle's, the cuboid's and the plane's `build` and the sphere's `ico` (its own method,
not `build`: the icospheres of the shots' sparks, the muzzle flash, a grenade whose model is missing and
the editor's markers), and since #817's third review round not the sphere's `uv`; of the SSAO, the
pipeline that makes the Hilbert table (`SsaoPipelines::from_world`); and since #839 nothing of
bevy_picking's mesh ray cast (`ray_mesh_intersection` before), which the debug exe doesn't have either
now that its feature is off. The serde helper is in neither.

The product owner's decisions on them (2026-12-19): the three with no licence found that the release exe
holds (NVIDIA's FXAA 3.11, the parallax mapping, AgX) ship in the alpha, credited and listed in part 4
as they are. LearnOpenGL's bloom code ships under CC BY-NC 4.0, credited in part 4 as the site asks
(Joey de Vries's name and Twitter handle, the article's link), with the article's author and the
licence's link: its non-commercial term is met because Reloaded is free (a release that is sold would
not meet it). The site asks for "a copyright notice" too, but neither it nor the article gives one (the
licence asks to keep one only where one is supplied), so the credit has the names, the links and what
Bevy changed, as the licence's attribution terms ask, and no copyright line of our own making. Catlike
Coding's threshold (MIT-0) and Oklab's conversions (public domain) need nothing. The SSAO's Hilbert
table is credited through XeGTAO, whose code it is. The editor's two markers make icospheres, so that
the UV sphere's code (songho.ca's) leaves the exe rather than be credited. Of Scratchapixel's GPL-3.0
code, the mesh ray cast's triangle test left the exe with #839: the editor's selection has a
Möller-Trumbore test of Reloaded's own, written from the 1997 paper, in place of bevy_picking's
`MeshRayCast` ("Not covered"). The volumetric fog's lines are formulas and need no notice ("Read and
left out").

### The tone-mapping tables left out (#817)

Bevy's `tonemapping_luts` feature, one of its default features, builds three lookup tables into the exe
(bevy_core_pipeline `src/tonemapping/luts/`): Tony McMapface's, AgX's and Blender's Filmic, the last two
with no licence found (above). The product owner's decision (2026-12-19): leave the feature out.
viewer/Cargo.toml lists Bevy 0.16.1's default features by hand, less that one (and since #839
`bevy_mesh_picking_backend`, "Not covered"), plus `ktx2` and `zstd`, which it turned on besides the
tables: `cargo tree -e normal --target x86_64-pc-windows-gnu` with features shows the same 321 crates
before and after, and only `tonemapping_luts` gone (from bevy, bevy_internal and bevy_core_pipeline;
bevy's `default` too). The exe no longer holds the tables' 680,955 bytes (the three .ktx2 files;
`luts/info.txt` beside them says where each came from): the debug `bf_play.exe` has two KTX2 images
where it had five, SMAA's two left.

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

* **Scratchapixel's ray-triangle test, removed by #839** (the table above): bevy_picking's
  `ray_triangle_intersection` follows Scratchapixel's `raytri.cpp`, whose header (the repository's copy
  of 2022, "Copyright (C) 2012") puts it under GPL-3.0-or-later (the file was rewritten in 2024, as
  other code under CC BY-NC-ND 4.0); Bevy's function is 25 lines of code with Scratchapixel's comments.
  The editor's selection cast rays at the placed things' meshes with Bevy's `MeshRayCast`
  (play_editor_select.rs), which put it in the release exe, and part 4 doesn't name it. The product
  owner's decision (2026-12-19) took it out: since #839 the selection has a Möller-Trumbore test of
  Reloaded's own (play_editor_ray.rs `MeshRays`), written from Möller's and Trumbore's 1997 paper, and
  nothing calls bevy_picking's. #839's symbol check is the proof: a release build of #839's branch that
  keeps its symbols (the command under "When it needs a person") has no symbol of bevy_picking's
  `mesh_picking`, where the same build of main's 03481730 had 167 of them: `ray_intersection_over_mesh`,
  `ray_aabb_intersection_3d`, `ray_mesh_intersection`'s closures (the triangle test inlined in them, so
  it has no symbol of its own in either), `MeshRayCast::cast_ray` and its system parameter's methods
  ("How it was checked"). Bevy's feature for it, `bevy_mesh_picking_backend`, is off as well
  (viewer/Cargo.toml's list), so bevy_picking's mesh ray cast isn't built at all and the debug exe
  hasn't it either: while it was on, bevy's prelude re-exported `MeshRayCast` (and `MeshPickingPlugin`),
  so a `use bevy::prelude::*` could have brought the GPL code back with no import to find; off, a use
  of either doesn't compile. The feature's going changed no crate: Cargo.lock lost only bevy_picking's
  two lines for its optional `bevy_mesh` and `crossbeam-channel`, which other crates use, and both
  targets' notices came out byte for byte the same. Turning the feature on again is the product
  owner's decision first; the release-exe check shows whether the code is back. (The volumetric fog's
  lines from the same site are formulas: "Read and left out".)
* **The capsule mesh's GPL-3.0 code** (the table above): Bevy's `Capsule3dMeshBuilder` follows the code
  of a tutorial whose author publishes it under GPL-3.0. Nothing in Reloaded or in the plugins it adds
  makes a capsule mesh, and the release exe has none of the builder's code, so the zip carries none of
  it and part 4 doesn't name it. A `Capsule3d` turned into a mesh (`Mesh::from`, `meshes.add`,
  `.mesh()`) would put it in the exe: that is the product owner's decision first (ship it under
  GPL-3.0's terms, ask the author, or make the mesh another way). The release-exe check under "When it
  needs a person" shows whether it is in.
* **The atmosphere's Shadertoy link** (the table): bevy_pbr's atmosphere documentation links the shader
  `slSXRW`, a link with no code of it. Shadertoy answers a script with a challenge page, and the other
  ways to it (Shadertoy's API, the Internet Archive's copy of Shadertoy's terms) were refused by the
  agent's permission rules, so it wasn't read here. The SSAO's `3tB3z3`, which the round before left
  here, is settled (the table): its code came through XeGTAO (MIT; part 4 names it), and the product
  owner read the Shadertoy page, which states no licence.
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
  zip's release exe): two KTX2 images where there were five; every part 4 shader's notice or credit line
  still in the debug exe (the release exe lacks the temporal anti-aliasing's, as the next round found);
  no Tailwind colour name; Bevy's "tonemapping requires the `tonemapping_luts` feature" text now in it,
  and in none of the runs' logs below.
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

#817's second review round (2026-12-19, build slot 1, with main merged at af5e5bea), every run of
Reloaded with `BF_MUTE=1 BF_BACKGROUND=1`:

* The wider search over the build's 47 Bevy crates (971 files), the command under "When it needs a
  person": 1,166 lines, every one read, the same lines as the Python script it was first run with. What
  they name was read where it is, through GitHub's API: Rendu's `fxaa.frag`, its history and its
  LICENSE; Fyrox's `fxaa_fs.glsl` and LICENSE.md at 9897b38, and today's LICENSE.md; kosua20's and MJP's
  gists; MJP's Shadows (LICENSE, `Mesh.hlsl`); sebh's UnrealEngineSkyAtmosphere (LICENSE and its sky
  shaders); Filament's LICENSE and its PBR document; behreajj/CreateCapsule (LICENSE, README,
  `capsule.gd`, its first commit); Bevy's pull requests for FXAA (#6393), the atmosphere (#16314) and
  the capsule and torus (#1223), and its commit a3241b4. Castaño's post and the parallax tutorial in the
  Internet Archive's copies Bevy links, the Apparat tutorial on its blog. Not read: the capsule's Medium
  tutorial (a block page for a script), the two Shadertoy shaders and Shadertoy's terms ("Not covered").
* Bevy's code against them: 46 of FXAA's 59 comments are in Fyrox's shader and 42 in Rendu's; Rendu's
  `fxaa.frag` last changed on 2021-09-25 (b94f7e4), and Fyrox's at 9897b38 (2022-09-29) is the last
  before Bevy's port (2022-11-02); MJP's `SampleShadowMapOptimizedPCF` is "The method used in The
  Witness"; the capsule builder has `capsule.gd`'s variable names and comments; the atmosphere's two
  sub-UV functions are sebh's lines.
* The exes: the debug `bf_play.exe` and the zip's release exe by their bytes, the symbols of the debug
  exe and of a release build that keeps them (`cargo rustc --release --bin bf_play -- -C strip=none`):
  the new shaders' lines in both exes (FXAA's three credit lines, Castaño's link, the parallax
  tutorial's link, the sub-UV functions, the Filament links); the temporal anti-aliasing's shader
  (Playdead's lines, the Catmull-Rom gist's link) in the debug exe only, as Reloaded doesn't add its
  plugin; bevy_mesh's mesh builders' `build` twenty in the debug exe and three in the release build (the
  rectangle's, the cuboid's, the plane's), so neither the torus's nor the capsule's (the count missed
  the sphere's `uv` and `ico`, which are its own methods, not `build`: both were in the release build,
  the third review round, below); `SsaoPipelines::from_world` and bevy_mikktspace in both; nothing of
  the serde helper in either.
* The partial hash: on a test file with a byte-order mark and Windows line ends, the lines above give
  the hash Python gives for cargo-about's cut, with a `start` and without, and ReadAllText's text gives
  another; on lewton's LICENSE they give its checksum.
* Both targets' files made with the command above: no warning; part 4 rendered exactly as
  `bevy_third_party.hbs` has it, in both (36,585 characters, 725 lines).
* `tools/package.ps1` end to end (GNU toolchain, release build): the notices written before the build
  (366,370 bytes, 321 crates), then the zip, 32,079,613 bytes (30.6 MB), with the five files:
  `BruteForceReloaded.exe` 95,407,104 bytes, `README.txt` 8,411, `LICENSE.txt` 1,083, `CHANGELOG.md`
  8,234, `THIRD-PARTY-NOTICES.txt` 366,370. Unzipped: the notices have Windows line ends only (7,626
  lines), no byte-order mark and the same text as cargo-about's; part 4 adds an e with an acute accent
  and an n with a tilde to the characters outside ASCII. The exe imports WINHTTP.dll now, with main's
  #770 (its release check), a DLL every Windows has.
* Captures: the campaign path through the briefing into the first map, as in the round before (menu.md's
  recipe with `start@30.0`, `BF_MENU_FRAMES=700 BF_CAPTURE_FRAMES=45`), run twice with this branch's
  debug exe and compared with `tools/capture_diff.py frames`: every picture the two runs share is the
  same, the front end's 510 (the menus, then the loading screen), the briefing's 3,436 and the map's 45.
  The loading screen ran nine frames longer in one run (519 front-end frames against 510), as its
  reading takes real time.
* `cargo build --bins`: no warning. `cargo test --lib`: 266 passed, 2 ignored (264 before main's merge,
  which brought two).

#817's third review round (2026-12-19, build slot 1, on main's af5e5bea), every run of Reloaded with
`BF_MUTE=1 BF_BACKGROUND=1`:

* The search under "When it needs a person", with `inspired` and every link: its 932 lines of words, 22
  credits by name and 936 lines with a link (852 different, to 122 sites), every one read with the code
  around it, the same lines as a Python script's search. What they name was read where it is:
  LearnOpenGL's bloom article and its About page (the site's licence), against Bevy's `bloom.wgsl`;
  Catlike Coding's licence page (the tutorial itself not read: MIT-0 asks for nothing); Björn Ottosson's
  Oklab post; Nathan Reed's post on hashes and his blog's licence; Bart Wronski's post on the spot
  lights' cone and 64.github.io's on tone mapping (no licence on either); XeGTAO.h at 0d177ce; and
  Scratchapixel's `raytri.cpp` and `raymarch-chap3.cpp` at 1158dcc and the file's rewrite (a26943c),
  through GitHub's API, as Scratchapixel's site dropped the connection twice. Not read: songho.ca's
  licence (the UV sphere's code left the exe) and the atmosphere's Shadertoy shader ("Not covered").
* The editor's markers, this branch's debug exe against main's (`bf_main/bf_play_af5e5bea.exe`):
  editor.md's "Verified" ("The markers' icosphere"), the same size and about the same outline from 1.2 m
  and from 7.4 m, and every other pixel the same.
* The exes: a release build that keeps its symbols (the command under "When it needs a person"), before
  the change (77b392b7) and after: the sphere's `uv` and `ico` before, `ico` alone after (the shots'
  sparks and the muzzle flash were icospheres already); of the other builders the rectangle's, the
  cuboid's and the plane's `build`, as before; hexasphere's 31 symbols in both; bevy_picking's
  `ray_mesh_intersection` in both, and in the debug exe, which keeps `uv` as well. The zip's exe by its
  bytes: the bloom shader's `karis_average`, `sample_input_3x3_tent` and `soft_threshold`, with
  LearnOpenGL's comment and Catlike Coding's link; the hash `rand_u` with Nathan Reed's link; the
  parallax's and FXAA's credits; the volumetric fog's three Scratchapixel links; no temporal
  anti-aliasing shader.
* The release exe is 95,643,136 bytes, 236,032 more than the round before's, and its code (`.text`)
  267,904 more: by the symbols' addresses, bevy_ecs's code is 279,088 bytes more, 617 of its functions
  bigger and 236 smaller under the same names, 259,584 bytes of it in the system parameters'
  `init_state`, which is the compiler inlining otherwise, not new code (why the change moved it there
  was not traced); the UV sphere's 2,368 bytes are gone.
* Both targets' files made with the command above: no warning; part 4 rendered exactly as
  `bevy_third_party.hbs` has it, in both (37,787 characters, 744 lines).
* `tools/package.ps1` end to end (GNU toolchain, release build): the notices written before the build
  (367,591 bytes, 321 crates), then the zip, 32,100,594 bytes (30.6 MB), with the five files:
  `BruteForceReloaded.exe` 95,643,136 bytes, `README.txt` 8,411, `LICENSE.txt` 1,083, `CHANGELOG.md`
  8,234, `THIRD-PARTY-NOTICES.txt` 367,591. Unzipped: the notices have Windows line ends only (7,645
  lines), no byte-order mark and the same text as cargo-about's; part 4 in them as the template has it.
* `tools/package/bevy_links.txt` made by the command's write-back: 852 lines, the same as the Python
  script's; with songho.ca's line taken out of a copy, the comparison names that line and no other.
* Captures: sdm_e34 with `BF_TEST_GOTO=0,0,0,-20 BF_TEST_FIRE=1` (the shots, their sparks and impacts),
  200 frames, this branch's debug exe against main's: none differs.
* `cargo build --bins`: no warning. `cargo test --lib`: 266 passed, 2 ignored.

#839's branch (2026-12-19, build slot 1, on main's 03481730), the editor's selection given its own ray
at the meshes (editor.md, "The selection"):

* The release exe's symbols: `cargo rustc --release --bin bf_play -- -C strip=none` in `viewer\`, for
  this branch and for an export of main's 03481730 built the same way in the same slot, then
  `nm --demangle` on each (414,139 symbols and 414,251). Main's has 167 symbols of bevy_picking's
  `mesh_picking`: `MeshRayCast::cast_ray` and its system parameter's `init_state`, `new_archetype`,
  `apply` and `queue`, `ray_intersection_over_mesh`, `ray_aabb_intersection_3d`, `ray_mesh_intersection`'s
  closures, and the component code of `RayCastBackfaces` and `SimplifiedMesh`. The branch's has none,
  and neither has a `ray_triangle_intersection` (inlined in main's). Of bevy_picking the branch's keeps
  2,929 symbols: the pointer's, the events', the hover's, the input's, the window's and the backends'
  shared types (`HitData`, `PointerHits`, `RayMap`), which the UI's and the sprites' picking use. The
  new test's are in it (`editor_select::ray::front_hit`, `MeshRays::nearest`). Its code (`.text`) is
  152,384 bytes less than main's (76,012,896 against 76,165,280).
* The debug exes (`nm --demangle`, this branch's and main's): both have `MeshRayCast::cast_ray` and
  `ray_mesh_intersection`, as a debug build keeps code nothing calls (the feature was still on).
* The selection against main's, the pick's time and the unit tests: editor.md's "Verified" ("The
  ray").
* `cargo build --bins`: no warning. `cargo test --lib`: 266 passed, 2 ignored; `cargo test --bin
  bf_play`: 1,641 passed, 1 ignored.

#839's review round (2026-12-19, build slot 1, with main merged at 1cf5116e), `bevy_mesh_picking_backend`
left out of viewer/Cargo.toml's Bevy features:

* The crates: `cargo tree -e normal --target <triple> --prefix none` before and after, for both
  targets, the same crates (322 lines for the GNU target, 321 for MSVC, Reloaded's own among them); with
  `-e normal,features`, only the feature gone (from bevy, bevy_internal and bevy_picking) and
  bevy_picking's use of `bevy_mesh` and `crossbeam-channel`, its two optional dependencies, which other
  crates of the build use. Cargo.lock: bevy_picking's two lines for them gone, nothing else.
* The notices: the package's cargo-about command (0.9.3, "How it is made"), both targets, before and
  after: byte for byte the same (321 crates for the GNU target, 320 for MSVC).
* The exes' symbols, the command under "When it needs a person" (`nm --demangle`): the release build
  that keeps them, 414,984 symbols, none of `mesh_picking` (no `ray_mesh_intersection`,
  `ray_intersection_over_mesh`, `MeshRayCast`, `RayMeshHit`, `RayCastBackfaces` or `SimplifiedMesh`), the
  new test's (`front_hit`, `MeshRays::nearest`) in it; the debug exe, which kept the mesh ray cast while
  the feature was on (793 symbols of `mesh_picking`), none of it either.
* `cargo build --bins`: no warning. `cargo test --lib`: 276 passed, 2 ignored; `cargo test --bin
  bf_play`: 1,654 passed, 1 ignored (with main's #832 and the setup batch).

#766's branch (a fresh clone, no `Brute Force/`, no `decompiled/`; GNU toolchain, target folder
`C:/Users/Kevin/.cargo/target/bf_freebuff`):

* the two workflows parse as YAML (Python's `yaml.safe_load`), with the events, permissions and
  jobs named above;
* the release workflow's PowerShell pieces run locally against the checkout: `cargo metadata`
  gives version 0.1.0; the tag check accepts `v0.1.0` and refuses another tag; the changelog
  pattern finds `## [0.1.0] - 2026-12-19`'s section (8,217 bytes, from its heading to just before
  the link references, ending at the Known issues' last line) and finds nothing for a version that
  isn't there;
* `cargo test --locked --lib`: 277 passed, 2 ignored, and `cargo test --locked --bin bf_play`:
  1,663 passed, 1 ignored, in the fresh clone: the workflow's two test commands, and they pass
  without game data;
* `cargo build --bins --locked` in the clone: no warnings (the CI build's `-D warnings` through
  `--config` was not run on MSVC here).

Not checked here (both need a push to GitHub, which the branch does not make):

* a CI run on `windows-latest` with stable MSVC: the `--config` rustflags override with
  `+crt-static`, the clippy step, the tests there;
* the release workflow: the MSVC release build and `package.ps1` on it (no MSVC linker was tried
  here; "Not checked here" above already says the MSVC build is untested), the cargo-about cache
  (dropped in review round 1), the dry run's artifact and the publish (`gh release create`).

#766's review round 1 (same clone and target folder; GNU toolchain, as MSVC isn't on this machine):

* both workflows parse as YAML (Python's `yaml.safe_load`);
* the tag check's PowerShell script (taken from `release.yml`) runs here against the clone: with
  the commit on `origin/main` and tag `v0.1.0` it passes; with the branch's commit (not an ancestor
  of `origin/main`) `git merge-base --is-ancestor $env:GITHUB_SHA origin/main` fails and the step
  throws; a mismatched tag (`v0.2.0`) throws too; a manual run (`workflow_dispatch`) skips both
  checks and passes;
* the notes pattern on `CHANGELOG.md`: for 0.1.0 the body starts at `The first alpha.` (the
  `## [0.1.0] - 2026-12-19` heading is not in the notes), has 8,055 bytes and ends before the link
  references; a version with no section (9.9.9) fails;
* `cargo test --locked --lib --bin bf_play` in one command, with the same `-D warnings` flags on the
  build and the tests (through `--config`, no `--target`, on the GNU host's target key; MSVC isn't
  installed here): build and tests pass with no warnings;
* not checked here: an actual CI or release run on `windows-latest` (needs a push), the MSVC build,
  `Swatinem/rust-cache`'s pinned commit in a run, the clippy step (this machine's GNU toolchain has
  no clippy component), cargo-about's build time there, the dry-run artifact and `gh release create`.
