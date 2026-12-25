# Building from source

How to build and run Reloaded from this repository. To play it, use the
[download](../../README.md#download) instead. Back to the [project README](../../README.md).

## The game's files

Copy the disc's contents to `Brute Force/` at the repository's root, so that `Brute Force/data/common.tgz`
exists. To keep them somewhere else, set `BF_DATA_DIR` to their `data` folder. A git worktree has no
`Brute Force/` of its own, so it needs `BF_DATA_DIR` too.

The programs look in `BF_DATA_DIR` first, then a player's copy made by the setup, then `Brute Force/data`:
the full order is in [game-files.md](game-files.md). Without the files `bf_play` opens the first-run setup
([setup.md](setup.md)); with `BF_SETTINGS` set it says what is missing and exits with code 1.

`Brute Force/` and `decompiled/` (what the tools extract from it) are git-ignored. Never commit them.

## The toolchain

* Rust `stable-x86_64-pc-windows-gnu`, with WinLibs MinGW-w64 for the `dlltool` and `as` that the bundled
  MinGW kit lacks. CI and the release build with MSVC at a pinned version, 1.99.0
  ([release.md](release.md), "The Rust version"): keep the PC on the same one.
* The GNU `dlltool` fails on a path with a space in it. If the project's path has one, send the build
  output elsewhere in a local, uncommitted `viewer/.cargo/config.toml`:

  ```toml
  [build]
  target-dir = "C:/Users/<you>/.cargo/target/bf_viewer"
  ```
* Bevy is pinned to 0.16.1 in `viewer/Cargo.toml`. It breaks its API each release, so upgrade deliberately.

## Build and run

```
cd viewer
cargo run --bin bf_play
```

The first build compiles Bevy (about 7 minutes); later ones take under a minute. The dev profile optimises
the dependencies, so `cargo run` is smooth; `--release` is a second full build.

Run these from `viewer/`:

| Program | What | Run |
|---|---|---|
| `bf_play` | The game | `cargo run --bin bf_play` |
| | its test map | `cargo run --bin bf_play -- --test` |
| | its map editor | `cargo run --bin bf_play -- --edit` |
| `bf_level` | Level viewer: terrain, objects, liquids, sky and fog (Battle of Bulgar unless you name a level) | `cargo run --bin bf_level -- [level]` |
| `bf_viewer` | Character and animation viewer, straight from the game's archives | `cargo run` |
| `glb_viewer` | Viewer for characters exported to `decompiled/characters/*.glb` | `cargo run --bin glb_viewer` |

Controls are in [play/](play/README.md), and the test hooks (`BF_*` environment variables) are on each
area's page.

## The movies and demos

The menu's background, the opening, the briefings, the cutscene movies and the credits are frames converted
once from the game's Bink movies. This needs [ffmpeg](https://ffmpeg.org)
(`winget install Gyan.FFmpeg`). From the repository's root:

```
python tools/build_decompiled.py
python tools/convert_movies.py
python tools/convert_demos.py
```

The first extracts the game's data to `decompiled/`, the second converts all 40 movies (it skips complete
ones), and the third makes the title screen's Game Demos. The recipes are in [menu.md](menu.md) and
[briefing.md](briefing.md). A player's import does the same without Python ([import.md](import.md)).

To try the import itself from a cargo build, name the folder it writes to: set `BF_GAME_DIR` and run
`cargo run --bin bf_play -- --import <image.iso>`.

## Releases

`tools/package.ps1` builds the zip a player downloads, and pushing a `vX.Y.Z` tag publishes it at once:
never push a test tag. See [release.md](release.md).
