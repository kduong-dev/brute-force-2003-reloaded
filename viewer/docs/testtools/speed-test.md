*Part of [testtools/](README.md).*

## The speed test: how many characters a frame holds (#897)

Reloaded's own tools, for the match sizes of epic #896: the game's deathmatch has eight players at most, and nothing here
is the game's. Three pieces: a hook that puts a crowd on a level (`BF_TEST_CROWD`, `src/bin/play_crowd.rs`), a log of
where each frame's time goes (`BF_FRAME_PARTS`, `src/frame_parts.rs`, `src/bin/play_frame_parts.rs`), and a script that
runs the whole series and prints the tables (`tools/speed_test.py`). Without the hooks nothing of it runs: no system is
added, the stopwatches in the game's systems read one flag, and captures are what they were ("Checked", below).

### The crowd: `BF_TEST_CROWD=<n>[,<option>...]`

`n` characters, 1 to 256 (0 too where they stand). A value that can't be read ends the run with what is wrong with it.

* **They fight**, unless told to stand: two teams, Blue and Red, turn about, in the deathmatch of slots
  ([brain/bots.md](../brain/bots.md)): the same bots, brains, hunt, credit and 6 s respawns, one slot each, on any level with a
  walk graph (`BF_MAP`, no other hook needed; a mission's level runs its mission too, cutscenes and all, so the deathmatch's are the
  ones to use). Each kind of character fights on both sides. No score or time limit unless `BF_MATCH` sets one.
* **`stand=<x>:<z>:<yaw>`: they stand**, brainless test map characters in rows ahead of (x, z) looking along yaw (degrees, 0
  to -z), all in the picture, for the drawing alone. On a map file (`BF_TEST_MAP_FILE`) they come once it is loaded. `0`
  characters is the map alone.
* **`cap=<n>`**: the pair table's most tests a pass, in place of the one worked out below.
* **`index`**: a pair is found in that table by its two characters' ids, not by looking through it from its first entry (what
  that search costs, by a run with it and one without).

What is sized for eight players, and the way round it, in the crowd alone:

| | For eight | A crowd |
|---|---|---|
| Slots | seven bots (`BOTS_MOST`), and only an arena has a deathmatch of slots | the hook makes the slots' bots itself, on any level |
| Start points | an arena has 15 or 16, the largest squad deathmatch map 26 | as many points of the level's walk graph as there are characters (at least 32), spread over its largest piece; a respawn still takes the one farthest from everyone |
| The world's pair table ([brain/pair-table.md](../brain/pair-table.md)) | at most five tests a 30 Hz pass, and each test put off by up to 0.087 s for each one before it | five for each 28 pairs (eight players' share), put off no further than eight players' are, so each pair is tested as often as in a match of eight. By the game's own numbers a pair of 64 against 64 would be tested once in half a minute, its first test up to six minutes after the start, and the bots would hardly see each other |
| The player | one more fighter | out of the world, going where the bot with the most characters round it goes (another every 5 s), so the picture, the sounds and the HUD are a player's in the thick of it |
| Score board | eight rows | eight rows |
| Radar, sounds, each character's random stream | no limit | the same |

What it **leaves out**:

* The players themselves: 128 bots are 128 brains; in a match of 64 people and 64 bots only half have one, and the people's
  machines send their moves (network play, #912, isn't there to measure).
* The large maps' own ground. They have no walk graph (#720), so the crowd fights on the game's levels, the largest 255 x 462 m,
  its paths over about 4 hectares of that, where Long Array is 512 x 512 m, 26 hectares: closer together than it would there, so
  more of them see, hear and shoot each other. The large map is measured for its drawing only.
* The caps on effects stay as they are (3,000 and 2,500 particles, 80 decals, 160 bullet holes, 16 lights of shots), so past
  them a bigger crowd draws no more of these.
* Vehicles, turrets, Conquest, and a long match: a run is under a minute.

### Where a frame's time goes: `BF_FRAME_PARTS=<file>[,<seconds>[,<warm-up seconds>]]`

Once the map is up (the LOADING cover gone, every body made, the crowd in its places) and the warm-up is over (20 s), every
frame's times are kept (30 s); then the summary goes into `<file>` as JSON, every frame into the same name with `.csv`, and the
run ends by itself. It works on any map and match, with or without a crowd, and needs a live run: with `BF_CAPTURE` or
`BF_DETERMINISTIC=1` the schedules run on one thread and wait for the graphics card.

The game's systems and the drawing run beside each other: while the main thread works out one frame, the render thread draws the
one before; then the main thread hands over the new one and both go on. A frame takes the longer of the two and the hand-over.

| Column (ms) | What |
|---|---|
| `frame` | from one frame's start to the next |
| `main`, of it `update` and `post_update` | the main thread's schedules: the game (`Update`), then what is worked out for the drawing (`PostUpdate`: transforms, visibility, layout, the text) |
| `wait` | the main thread's wait for the render thread |
| `extract` | the hand-over |
| `render`, of it `render_work` and `acquire` | the render thread: its work, and its wait for the window's next image, which is where a frame the graphics card holds up waits |
| `render_views` ... `render_cleanup` | the render thread's steps |
| `gpu` | the graphics card's work on a frame, first command to last |
| `pair_table`, `senses`, `routes`, `goals`, `animation`, `shots`, `ragdolls`, `movement`, `characters_rest`, `new_bodies`, `cameras`, `guns`, `effects`, `sounds`, `hud` | the main thread's parts (`frame_parts::Part` says what each has): a part's own time, without the parts inside it |
| `update_rest`, `post_rest`, `others_rest` | what no part has of `Update`, of `PostUpdate` and of the other schedules |

The summary has each column's mean, median, 95th and 99th percentile and worst; the share of frames over 16.7 and 33.3 ms; what
held the frames up (the main thread, the render thread or the graphics card: `Row::held_up_by`); each schedule's and each
graphics pass's mean; how often each part ran; the ten worst frames with when they were, the bodies made in them and what took the
most; the build, the map, the window's size in the screen's pixels, whether it waits for the screen, and the graphics card. And
**what the crowd did**, as a time read of characters that stood still says nothing: how many lived, moved, had a target and were in
the picture; the rounds, hits, kills and deaths; the pairs and their tests; how far the game's clock got (under ten frames a second
it falls behind); how many were within 20 to 120 m of the player, and, with every other one of each team taken for a person, how
many of the rest had no person that near (#899's cheaper AI is for those).

The log costs a little itself: two readings of the clock for each part each time it runs, and the graphics card's time stamps
round each pass. While it runs `BF_MUTE` makes the voices unheard instead of leaving them out, so that what they cost is in the times.

### The series: `tools/speed_test.py`

```sh
python tools/speed_test.py run <bf_play.exe> <out folder> --stand "<map file>:96:0:75"
python tools/speed_test.py table <out folder>
python tools/speed_test.py compare <exe> <exe> <out folder>
```

`run` copies the exe and the map file into the folder, then runs one after another: 8, 16, 32, 64 and 128 fighting on sdm_e40 (the
largest of the deathmatch's levels, 255 x 462 m of beach and ruins) and on sdm_e34 (148 x 130 m, a compound with rooms and
20 doors), then 0, 16, 32, 64 and 128 standing on the map file (96:0:75 is a flat place on Long Array with the base behind the
crowd), each at 1280 x 720 and 1920 x 1080, without vsync. Then it prints the tables: one for each map and window size, and where
60 and 30 frames a second are lost. A run is stopped if it hangs and tried once more if it fails, and the table says so. The
script's own notes have the options.

* **The build.** A release build (`cargo build --release --bin bf_play`). Players get the same profile built by GitHub with
  Microsoft's toolchain ([release.md](../release.md)); this PC has the GNU one. A published build has no `BF_TEST_CROWD`, so
  `compare` runs the same match of seven bots in both by `BF_FRAME_TIME_LOG` and gives their frame times side by side.
* **A quiet PC.** The load other programs put on the processor before each run is in the tables.
