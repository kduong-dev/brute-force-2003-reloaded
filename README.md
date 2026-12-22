# Brute Force (2003) Reloaded

An unofficial, fan-made rebuild of **Brute Force** (Digital Anvil / Microsoft Game Studios,
Xbox, 2003): a playable demo in Rust and [Bevy](https://bevyengine.org) that loads the original
game's own files, plus the tools used to take those files apart.

This project is not affiliated with or endorsed by Microsoft. It contains no game data: you need
your own copy of the game.

## What's here

| Path | What it is |
|---|---|
| [`viewer/`](viewer/) | The Rust / Bevy crate: the demo and the viewers (see [Programs](#programs)). |
| [`viewer/docs/`](viewer/docs/README.md) | How everything works, one page per area: what the game does, where each value comes from, the test hooks, and how it was checked. The [code map](viewer/docs/code-map.md) lists the `default.xbe` functions the project relies on. |
| [`tools/`](tools/) | Python tools for the game's formats and the decompilation, and the Ghidra scripts (see [Tools](#tools)). |

## Download

**Brute Force Reloaded v0.2.0 (alpha)**, for Windows 10 and 11 (64-bit), is on the
[releases page](https://github.com/kduong-dev/brute-force-2003-reloaded/releases). The alphas are
pre-releases, so they are listed there and not as the repository's "Latest" release. What each one
has, and what is known not to work yet, is in [CHANGELOG.md](CHANGELOG.md).

Reloaded needs your own copy of the game: an image of the Brute Force disc (an `.iso`). **Only the
European (PAL) disc is supported.** A Japan/Asia disc imports with a warning but isn't supported (its
menu text comes out garbled, and it was never played to a map), and no US disc has been tested. It
also needs about 3.4 GB free where the game's files go, not counting Reloaded itself (about 0.1 GB):
the setup's estimate of 1.17 GB copied from the disc and about 2.2 GB of movies and demos converted
from it.
It also needs a graphics card with DirectX 12 or Vulkan and **2 GB of video memory recommended**:
the largest levels measured use about 950 MB at their peak, so a 1 GB card has almost no headroom
(not every map was measured; 1 GB is an estimate as the minimum, and the measured figures are in
[viewer/docs/gpu-failure.md](viewer/docs/gpu-failure.md)).

1. Download `BruteForceReloaded-v0.2.0-windows-x64.zip` and unzip it somewhere you can write to, such
   as `C:\Games`: not `C:\Program Files`, and not your Documents either, which OneDrive may sync.
   Reloaded keeps its log in its own folder, and the game's files too unless you choose another.
2. Start `BruteForceReloaded.exe`. It isn't signed, so Windows SmartScreen may stop it the first time:
   click "More info", then "Run anyway".
3. The first time, Reloaded's setup takes you through a few pages: choose your disc image (Browse, or
   drop it on the window), choose where the game's files go (`game\` beside the exe at first, or a
   folder of your own), ffmpeg, and the copy (1.17 GB, once). Then Play.
4. ffmpeg, optional, is for the movies (the menu's background, the opening, the briefings, the credits)
   and the title's DEMOS: the setup's page says whether it is there and can install it with winget
   (`winget install Gyan.FFmpeg`), or go on without it. Without it the game plays without them;
   dropping the image on `BruteForceReloaded.exe` later converts them. Keep the image until they are
   converted: after that Reloaded never reads it again.
5. Play. The keys, where Reloaded keeps your settings and saves, and other ways to import are in the
   zip's `README.txt`. To put the game's files in another folder later: OPTIONS, GAME FILES, Game
   Folder (it copies them there from your disc again).

The setup's last page has two tick boxes, both ticked at first. "Check for new releases when Reloaded
starts" (#770) makes Reloaded ask GitHub once each start, once it has the game's files (never while the
setup is up), whether a newer release is out (the request carries its version and nothing about the
player), and the title screen says so if one is; it downloads nothing. OPTIONS, GAME FILES, Check for
Updates changes it later ([viewer/docs/menu.md](viewer/docs/menu.md) "A newer release"). "Create a
desktop shortcut" (#849) makes Play write the game's icon picture from your own files as
`BruteForceReloaded.ico` into the game folder, and, while this box is ticked, put
`Brute Force Reloaded.lnk` on the desktop, asking before replacing one of that name. The window also
takes that picture as its icon once the files are in, whether this box is ticked or not.

Found a bug? Open an [issue](https://github.com/kduong-dev/brute-force-2003-reloaded/issues), say what
you did and what happened, and attach the `logs\latest*.log` or `logs\previous.log` whose first
line gives the process ID and start time of the run.

## Getting started

This part is for developers: building and running Reloaded from its source. To play, download
the release instead ([Download](#download)).

Reloaded needs a copy of the game's disc. `bf_play`, `bf_level` and `bf_viewer` look for its
`data` folder (the one `common.tgz` is in) in this order, and take the first that has it
([viewer/docs/game-files.md](viewer/docs/game-files.md)):

1. the folder `BF_DATA_DIR` names;
2. a player's copy: the folder chosen at Reloaded's first-run setup, then `game\data` beside the exe
   (or, instead of both, the folder `BF_GAME_DIR` names), with the disc's `default.xbe` beside `data\`
   and the converted movies in `converted\movies\`;
3. `Brute Force/data` beside this README (`cargo run` finds it through the crate's folder), then
   `Brute Force/data` and `../Brute Force/data` under the folder Reloaded was started from.

Without it, a player's run opens the first-run setup; a test run or an agent's (`BF_SETTINGS` set) says
what is missing on the console and exits with code 1.

**The first run** ([viewer/docs/setup.md](viewer/docs/setup.md)). A player's copy comes from an image of
the Brute Force disc (an `.iso`: an xiso, or a full image of the disc). Start `bf_play.exe`: without the
game's files its setup comes up, a few pages with Back and Next:

1. choose your disc image (Browse, or drop it on the window), or the folder you copied the disc into;
2. choose where the game's files go (`game\` beside `bf_play.exe` at first, or any folder or drive: the
   page says the space needed and free);
3. ffmpeg, for the movies and the title's DEMOS: the page says whether it is there, can install it with
   winget, or goes on without it;
4. the copy, with one bar and the time left (Cancel asks first, keeps what is copied, and copying
   again goes on);
5. Play. The next start finds the files in the folder you chose (noted in
   `%APPDATA%\BruteForceReloaded\saves\install.toml`) and goes straight to the title; if they aren't
   there (a drive unplugged), the setup's first page names that folder, with Look again.

OPTIONS' GAME FILES tab shows the folder, and its Game Folder copies the files from the disc into
another one (the same pages); `--import` writes into the folder the setup chose.

Or drop the `.iso` on `bf_play.exe` itself (the setup, with that disc chosen), or run
`bf_play.exe --import "D:\Games\Brute Force.iso"` on the console, then start Reloaded
([viewer/docs/import.md](viewer/docs/import.md)). Reloaded copies the files it reads (173 files, 1.17 GB
from the European disc), once. A folder the disc was copied into works the same way. The European (PAL) disc is the one Reloaded is
made and tested with; a US disc is imported but untested, and a Japan/Asia disc is imported with a
warning ("Use it anyway"). Another game's image, a compressed or split one, or an archive, is refused in
plain words.
Importing again copies nothing, and an import that was stopped goes on from where it stopped. Windows
only, for now.

The import ends by converting the disc's 40 movies (the menu's background, the opening, the credits,
the briefings) into `game\converted\movies\` with [ffmpeg](https://ffmpeg.org), which Reloaded doesn't
include: install it with `winget install Gyan.FFmpeg`, or put ffmpeg.org's `ffmpeg.exe` beside
`bf_play.exe`. It takes about 1.5 minutes from the console, 2 to 2.5 in the setup, and 1.45 GB
(59,432 files) more. Then it makes the title's Game Demos launcher (DEMOS: its pictures, sounds and five
demo videos) into `game\converted\demos\`, in about half a minute and 0.47 GB (19,731 files) more.
Without ffmpeg the files are imported all the same and the game plays without the movies (the menu on
black) and without DEMOS on the title; dropping the image on `bf_play.exe` later converts them, copying
nothing (the setup's ffmpeg page finds an ffmpeg winget has just installed without starting Reloaded
again).

To build and run from the source:

1. Copy the game's disc contents to `Brute Force/` next to this README, so that
   `Brute Force/data/common.tgz` exists. (A git worktree has no `Brute Force/` of its own: set
   `BF_DATA_DIR` to the main checkout's `Brute Force/data`.)
2. Build and run Reloaded:

   ```
   cd viewer
   cargo run --bin bf_play
   ```

Some features (the menu's background movie, the opening movies, the credits, the briefings and
the campaign's cutscene movies) need frames converted once from the game's Bink movies with
ffmpeg. After `python tools/build_decompiled.py`, run `python tools/convert_movies.py` to convert
all 40 (it skips complete ones; `--help` lists the options; the recipes are in
[menu.md](viewer/docs/menu.md) and [briefing.md](viewer/docs/briefing.md)). The title's Game
Demos launcher needs `python tools/convert_demos.py` (its UI pictures, sounds and the disc's five
demo videos, in `decompiled/demos/`). Extracted and
converted files go in `decompiled/`, which stays out of the repository
(`python tools/build_decompiled.py` regenerates most of it); a player's copy has its converted
movies and launcher in `game\converted\` beside the exe instead, which the import makes the same way
(bf_play itself, no Python: [import.md](viewer/docs/import.md)).

### Building

* The first build compiles Bevy (about 7 minutes); later builds take under a minute. The dev
  profile optimises dependencies, so `cargo run` is smooth; `--release` would trigger a second
  full build.
* Bevy is pinned to 0.16.1 in `viewer/Cargo.toml`. Bevy breaks its API each release, so upgrade
  deliberately.
* Toolchain: `stable-x86_64-pc-windows-gnu` plus WinLibs MinGW-w64, which provides the
  `dlltool` and `as` that the bundled MinGW kit lacks. dlltool fails on paths with spaces (like
  "XBE Mod"): if the project's path has one, send the build output elsewhere in a local,
  uncommitted `viewer/.cargo/config.toml`, e.g.
  `[build] target-dir = "C:/Users/<you>/.cargo/target/bf_viewer"`.
* **The release zip** ([viewer/docs/release.md](viewer/docs/release.md)): `powershell
  -ExecutionPolicy Bypass -File tools\package.ps1` (here from the repository's root; the script
  works from any folder, as it runs cargo in `viewer\`, where cargo finds both `.cargo/config.toml`
  files) builds `bf_play` with the `release` profile (optimised, stripped, thin LTO; an MSVC build
  links the C runtime statically, through the repository's `.cargo/config.toml`) and packs
  `BruteForceReloaded-v<version>-windows-x64.zip` in the target folder's `package\`:
  `BruteForceReloaded.exe` (bf_play, renamed), the player's `README.txt`
  (`tools/package/README.txt`), `LICENSE.txt`, `CHANGELOG.md` and `THIRD-PARTY-NOTICES.txt`, the
  licences of the crates (and of the code Bevy carries from other projects), Bevy's font and the
  runtime built into the exe, which it makes with
  [cargo-about](https://github.com/EmbarkStudios/cargo-about) from `Cargo.lock` (install it once:
  `cargo install cargo-about --locked --features cli --version 0.9.3`). It fails an exe that imports
  a C runtime DLL a fresh Windows lacks. Never a file of the game's: the release exe doesn't even
  carry the icon a debug build takes from the game's picture.
* The release exe has **no console window**: what it would print goes to `logs\latest.log` beside
  the exe (an inactive log can move to `previous.log`, concurrent copies use `latest-<number>.log`),
  and its window is titled "Brute Force
  Reloaded", with the version ("v0.2.0 (alpha)") in the title screen's corner. A debug build
  (`cargo run`) keeps its console.
* **CI and releases** (`.github/workflows/ci.yml` and `release.yml`, #766;
  [viewer/docs/release.md](viewer/docs/release.md) "CI and the release workflow"): every push to
  `main` and every pull request builds the bins on `windows-latest` with stable MSVC, with no
  warnings (build scripts too), runs clippy (report-only at first) and runs the tests that need no
  game data in one command. To make a release: bump `viewer/Cargo.toml`'s `version`, move
  `CHANGELOG.md`'s `## [Unreleased]` entries under `## [X.Y.Z] - <date>` (and update its link
  references), update the root README's Download section (the zip's name) and the version's words
  if the stage changed, commit and merge to `main`, then push the tag `vX.Y.Z` (`git tag vX.Y.Z`,
  `git push origin vX.Y.Z`). The workflow checks first that the tag is `v` + that version and that
  its commit is on `main`, then reads that version's changelog section as the notes (without the
  heading line), failing in seconds if either is wrong; then it builds cargo-about 0.9.3 from
  source on every run (no cache), runs `tools/package.ps1 -Target x86_64-pc-windows-msvc`, writes
  `SHA256SUMS.txt` and publishes the GitHub **pre-release** "Brute Force Reloaded vX.Y.Z (alpha)"
  with the zip and the checksums attached, with no manual step. **A `v*` tag publishes at once**:
  never push a test tag. To test the workflow, run **Release** from the Actions tab (**Run
  workflow**): a dry run that uploads the zip, the checksums and the notes as an artifact and
  publishes nothing. `v0.1.0` was released by hand, so the workflow's first publish is the next
  version.

## Programs

Run from `viewer/`.

| Binary | What | Run |
|---|---|---|
| `bf_play` | The playable demo: the front end, the campaign's first missions, the deathmatch and squad deathmatch maps, the squad, weapons, skills and HUD | `cargo run --bin bf_play` (the test map: `-- --test`; the map editor: `-- --edit`; the import of a disc image: `-- --import <image.iso>` with `BF_GAME_DIR` naming the folder, since a cargo build doesn't import beside itself) |
| `bf_level` | Level viewer: the terrain, placed objects, liquids, sky and fog of a level (default Battle of Bulgar) | `cargo run --bin bf_level -- [level]` |
| `bf_viewer` (default) | Character and animation viewer, straight from the game's archives | `cargo run` |
| `glb_viewer` | Viewer for characters exported to `decompiled/characters/*.glb` | `cargo run --bin glb_viewer` |

## Tools

Run from the repository root, e.g. `python tools/xmb_tool.py --help`; each has its usage at the
top of the file.

| Tool | What it does |
|---|---|
| `tools/xmb_tool.py` | Binary XML (`.xmb`) and schema (`.xsb`) decoder, and the name hash; recovered names are in `tools/xmb_names.txt` |
| `tools/xbe_tool.py` | `default.xbe`: header, sections, XDK libraries, kernel imports, disassembly |
| `tools/tex_tool.py` | Texture libraries (`.tex` + `textures-*.xmb`) to PNG or DDS |
| `tools/xwb_tool.py` | XACT wave banks (music, sounds, voices): list, extract to WAV, replace an entry, rebuild |
| `tools/ale_tool.py` | ALE effect libraries (`effects-<level>.ale`): effects and their nodes |
| `tools/char_render.py` | Renders a character playing an animation; `gltf` exports it with `tools/gltf_export.py` |
| `tools/build_decompiled.py` | Regenerates `decompiled/` from the disc in `Brute Force/` |
| `tools/convert_movies.py` | Converts all 40 Bink movies (`Brute Force/data/movies/*.bik`) to `decompiled/movies/<name>/` with ffmpeg |
| `tools/convert_demos.py` | Converts the Xbox Game Demos launcher's UI pictures, sounds, previews and five demo videos (`Brute Force/cdxmedia/`, `Brute Force/videos/`) to `decompiled/demos/` |
| `tools/fn.py` | Prints decompiled functions from `decompiled/xbe/ghidra/` by address or name |
| `tools/xbe_peek.py` | Reads floats, ints or dwords from `default.xbe` by virtual address |
| `tools/xbe_tga.py` | Finds and extracts the TGA images compiled into `default.xbe` (the boot screen's emblem and "Loading" in five languages) to PNG |
| `tools/package.ps1` | Builds the release exe and packs the zip a player downloads: the exe, its README, the licence, the changelog and the third-party notices (made with cargo-about from `tools/package/about.toml` and `tools/package/notices/`), no file of the game's (PowerShell; from any folder, as it runs cargo in `viewer\`; [viewer/docs/release.md](viewer/docs/release.md)) |
| `tools/capture_diff.py` | Checks that two runs of the demo repeat (#240): compares two `BF_CAPTURE` folders frame by frame, or the `state` lines two runs print with `BF_STATE_LOG=1` ([viewer/docs/testtools/captures.md](viewer/docs/testtools/captures.md)) |
| `tools/ghidra_scripts/` | Ghidra headless scripts: `ExportDecomp.java` writes every function as C; `CreateFunctions.java` creates the functions in `call_targets.txt` that the analysis missed |
| `tools/run_ghidra.sh`, `tools/run_ghidra_pass2.sh` | The headless Ghidra runs; their output goes to `decompiled/xbe/ghidra/` |

Ghidra itself (12.0.3, with the XboxDev ghidra-xbe extension; Java 21 or later) and its project
are installed locally under `tools/` and kept out of the repository.

## Licence

The code is MIT licensed (see [LICENSE](LICENSE)). The libraries it is built with, and Bevy's Fira
Mono font, keep their own licences: the release zip lists them in `THIRD-PARTY-NOTICES.txt`
([viewer/docs/release.md](viewer/docs/release.md)). Brute Force and its assets belong to their
owners.
