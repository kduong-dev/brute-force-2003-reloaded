# Brute Force Reloaded

An unofficial, fan-made rebuild of **Brute Force** (Digital Anvil / Microsoft Game Studios, Xbox, 2003)
for Windows PCs. It runs on the original game's own files, so it needs your own copy of the game: none
of the game's files are included here or in the download.

The [changelog](CHANGELOG.md) says what each version has and its known issues, and
the [milestones](https://github.com/kduong-dev/brute-force-2003-reloaded/milestones?sort=title&direction=asc) show what is planned.

[Download](#download) · [Controls](#controls) · [Changelog](CHANGELOG.md) ·
[Bugs and feedback](#bugs-and-feedback) · [Build from source](viewer/docs/building.md)

## What it is

Reloaded rebuilds the original game to look, sound and play as it did on the Xbox:

- **The campaign**, with Tex, Brutus, Hawk and Flint: squad orders, special skills, briefings and
  cutscenes.
- **Deathmatch and squad deathmatch** on the original arenas, with bots to play against.

It also adds things the original never had:

- a first-person view;
- a hummer to drive and a chopper to fly;
- a map editor;
- new squads and playable characters.

## Download

### What you need

| | |
|---|---|
| **Windows** | 10 or 11, 64-bit |
| **Graphics card** | DirectX 12 or Vulkan, 2 GB of video memory recommended |
| **Free space** | about 3.4 GB for the game's files, plus 0.1 GB for Reloaded |
| **The game** | an image (`.iso`) of your **European (PAL)** Brute Force disc |
| **ffmpeg** | optional, for the movies; the setup can install it for you |

Discs from other regions may not work: see the known issues in the [changelog](CHANGELOG.md).

### Install

1. Download the zip of the newest version from the
   [releases page](https://github.com/kduong-dev/brute-force-2003-reloaded/releases).
2. Unzip it into a folder you can write to, such as `C:\Games`. Avoid `C:\Program Files`, and Documents if
   OneDrive syncs it.
3. Start `BruteForceReloaded.exe`. If Windows warns you about it, click **More info**, then **Run anyway**.
4. Follow the setup. It asks for your disc image and a folder for the game's files, offers to install
   ffmpeg, and copies what it needs.
5. Play. Keep the disc image until the movies are converted; after that Reloaded doesn't need it.

Without ffmpeg the game still plays, but without its movies and the title screen's demos. To add them
later, install ffmpeg and drop the disc image onto `BruteForceReloaded.exe`.

If you leave "Check for new releases" ticked in the setup, Reloaded asks GitHub at each start whether a
newer version is out. It sends only its own version number and downloads nothing. You can turn this off in
Options, under Game Files.

The `README.txt` in the zip covers the rest: where your saves and settings are kept, moving the game's
files, and removing Reloaded.

## Controls

| Key | On foot |
|---|---|
| W A S D | Move |
| Mouse | Look and aim |
| Left button / right button (hold) | Fire / aim |
| Shift / Ctrl | Sprint / walk |
| Space / C / Z | Jump / dodge roll / crouch |
| Q / R | Switch weapon / reload |
| G | Use the selected item (hold to charge a grenade, let go to throw) |
| Tab | Next item (hold for the list) |
| B | Use a medkit |
| E (hold) | Use panels, turrets and vehicles |
| V | Special skill on or off |
| 1 2 3 4 | Play as Brutus, Flint, Hawk or Tex (hold for squad orders) |
| Backspace | Objectives, or the score board in a match |
| P | First-person view |
| Esc | Pause menu and settings |

The hummer and chopper controls are in the zip's `README.txt`.

## Bugs and feedback

**Found a bug?** Fill in the
[bug report form](https://github.com/kduong-dev/brute-force-2003-reloaded/issues/new?template=bug-report.yml).
Attach the log of that run if you can: it's in the `logs` folder beside the exe, usually `latest.log`, or
`previous.log` if you have started Reloaded again since.

**Ideas, questions or feedback?** Post them in
[Discussions](https://github.com/kduong-dev/brute-force-2003-reloaded/discussions).

## For developers

Reloaded is written in Rust with [Bevy](https://bevyengine.org).

| Where | What |
|---|---|
| [Building from source](viewer/docs/building.md) | The toolchain, the game's files, the programs and how to run them |
| [`viewer/`](viewer/) | The Rust crate: the game and the viewers |
| [`viewer/docs/`](viewer/docs/README.md) | How everything works, one page per area, with where each value comes from |
| [Code map](viewer/docs/code-map/README.md) | The original game's functions the project relies on |
| [`tools/`](tools/README.md) | Python tools for the game's file formats, and the Ghidra scripts |
| [Releases](viewer/docs/release.md) | The release zip, CI and how a release is made |

## Licence

The code is under the [MIT licence](LICENSE), and so are the models we made ourselves, in
[`viewer/assets/own/`](viewer/assets/own/). The libraries it's built with keep their own licences, listed
in the download's `THIRD-PARTY-NOTICES.txt`.

This project is not affiliated with or endorsed by Microsoft. Brute Force and its assets belong to their
owners.
