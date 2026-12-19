# Brute Force Reloaded: notes for outside coding agents

This file is for coding agents from outside the project's own team, such as Freebuff, Codebuff or
Codex, that are handed one ticket. The project's own team works from `CLAUDE.md`. Don't follow that file's team
workflow (agent roles, the project board, merging).

## What this is

Brute Force Reloaded is a reimplementation of Brute Force (Xbox, 2003). It runs on the original game's
own files, which the player supplies. Its releases are **alpha** (0.x). Call it "Brute Force Reloaded"
or "Reloaded", never "the demo".

| Path | What |
|---|---|
| `viewer/` | the Rust + Bevy 0.16 crate. `bf_play` is the game; `bf_level`, `bf_viewer` and `glb_viewer` are tools |
| `viewer/src/bf/` | readers for the game's file formats |
| `viewer/src/bin/play*.rs` | the game, one module per feature |
| `viewer/docs/` | one page per area, indexed by `viewer/docs/README.md`. Read the page for your area first |
| `tools/` | the Python format tools |

## Never

- **Don't open, search, copy or commit** `Brute Force/`, `Brute Force DLC/`, `decompiled/` or `todo/`. They hold the original
  game's data, its decompiled code and reference footage. They are git-ignored, and none of them may leave
  this machine. A fresh clone doesn't have them, so work in a fresh clone.
- **Don't search outside the repo**, and never search the user's home folder or a drive root: the home
  folder holds OneDrive, and a search there downloads its files.
- **Don't push** or merge, don't create or edit GitHub issues, pull requests or the project board, and
  don't change `CLAUDE.md`, `.claude/` or this file. Work on a branch of your own and commit there.
- **Don't touch the player's own files:** `%APPDATA%\BruteForceReloaded\` (the settings and the saved
  profiles).

## Building

- The repo's path may have a space in it, and the GNU toolchain fails on that, so build into a folder
  outside it. Each outside tool has its own build folder, kept between tickets so a build only redoes what
  changed:

  | Tool | `CARGO_TARGET_DIR` |
  |---|---|
  | Freebuff (or Codebuff) | `C:/Users/Kevin/.cargo/target/bf_freebuff` |
  | Codex | `C:/Users/Kevin/.cargo/target/bf_codex` |
  | another tool | `C:/Users/Kevin/.cargo/target/bf_<tool>`, named after it |

  If two sessions of the same tool run at once, give the second one a folder of its own
  (`bf_freebuff2`, say). **Never use a `bf_slot*` folder or `bf_viewer`**: they belong to the project's
  own team, and nothing shows when one of them is in use.
- Before your first build in a folder that last built another clone or branch, run
  `touch viewer/src/lib.rs`. Otherwise cargo can hand back that tree's compiled library as fresh.
- Run the build from `viewer/`: `cargo build --bins`. It must finish with **no errors and no warnings**.
  Run `cargo test --bin bf_play` and `cargo test --lib`, and check that they pass.

## Running the game (only if your ticket needs it)

- Point it at the game data with `BF_DATA_DIR`, and only when you were given that path.
- Run it like this, so it is silent, takes no focus and never reads or writes the player's settings or
  saves:

  ```sh
  BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_SAVES_DIR=<a scratch folder> \
  BF_MAP=<map> BF_CAPTURE=<scratch dir> BF_CAPTURE_FRAMES=<n> cargo run -q --bin bf_play
  ```

- Every run has a `BF_MAP` and a bounded length. Without a map it waits in the menus until it is
  killed.
- The other test hooks are listed in `viewer/docs/testtools/`.
- Put captures and scratch files outside the repo, and delete the frames once you have looked at them.

## Conventions

- **Faithful to the game.** Values come from the game's data or are measured. A value that is
  Reloaded's own choice says so in its comment, and a guess is called a guess.
- **Doc comments:** every const, struct and fn gets one, saying what it is and where its value came from.
  Write plain sentences, and match the voice of the code around it.
- **Test hooks:** a new one is a `BF_*` environment variable, documented in its comment and on its area's
  docs page.
- **Docs:** every change updates its area's page in `viewer/docs/`. For an area that is a folder, update
  the file of the section you touched. Say what changed and how you checked it.
- **Commits:** a short imperative subject, and a body that says why. End it with `Refs #N` for the
  ticket, not `Closes`: the team closes the ticket when it merges.

## When you're done

Report:
- the branch and its last commit;
- what you changed;
- how you checked it: the build, the tests, any runs and their commands;
- what you didn't check or had to guess;
- anything you found outside the ticket.

The team's reviewer and tester check the branch before it is merged.
