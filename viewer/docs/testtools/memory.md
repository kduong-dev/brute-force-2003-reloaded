*Part of [testtools/](README.md).*

## Memory over a long session (#1058; `src/bin/play_memory.rs`, `src/bin/play_render_leaks.rs`, `src/bin/play_warmup.rs`, `bf_play.manifest`)

Every RESTART MISSION left v0.2.2 bigger: 956 MB of private bytes in the first match, 1,208 after 16
restarts (mp1, three bots, the release exe in Windows Sandbox). Four things grew. None of them was one of
Reloaded's own assets, entities or statics, whose counts are the same at every start.

### The recipe

```sh
BF_MAP=mp1 BF_DEATHMATCH=1 BF_MATCH=-,-,3 BF_MEM_LOG=3 BF_TEST_AGAIN=41 \
  BF_TEST_PAUSE="esc@4;row:restart@4.4;a@4.8;a@5.2" BF_MUTE=1 BF_BACKGROUND=1 cargo run -q --bin bf_play
```

restarts mp1 41 times, 8 to 10 s a match (6 to 7 minutes in all), prints a line 3 s into each and quits by
itself:

`memory: map 2 (mp1), 3.0 s in: private 1434.8 MB, working set 1086.3 MB, heaps 617.3 MB in 655.6 MB
(segment heap); entities ...; gpu buffers 478, textures 546, bind groups 199; meshes 358 (~3 MB), images
518 (53 MB), materials 3072, ...`

* **private** is what the ticket measured (the process's private bytes), **heaps** what the process's Win32
  heaps have handed out and what they hold committed for it, with the main one's kind, and **gpu** wgpu's
  own counts of its objects.
* A line without `(segment heap)` is from an exe that lacks its manifest (or a Windows older than 10 2004): it
  isn't the build to measure ([release.md](../release.md) "The manifest").
* Private bytes swing by 64 MB on the same build: two blocks of 32 MB, made as the views of a map's first
  drawn frame are prepared, are there in two maps of three (the sun's shadow map, which bevy drops and makes
  again with each map, has that size). Compare averages of three maps, or the parts. The graphics driver
  also starts higher or lower by up to 60 MB from run to run: compare rises, not levels, of two builds.
* Measure without `BF_CAPTURE`: a capture has no limit on what goes to the graphics card in a frame, which is one
  of the cures below.
* `BF_TEST_AGAIN=<n>` plays `BF_TEST_PAUSE`'s presses in each of the first n maps, and `BF_MENU_GO` again at each
  front end ([test-hooks.md](test-hooks.md)).

The other ways round:

| Flow | In place of the above |
|---|---|
| Replay on the results screen | `BF_TEST_PAUSE="esc@4;row:quit@4.4;a@4.8;a@5.2" BF_RESULTS_PRESS="a@2"` |
| the main menu and back into a match | no `BF_MAP`, `BF_DEATHMATCH` or `BF_MATCH`; `BF_MENU_SCREEN=bots BF_MENU_PICK=3 BF_MENU_GO=1 BF_MEM_LOG=0.3,2.7`, the same quit, `BF_RESULTS_PRESS="b@2;a@3"` |
| a squad deathmatch | `BF_MAP=sdm_e34 BF_MATCH=-,-,1,1,2`, no `BF_DEATHMATCH` |
| a campaign mission | `BF_MAP=e34 BF_SCRIPT=off BF_MOVIES_SKIP=0.5,1,1.5,2,2.5,3`, no `BF_DEATHMATCH` or `BF_MATCH` |

### What grew, and what stops it

| What grew | How it was found | The cure |
|---|---|---|
| **The process's heap, in pieces** (the largest part). What is handed out grew by 25 MB over 41 restarts, 18 of them the two leaks below. But a restart puts a whole map's data in place of another's, and the default heap keeps the gaps that leaves: 68 MB committed and unused at map 2, 132 at map 10, 156 at map 21, 163 at map 41 | the heap walked block by block (`HeapWalk`): free blocks of every size from 16 bytes to 1 MB, beside blocks of every owner (tables, archetypes, bind groups, images, the loading threads' data), so there is no one place to mend. Asked to give memory back at each map's end it gave none (`HeapOptimizeResources`) or 0 to 5 MB (`HeapCompact`); with the old map's data let go before the next is read, still 113 MB and rising at map 13. The same exe with Windows' segment heap: 26 to 72 MB, up and down | `viewer/bf_play.manifest`: the segment heap for bf_play's exe ([release.md](../release.md) "The manifest") |
| **The images on their way to the graphics card.** A map's 520 went in one frame: thousands of copies in one command buffer, which wgpu records in whichever of its command pools comes up. A pool keeps the most it ever held (wgpu-hal's `reset_all` resets it without releasing it) and is never destroyed | the graphics driver's own reservation read at each stage of the frame: over 41 restarts it grew by 39 MB as the images were sent, and by 4 at 4 MB a frame. One build with each limit, 16 restarts: private bytes at maps 8 to 16 of 1,539 MB with none, 1,504 at 8 MB a frame, 1,484 at 4, 1,462 at 2 and 1,491 at 1 | `play_warmup.rs` `UPLOAD`: 4 MB a frame behind the LOADING cover ([menu.md](../menu.md) "The level's start behind LOADING") |
| **Material slabs**, mostly on the card. Bevy's count of what a slab holds goes wrong each time a material with the same picture in two slots changes, which a character's does as it moves through a lamp's light; the slab looks full, and another is made. It never settles | wgpu's counts: buffers 480 to 544 and bind groups 200 to 230 from map 2 to 42; 1 slab to 12 in two minutes of one match, and 1 throughout with the lamps' light on characters left out | `play_render_leaks.rs` `part_textures` |
| **Meshes that are gone.** Bevy's tables of when a mesh last changed get every despawned one back, in each of the five material types that cast shadows. It never settles either: 2.7 MB at map 10, 5.4 at 19, 10.9 at 37 | a sampling heap profiler: the five tables were all that grew map after map; then their counts, 62,800 entries each at map 40 and about 300 with the cure | `play_render_leaks.rs` `living` |

The two modules' notes have the details of what is wrong in bevy (0.16.1) and in wgpu, and what to look for at
an upgrade. Each was shown to be a cause by leaving its cure out: that part of the growth came back.

### Before and after

The recipe on one PC (Windows 11, an RTX 3080, a development build), v0.2.2 and this: averages of three
maps, MB. v0.2.2 has neither the log nor the hook, so its numbers here and below are this build's with every
cure taken out. *Unused* is what the heaps hold beyond what they have handed out, *driver* the graphics
driver's own reservation.

| Maps | Private: v0.2.2 | now | Unused: v0.2.2 | now | Driver: v0.2.2 | now |
|---|---|---|---|---|---|---|
| 1-3 | 1,376 | 1,420 | 58 | 36 | 122 | 154 |
| 10-12 | 1,537 | 1,462 | 134 | 38 | 146 | 189 |
| 19-21 | 1,589 | 1,473 | 155 | 36 | 169 | 196 |
| 31-33 | 1,663 | 1,506 | 158 | 63 | 205 | 203 |
| 40-42 | 1,695 | 1,510 | 163 | 55 | 214 | 209 |

Over a hundred restarts it levels off (the same recipe with `BF_TEST_AGAIN=100`, a quarter of an hour; *rest*
is what is in neither the heaps nor the driver's reservation):

| Maps | Private | Handed out | Unused | Driver | Rest |
|---|---|---|---|---|---|
| 1-3 | 1,371 | 607 | 40 | 133 | 590 |
| 19-21 | 1,456 | 621 | 56 | 176 | 602 |
| 40-42 | 1,466 | 623 | 51 | 186 | 607 |
| 61-63 | 1,479 | 624 | 60 | 189 | 607 |
| 79-81 | 1,481 | 624 | 61 | 189 | 607 |
| 97-99 | 1,487 | 624 | 65 | 191 | 607 |

Lines fitted to these runs, the 64 MB swing taken out, rise by this much a restart, MB:

| Maps | v0.2.2, 41 restarts | now, 41 restarts | now, 100 restarts |
|---|---|---|---|
| 2-22 | 9.0 | 2.9 | 2.6 |
| 22-42 | 3.8 | 1.4 | 0.5 |
| 42-62 | | | 0.0 |
| 42-101 | | | 0.25 |

From map 40 on it is the heap's spare part that goes up and down (46 to 70 MB). The entities, assets and wgpu's
objects at map 101 are as many as at map 2.

The other ways round, ten times each, averages of maps 2-4 and 9-11:

| Flow | Private: v0.2.2 | now |
|---|---|---|
| Replay | 1,469 to 1,622 | 1,414 to 1,495 |
| the main menu and back | 1,439 to 1,523 | 1,428 to 1,473 |
| a squad deathmatch | 1,879 to 2,018 | 1,822 to 1,939 |
| the campaign's e34 | 1,975 to 2,150 | 1,850 to 1,889 |

Frames cost no more with the segment heap: mp1 with seven bots at a fixed step, seven rounds of 1,800 frames
with each heap, the least time of each frame: 5.3 s of main schedules in all, 6.0 with the default heap.

A restarted match plays and looks as in v0.2.2: 300 frames captured across a restart are the same to the byte,
and their `state` lines but for entity ids, on mp1, in sdm_e34's squad deathmatch and in the campaign's e34 (two
to four runs of each build, v0.2.2's own exe here). A capture leaves the upload limit out
([captures.md](captures.md)). With it on, mp1's and sdm_e34's frames were v0.2.2's but for one pixel in a few
of them, so no picture is missing when the cover goes.

### What is left

* **The driver's command pools** still take turns at the largest frame, now the largest drawn and no longer the
  one that sent a map's images: 0.4 MB a restart between maps 22 and 42, and under 0.1 from there to 101. One
  to three times in a run of 41 the driver also takes 5 to 28 MB more at once, in play and on a thread of its
  own, with v0.2.2 as with this; a single match has it too (25 MB, 18 to 33 s in).
* **The heap's spare part** goes up and down with what the last map left.
* **A match grows as it's played**, and starts again from the same numbers: mp1 left to its bots went from 517
  images (52 MB) to 850 (94 MB) in nine minutes, in steps that got smaller. By the code they are its effects'
  pictures, read at their first use and kept until the map ends (`ale_fx.rs` `texture`); they weren't traced
  one by one. Private bytes went from 1,277 to 1,457 MB, the 64 MB above among them.
