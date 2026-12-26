*Part of [brain/](README.md).*

## The world's pair table: a deathmatch bot's sight on the game's schedule (#928)

`src/bin/play_pair_table.rs` (the table, its pass and its test), read by `src/bin/play_brain.rs` (`sense`,
`Sensor::scan_by`, `Sensor::lines_by`) and run from play.rs `update_player`. From todo/868-target-keep/leads.md
§1.4 and §4.1 (the reduced #564), with FUN_00057a30, FUN_00057890, FUN_00056e40, FUN_00056fe0 and FUN_00056f50
read again for it.

**What the game does.** A brain's sense step casts no ray. FUN_00043000 reads two bits the world keeps for each
pair of objects (FUN_000572a0 at 0x430a0) and writes them into the contact's entry (+0x80 bit 3 the ray, bit 4
its own muzzle line, at 0x430f2-0x43131). The world's pair table (world+0x1f8) renews an entry only when its own
pass tests it (FUN_00057a30, once a world update at 0xd9b37, before the brains run at 0xd9b4f):

* **Its entries** are 0x1c bytes each, one for each pair of objects that may see each other (FUN_00056f50: two
  characters hostile to each other, both alive), sorted by the two objects' +4, the lower first (FUN_00056d50's
  key, FUN_000581f0's lower bound, FUN_00057d20's insert). An object's +4 is its name's hash: FUN_000da6f0 finds
  a level object by its name hash on it ([code-map/cutscenes.md](../code-map/cutscenes.md)), FUN_000da8f0 names
  an object's follow camera `follow_cam_%X` of the object's +4 and gives the camera that name's hash
  (FUN_002383b0) as its own +4 ([code-map/camera.md](../code-map/camera.md)), and a sound-trigger's is its
  name's ([code-map/sound.md](../code-map/sound.md), FUN_00141100). So the table is in the order of the
  names' hashes. Each entry holds the ray bit (+0x14 bit 0), the two muzzle bits (bit 1 the first's line to the
  second, bit 2 the second's to the first) and the time to its next test (+0x18).
* **A pass** takes its dt off every entry, then from its cursor (+0x20) round the table tests at most 5 entries
  that are due (time at or under 0), each rescheduled at FUN_00057890's interval plus rand x n x 0.0867 s for
  the n-th of the pass, and leaves the cursor after the last one tested. **A pass that found nothing due tests
  the entry with the least time left** (0x57c81-0x57d11), at its interval plus rand x 0.0867 s. So every pass
  tests one entry at least.
* **The interval** (FUN_00057890, worked out at the test from the brains' state the last frame left): 1.5 s
  while neither of the two is alerted (brain+0x770), 0.0833 s while either has the other as its target, else
  0.5333 s; 4.0 s for a dormant brain, returned as it is (0x57a03); 5.0 s for a dead or brainless one, 2.5 s
  for a turret's pair. All but the 4.0 are times L, which is 1 in multiplayer (FUN_000d9090 zeroes world+0xc58
  there).
* **The test** (FUN_000577c0) asks each way whether the watcher knows the other (a contact), doesn't refuse it
  (in its field of view, or out of reach: FUN_0004d140) and has it in reach (FUN_00057610). When either knows
  or doesn't refuse the other **and** either has it in reach, it casts the ray between the two heads
  (FUN_00057730 -> FUN_0004cfd0). Clear, it sets both muzzle bits from the two corridors (FUN_00057570 ->
  FUN_00057360, each character the shooter in turn); blocked, the muzzle bits keep their values.
* **A new entry** is untested, its bits 0, and first due after FUN_00057890's interval for the pair as it
  stands then plus rand x count x 0.0867 s, the count being the inserts since the last pass (FUN_00056e40,
  0x56ea6-0x56ef7). A respawned character's pairs are asked for by FUN_0008b300 (0x8b3e5) and FUN_0008ada0
  (0x8aebd), before its brain's set-up (FUN_00017b60 at 0x8aecf), with the brain there: alert 0, no target.
  That is inferred, from FUN_0008ada0 reading the brain right after the insert (0x8aecf); with no brain there
  FUN_00057890 would give 5.0 s (0x57950-0x579f1).
* **A death** (FUN_00157260) takes the character's entries out (FUN_00057140) and asks FUN_00056fe0 for them
  again, which in a deathmatch finds none: FUN_00056f50 refuses a pair of a living character and a dead one
  when the living one's squad has a member in a player's slot (0x56f76-0x56f8e: FUN_00112770 ->
  FUN_0005c0a0), and every deathmatch character is a player in a slot.

**What Reloaded does.** Since #928 a deathmatch bot's sense step reads the table (`Brain::is_bot`, the
deathmatch's slot bots of #854): it sees a hostile in reach and in its field of view whose pair's ray bit is
set (`Sensor::scan_by`), and its contacts' ray and muzzle bits are its pair's bits while the contact is in
reach (`Sensor::lines_by`), so they change only on a frame where the pair was tested or the contact went in or
out of reach, and the target pick that reads them (`pick`, FUN_0004a860) with them. The table holds the pairs
with a bot at one end or both: the player's character and a bot, two bots. Every other brain (the campaign's,
the squad's AI, a squad deathmatch's bot squads) casts its ray and its corridors each frame, as before (#564
would put them on the table too).

* **The pass** (`PairTable::pass`) runs on 30 Hz ticks (`shots::TICK`) in `update_player` after the frame's
  sight list and before the brains' loop: two passes in a captured frame of 1/15 s, one in every other frame
  live at 60 fps. Its random draws are a stream of its own (`TABLE_SEED`, the same every run).
* **The characters come in** at their first frame alive in the world (`PairTable::sync`): at the match's start
  the player, then the bots in slot order, each one's pairs with those already in inserted; a respawn at its
  first frame, after them all. A death takes the character's pairs out at the next frame, before any pass.
* **The entries' order is Reloaded's own.** Each character gets the next id as it comes in (the player 1, the
  bots 2 to 8 by slot, each respawn the next after them all), and an entry's ends are in id order, where the
  game's key is the object's name hash (above): the deathmatch characters' names aren't read, nor is it known
  whether a respawn keeps its name, and so its place. The order decides which of the due entries a pass tests
  first when more than 5 are due (the cursor's walk), each tested entry's place n in its pass and so its stagger
  (rand x n x 0.0867 s), and which entry the soonest-entry rule takes on a tie.
* **A test crowd's table** (`BF_TEST_CROWD`, #897, up to 256 bots: [testtools/speed-test.md](../testtools/speed-test.md)) has
  thousands of pairs, which the five tests a pass don't get round: there, and nowhere else, a pass tests five for each 28 pairs
  (eight players' share) and the stagger counts no further than eight players' tests and inserts do (play_crowd.rs `pair_cap`,
  `stagger`). A real match past eight players (#896) needs a rule of its own here.
* **The player is a calm brain, Reloaded's own.** It counts as a brain that is never alerted and has no target
  (its sensor is cleared every frame), so the player's pairs run at 1.5 s while the bot is calm, 0.0833 s while
  the bot's target is the player and 0.5333 s otherwise, and its ray bit is what a bot reads of it. The game's
  player has a brain (FUN_0008ada0 -> FUN_00017b60) whose state in a fight isn't traced. A brain that is off
  runs the off-update (its vtable +8, 0x1a220, called by FUN_000d9770 at 0xd97e1), whose alert step (FUN_00047730
  at 0x1a305, on brain+0x770: 0x1a2fd) runs only for a living character (0x1a254) with an own world point
  (char+0x24c, 0x1a25e), a squad brain (+0x3c4 bit 8, 0x1a26c-0x1a275) and a human player driving it
  (FUN_00112800, 0x1a27b-0x1a284) ([code-map/ai.md](../code-map/ai.md), 0x1a220). Every deathmatch type is a
  squad type, so the game's player may be alerted, and its pairs with calm bots would then run at 0.5333 s, not
  1.5 s.

* **A bot that was hurt has its pair with whoever hurt it cast at once** (#951, Reloaded's own: `out_of_turn`,
  `PairTable::cast_now`; [bots.md](bots.md), "Whoever hurts it"), at the frame's start and out of turn, so that its sense step
  reads the ray and its gun's line as the two stand now: a calm bot's pair can be 1.93 s from its next test. Not with its own
  target, whose pair is tested every 0.0833 s as it is. And while a bot has no target, its pair is cast every frame with each
  contact it has to see for 0.4 s before it takes him (`Contact::must_see`), or whose hit waits for its target pick, which a dodge,
  say, holds (`Contact::hit`): one clear test would else stand for the 0.5333 s
  to the next. The game does the same where a brain is handed a contact, for a scripted goal's character: FUN_0004a860's
  branch puts the pair in the table (FUN_00056e20 at 0x4a961) and casts it (FUN_000571e0 at 0x4a979, FUN_00057730 at
  0x4a98b), whatever the reach and the field of view; and GOAL_ATTACK_COVER has its pair with its target cast as it settles at
  its point (FUN_0002fd40's state 1, 0x3002d and 0x3003b). The entry keeps its time and the pass its cursor and its draws, so
  a match in which nobody is hurt goes as it did. In two matches of seven bots (mp1 and mp4, 3 minutes, `BF_PAIR_LOG=1`) that is
  155 and 251 casts in 2,700 frames, three at most in one, beside the pass's own three a frame.

**What it shows** (mp1, seven bots, 60 s; the recipe below):

* **First sightings spread over the match's first seconds.** All 28 entries are made at the first frame with
  the stagger of 1 to 28 inserts: first due 1.54 to 3.61 s, so nothing is due for 1.5 s and the soonest-entry
  rule tests one entry a pass (30 a second, 30 in the first second, all of them that rule's). 16 of the 28
  pairs had their first test within 1.0 s, 20 within 1.5 s, 23 within 2.0 s and the last at 3.67 s. On main
  six sightings came on the first frame; here the first came at 0.93 s (the brain log's clock: Edward Kingman
  and the Hunter Lord, 41 m apart) and the next at 1.33 s (Brutus and the Hunter Lord, 42.5 m). With every
  pair calm the rule keeps ahead of the table (28 entries due over 1.5 s against 30 passes a second): in the
  first 3 s all 90 tests were its, an entry retested about every 0.93 s; in the fight after, 45 to 59 tests a
  second, 2 to 9 of them its.
* **A respawned bot is blind for half a second to two seconds.** Its pairs are first due 0.5333 s on against an
  alerted foe and 1.5 s against a calm one, plus the stagger (up to 7 x 0.0867 s): over the run's 11 respawns
  its 4 to 7 pairs (fewer while others lay dead) had their first tests 0.47 to 2.4 s after it was made (median
  1.47 s; 2 of the 66 under 0.5 s, by the soonest-entry rule, 32 within 0.5-1.5 s, 32 later). Its first
  sighting came 1.5 to 6.9 s after for eight of them (the start points are mostly out of sight; three saw
  nobody within 8 s).
* **The target holds.** On main the bots' targets swapped 341 times in the 60 s, 214 of them one frame after the
  last change and 192 back to the target held two changes before within 0.2 s (the Feral Shaman 24, Brutus 16,
  Edward Kingman 26 and the Hunter Lord 126 of its 144 swaps). With the table: 52 changes, 2 one frame after
  the last (each to a third contact, just tested), none back within 0.2 s in this 60 s run. Of the 52, 38 came
  on a frame where a pair test changed a bit (29 the muzzle bit, 9 the ray), 10 with a contact found, given or
  forgotten, and 4 with no line changed at all: the squad type's threat order (FUN_0004ab70's "the most
  threatening contact identified", whose score moves with the distances and the contacts' own targets), which
  the game's pick also follows with no test.
* **Since #868 no two bots swap in step.** With the table alone some swaps back remained in longer matches,
  nearly all in one burst a run, two bots swapping every frame in step with their lines clear throughout: mp3's
  Brutus and the Hunter Lord, 36 changes each from 133.2 to 135.6 s, each between the other and Shadoon, every
  pick FUN_0004ab70's "the most threatening contact identified, its ray and muzzle line clear"; mp1's the Feral
  Shaman and Edward Kingman at 92.0 to 93.3 s, each between the other and the Seer Slave; mp6's the Feral Shaman
  and the Hunter Lord at 63.3 to 63.8 s. Each brain read the others' targets from the frame's start
  (`cover::profiles`), so each took the other exactly while the other's target was it (FUN_0004a3a0's x1.5) and
  the third while it wasn't: Brutus on the Hunter Lord and the Hunter Lord on Shadoon, the next frame Brutus on
  Shadoon and the Hunter Lord on Brutus, and round again. The game's brains run one after another, each its
  whole AI update, the pick among it (FUN_000d9770, the AI update at 0xd97b5), and FUN_0004a3a0 reads a target as
  it stands (FUN_00049ca0); since #868 each brain's sense step puts its pick in its profile at once (`brain::sense`
  -> `cover::retarget`), so a brain reads the picks the brains before it in the loop made this frame (the loop's
  order Reloaded's own, the squad list's: the bots by slot; the game's list is in its brains' set-up order, not
  traced for them). Brutus, before the Hunter Lord in the loop, takes Shadoon; the Hunter Lord then sees no x1.5 on
  Brutus and takes Shadoon too, and it holds. In the 180 s runs (the recipe below; main 10e1ec62 against #868):

  | | mp1 | mp3 | mp6 | mp7 |
  |---|---|---|---|---|
  | target changes | 239, 227 | 322, 275 | 289, 243 | 118, 118 |
  | one frame after the bot's last change | 41, 6 | 89, 13 | 33, 13 | 7, 6 |
  | back to the one before, the three within 0.2 s | 37, 1 | 69, 0 | 12, 1 | 3, 2 |
  | bursts (4 or more changes a frame apart) | 2, none | 2, none | 2, none | none, none |
  | hits (on the player) | 428 (65), 402 (3) | 499 (106), 521 (57) | 508 (81), 559 (39) | 386 (55), 396 (55) |
  | deaths | 37, 36 | 37, 37 | 39, 42 | 16, 16 |
  | rounds the bots fired | 323, 313 | 410, 441 | 404, 420 | 315, 324 |

  Each run is main's to the frame until the first pick that reads a pick of the same frame (its log differs
  sooner only in the cover goals' lines, three times in DEBUG1's verdict: "Verified for #868" below), and parts from
  there: on mp3 at 26.53 s Edward Kingman takes the Hunter Lord, and the Hunter Lord, after him in the loop,
  takes Kingman in that frame where main's took him a frame later (mp1 at 80.87 s, mp6 at 33.73 s the same with
  the Seer Slave and Shadoon; mp7 at 136.00 s Edward Kingman takes the Seer Slave a frame sooner, Shadoon having
  dropped Kingman for the Seer Slave in that frame). The fights after are other fights, so the hits on the
  player standing at its start point (fewer here) vary with who comes by; the bots fight as hard (the rounds,
  the hits on each other, the deaths). What remains of the quick changes are single ones: a contact taken for a frame or two
  between two others by the nearest-contact pick (the Seer Slave's, two contacts at nearly one distance) or
  when a pair test blocks the line to the contact just taken, which the game's rule allows (no hold). mp3's
  pair at 139.67 s shows the order's other side: Brutus takes the Hunter Lord, and the Hunter Lord, seeing it in
  the same frame, takes Brutus; the two hold each other 5.1 s. On the 60 s recipe below #868 changes nothing but
  four threat figures of the cover goals' log (a target's x1.5 for a pick made earlier in that frame; every
  verdict the same in that run, though such an x1.5 can tip one: below).
* **The bots fight on.** 11 deaths in the run (main's 10: the runs part after the first second), 137 hits (main's
  122), the Hunter Lord, Edward Kingman and Brutus landing them as on main; the routes planned
  fell from 264 to 118 and the attack goal's EVT_DEBUG1 (CANT_ATTACK) posts from 1744 to 242, each target swap
  having started the attack goal again.
* **A bot on a raised floor can now see nobody all match.** On mp7 the Feral Shaman (bot 1) starts on a raised
  floor with the Molotov Mutant 43.7 m off on the same floor. On main it saw the Molotov at the first frame (the
  ray cast before either was posed) and took it as its target at 4.13 s, its fights starting there (5 sightings
  and 5 targets in the 180 s). With the table the pair's first test
  (1.60 s, by the soonest-entry rule) found the ray blocked, the Shaman having turned on its idle; when a later
  test found it clear the Shaman faced away (the Molotov about 106 degrees off its facing, past its field of
  view's 90). It saw nobody in the 180 s, and it had no route off the floor. Since #858 the floor's teleporter pad
  is one: in #858's seven-bot match on mp7, with the table in, its hunt warps it to the ground at 4.87 s
  ([nav/graph.md](../nav/graph.md#the-teleporter-pads-858-reloadeds-own)).

**Reloaded's own:** the objects' ids, by the order the characters came in where the game's key is their name
hash, and so the entries' order (above); the player as a calm brain with no target (above); the table's random
stream (the game's draws are its one LCG, 0x46cfd8, shared by every system) and its 30 Hz clock (the game's pass
takes the world update's dt); a frame's two passes read one frame's places and brain states.

**Not modelled:** the table's other writers: GOAL_ATTACK_COVER's cast of its target's pair as it settles at its point
(FUN_0002fd40's state 1, a single update: FUN_000571e0 at 0x3002d, FUN_00057730 at 0x3003b), GOAL_HIDE's dash end (FUN_00057280 at 0x2bc31) and
FUN_0004a860's scripted branch itself (FUN_00056e20 at 0x4a961, "ADD OBJ TO CONTACTS"); ATTACK_COVER's flank test, which
reads the contact's ray bit in the game, still casts its own ray (play_cover.rs, `Sensor::sees_at`); the
chatter's look for a hostile (play_chatter.rs `scan`) and the player's nearest hostile for the squad's broadcast
(play.rs `nearest_hostile`) still cast every frame; a team change's rebuild (FUN_0004e030: no deathmatch has
one); the dormancy (FUN_00112a20: no brain of Reloaded's is dormant). The turrets keep their own tables
([play/turrets.md](../play/turrets.md), play_turret_ai.rs, one for each turret), and the campaign's brains
their casts of every frame (#564).

**Test hooks:** `BF_PAIR_LOG=1` prints, on the player's clock (a frame ahead of the brain log's `t=`), each
character coming into the table (its id, its pairs and their first due times) or leaving it, each cast out of turn
(#951: who was hurt, by whom, what it cast), each test (the
pair, `due` or `the soonest: none due this pass`, what it cast, the muzzle lines when the ray was clear, the next
time with its interval and stagger), and once a second the table's size, the cursor and the tests since the
last such line (how many by the soonest-entry rule).

**Verified** (`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, a scratch `BF_SAVES_DIR`, 15 fps; main 6cf0e02e's
exe against this build):

```sh
# seven bots on mp1, 60 s: the pair log beside the brain log
BF_MAP=mp1 BF_DEATHMATCH=1 BF_MATCH=2,-,7 BF_GOAL_WATCH=1 BF_BRAIN_LOG=1 BF_ROUTE_LOG=1 BF_AI_STOP_LOG=1 \
  BF_COMBAT_LOG=1 BF_PAIR_LOG=1 BF_CAPTURE=cap BF_CAPTURE_FRAMES=900 BF_CAPTURE_EVERY=150 cargo run --bin bf_play
# the same match seen from above the first fight (Edward Kingman and the Seer Slave at 6-11 s)
BF_MAP=mp1 BF_DEATHMATCH=1 BF_MATCH=2,-,7 BF_VIEW_AT=-5,46,52,0,-38 BF_CAPTURE=cap BF_CAPTURE_FRAMES=180 \
  BF_CAPTURE_EVERY=15 cargo run --bin bf_play
```

* The figures above are this mp1 run's. The second run's logs are the first's for its 12 s, line for line (the
  table repeats, and the view hook changes nothing but the picture); its frames show Edward Kingman firing at the
  Seer Slave and the Molotov Mutant's fire at 10-11 s.
* Unit tests (play_pair_table.rs): `the_constants_are_the_games`, `the_interval_is_the_games`,
  `a_pass_tests_five_due_from_the_cursor`, `the_stagger_grows_with_the_number_tested`,
  `a_pass_with_nothing_due_tests_the_soonest`, `a_match_start_inserts_every_pair_untested`,
  `only_hostile_pairs_with_a_bot_are_kept`, `a_death_takes_the_pairs_out_and_a_respawn_inserts_new_ones`,
  `a_respawned_bot_is_blind_for_its_pairs_first_interval` (on `TABLE_SEED`'s stream, pinned),
  `a_hurt_bots_pair_is_cast_out_of_turn` and `a_bot_has_its_targets_pair_wait_its_turn` (#951); play_brain.rs:
  `a_bots_sense_step_reads_its_pairs_bits` (the reading: the ray and the muzzle line from a table, an untested
  pair's `Why::Untested`, BF_TEST_MUZZLE_CUT's cut over it, out of reach).
* No regressions: the schedules (`BF_SCHEDULE_DUMP=1` on mp1, grouped by schedule: 781 lines) are main's, the
  table being a resource whose pass is a call from `update_player`. With `BF_STATE_LOG=1` and every 10th frame
  captured, these are main's frame for frame (`capture_diff.py frames` and `state`), their logs line for line
  but for the route search's microseconds: e34's guards with the squad (`BF_MAP=e34 BF_TEST_WARP=25,me,-6,-61,42
  BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_SHOT_LOG=1 BF_COMBAT_LOG=1`, 750 frames: 75 pictures, 773 state lines),
  the tutorial's first patrol (`BF_MAP=tutorial BF_TEST_GOTO=44,91,32.67,93.7 BF_TEST_PANEL=a,1 BF_BRAIN_LOG=1
  BF_COMBAT_LOG=1 BF_SHOT_LOG=1`, 645 frames: 65 and 654), sdm_e34's bot squads, which aren't on the table
  ([bots.md](bots.md)'s recipe, 900 frames: 90 and 923) and e05's turret from take20's place
  ([play/turrets.md](../play/turrets.md)'s recipe with `BF_TURRET_LOG=3`, 600 frames: 60 and 623, the state
  lines' entity ids aside). On a map with no bot the table stays empty and its pass returns at once.

**Verified for #868** (the same settings; main 10e1ec62's exe against this build):

```sh
# seven bots, 3 minutes, on mp1, mp3, mp6 and mp7: the counts in "Since #868 no two bots swap in step"
BF_MAP=mp3 BF_DEATHMATCH=1 BF_MATCH=3,-,7 BF_BRAIN_LOG=1 BF_GOAL_WATCH=1 BF_PAIR_LOG=1 BF_COMBAT_LOG=1 \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=2700 BF_CAPTURE_EVERY=300 cargo run --bin bf_play
# the same mp3 match from above Brutus, every frame: main's exe at its burst (frames 1990-2036 kept), then this
# build at its lock (frames 2088-2172 kept); frame n is the brain log's t = (n + 1) / 15 s (the simulation
# waits through the capture's warm-up, play.rs `capture`)
BF_MAP=mp3 BF_DEATHMATCH=1 BF_MATCH=3,-,7 BF_BRAIN_LOG=1 BF_GOAL_WATCH=1 BF_PAIR_LOG=1 BF_COMBAT_LOG=1 \
  BF_WINDOW_SIZE=960x540 BF_VIEW_AT=-22,52,13,0,-50 BF_CAPTURE=cap BF_CAPTURE_FRAMES=2040 cargo run --bin bf_play
BF_MAP=mp3 BF_DEATHMATCH=1 BF_MATCH=3,-,7 BF_BRAIN_LOG=1 BF_GOAL_WATCH=1 BF_PAIR_LOG=1 BF_COMBAT_LOG=1 \
  BF_WINDOW_SIZE=960x540 BF_VIEW_AT=24.15,51.5,29.3,0,-50 BF_CAPTURE=cap BF_CAPTURE_FRAMES=2176 cargo run --bin bf_play
```

* The counts are read off the logs: a **change** is a bot's `target` line (BF_BRAIN_LOG); **one frame after** is
  within 1/15 s of that bot's last change (the log's times are rounded to 0.01 s); **back within 0.2 s** is a
  target A, then B, then A again, the three changes within 0.2 s (the #928 tester's count: main's mp1 37, mp3 69,
  mp6 12 and mp7 3 are its figures); a **burst** is 4 or more changes of one bot each a frame after the last;
  **hits** are the `hit <victim> for ... hp` lines and **rounds** the `<bot> shoots <victim>` lines
  (BF_COMBAT_LOG); **deaths** are the pair log's `leaves the table` lines, the player's among them. A life's
  first target counts as a change; a death ends a bot's run of changes.
* The 60 s recipe above gives main's run of it but for four threat figures of the cover goals' log (GOAL_DEBUG1's
  "its target's" and "the sum", x1.5 where the bot's target had picked the bot earlier in the frame; each verdict
  the same in this run): 52 changes, 2 one frame after the last, none back within 0.2 s, 137 hits, 11 deaths, 118
  routes, its six pictures main's.
* Before its first differing pick each 3-minute run's brain log is main's but for the cover goals' lines: DEBUG1's
  threat figures (6 lines on mp1 and on mp3, 5 on mp7, none on mp6) and three times its take-cover verdict
  (FUN_00036970, `cover::outnumbered`: the target's threat over twice the bot's own at 25 m), each from "not hurt
  or outnumbered" to outnumbered: mp7 at 10.07 s Edward Kingman (his target's threat 0.55 -> 0.83 against twice
  0.38), mp3 at 18.13 s Edward Kingman (0.75 -> 1.12 against twice 0.38) and mp1 at 76.93 s the Hunter Lord (1.00
  -> 1.50 against twice 0.73). Each then called for help at the cover pick (EVT_ALARM_CLOSE_RANGE, which told
  nobody), found no cover point to be had and ran ATTACK_VARY as on main, so the frames stayed main's. With a
  cover point in reach the pick would have sent the bot to it (FUN_0002f270's rule, [cover.md](cover.md)): none of
  these runs had one to show it.
* Close up (the last two recipes, whose brain logs are the 3-minute runs' line for line to their ends): on main,
  from frame 1998 (133.27 s) to 2031 (135.47 s), Brutus's target and the Hunter Lord's flip every frame in step
  (Brutus: the Hunter Lord, Shadoon, the Hunter Lord ...; the Hunter Lord: Shadoon, Brutus ...), and Brutus's
  body flips with them between two facings, one a frame (clearest at frames 2024-2031, where he stands in the
  open); neither of the two fires a round in the burst (133.27-135.60 s, BF_COMBAT_LOG's `shoots` lines). In this
  build Brutus comes to a stop at (24.15, 21.56) about frame 2094 (139.67 s), as he and the Hunter Lord pick
  each other, and he holds one facing and fires at the Hunter Lord (off the picture's left) until a shot at him
  makes him dodge at 144.07 s; the Hunter Lord takes Edward Kingman at 144.80 s. In those 5.1 s Brutus fires 3
  rounds and lands 3 hits, the Hunter Lord 21 and 21.
* Unit tests: play_cover.rs `the_brains_read_each_others_picks_in_their_order` (two bots and a third with the
  Ugly's gun: read from the frame's start they swap in step every frame, read in the loop's order they settle
  on the third at the first frame); play_brain.rs `a_bots_sense_step_puts_its_pick_in_the_profiles` (the same
  three as deathmatch bots through `sense` on one profiles list: the second reads the first's pick of the frame,
  and on the frame's start's list takes the other bot); `a_bots_sense_step_reads_its_pairs_bits` now reads from the
  pair's second end too (its own direction's bit 2, not the first's bit 1) and a pair whose ray a later test
  found blocked (nobody seen, the muzzle bit kept).
* No regressions: the schedules (`BF_SCHEDULE_DUMP=1` on mp1, 781 lines sorted) are main's line for line
  (`retarget` is a call in the sense step). The campaign's recipes above (e34's guards, 750 frames; the
  tutorial's first patrol, 645 frames) and sdm_e34's bot squads (900 frames), with `BF_STATE_LOG=1` and every
  10th frame captured, are main's frame for frame (75, 65 and 90 pictures), their state lines main's but for the
  entity ids (and e34's lights' order, which bevy sorts by them), their logs line for line but for the route
  search's microseconds. In the two campaign runs no brain reads another brain's target in its threat (the
  enemies fight the squad's AI and the player, which have no brain); sdm_e34's bot squads have brains on both
  sides, and in its 60 s no pick or threat came out otherwise. A level whose brains fight each other (two hostile
  sides of brains, a joined member) reads the targets in the loop's order too since #868, as the game's do.
  With `retarget` moved from `update_player`'s loop into the sense step (#868's review), mp3's 3-minute run (the
  recipe above) gives the earlier build's log byte for byte.
