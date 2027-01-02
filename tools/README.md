# Tools

Python tools for the game's file formats and the decompilation, the release script and the Ghidra scripts.
Back to the [project README](../README.md).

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
| `tools/package.ps1` | Builds the release exe and packs the zip a player downloads: the exe, its README, the licence, the changelog and the third-party notices (made with cargo-about from `tools/package/about.toml` and `tools/package/notices/`), no file of the game's (PowerShell; from any folder, as it runs cargo in `viewer\`; [viewer/docs/release.md](../viewer/docs/release.md)) |
| `tools/capture_diff.py` | Checks that two runs of Reloaded repeat (#240): compares two `BF_CAPTURE` folders frame by frame, or the `state` lines two runs print with `BF_STATE_LOG=1` ([viewer/docs/testtools/captures.md](../viewer/docs/testtools/captures.md)) |
| `tools/heavy.py` | The launcher for heavy runs (a build, a test suite, a simulation, a game run): a limit on each one's threads, low priority and a line, so that several developers' work shares the PC. It also keeps who has which build slot, and `status` lists what runs and waits. What the worktrees share is in `D:/cargo-target/heavy`: a `limits.json` there changes the limits for all of them (`{"sim": 4}`), and `BF_HEAVY_DIR` names another folder, for a test that must not get in the real line. `tools/test_heavy.py` checks it |
| `tools/branches.py` | Lists the working branches that are behind `main` and what merging it would do (conflicts, changelog lines that would move), merges it into the ones without a conflict (it settles the changelog where both sides only added lines), and builds and tests branches in a build slot |
| `tools/ghidra_scripts/` | Ghidra headless scripts: `ExportDecomp.java` writes every function as C; `CreateFunctions.java` creates the functions in `call_targets.txt` that the analysis missed |
| `tools/run_ghidra.sh`, `tools/run_ghidra_pass2.sh` | The headless Ghidra runs; their output goes to `decompiled/xbe/ghidra/` |

Ghidra itself (12.0.3, with the XboxDev ghidra-xbe extension; Java 21 or later) and its project
are installed locally under `tools/` and kept out of the repository.
