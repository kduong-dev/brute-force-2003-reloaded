# Brute Force Reloaded: notes for outside coding agents

This file is for coding agents from outside the project's own team that are handed one ticket
(Freebuff, Codebuff, Codex or any other). The project's own team works from `CLAUDE.md`. Don't follow
that file's team workflow (agent roles, the project board, merging).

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
  this machine. A fresh clone doesn't have them, so work in a fresh clone. (Passing the data folder to the
  game with `BF_DATA_DIR`, below, is fine: the game reads it, you don't.)
- **Don't search outside the repo**, and never search the user's home folder or a drive root: the home
  folder holds OneDrive, and a search there downloads its files.
- **Don't push** or merge, don't create or edit GitHub issues, pull requests or the project board, and
  don't change `CLAUDE.md`, `.claude/` or this file. Work on a branch of your own and commit there.
- **Don't touch the player's own files:** `%APPDATA%\BruteForceReloaded\` (the settings and the saved
  profiles).
- **Don't work in the team's checkout**, `C:/Users/Kevin/projects/github/XBE Mod`: never check out a
  branch there, commit there or build there. The team works in it, and a switched branch under it breaks
  their work.

## Starting a ticket

- **Read the ticket and all its comments:** `gh issue view <N> --comments` (reading is fine; only
  writing is off limits). The comments are newer than the body: where they disagree, the comments win.
- Read the ticket's area page in `viewer/docs/` and the code it names.
- **A value the ticket and the docs don't give is a question, not a guess.** You can't read the game's
  data or code to look it up. Say in your report what you needed and what you did meanwhile (a value
  marked as a guess in its comment, or the part left out).
- In your own clone, start from an up-to-date main: `git fetch origin` and
  `git switch -c <tool>/<N>-<short-slug> origin/main` (`codex/853-respawn`, say). One branch per ticket.
  Branch names follow https://conventionalbranch.org/: if your tool isn't one of its agent prefixes
  (`claude/`, `codex/`, `copilot/`, `cursor/`), use `ai/`.
  For a later round on the same ticket, keep the branch and add commits to it.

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
- Others build and test on the same PC. Put the launcher in front of each `cargo` command and game run
  below: `python ../tools/heavy.py -- cargo build --bins --locked`. It limits the run's threads, and may have
  it wait in line first (`python tools/heavy.py status` shows the line).
- Run these from `viewer/`. **All of them must pass with no errors and no warnings**, because the
  project's CI runs the same checks and fails on any warning, the test build's included:

  ```sh
  cargo build --bins --locked
  cargo rustc --lib --profile test --locked -- -D warnings
  cargo rustc --bin bf_play --profile test --locked -- -D warnings
  cargo test --locked --lib --bin bf_play
  ```

  The two `cargo rustc` lines catch what `cargo build` doesn't show: code that is used only outside
  tests (a `#[cfg(test)]` early return leaves the real path unused in the test build, for example; use
  `if cfg!(test) { return ...; }` instead, which keeps it compiled). Don't add `RUSTFLAGS`: it rebuilds
  every dependency.
- `--locked`: don't change `Cargo.lock` unless the ticket adds a dependency.

## Line endings and the diff

- Git turns this checkout's line endings into CRLF on Windows. Keep each file's endings as they are:
  write LF or the file's own CRLF, never `\r\r\n`, and never re-save a whole file just to change a line.
- Before each commit, run `git diff --check` (it must print nothing) and look at `git diff --stat`: a
  file whose every line changed is a line-ending accident, not your change.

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
- **Such a run is a "private run"**: any `BF_TEST_*` hook, `BF_CAPTURE`, `BF_BACKGROUND`, or
  `BF_SETTINGS` set to anything (`none` included) makes one. A private run shows no message boxes or
  dialogs and leaves the player's folders alone. To see a box the player would see, you can't use a
  private run; say so in your report instead of working around it.
- The other test hooks are listed in `viewer/docs/testtools/`.
- **Comparing runs:** captures repeat exactly on this machine, so compare a run of your branch with a
  run of main (the same hooks) with `python tools/capture_diff.py frames <a> <b>`, and treat any
  difference as real. One exception: a change to `viewer/Cargo.toml` or `Cargo.lock` alone can move
  single pixels. If your branch changes them, build main with your branch's two files before comparing.
  `viewer/docs/testtools/captures.md` has the rest.
- Put captures and scratch files outside the repo, and delete the frames once you have looked at them.

## Conventions

- **Faithful to the game.** Values come from the game's data or are measured. A value that is
  Reloaded's own choice says so in its comment, and a guess is called a guess.
- **Doc comments:** every const, struct and fn gets one, saying what it is and where its value came from.
  Write plain sentences, and match the voice of the code around it.
- **Test hooks:** a new one is a `BF_*` environment variable, documented in its comment and on its area's
  docs page and in `viewer/docs/testtools/test-hooks.md`.
- **Docs:** every change updates its area's page in `viewer/docs/`. For an area that is a folder, update
  the file of the section you touched. Say what changed and how you checked it.
- **Commits:** a short imperative subject, and a body that says why. End it with `Refs #N` for the
  ticket, not `Closes`: the team closes the ticket when it merges.

## When you're done

Report:
- the branch and its last commit;
- what you changed;
- how you checked it: the four build and test commands above, any runs and their commands;
- what you didn't check or had to guess, and any value you needed and didn't have;
- anything you found outside the ticket.

The team's reviewer and tester check the branch before it is merged.
