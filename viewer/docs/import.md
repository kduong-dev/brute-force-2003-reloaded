# Importing the disc's files (#763, the release epic #44)

`src/import.rs` (the import, in the lib), `src/bf/xdvdfs.rs` (the Xbox disc's file system),
`src/bf/xbe.rs` (an executable's certificate), `src/sha1.rs` (SHA-1), and in bf_play
`src/bin/play_import.rs` (its ways in, and its thread) and `src/bin/play_setup.rs` (the first-run setup
that is its front since #801, [setup.md](setup.md); `src/bin/play_game_files.rs` puts it up,
[game-files.md](game-files.md)). Reloaded plays the original game from the player's own copy of the
disc, and a PC can't open an Xbox disc: the import copies the files Reloaded reads out of a disc image
(an `.iso`) into `game\` beside the exe (or the folder the player chose at the setup), once, where the
lookup finds them (game-files.md, "The order").
The research behind it (the two images here, the region check, the runtime reads) is the git-ignored
`todo/44-release/leads.md` §1, §3 and §4 (44-2).

## For a player

* Start Reloaded without the files: the first-run setup comes up (#801, [setup.md](setup.md)): choose
  the disc image (Browse, or drop it on the window), the folder the files go in (`game\` beside the exe
  at first), get ffmpeg or go on without it, then the copy with one bar (about 20 s from a hard disk for
  the files), and the game starts in the same run. The next start finds the chosen folder by itself.
* Or drop the `.iso` on `bf_play.exe` itself (Explorer starts the exe with the image's path): the setup,
  that disc chosen, before anything is read.
* Or on the console: `bf_play.exe --import "D:\Games\Brute Force.iso"`, then start Reloaded. It writes
  the folder a setup chose before (the saves' install file's `[game-files]`, read before the import
  starts), else `game\` beside the exe. The release's exe, `BruteForceReloaded.exe` in the zip (#765,
  [release.md](release.md)), is a Windows program with no console of its own, which a shell doesn't wait
  for. In a Command Prompt (cmd.exe), `start /wait BruteForceReloaded.exe --import "D:\Games\Brute
  Force.iso"` keeps the prompt until the import is done; in PowerShell, where `start` is `Start-Process`
  and has no `/wait`, `Start-Process -Wait .\BruteForceReloaded.exe '--import "D:\Games\Brute
  Force.iso"'` does. Its lines go to the console it was started from (play_release.rs `start_log`), or to
  the file or pipe its output is sent to; with neither, to its log (`logs\latest.log` beside the exe).
* A folder the disc was copied into works the same way, picked, dropped or named: its root (where
  `default.xbe` is) or its `data` folder.
* The files: 173 files, 1.17 GB from the European disc. Importing again copies nothing; an import that
  was stopped goes on from where it stopped.
* Then the movies (#764, "The movies" below): with ffmpeg on the PC, the import converts the disc's 40
  movies into `game\converted\movies\` (1.45 GB more; about 1.5 minutes from the console, 2 to 2.5 in
  the setup, here), then the title's Game Demos launcher into `game\converted\demos\` (#790, "The Game
  Demos launcher" below: 0.47 GB, half a minute to a minute). Reloaded doesn't include ffmpeg: the
  setup's "Movies and demos" page says whether it is there, offers winget's install, and goes on without
  it (the menu then on black, the title without DEMOS). Dropping the image on `bf_play.exe` later opens
  the setup with it, which converts them, copying nothing; on the setup's pages an ffmpeg winget has just
  installed is found without starting Reloaded again.
* Windows only (the product owner's decision for the first release).

## What it takes

Of the disc, what Reloaded reads (leads.md §2.2, `import::wanted`), the folders named as Reloaded names
them (`data`, `sounds`, `ml-sounds\en`, in lower case) and the files as the disc names them:

| On the disc | PAL disc |
|---|---|
| `default.xbe` | 1 |
| `data\*.tgz` (the common archive and the levels) | 56 |
| `data\sounds\*.xwb` (the levels' sounds, the music) | 55 |
| `data\ml-sounds\en\*.tgz` (the English voices, the menu's music) | 61 |
| **in all** | **173 files, 1,169,186,390 bytes** |

Not the movies' Bink files (`data\movies\`: they are converted instead, "The movies" below; the 25 fps
copies in `data\movies-pal\` aren't read), the other languages (#513), `default.xbe_orig`, `version.bin`
or the dashboard's files.

## The image

An Xbox disc's file system (XDVDFS, `bf/xdvdfs.rs`; the format as the analyst's
`todo/44-release/xdvdfs_ls.py` reads it): 2048-byte sectors; in the game partition, sector 32 is the
volume descriptor (`MICROSOFT*XBOX*MEDIA` at its start and at 0x7EC, the root table's sector at +20 and
size at +24, the volume's FILETIME at +28). A directory is a table of entries, a binary tree by name:
{left, right (in 4-byte steps from the table's start, 0 for none), sector, size, attributes (0x10 a
folder), the name's length, the name}, each 4-byte aligned, none across a sector, the rest of a sector
0xFF. An empty folder has size 0 or a table of 0xFF.

The game partition starts at 0 in an **xiso** (the game partition alone: both images here), at
0x18300000 in a **full image** of an original disc (XGD1, a redump), at 0xFD90000 (XGD2) or 0x2080000
(XGD3); `Volume::open` looks at each. The walk is in name order, each table once (a broken tree that
points back into itself ends). It has bounds no disc comes near, past which the tree is broken (#763's
review; measured on the 49 Xbox images in `D:\Emulators\Xbox\ISO\` with the analyst's lister): a table
of 1 MiB, 65,536 entries (the most there, Silent Hill 2's, has 16,568; Brute Force's PAL disc 718), 32
names deep (the deepest 8; Brute Force 6), a path of 512 bytes (the longest 88; Brute Force 51) and 4 MiB
of paths in all (the most 636,600 bytes; Brute Force 18,949). `Volume::read` reads a file whole only up to
64 MiB, and only bytes the image has. A name that no folder may have is no entry (`xdvdfs::safe_name`:
empty, `/`, `\`, `:`, `* ? " < > |` or a control character in it, or ending in a space or a dot, so `.`
and `..` too); the same rule holds for every name the import writes or takes away, a folder's files and
the manifest's paths. The PAL image's tables are packed, the Japan/Asia image's padded to whole sectors:
both are read.

What isn't a plain image of the disc is refused before anything is written, in plain words
(`import::Failure`):

| | The title, and what it says |
|---|---|
| nothing there | "There is no such file" |
| a compressed image (CSO `CISO`, CCI `CCIM`) | "That disc image is compressed": unpack it to a plain .iso first |
| an archive (zip, 7z, RAR, gzip) | "That is an archive, not a disc image": take the .iso out first |
| a part of a split image (`<name>.1.iso`, `.2.iso` ...), whether its files or its tables are in the next part | "That is part of a split disc image": join the parts first |
| an image whose files or tables run past its end | "That disc image is cut short" |
| no Xbox file system (a PC's ISO 9660 image, a text file) | "That isn't an Xbox disc image" |
| an Xbox disc without `default.xbe` | "That isn't Brute Force" |
| another game (its certificate's title id isn't 4D53001E "Brute Force") | "That isn't Brute Force": "Halo - Combat Evolved.iso is an Xbox disc image, but not Brute Force: it is Halo - Combat Evolved (title id 4D530004)." |
| Brute Force without `data\common.tgz` | "That isn't a whole copy of the disc" |
| a folder with no `default.xbe` (nor the `data` folder beside one) | "That isn't a copy of the Brute Force disc" |
| the folder the import fills itself, or its `data` (a junction to it too), or an image that is a file it writes there: the player's `game\` dropped on its own screen (#763's review: the copy takes `common.tgz` away first, and would then have none to copy) | "That is the folder the files go into": drop the disc image instead, or a copy of the disc kept in another folder |
| `game\` can't be made or written to | "Reloaded can't write its folder": move the Brute Force Reloaded folder somewhere you can write to (not under C:\Program Files) |
| not enough room (the files plus 64 MB) | "Not enough room on the drive", with what it needs and has |

The image is opened read-only, and only read.

## The disc: its region and version

`import::check` reads `default.xbe`'s certificate (`bf/xbe.rs`: the title id at +0x08, the title at
+0x0C, the media at +0x9C, the regions at +0xA0, the version at +0xAC, and the header's build time at
+0x114), and the region as leads.md §1.5 has it (`region_of`):

1. the certificate allows **one** region (1 the US, 2 Japan/Asia, 4 the rest of the world): that one;
2. it allows more (a region-free copy: the PAL image's `default.xbe` was patched to 7) and the disc keeps
   its own executable beside it as `default.xbe_orig` with one: that one (the PAL image's: 4, PAL);
3. neither: the disc's known `common.tgz` (the table below), else the region the folder's own
   `import.toml` records when it is a copy Reloaded made (both of the record's SHA-1s must be the folder's:
   #840, a copy's root or `data` folder chosen as the disc checked as the US), else
4. the disc's languages. `data\movies-pal\` (the 25 fps movies the game plays on a PAL console,
   FUN_001e8160) is Europe, `data\ml-sounds\jp\` or `ko\` Japan/Asia, and anything else the US, **a
   guess**: there is no US disc here to check.

A copy Reloaded made has no `default.xbe_orig`, no `data\movies\` and no launcher, so the setup and the
console say so ("The folder: a copy Reloaded made of the disc's files.") and offer no conversion (setup.md).

Reloaded knows two discs by their `data\common.tgz`'s SHA-1 (`import::KNOWN`, leads.md §1.1):

| Disc | `common.tgz` SHA-1 | `default.xbe` | files taken |
|---|---|---|---|
| Europe (PAL) | `3bd4ab08d0fecd912a85615d141cc87c36389998` | version 7, built 2003-05-07 | 173, 1,169,186,390 bytes |
| Japan/Asia | `adf5dd11138a1b93889aa95fc71f436cf90f3082` | version 3, built 2003-07-09 | 173, 1,169,074,156 bytes |

and says so, by the product owner's policy (#763):

* the PAL disc: "This is the disc Reloaded is made with: supported and tested."
* a US disc: imported, with a warning that Reloaded hasn't been tried with it;
* a Japan/Asia disc: imported, with a warning that it is a later build than the European disc (by the
  day its `default.xbe` was built: each region counts its versions on its own, so its 3 is later than the
  European 7) and that some things may not look or work right;
* a PAL disc whose files aren't the known disc's: imported, with a warning.

A warning is amber on the screen and starts with "Warning:" on the console. The disc's lines: the image
(its layout, the day its volume was written), the disc (title, title id, version, build day, region),
where the region was read when it isn't the certificate, the policy's line, and what will be copied.

## Where it writes

The folder the player chose at the first-run setup (#801, [setup.md](setup.md): its "Where the game's
files go" page, kept in the saves' install file and read as bf_play starts, before `--import` too, so the
console's import fills that folder: #801's review), else `game\` beside the exe (play_import.rs `target`,
game_dir.rs `home`): the folders the lookup reads second. `BF_GAME_DIR` names another (both the import's
folder and the lookup's, over the chosen one). A test run reads no install file, so its `--import` writes
`BF_GAME_DIR`'s folder or `game\` unless `BF_SAVES_DIR` names a saves folder. The setup refuses a folder
before the copy (no room, can't write, kept with the builds ...: setup.md "The pages"), in its own
words; the import still checks the same at its start. Never beside the exe of a cargo build's
folder (one with `.fingerprint` and `deps` in it: `target\debug`), nor of a folder under a cargo target
folder (cargo's `CACHEDIR.TAG` marks one) or under `.cargo` (the build slots, and main's baseline copies
in `.cargo\target\bf_main`, which have neither): every later run of that exe would read it (#762's and
#763's reviews, play_import.rs `cargo_build`, `with_builds`). That folder is refused with the reason
(on the setup's folder page "That folder is kept with Reloaded's builds", and another may be chosen;
`--import` ends with it, and so does a chosen folder there); `BF_GAME_DIR` names a folder for such a build.
With `BF_DATA_DIR` set the setup shows only what is missing, with Quit, and takes no drop (that run reads
only the folder the hook names), and `--import` still writes its folder (the chosen one, else `game\`).

## The copy, the manifest, and going on

* **The order:** the files by their place in the image (the fewest seeks), `data\common.tgz` last. Each
  is written to `<name>.part` in 4 MiB pieces, hashed on the way, flushed to the disk, its size checked,
  then renamed to its name. A copy that fails or is stopped takes its `.part` away.
* **No partial boot** (#762's review): the lookup takes a folder once its `data\common.tgz` is there
  (game-files.md), so an import that has anything to write first takes `common.tgz` away, and copies it
  last. A folder whose import stopped part way isn't the game's, and a run doesn't start on half a copy.
* **The manifest**, `game\import.toml` (Reloaded's own TOML, written through `import.toml.part`): written
  as the copy starts (`complete = false`), again after each file, and with `complete = true` after
  `common.tgz`. It says where the files came from (`source`, `layout`, `volume_date`), the disc (`title`,
  `title_id`, `version`, `region`, `region_from`, `region_free_copy`, `version_bin`, `known_disc`), its
  identity (`xbe_sha1`, `common_sha1`: the SHA-1s of its `default.xbe` and `common.tgz`), and each file
  with its size and SHA-1 under `[files]`.
* **Importing again** (`import::plan`): with the folder's manifest of the same disc (the same two
  SHA-1s), a file it lists that is there with its size is kept (`common.tgz` only if its SHA-1 is the
  manifest's too), the rest copied. A whole folder copies nothing and writes nothing. An import that was
  stopped (or killed: its `.part` is overwritten) goes on with the files it hadn't finished. With another
  disc's manifest, or none, every file is copied, and the files the earlier import wrote that this disc
  hasn't are taken away (only names the import writes: the player's own files stay). A manifest with a
  path that has a name no folder may have (`safe_name`: `data/..\..\x.tgz`) isn't Reloaded's: it isn't
  read, so nothing is kept or taken away by it (#763's review: such a path reached out of `game\`).
* **The repair:** a copy that is there and doesn't read (the "can't read" screen, game-files.md) is
  imported fresh when the image is dropped on that screen: every file copied again, whatever the
  manifest says (a broken file may have kept its size).

## The movies (#764)

Reloaded can't play Bink, so the import's last part turns the disc's movies (`data\movies\*.bik`, 40 on
the PAL disc) into JPEG frames and a stereo `audio.wav` each, in `game\converted\movies\<name>\`, where
the menu's background, the opening movies, the credits and the briefings find them (game-files.md, "The
order"). It is the conversion `tools/convert_movies.py` makes for a developer (briefing.md "Converting
the movies"), run by bf_play itself, since a player has no Python (`src/movies.rs`, in the lib; the
product owner's narrowing of #764):

* **The recipe**, by the movie's name (`movies::recipe`, `args`): `menuBack` at 15 frames a second, JPEG
  quality 4, no sound; `credits` and `end-mission` at 30, quality 5, track 0 alone; every other movie at
  30, quality 5, its four tracks mixed to stereo (menu.md "Starting up", the mix FUN_001781c0's routing).
  One ffmpeg makes a movie's frames and its sound together.
* **The names** (`movies::names`): as the campaign list names the movie (`common.tgz`'s
  `campaign-bf.xmb`, its `bink-file`s without `.bik`: `mb01`, `M01_CS2`, `hawk_intro_final`, `EndGame`
  ...), else the disc's (`menuBack`, `MGS_Logo_Final`, `credits`, `end-mission` ...). A name
  `xdvdfs::safe_name` refuses, as the folder's or in its temporary name, isn't converted: it is said and
  left out, as a file that isn't a Bink 1 movie is.
* **Whole** (`movies::complete`): as many frames as the movie's Bink header gives at the recipe's rate
  (its frames x the rate / the header's 2997/100, rounded, at least 1: menuBack's 1,140 at 29.97 a second
  make 571 at 15) and, with sound, an `audio.wav` that isn't empty. Each movie is made in `.<name>.part`,
  checked whole, then renamed to its name (a folder by that name taken away first), so a folder with a
  movie's name is always whole and nothing reads a `.part`. A movie that doesn't convert is said with
  ffmpeg's last lines, its `.part` taken away, and the others go on; the screen and the console list five
  of them at the most, and count the rest ("and 34 more."; so are the files left out).
* **Out of range** (#764's review): a header with no frames or more than 1,000,000, or a rate outside 1
  to 240 a second, isn't taken for a movie (left out, as a file that isn't Bink is), and the sums made of
  the headers can't overflow. A name is matched to `.bik` by its bytes, so one with a letter beyond ASCII
  (`naïves`) is just a name. A panic on the import's thread would still end the import, with "The import
  stopped on an error" (play_import.rs `panicked`, which says where the panic's own words are: the
  console, or a release build's log file, #833), so the screen's Esc and its wait never hang.
* **Again:** a whole folder is kept, so importing again converts only what is missing (and copies none
  of the files it has): a conversion that was stopped goes on with the movie it was on. The movies are
  planned before ffmpeg is looked for, so an import whose movies are all there needs no ffmpeg and says
  "All 40 movies were there already" (#764's review).
* **No movies:** a source without `data\movies\*.bik` (a copy of the disc made without them) has them
  missing, not "all 0 there": "The movies weren't converted: what was imported has none", and a player's
  run waits as it does without ffmpeg. Its last line says what the game lacks without them only when the
  folder has none from an earlier import; else "The 40 movies converted before stay." (`there_already`:
  the folders but a temporary one; #764's review).
* **The order:** the menu's background and the opening movies first (`movies::FIRST`, Reloaded's own: a
  conversion stopped early has what every start shows), then the rest by their place on the disc.
* **Reading the disc:** an image's movies are read where they are, through ffmpeg's `subfile` protocol
  (`subfile,,start,<byte>,end,<byte>,,:file:<image>`, the bytes from `import::Disc::at`), nothing written
  for them; an ffmpeg built without `subfile` gets each copied out first to `.<name>.bik.part`, taken
  away after. A folder the disc was copied into gives its files.
* **The room:** about 0.8 MB for each second of film, plus 64 MB (`BYTES_PER_SECOND`, a fit: the PAL
  disc's 1,998 s of film made 1.45 GB, 0.73 MB a second); with less free the movies aren't converted, and
  the message says what they need.

**ffmpeg** isn't part of Reloaded (the product owner's decision). It is the file `BF_FFMPEG` names (that
one only, when set), else `ffmpeg.exe` beside the exe, else the first on PATH, else the first on the
PATH Windows has now or in winget's Links folder (`movies::find`, "The PATH Windows has now" below), asked its
version (`-version`), whether it reads `subfile` (`-protocols`), and whether its filters have the options
the mix uses (`-h filter=amix` and `filter=alimiter`: amix's `normalize` and alimiter's `level`, `NEEDS`);
one without them is refused as too old, "the ffmpeg found (4.3.1) is too old for them", the option it lacks
under it (the message names no version: amix's `normalize` came with ffmpeg 4.4, convert_movies.py's
note, but when alimiter's `level` came isn't known here; #764's review). Esc or
the window's close kills these questions too. Each ffmpeg runs without a console
window (`CREATE_NO_WINDOW`: the release exe has none) and in a job object that the system closes when
Reloaded's process ends, however it ends, which kills it too. Its `-progress pipe:1` (the frames
written) moves the screen's bar. Without one, the files are in all the same, and the import says
(`movies::NoFfmpeg::lines`):

```
The movies weren't converted: that needs ffmpeg, a free program Reloaded doesn't include.
To get ffmpeg, run this in a command prompt (winget comes with Windows):
    winget install Gyan.FFmpeg
or download a Windows build from ffmpeg.org and put its ffmpeg.exe beside bf_play.exe, in:
    <the exe's folder>
Then drop the disc image on this window again: Reloaded converts the movies, and copies nothing it has already. If this message comes back, close the window and drop the image on bf_play.exe.
Without them the menu plays on black, and the opening movies, the credits and the briefings are left out.
```

(On the console the next-to-last line is "Then drop the disc image on bf_play.exe, or run bf_play.exe
--import again: ... If this message comes back, run it from a new command prompt.") After an import that
converted some of them, the first line counts the rest, "2 of the 40 movies weren't converted: ...", and
the last says only "Until then the game goes on without them." (`movies::Missing`: what the game lacks
is said when none is there; #764's review).

`BF_FFMPEG` naming a file that isn't there, or an ffmpeg that doesn't answer as one, has its own first
line. winget's `Gyan.FFmpeg` is Gyan Doshi's full build (`winget show --id Gyan.FFmpeg --exact`,
2026-12-13: 9.1, GPL-3.0); the movies were checked with his 7.1 essentials build (imageio-ffmpeg's).

**The PATH Windows has now** (`movies::fresh_places`, the product owner's decision on #764's review):
winget puts ffmpeg on the PATH of programs started after it, and a window still up has the PATH it
started with. So when neither the exe's folder nor that PATH has ffmpeg, Reloaded reads the PATH a new
program would get: the system's Path, then the user's, from the registry
(`HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Environment` and `HKCU\Environment`, value
`Path`, read with advapi32's `RegGetValueW`: Reloaded's own calls, no new library), a REG_EXPAND_SZ's
`%NAME%`s expanded from Reloaded's environment as Windows expands them (`expand`: `%LOCALAPPDATA%`, a
name it doesn't know left as it is), split at the `;`s outside quotes (`folders`); then winget's Links
folder itself, `%LOCALAPPDATA%\Microsoft\WinGet\Links`, where `winget install` links the programs it
installs (and which it adds to the user's Path). So the image dropped again on the same window finds an
ffmpeg installed meanwhile, and the message says so; closing the window is its fallback, should the
message come back. The console says where it was found: "on the system's PATH", "on the user's PATH",
"in winget's Links folder".

## The Game Demos launcher (#790)

The title's DEMOS opens Microsoft's Xbox "Game Demos" launcher (`demos.xbe`, CDX: menu.md "Game Demos",
`play_demos.rs`), drawn from its own files on the disc, none of which Reloaded reads as they are. After
the movies, the import makes them once into `game\converted\demos\`, in the layout a developer's
`tools/convert_demos.py` gives `decompiled\demos\`, the same conversion run by bf_play itself
(`src/demos.rs`, in the lib; `bf/cdx.rs` reads `cdx.inx`, `bf/xpr.rs` reads `cdx.xpr`):

| Made | From the disc | How |
|---|---|---|
| `ui\background.png`, `xbox_logo.png`, `arrow_up.png`, `arrow_down.png`, `select_bar.png`, `bar.png`, `loading_0.png`, `loading_1.png` | `cdxmedia\cdx.xpr` | its eight textures (XPR0; DXT3 and swizzled A8R8G8B8), the DXT colours widened as PIL widens them (`texture::Expand::Replicated`: the script's pictures pixel for pixel) |
| `ui\arialuni.ttf` | `cdxmedia\ArialUni.Ttf` | copied |
| `media\fx\fx.png`, `media\mech\mechassault.png` | the PNG previews `cdx.inx` names | copied, the path in lower case (`cdx::key_of`) |
| `ui\sound_0.wav` ... `sound_5.wav` | `cdxmedia\cdx.xwb` | its six waves (`audio::xwb_wav`) |
| `ui\ambient.wav` | `cdxmedia\ambient\ambient.wma` | ffmpeg, stereo at 44.1 kHz |
| `videos\<stem>\0001.jpg ...`, `audio.wav`, `.done` | the videos `cdx.inx` names: `videos\Amped2.xmv`, `fable.xmv`, `halo2.bik`, `pso.xmv`, `sudeki.xmv` | ffmpeg: the first picture at 30 frames a second, JPEG quality 5, the first sound stereo at 44.1 kHz; Amped 2's black lead-in cut (`demos::TRIM`, 163 / 30 = 5.433 s: by time for the picture, by 260,784 samples at 48 kHz for the sound) |
| `cdx.inx` | `cdxmedia\cdx.inx` | copied, last |

From the PAL disc: 24 parts, 19,731 files, 0.47 GB (466,956,987 bytes), in 32.5 s after the movies on
the console here (the videos 5 to 8 s each, the sound bed 0.2 s, the rest under 0.1 s).

* **The same files as the script's:** every picture's pixels, every sound, the font, the previews, the
  config, every frame and every `audio.wav` are the developer's `decompiled\demos\` byte for byte (19,726
  of 19,731 files; PNGs by their pixels, as their encoders differ); a `.done` differs only in its line
  ends (the script, Python on Windows, writes CR LF; the import LF; each reads the other's).
* **Whole:** a video is made in `videos\.<stem>.part` and renamed when ffmpeg has ended well with frames
  and an `audio.wav`, with a `.done` naming its frames and its cut ("3886", "trim 5.433 48000"); any
  other file under `.<name>.part`, renamed when written. A video's folder is kept when its `.done` says
  as many frames as it has and its cut (`demos::whole`, the script's check with the frames counted), any
  other part when its file is there, the config when it is the disc's. So importing again makes only
  what is missing, and a stop leaves no part half made.
* **The config last** (Reloaded's own order): `play_demos.rs` reads the launcher only when `cdx.inx` is
  there with its background and font, and without the launcher the title leaves DEMOS out, as the game's
  title does when `d:\demos.xbe` isn't on the disc (menu.md "Game Demos": 0xf8a6f). So `cdx.inx` is
  written once the parts that need ffmpeg have run, never while there's no ffmpeg: DEMOS appears with a
  launcher that has its videos and its sound bed.
* **Without ffmpeg** the pictures, the sounds, the font and the previews are made (they need none), and
  the import's one message says what waits for it, the movies' and the launcher's together
  (`movies::Missing::launcher`, play_import.rs `Converted::lines`):

  ```
  The movies and the Game Demos launcher weren't converted: that needs ffmpeg, a free program Reloaded doesn't include.
  ...
  Then drop the disc image on this window again: Reloaded converts the movies and the Game Demos launcher, and copies nothing it has already. ...
  Without them the menu plays on black, and the opening movies, the credits, the briefings and the title's DEMOS are left out.
  ```

  With the movies there and the launcher waiting: "The Game Demos launcher wasn't converted: ..." and
  "Until then the title's DEMOS is left out." (on the screen without the movies' "All 40 movies were
  there already" over it, which the console keeps: with it and `BF_FFMPEG`'s path the screen's Esc line
  was below the window's edge; play_import.rs `Converted::lines`). A player's run waits on the words with "Press Enter to
  continue without them." (without the movies: `CONTINUE`; without the launcher alone: "... without the
  Game Demos launcher."; a launcher video that didn't convert: "Press Enter to continue.", the launcher
  saying so on that video: "This video hasn't been converted. Drop the disc image on bf_play.exe to
  convert it.").
* **ffmpeg** is the movies', looked for once for both (`movies::Once`) and only when a part needs it, and
  run as theirs is (`movies::run_ffmpeg`: no window, the job object, its progress read, Esc or the
  window's close killing it within 0.1 s); the disc's videos and sound bed are read through `subfile`, or
  copied out first (`movies::input_of`). A disc whose config doesn't read, or the drive without the room
  (the videos at the movies' 0.8 MB a second of their length, the sound bed at 10 times its WMA's bytes:
  a fit, it made 8.8), is said, and the files and the movies stay in. A disc without
  `cdxmedia\cdx.inx` (a copy made without it) has no launcher: nothing is made, and the title leaves
  DEMOS out.
* **The videos' lengths**, for the bar and the room: a Bink's from its header (halo2: 4,704 frames at
  29.97 make 4,709 at 30); an XMV's from its header's duration at +28, which is about twice the length
  ffmpeg converts on this disc, so it is halved (a fit: fable's 208,608 for 3,131 frames, 104.4 s; within
  3% for the four), less the cut.

## On the screen: the setup (#801)

Since #801 the import's front is the first-run setup ([setup.md](setup.md)). Its disc page runs the
import's checks (`open`, `check`) as soon as a disc is chosen (Browse, a drop, or named), its folder page
the import's look at the folder (`import::survey`: the disc's own folder, the room, what an earlier copy
left) and `import::can_write`, and its copy page starts the import's thread (play_import.rs
`Running::start`, as #763's drop did) and shows its status each frame: one bar over the copy, the movies
and the launcher, the step, the file, movie or part at hand (the lines #763, #764 and #790 put under
their bars: "590 of 1,169 MB (51%): data\ml-sounds\en\m07_a-en.tgz, 67 of 173", "mb01, 21 of 40: 3,609
of 3,982 frames (50% of the movies)", "videos/halo2, 4 of 7: 2,986 of 4,709 frames (51% of the
launcher)"), and the time left. What #763's screen said in lines (the disc's, the plan's, the summaries,
the refusals) is on the pages it belongs to; the console has all of it as before. The folders the lookup
looked in are still said on the console only (#763's lead: a player can't act on them).

* **Cancel** (the button, Esc, B) stops the import at its next 4 MiB, as #763's Esc did, and the page
  says what was kept, with Copy again. **Closing the window** does the same: the import's handle stops it
  and waits for its thread when the app's world is dropped (play_import.rs `Running`), so the files copied
  so far and the manifest stay, with no `.part`. While the movies or the launcher (#790) convert, either
  kills ffmpeg within 0.1 s (`movies::POLL`) and takes its `.part` away; what was converted so far stays,
  and the next import converts the rest (the launcher's `cdx.inx` waits for it, so DEMOS stays out till
  then). A process killed outright takes its ffmpeg with it (the job object), and may leave a `.part`,
  which the next import replaces.
* **Done:** the setup's last page has the summaries ("Copied 173 files (1.17 GB) in 5.0 s, 235 MB/s",
  the movies', the launcher's) and what is missing, with how to add it later. Its Play runs the boot again
  in the same run, no restart (the product owner's choice): play_menu.rs `finish_boot` reads the DNA
  unlocks again first (play_unlocks.rs `reload`: the only game data read as the app is built, which found
  no `common.tgz` then), starts the boot's thread again, and the page stays up ("Starting the game...")
  until it has read the files; then the menu comes in as at any start. #764's wait on the words ("Press
  Enter to continue without the movies.") is that page now: the player reads it and presses Play.
* **Refused, or stopped:** the refusal's words on the page they belong to (the disc's on the disc page,
  the folder's on the folder page, the import's own at its start on the copy page), with what to do.
* **An image named on the command line** (an `.iso` dropped on the exe) puts the setup up as the boot
  starts, that disc chosen and checked, before anything is read; with the game's files there, its first
  page offers Play now beside Next. A run that starts a map (`BF_MAP`) imports it on the console first,
  then plays, as before. A test run whose named image is refused while the files are there starts the
  game with them, as #763's review had it (play_game_files.rs `Screen::Start`).
* No system of its own: `finish_boot`, already in `Update`'s boot chain, runs it, so every schedule's
  order is the one Reloaded had (`BF_SCHEDULE_DUMP`).

## The console

`bf_play --import <image>` runs before anything else (no window, no settings file, no game file read)
and exits with 0 once the files are in (whatever came of the movies and the launcher: without ffmpeg it
says how to get it, as the screen does), 1 when the image is refused or the copy stops, 2 with no image named. A
relative path is taken from the working folder (`--import data` names that folder whole):

```
Brute Force Reloaded v0.1.0 (alpha): importing the disc's files
    from  D:\Emulators\Xbox\ISO\Brute Force.iso
    into  C:\...\t763dev\run\game
The image: an xiso (the disc's game partition alone), its volume written 2022-11-20.
The disc: Brute Force (title id 4D53001E), version 7, built 2003-05-07, Europe (PAL).
A region-free copy: its default.xbe is made to run in every region, so the region is the disc's own executable's, kept beside it as default.xbe_orig (Europe (PAL)).
This is the disc Reloaded is made with: supported and tested.
173 files, 1.17 GB: default.xbe and, of the data folder, the .tgz files, sounds\ and ml-sounds\en\.
173 files to copy (1.17 GB), 0 there already; 122.23 GB free on the drive.
    120 of 1,169 MB (10%): data\m02_b.tgz, 14 of 173
    ...
    1,169 of 1,169 MB (100%): data\common.tgz, 173 of 173
Copied 173 files (1.17 GB) in 18.4 s, 63 MB/s; 0 were there already.
Converting the movies with ffmpeg 7.1-essentials_build-www.gyan.dev (C:\...\ffmpeg.exe, BF_FFMPEG).
40 movies to convert (33 min of film, about 1.60 GB), 0 there already; 159.42 GB free on the drive.
    menuBack, 1 of 40: 571 files, 8 MB, 0.6 s
    MGS_Logo_Final, 2 of 40: 301 files, 6 MB, 0.4 s
    ...
    Tex_Intro_Final, 40 of 40: 1438 files, 23 MB, 1.6 s
Converted 40 movies (1.45 GB, 59,432 files) in 1 min 30 s with ffmpeg 7.1-essentials_build-www.gyan.dev; 0 were there already.
Converting the Game Demos launcher with ffmpeg 7.1-essentials_build-www.gyan.dev (C:\...\ffmpeg.exe, BF_FFMPEG).
The Game Demos launcher: 24 parts to make (5 videos, 11 min; about 0.64 GB), 0 there already; 139.05 GB free on the drive.
    ui/background.png, 1 of 24: 1 file, 178 KB, 0.0 s
    ...
    ui/ambient.wav, 18 of 24: 1 file, 57 MB, 0.2 s
    videos/amped2, 19 of 24: 3888 files, 99 MB, 5.9 s
    ...
    cdx.inx, 24 of 24: 1 file, 8 KB, 0.0 s
Converted the Game Demos launcher (0.47 GB, 19,731 files) in 32.5 s with ffmpeg 7.1-essentials_build-www.gyan.dev.
The game's files are in C:\...\t763dev\run\game: start Brute Force Reloaded (bf_play.exe).
```

Importing again says "All 173 files are there already", "All 40 movies were there already: nothing
was converted." and "The Game Demos launcher was there already: nothing was converted." A movie that
doesn't convert is said on its line ("mb01, 21 of 40: didn't convert: ...") and in a warning after; a
launcher's part the same ("videos/pso, 22 of 24: didn't convert: ..."). Without ffmpeg the launcher's
plan line ends on what is made now ("... Without ffmpeg, the 17 that don't need it are made now, and
the other 7 wait for it."), its 17 lines follow, and the one message for both comes after.

A refusal goes to standard error, as the missing-files message does. The screen's import says the same
on the console.

## Test hooks

* `BF_GAME_DIR=<folder>` (game_dir.rs `GAME_HOOK`): the folder of a player's copy in place of `game\`
  beside the exe: where the import writes, and the lookup's second place. **A test imports into a scratch
  folder with it, or with the exe copied into one, never beside a build slot's exe** (the import refuses
  a cargo build's folder anyway). Empty is unset.
* `BF_TEST_DROP=<path>` (play_import.rs `DROP_HOOK`): that image or folder dropped on the window at the
  first-run setup's 30th frame (play_setup.rs `DROP_FRAME`; #763's screen's 20th), as the window's drop
  event, so the disc is taken as a player's drop takes it; the setup then goes on by itself (setup.md,
  "Test hooks"). A `BF_TEST_` hook, so a test run (the player's settings are left alone). A run with no
  setup to drop on (one that starts a map, or whose files are there and read) says so and exits with 1.
* `BF_FFMPEG=<file>` (movies.rs `FFMPEG_HOOK`, #764): the ffmpeg the movies and the Game Demos
  launcher (#790) are converted with, over
  the one beside the exe, PATH's and the PATH Windows has now (`fresh_places`); a file that isn't there is said ("names an ffmpeg that isn't
  there") and no other is looked for, so a missing path tests the import without ffmpeg.
  `tools/convert_movies.py` reads it too (`tools/convert_demos.py` doesn't). Empty is unset.
* `BF_TEST_IMPORT_WAIT=<frames>` (play_setup.rs `WAIT_HOOK`, #764): a setup going on by itself waits that
  many frames on its last page (what was converted and what is missing) before Play, so the page is
  seen.
* `BF_IMPORT_SHOTS=<folder>` (play_setup.rs `SHOTS_HOOK`, the setup's since #801): the window saved as
  the setup goes, numbered in order: by itself, each page as it comes up and the moments `checked`,
  `surveyed`, `copy-25`, `copy-50`, `copy-75`, `movies` and `movies-50` (the movies' conversion started,
  and half way by the frames: #764), `demos` and `demos-50` (the launcher's, started and half way by its
  videos' frames: #790), `done`, `refused`, `stopped` or `failed`, each 4 frames after its moment at the
  soonest and none before the setup's 20th frame; or at `BF_TEST_SETUP`'s `shot:` steps (setup.md). A run
  whose setup going by itself meets a refusal or a stop quits 20 frames after that shot, with 1; one
  whose copy is done quits once the boot has read the files, unless `BF_MENU_SHOT` is set, whose menu
  shot ends it (play_menu.rs). A test run's marker (play_settings.rs `TEST_HOOKS`).
* A test run whose setup goes by itself and meets a refusal or a stop, without `BF_IMPORT_SHOTS`, says
  why and exits with 1: nobody watches its window. One whose copy is done goes on as its other hooks say
  (give it a bound: `BF_MENU_SHOT`, or a timeout).
* The one exception to both: an image named first (on the command line or dropped on the exe) that is
  refused while the game's files are found. Reloaded then starts with those files (`Screen::Start`), with
  no exit 1, so such a run needs its own bound.
* The setup's own hooks (`BF_TEST_SETUP`, `BF_TEST_PICK`, `BF_TEST_WINGET`, `BF_TEST_FREE`,
  `BF_TEST_SETUP_FAIL`, whose `copy` and `convert` make the import's thread panic, and
  `BF_TEST_DESKTOP` and `BF_TEST_REPLACE` for the desktop shortcut, #849) are in
  [setup.md](setup.md), "Test hooks".

The images here (`D:\Emulators\Xbox\ISO\`) are opened read-only; a test's imported copy (1.2 GB, 2.7
GB with the movies, 3.1 GB with the launcher) goes in the agent's scratch folder and is deleted after. There is no ffmpeg on
PATH here: a test names imageio-ffmpeg's with `BF_FFMPEG` (`python -c "import imageio_ffmpeg;
print(imageio_ffmpeg.get_ffmpeg_exe())"`).

## How it was checked

#801's checks of the import through the first-run setup (a whole copy with and without ffmpeg, Cancel
and Copy again, the refusals on its pages, a second start that finds the chosen folder) are in
[setup.md](setup.md), "How it was checked". The screens #763, #764 and #790 checked below are the
setup's pages now; the console's runs are as they were.

#763's build against main's 681dae0 exe, every run with `BF_MUTE=1`, the exe copied into empty scratch
folders (never a build slot's), the images in `D:\Emulators\Xbox\ISO\` read-only (their size and time
the same after every run):

* `cargo build --bins`: no warnings. `cargo test -q` (the branch merged with main's 04e5b31): the
  library's 218 tests (2 ignored) and bf_play's 1428 (1 ignored) pass. Among them `bf::xdvdfs` (a volume
  made in memory, read at 0 and behind 0x18300000 bytes through a reader that serves zeros before it:
  left and right subtrees, an empty folder, the tables packed and padded with 0xFF, a table over two
  sectors, a tree that points into itself or out of its table, a name with `\`, the walk's bounds, the
  read's, `safe_name`, FILETIME days), `bf::xbe` (a certificate and its regions), `sha1` (FIPS 180-4's
  vectors), `import` (what is taken; the region by §1.5's cases; the check of made PAL, full-image, US and
  Japan/Asia discs and their lines; every refusal, with nothing written, a split part whose tables are in
  the next part among them; an import and a second one that writes nothing; one stopped part way that
  leaves no `common.tgz` and goes on; a broken file copied again; a fresh import; another disc's; the
  game folder imported into itself, refused with its files kept; a manifest path out of the folder, not
  read; the manifest read back), play_import.rs (where it writes, a cargo build's folder, one under a
  target folder and `.cargo` refused; the screen's lines) and play_game_files.rs (whose screen; the
  shots).
* **The PAL image** (`D:\Emulators\Xbox\ISO\Brute Force.iso`): `--import` into an empty folder says PAL,
  version 7, the xiso layout and the region-free copy read through `default.xbe_orig`, and writes 174
  files: the 173 and `import.toml`. Every file's SHA-1 and size match `todo/44-release/pal-iso-sha1.txt`
  (173 of 173, a Python check), and so do the manifest's 173 entries. 18.4 s the first time (63 MB/s),
  about 5 s with the image in the system's cache. **Again:** 0.17 s, "All 173 files are there already",
  the manifest's and `common.tgz`'s times unchanged. **Killed** after 2 s (`timeout 2`): 54 files in the
  manifest, `complete = false`, no `common.tgz`, a `.part` left; the next import copied 119 and kept 54,
  and the 173 matched the list. **The extracted folder** (`Brute Force\`, the developers' copy): the same
  173 files, `layout = "folder"`, the region through `default.xbe_orig`.
* **Refused, nothing written** (the folder had only the exe after each): Halo's image ("That isn't Brute
  Force ... Halo - Combat Evolved (title id 4D530004)", exit 1), and files made in the scratch folder: a
  PC's ISO 9660 image, a text file and an empty file named `.iso` ("That isn't an Xbox disc image"), a
  CSO header, a zip, the PAL image's first 64 MB as `Brute Force.1.iso` ("part of a split disc image"),
  no such file, a folder with no `default.xbe`; `--import` with no image (exit 2); `BF_GAME_DIR` under a
  file ("can't write its folder"); the build slot's own exe ("Not beside a build's exe", nothing written
  in the slot).
* **The Japan/Asia image** (optional in the ticket): version 3, built 2003-07-09, Japan and Asia, the
  warning, 173 files (1,169,074,156 bytes), `known_disc = "japan-asia-3"`; on the screen too (named on the
  command line), the warning amber. Its front end then runs, its words garbled (found, not in scope: the
  later build's text doesn't read as the PAL build's does).
* **Playing from the import:** the exe beside the imported `game\`, started from `C:\` with no
  `BF_DATA_DIR`: `BF_MAP=sdm_e34 BF_TEST_GOTO=0,0,0,-20 BF_TEST_FIRE=1 BF_CAPTURE_FRAMES=60
  BF_BACKGROUND=1` reaches sdm_e34, and its 60 frames are main's exe's on `Brute Force\` (`BF_DATA_DIR`)
  frame for frame (`python tools/capture_diff.py frames`: 0 differ). The front end (`BF_MENU_PRESS=a@0.5
  BF_MENU_FRAMES=60`) against main's exe on the same imported folder: 0 of 60 differ. With
  `BF_SCHEDULE_DUMP=1` both runs' 745 and 673 `SCHED` lines are main's (each system at its index).
* **On the screen** (the exe in an empty folder, `BF_BACKGROUND=1`): `BF_TEST_DROP` of the PAL image with
  `BF_IMPORT_SHOTS` and `BF_MENU_SHOT`: the missing-files screen with the drop line, the import's lines,
  the bar at 0, 25, 51 and 75%, "The game's files are in", and the menu, pixel for pixel main's menu on
  the same files. Halo's image dropped: the refusal with the drop line under it, exit 1, nothing
  written. A copy with a broken `common.tgz`: the "can't read" screen with its drop line; the drop
  copied every file again and the menu came in; with `BF_FLAG_LOG=1` the unlocks read again after the
  import ("26 flags, from the defaults"). `BF_MISSING_SHOT` with no files: the new screen, quitting by
  itself (1.7 s). A test run with no files (`BF_BACKGROUND` alone, `BF_MAP`): the console message, now
  leading with the import, exit 1 in 0.17 s.

**Not checked:** a drop by hand on the window (the hook sends the event winit sends for one); Esc and the
window's close during a copy (no input in an agent's run); a full (redump) image, which isn't here (the
layout is checked in memory only); a US disc (none here: its region from the languages is a guess); "not
enough room" on a real drive (its words in a unit test). One `BF_IMPORT_SHOTS` first shot of seven came
out black (the screen's 14th frame on a busy machine); six repeats didn't.

**The movies (#764)**, the build against main's e49d7e6 exe, every run with `BF_MUTE=1 BF_BACKGROUND=1`
(or `--import`), `BF_GAME_DIR` naming a scratch folder, no `BF_DATA_DIR`, the PAL image read-only, and
imageio-ffmpeg's 7.1 essentials build named with `BF_FFMPEG` (there is no ffmpeg on PATH here):

* `cargo build --bins`: no warnings. `cargo test -q` (after the review, merged with main's f567fb97):
  the library's 238 tests (2 ignored) and bf_play's 1475 (1 ignored) pass, among them `movies` (the Bink header and the frames it makes at 15 and 30 a
  second, the recipes, ffmpeg's arguments, a whole folder, where ffmpeg is looked for and one that
  doesn't run, the message without it, the plan of a disc made in a folder) and play_import.rs's
  screen lines (the bar's, the converting screen's, the done screen's with and without the wait).
* **The console** (`--import` into an empty folder): the 173 files in 5.3 s, then the 40 movies in 1 min
  30 s (1 min 37 s in all, the image in the system's cache): 1.45 GB, 59,432 files (1,512 MB on the
  disk), the slowest mb01 (16.9 s). Every folder has `convert_movies.py`'s name, its frames' count
  (`Bink::expected` agrees with the 40 Bink headers), and every JPEG and `audio.wav` byte for byte the
  same as the developers' `decompiled/movies/` (a Python check); menuBack 571 frames and no sound.
  **Again:** 0.36 s, nothing copied or converted.
* **Playing them** from that folder (started in it, `BF_GAME_DIR` naming its `game\`, no `BF_DATA_DIR`
  and no `decompiled\` in the worktree: nothing else to find them by): the opening
  (`BF_SHOT_EARLY=1 BF_MENU_SHOT`: the Microsoft Game Studios logo), the menu over menuBack
  (`BF_MENU_SHOT`), CREDITS (`BF_MENU_SCREEN=credits`: PRODUCER, Erin Roberts), and the tutorial's
  briefing (`BF_MOVIES=m00 BF_MOVIES_SKIP=4,8 BF_CAPTURE`: Campaign_Intro, Tex_Intro_Final and mb01, each
  started in `BF_MOVIES_LOG`), with no "no frames of movies/..." line. The front end's capture there
  (`BF_MENU_PRESS=a@0.5 BF_MENU_FRAMES=60`) against main's exe: 0 of 60 frames differ.
* **On the screen** (`BF_TEST_DROP` into an empty folder, `BF_IMPORT_SHOTS`, `BF_MENU_SHOT`): the copy,
  then "Converting the movies" with the bar at 0 ("menuBack, 1 of 40: 0 of 571 frames") and half way
  ("mb01, 21 of 40: 3,609 of 3,982 frames (50% of the movies)"), the done screen with both summaries, and
  the menu over menuBack; the folders again byte for byte `decompiled/movies/`. The movies took 2 min
  38 s there against the console's 1 min 30 s (credits 20.3 s against 5.4 s; not looked into: the
  window drawing at about 160 frames a second beside ffmpeg, or other work on the machine).
* **Without ffmpeg** (`BF_FFMPEG` naming a file that isn't there; and none at all, the console's
  "that needs ffmpeg" message): the files in, the message on the console with exit 0; on the screen (the
  image named on the command line, `BF_TEST_IMPORT_WAIT=60`) the message with "Press Enter to continue without
  the movies.", the disc's lines given way to it, then Enter and the menu on black. (It was white before:
  Bevy's default image under a menu with no menuBack frames, main's build too; now a black pixel.)
* **The window closed** (PowerShell's `CloseMainWindow`) while credits converted, 6 movies in: Reloaded
  ended 0.4 s after, its ffmpeg with it, no `.part` left, 6 folders. **Killed outright**
  (`Stop-Process -Force`) 3 movies later: its ffmpeg ended with it (the job object), `.epilogue_final.part`
  stayed; the next `--import` took it away and converted the other 31 in 59 s ("9 were there already"),
  and the 40 folders were byte for byte `decompiled/movies/`.

**After the review** (`--import`, the build merged with main's f567fb97): into an empty folder, the 173
files and the 40 movies in 89 s (1 min 21 s of movies); again with `BF_FFMPEG` naming a file that isn't
there, and again with no ffmpeg at all: "All 40 movies were there already: nothing was converted.", no
warning, ffmpeg not looked for; with two folders taken away and no ffmpeg, the warning and the console's
line on what to do then (in the words of then: the second review's are below); with ffmpeg, "Converted 2 movies (0.25 GB, 8,489 files) in 10.0 s ...;
38 were there already." A folder copy of the disc without its movies, the reviewer's `naïves` in its
`data\movies`: no panic, the 173 files in, then "The movies weren't converted: what was imported has
none", exit 0. The unit tests add the headers out of range, the sums that can't overflow, the names
beyond ASCII, the filter options, the list cut at five, and the movies planned before ffmpeg is looked
for (`planned_first`).

**The second review** (`--import` into an empty scratch folder, `LOCALAPPDATA` pointed at a scratch
folder of the run's own, so winget's Links folder is the test's and nothing of the PC's registry or
folders is written; no `BF_FFMPEG`, no ffmpeg on this PC's PATH or in its registry's Paths): with the
Links folder empty, the 173 files in 8.9 s and "The movies weren't converted: that needs ffmpeg", the
console's "If this message comes back, run it from a new command prompt." and the line on the menu on
black; imageio-ffmpeg's ffmpeg put in that Links folder, as `winget install` would, and the same
command again: "Converting the movies with ffmpeg 7.1-essentials_build-www.gyan.dev (...\Microsoft\WinGet\
Links\ffmpeg.exe, in winget's Links folder)", the 40 in 1 min 29 s; two folders taken away and ffmpeg
taken out: "2 of the 40 movies weren't converted: ..." and "Until then the game goes on without them.";
ffmpeg back: "Converted 2 movies ...; 38 were there already."; one taken away, no ffmpeg: "1 of the 40
movies wasn't converted: ..." and "... without it.". On the screen (the image named on the command line,
`BF_TEST_IMPORT_WAIT=40`, the movies' folder moved aside): the new "Then drop the disc image on this
window again: ... If this message comes back, close the window and drop the image on bf_play.exe." line
fits, under "that needs ffmpeg" and under `BF_FFMPEG`'s three-line path (the longest, its last line at
690 of 720); Enter, then the menu on black. The unit tests add the expansion as Windows does it and the
split (`the_fresh_path`, which also reads this PC's registry: the system's Path's `system32` a folder
once expanded, the user's Path there), the fresh folders asked only when nothing else has ffmpeg
(`where_ffmpeg_is`), the counts and the last line by what is there (`without_ffmpeg`, `planned_first`:
a temporary folder isn't counted).

**Not checked (#764):** an ffmpeg without `subfile` (the copy-out path; both builds here have it), one
too old (refused by its filters' options, `has_option`'s unit test; none is here), a movie that
fails part way (its words in a unit test), "not enough room" on a real drive, Esc during the conversion
(no input in an agent's run; it is the window's close's stop), a panic on the import's thread (none was
left to make one: the guard was read, not run; #833's `BF_TEST_SETUP_FAIL=copy` and `convert` make one
since, setup.md "How it was checked"), a drop by hand after `winget install` (nothing was
installed on this PC: winget's id was checked with `winget show`, and its Links folder with a scratch
`LOCALAPPDATA`, above), an ffmpeg found through the user's Path in the registry (the PC's Path wasn't
changed for a test: the read is the unit test's), a second drop on the screen's wait (no hook drops
twice: `take_drop`'s `copied`, kept across a drop that fails, is read, not run), and the Japan/Asia
disc's movies.

**The Game Demos launcher (#790)**: the exe copied into empty scratch folders, `BF_GAME_DIR`,
`BF_SAVES_DIR` and `BF_MAPS_DIR` naming scratch folders, no `BF_DATA_DIR`, `BF_MUTE=1`, imageio-ffmpeg's
ffmpeg 7.1 by `BF_FFMPEG`; the images read-only, their size and time the same after:

* **Unit tests**: `bf::cdx` (the config's sections, keys and words; what it shows), `bf::xpr` (the
  textures' headers; the DXT colours widened as PIL widens them), `demos` (ffmpeg's arguments; a video's
  folder whole or not, its `.done` with LF or CR LF; without ffmpeg: what is made, what waits, the plan's
  line, nothing temporary left; the config alone, "1 part to make", "1 file"; the progress and the
  summary's words, no Python, ASCII only), movies.rs (the one message with the launcher's words), and
  play_import.rs (the launcher's turn on the screen: the movies' line or the ffmpeg line, not both; the
  done screen's launcher message without the movies' "were there already" line over it, the console's
  with it).
* **The console** (`--import` the PAL image into an empty folder): 3 min 3 s in all, the movies 2 min 1
  s, then the launcher's 24 parts in 32.5 s (each video 5 to 8 s), 19,731 files, 466,956,987 bytes.
  Against the developer's `decompiled\demos\` (a Python check): no file on one side only; 19,726 the
  same (the PNGs by their pixels, the rest byte for byte); the five `.done` different only in their line
  ends. **Again:** 2.8 s, nothing copied or converted ("The Game Demos launcher was there already:
  nothing was converted.").
* **The launcher from that folder** (started in it, `BF_GAME_DIR` naming its `game\`): `BF_MENU_SHOT` of
  the title on DEMOS, `demos` 0 and 1, `demos_menu` 0, `demos_videos` 1 at frame 200 (Fable's preview
  playing) and 0 at 40 (Amped 2's, after the cut), Halo 2 fullscreen at 200 (`demo video sound` at gain
  0.60 in `BF_SOUND_LOG`) and Amped 2 fullscreen at 60 (its picture): the seven are the same pixels as
  the same shots of the dev tree's `decompiled\demos\` (`capture_diff.py frames`: 0 of 7 differ).
* **Without ffmpeg** (`BF_FFMPEG` naming a file that isn't there, an empty folder): the 173 files in 22.7
  s, the launcher's plan line and its 17 parts that need no ffmpeg, the one message for the movies and
  the launcher, exit 0. On the screen (the image named on the command line, `BF_TEST_IMPORT_WAIT=40`,
  `BF_IMPORT_SHOTS`): the same message with "Press Enter to continue without them.", then the title on
  black with START alone (`BF_MENU_SCREEN=title BF_MENU_PICK=1` kept on START) and on the console
  "demos: the Game Demos launcher isn't there (no converted demos\cdx.inx), so the title leaves DEMOS
  out; importing the disc image again (drop it on bf_play.exe) converts it".
* **Then with ffmpeg, on the screen** (that folder): the movies in 1 min 17 s, then "Converting the Game
  Demos launcher", its 7 parts in 32.3 s ("Converted 7 of the Game Demos launcher's 24 parts ...; 17
  were there already."), the `demos` and `demos-50` shots, the done screen, and the title with DEMOS.
  That run's launcher turn had its Esc line below the window's edge (the movies' line and the ffmpeg
  line both); with one of the two, two runs (a movie folder and a video taken away; a video alone) end
  it at rows 701 and 697 of 720. The folder made in those goes (17 parts, then 7, then videos again)
  is the developer's `decompiled\demos\` again (the same check).
* **The dev tree** against main's f15043e exe (`BF_DATA_DIR`, so the developer's `decompiled\demos\`):
  nine shots (the title on DEMOS, `demos` 0 and 1, `demos_menu` 0 and 1, `demos_videos` 0 at 40 and 1
  at 200, Halo 2 fullscreen at 200, Tao Feng's popup at 80) and a 120-frame capture
  (`BF_MENU_PRESS="down@0.5;a@1.0;down@3.0;a@4.0"`: DEMOS, the launcher, Videos, its list with Amped 2's
  preview): 0 differ. Again with main merged (b4a3d1a3, #787 and #789's join pages) against its exe:
  0 of the nine and 0 of the 120 differ, and the merged build's eight shots of the imported launcher are
  the pre-merge build's (0 of 8 differ).
* **The window closed** during the launcher's turn (`WM_CLOSE` posted to the "Brute Force" window, 3 s
  into halo2; PowerShell's `CloseMainWindow` reached another window of the process, with no title, under
  `BF_BACKGROUND`): Reloaded ended 1.0 s after, "The conversion of the Game Demos launcher was stopped"
  on the console, no ffmpeg left running, no `.part` left, no `cdx.inx`; the next `--import` made the
  three parts in 11.1 s ("Converted 3 of the Game Demos launcher's 24 parts ...; 21 were there
  already."), and the folder was the developer's again.
* **Without the launcher** (its `cdx.inx` moved aside, the merged build): the title with START alone,
  Down the error sound and no move, A the main menu. **The launcher alone waiting** (a video and
  `cdx.inx` taken away, the movies there, `BF_FFMPEG` naming a file that isn't there, on the screen):
  "The Game Demos launcher wasn't converted: ...", "Until then the title's DEMOS is left out." and "Press
  Enter to continue without the Game Demos launcher."; with the movies' line over it the Esc line was
  below the window's edge, so the screen leaves that line to the console: the Esc line then ends at row
  694 of 720. (Two of that run's three import shots, at the screen's frames 6 and 14, came out black, as
  one of #763's did; of the two runs of it before, one had all three black and one none: not looked into.)
* **The Japan/Asia disc** (`--import` into an empty folder): its launcher is larger, 36 parts (a
  Japanese / English main list, 11 videos, 6 more previews), 45,526 files, 1.22 GB in 1 min 34 s, all
  made. From that folder: its main list, its Videos list in Japanese (ArialUni's glyphs) scrolled with
  its arrows, its previews, and True Fantasy Live Online fullscreen. (Its movie `jpn_warning_copy`
  didn't convert: #764's conversion, not this ticket's.)

**Not checked (#790):** Esc during the launcher's turn (no input in an agent's run; it is the window's
close's stop, checked above), a launcher video that fails part way (its words in a unit test), "not
enough room" on a real drive, and the US disc (none here).
