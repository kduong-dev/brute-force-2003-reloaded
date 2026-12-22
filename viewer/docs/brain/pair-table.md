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
  an object's follow camera `follow_cam_%X` of it and gives the camera that name's hash, and a sound-trigger's
  is its name's ([code-map/sound.md](../code-map/sound.md), FUN_00141100). So the table is in the order of the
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
  first when more than 5 are due (the cursor's walk), and which entry the soonest-entry rule takes on a tie.
* **The player is a calm brain, Reloaded's own.** It counts as a brain that is never alerted and has no target
  (its sensor is cleared every frame), so the player's pairs run at 1.5 s while the bot is calm and 0.5333 s
  once it is alerted, and its ray bit is what a bot reads of it. The game's player has a brain (FUN_0008ada0 ->
  FUN_00017b60) whose state in a fight isn't traced: the off-update runs the alert step for a brain a player
  drives (0x1a2fd), so it may be alerted, and its pairs with calm bots would then run at 0.5333 s, not 1.5 s.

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
* **Some swaps back remain in longer matches.** In the tester's 180 s runs the swaps back within 0.2 s are mp1
  37 (main's 233), mp3 69 (main's 48), mp6 12 (main's 75) and mp7 3 (main's 30). Nearly all come in one burst a
  run, two bots swapping every frame in step with their lines clear throughout: mp3's Brutus and the Hunter
  Lord, 34 each from 133.3 to 135.6 s, each between the other and Shadoon (one takes the other while the other
  takes Shadoon, and the next frame the other way round), every pick FUN_0004ab70's "the most threatening
  contact identified, its ray and muzzle line clear"; mp1's the Feral Shaman and Edward Kingman at 92.1 to
  93.3 s, each between the other and the Seer Slave; mp6's the Feral Shaman and the Hunter Lord at 63.5 to
  63.8 s. That is the threat order again, likely because each brain reads the others' targets from the
  `cover::profiles` snapshot taken at the frame's start, before the brains run, where the game's brains run one
  after another (#868's area).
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

**Not modelled:** the table's other writers: GOAL_ATTACK_COVER's update casts its target's pair at each update
(FUN_000571e0 at 0x3002d, FUN_00057730 at 0x3003b), GOAL_HIDE's dash end (FUN_00057280 at 0x2bc31) and
FUN_0004a860's scripted branch (FUN_00056e20 at 0x4a961, "ADD OBJ TO CONTACTS"); ATTACK_COVER's flank test, which
reads the contact's ray bit in the game, still casts its own ray (play_cover.rs, `Sensor::sees_at`); the
chatter's look for a hostile (play_chatter.rs `scan`) and the player's nearest hostile for the squad's broadcast
(play.rs `nearest_hostile`) still cast every frame; a team change's rebuild (FUN_0004e030: no deathmatch has
one); the dormancy (FUN_00112a20: no brain of Reloaded's is dormant). The turrets keep their own tables
([play/turrets.md](../play/turrets.md), play_turret_ai.rs, one for each turret), and the campaign's brains
their casts of every frame (#564).

**Test hooks:** `BF_PAIR_LOG=1` prints, on the player's clock (a frame ahead of the brain log's `t=`), each
character coming into the table (its id, its pairs and their first due times) or leaving it, each test (the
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
  `a_respawned_bot_is_blind_for_its_pairs_first_interval` (on `TABLE_SEED`'s stream, pinned); play_brain.rs:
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
