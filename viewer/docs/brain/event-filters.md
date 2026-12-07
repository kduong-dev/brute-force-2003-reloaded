*Part of [brain/](README.md), the former page `brain.md`.*

## Event-trigger filters and scripted-goal exits (#450)

(`src/bin/play_event_filter.rs`, with `play_hints.rs`, `play_ai_triggers.rs` and the relays in `play_alarm.rs`,
`play_enemies.rs` and `play_brain.rs`; part H of #26's hearing, [hearing.md](hearing.md) being what makes the events.)

A level's scripts name an event in two places, and in neither does the game compare event numbers. It reads
**personality priorities** off the brain of the character the event is about:

* **An event-trigger's `event-filter`** (FUN_0004c800, called from the trigger's handler 0x202dd0). With the default
  filter h_fe4bc988 (none) the AI event's number must be the trigger's `event-id`, as it always was here. With any other
  filter the trigger asks the brain of **its first listed object** (an object with no brain, or none yet, fails):
  P1 is the priority of the trigger's `event-id` in the brain's personality (FUN_0003a990: the entry's priority, -1
  without one), P2 the priority of the event that came, F the priority of the front of the brain's queue (its highest),
  M the larger of F and P2. P1 and P2 must be 0 or more and the queue must not be empty. Then h_08267484 passes when
  M >= P1, h_1eab5bc9 when M > P1, h_13cd5faa when M <= P1, h_fc443c28 when M < P1, and h_118bf2e7 when the two numbers
  are equal; any other filter value never passes. So the tutorial's "event 49, h_08267484" (EVT_SOUND_ENEMY_NOISE, 10 in
  `default`) passes for **any** event at least that important about its guards: a seen enemy (18), an alarm (14.3), a
  heard shot (13), a hide post (27); a footstep (9) doesn't, unless the first guard's queue already holds something at
  10 or over.
* **A scripted goal's exit event** (FUN_0004c970, called from the goal machine FUN_0003abe0 at 0x3ad0c for a goal record
  whose `exit-event` isn't 0, with the record's filter). It needs the brain's goal stack and a queued event. h_fe4bc988
  and h_118bf2e7 ask whether **the queue holds an event with the exit event's id** (FUN_00023110); the four compare filters
  (h_08267484, h_1eab5bc9, h_13cd5faa, h_fc443c28: the exit test reads them alike) ask whether the front event's priority is
  at least the exit event's (both from FUN_0003a990, both 0 or more).

The code map has the functions ([ai.md](../code-map/ai.md): FUN_0004c800, FUN_0004c970, FUN_00023110, FUN_0003a990,
FUN_000560c0, `0x3dce0`; [levels-and-triggers.md](../code-map/levels-and-triggers.md): `0x202dd0`, FUN_001fe440,
FUN_001fb020). The asm of both tests was read in full for this ticket.

### What the brain relays (the events an event-trigger hears)

The brain's message handler (0x3dce0) hands **every** message it gets to the event-triggers listening to its character
(FUN_001fe440, 0x3dd57-0x3dd80), before its mode test and before the event joins the queue. The demo's brains don't send
themselves messages, so each place that hands one an event also relays it (`alarm::relay`, taken once a frame by
`ai_events`, play_hints.rs, before the triggers' frame; so an event reaches the triggers a frame after the brain got it):

| Event | Where the demo hands it to a brain |
|---|---|
| EVT_SOUND_WEAPON_FIRE 48, EVT_SOUND_QUIET_UNIDENTIFIED 52, the other noises | a noise a brain hears (`alarm::hear`, [hearing.md](hearing.md)) |
| EVT_ALARM_CLOSE_RANGE 37, EVT_ALARM_LONG_RANGE 38, EVT_FRIEND_DEATH_NOISE 86 | a call for help delivered (`alarm::deliver`, [calling-for-help.md](calling-for-help.md)) |
| EVT_USER1 69, EVT_USER9 77, EVT_RETURN_HOME 31, event 93 and the like | an entry's spawn-events (`alarm::spawn`), the hide's post ([hide.md](hide.md)) |
| EVT_DAMAGED 13, then EVT_DAMAGE_LIGHT 14 / HEAVY 15 or EVT_DAMAGED_NO_ENEMIES 30, EVT_USER2 70 | a hit that didn't kill (`enemies::damaged`); a lethal hit, a frozen brain and a controlled character post none |
| EVT_SHOT_AT 24 | a near miss (`brain::attacked`) |
| EVT_FIRST_ENEMY_KNOWN 88 | the contact identified (`brain::first_known`, [alert.md](alert.md)) |
| EVT_ENEMY_SEEN 4 | the frame a character that isn't the controlled one gets a target (`ai_events`: the stand-in for the target pick's post, FUN_0004a860 at 0x4aadd) |
| EVT_HEALTH_PCT_75 / 50 / 25 (57 / 56 / 55) | a character's health falling under 75, 50 or 25 percent (`HEALTH_EVENTS`, [hints.md](../hints.md)) |

Only a character the triggers know by name (the player, the squad, the spawn-triggers' copies) is heard. The throw's posts
(EVT_TGT_ENTRENCHED 18, EVT_TGT_IN_GROUP 91), the fallback's EVT_TGT_TOO_CLOSE 85 and the cover goal's own events are kept
by their modules and not relayed.

### The first object, and the queue the filters read

* **The first object** is the first entry of the trigger's object list (`h_0b6b92ba`), as the character that stands for it
  now: a spawn-trigger in the list stands for the copy it made last (FUN_001fb020; `Triggers::first_object`), and for none
  before it has made one, when the filter answers false (FUN_0004c800 tests its object for null first). The trigger hears
  the events of **all** its listed objects, but the brain it asks is the first object's in every case: e23's trigger
  listens to three mutants and always reads the Molotov Mutant h_14b9e823's brain.
* **The brain's queue** is the game's one heap (brain+0x404). The demo keeps it in pieces, which `event_filter::heap`
  gathers: the calls queued and the events delivered and waiting to join them (`alarm::held`), the damage events waiting for
  their reaction (`enemies::held`) and the summary of the rest (`alarm::rest`, kept by `think`: the base goal's EVT_BASE 3 at
  1, the fight's EVT_ENEMY_SEEN 4 at 18, a walk home's EVT_RETURN_HOME 31 at 1.5, PATH_TOWARD_HOME's EVT_PAST_HOME_AREA 84 at
  20.19, GOAL_ALERT's EVT_FIRST_ENEMY_KNOWN 88). Its front is the highest priority among them. The snapshot is taken with the
  event itself in it (the game relays before it queues: the event's priority is P2, so M is the same either way).
* **The personality** is the brain's own (`Brain::personality`), read in its first mode's table, which is the only one the
  demo's characters use.

### In the game's data and in the demo

* The campaign has **69 event-triggers** (counted from the decoded levels): EVT_ENEMY_SEEN 4 on 44 (28 with no filter, 16 with
  h_08267484: e05, e10, e13, e34, m03_a/b/c, m04_c, m05_d, m07_a, m08_a), EVT_SOUND_ENEMY_NOISE 49 on 7 with h_08267484 (e05 x3,
  m02_a, m04_a, m07_b and the tutorial's event156), EVT 36 on 5, 23 on 4, EVT_DEAD_BODY 20 on 3, EVT 51 on 2, and one each
  of 48 (e23's h_ea6c8209), 13 (m03_c's), 24 (m05_b's, no filter) and 55 (the tutorial's event486). Before #450 the demo posted
  only the health marks and a stub 49, so the 44 triggers on EVT_ENEMY_SEEN never fired; they do now, whenever a character
  they list gets a target. Their targets are sounds, dialogs and routers: e34's two switch the music: event272, which lists the
  guards, starts caspian_action20 and stops caspian_mellow8 for the first event about one of them with a priority of 18 or
  more in their personality (a sight, 18; a heard shot, 13, doesn't; a shot that misses one, EVT_SHOT_AT 24 at 20.15, does).
  That is the first shot at a guard in `BF_AUTOPILOT=1`, 13.07 s in, where main's exe has no cue at all.
* **The tutorial's event156** (h_e55fe196: event 49, h_08267484, listening to the second building's guards, enabled by the
  proximity detector prox332's ENTER_DETECTOR) fires at the same moment as the stub did: the first guard that sees Tex
  (EVT_ENEMY_SEEN, 18 against 49's 10), 1.13 s into the staging below, with the same EVENT_MATCH to anim15, spawn158 and
  h_139d80d6 and the same log after it.
* **e23's trigger** (h_ea6c8209, `trigger_event132` in the logs: event 48, h_08267484; it lists the three spawn-triggers
  h_0bce08ba, h_1590146f and h_02c9382c, whose copies are h_e187e355, h_14b9e823 and h_e880d3c3) fires on the first **heard shot**
  (48 at 13 in the Molotov Mutant's personality h_f082a809) and not on a footstep (52 at 9): its EVENT_MATCH starts the 5 s
  timer h_06a030b2, and the timer's pulse fires the ai-trigger h_ffc20f92, which pushes GOAL_ATTACK_COVER (19) on the three
  copies. The demo doesn't run that goal and takes it as refused ("isn't run by the demo", popped, [scripted-goals.md](scripted-goals.md)),
  so what the player sees is the three brains' own goals starting again five seconds after the first shot they hear.
* **Scripted goals with an exit event**: 83 of the campaign's 803 pushable ai-trigger records have one (EVT 4 on 21, 20 on 19,
  59 on 11, 15 on 8, 14 and 49 on 7 each; the filter h_08267484 on 68, none on 13, h_13cd5faa on 2; 12 with the unlock
  bit). None is a goal the demo runs (IDLE, PATROL, PURSUE, SEER_PRAY, WORK_MOTION ...: their start is refused and the
  record popped at once), so no level shows it: `BF_TEST_AI_GOALS` puts one on a GUTTERBALL or GROUNDSHAKE record.

### The scripted goal's step (FUN_0003abe0 at 0x3ac60-0x3ad36)

For a record with +0x88 bit 13 set (an ai-trigger's) and bit 14, bit 8 and its class's bit 5 clear: the timeout (+0x8c) is
counted first, then the exit event. The class table at 0x4a5908 (FUN_000560c0) puts bit 5 on the goals 20, 37, 38, 40, 41, 44,
45, 59-63, 65-70, 111-113, 118 and 119; GUTTERBALL (115) and GROUNDSHAKE (116) are class 2, so their exit is tested. **Reached**,
the goal ends as at a timeout (GOAL_FINISHED, the record popped, the goal under it started again), or, when the record has
**bit 9** (`unlocks`, h_142eee21), **bit 8 is set instead**: the record is no longer tested and its timeout no longer counts,
the goal machine takes events again over it (`Stack::holds` is false, so a hit's reaction can start), and the goal runs on
until something replaces it or a timeout falls in the same step (then it ends). The demo's brain doesn't replace an unlocked
goal with the event's draw while the goal runs (`think` stays on the record): the event waits and is dropped as late if the
goal ends first, as in the unlock run below. None of the 12 unlocking records is a goal the demo runs.

### Test hooks

* `BF_HINT_LOG=1`: each AI event the triggers are handed ("AI event EVT_SOUND_WEAPON_FIRE (48) about h_e187e355 (its brain's
  handler relays it)", "... (starts to see a hostile)", "... (health 81% -> 61%)"); with it or `BF_TRIGGER_LOG=1`, each
  event-trigger's answer with what its filter read ("trigger_event132 (event) hears EVT_SOUND_WEAPON_FIRE (48) about
  h_e187e355 (filter h_08267484, M >= P1: the brain of h_14b9e823: P1 13 of EVT_SOUND_WEAPON_FIRE (48), P2 13 of ..., F 13,
  M 13)" or "doesn't take ...").
* `BF_BRAIN_LOG=1`: the exit test each time what it reads changes ("GOAL_ATTACK_SM_GUTTERBALL's exit event
  EVT_SOUND_ENEMY_NOISE (filter h_08267484): the queue's front is 13, the exit event's 10: reached"), and the end ("reached its
  exit event ...: GOAL_FINISHED 1 from it (no trigger listens), popped", or "... it unlocks the goal (+0x88 bit 8) ...").
* `BF_TEST_AI_GOALS=<s>,<name>,<goal>[:<timeout>][@<exit>[/<filter>][/unlock]][,<goal>...][;...]`
  ([scripted-goals.md](scripted-goals.md) has the rest of it): `@<exit>` gives the goal the exit event `exit` (an EVT_
  number) with the filter `ge` (h_08267484, the default: the front's priority at least the exit event's), `gt`, `le`, `lt`
  (the other three compares, which the exit test reads alike), `same` (h_118bf2e7) or `none` (h_fe4bc988: the queue holds the
  id); `/unlock` sets the record's bit 9.

```sh
# e23's trigger on a heard shot, not a footstep (the acceptance): the three copies spawned at 3 s, every other mutant deaf and blind,
# Tex sprinting past the Molotov Mutant at 28.5 s (footsteps: refused at 29.07 and 29.60) and firing at 36.0 s (heard: the trigger
# fires at 36.13 and the ai-trigger pushes GOAL_ATTACK_COVER at 41.13)
BF_MAP=e23 BF_NO_SQUAD=1 BF_MUTE=1 BF_BACKGROUND=1 BF_NO_FADE=1 BF_BRAIN_LOG=1 BF_TRIGGER_LOG=1 BF_HEARING_LOG=1 BF_HINT_LOG=1 BF_ALARM_LOG=1 \
  BF_TRIGGER_FIRE="h_0bce08ba,ENTER_DETECTOR,3;h_1590146f,ENTER_DETECTOR,3;h_02c9382c,ENTER_DETECTOR,3" \
  BF_TEST_GOTO=-56.5,101.8,-89.4,36.5 BF_TEST_GO_AT=28.0 BF_TEST_SPRINT=28.0 BF_TEST_WARP="28.5,me,-71.79,43.62,67;32,me,-89.4,36.5,90" \
  BF_TEST_TRIGGER=36.0-36.3 BF_TEST_HEALTH=5000 \
  BF_TEST_VISION="h_14b9e823,1;h_e187e355,1;h_e880d3c3,1;h_e2d31cac,1;h_e8008de4,1;h_f5f8f2ca,1;h_eef1a370,1" \
  BF_TEST_HEARING="h_e2d31cac,1000000;h_e8008de4,1000000;h_f5f8f2ca,1000000;h_eef1a370,1000000" cargo run --bin bf_play
# the tutorial's event156: the second building's guards spawned at 1 s (the three spawn-triggers), Tex inside prox332 from the start
BF_MAP=tutorial BF_NO_SQUAD=1 BF_TEST_GOTO=44,-86,44,-86 BF_TRIGGER_FIRE="h_fc62d6fc,ENTER_DETECTOR,1;h_110173c9,ENTER_DETECTOR,1;h_0a082273,ENTER_DETECTOR,1" \
  BF_TRIGGER_LOG=1 BF_HINT_LOG=1 BF_BRAIN_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# a scripted goal's exit: e23's Supermutant (spawned at 3 s, home at 56 s) pushed a GUTTERBALL with exit event 49 at 56 s, Tex 6 m off
# firing at 56.45 s (the S case below); Tex sprinting past instead of firing is the F case, and a hand-placed `@48/none` or `@52/none`
# is the id test
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TRIGGER_FIRE=h_f8b26376,ENTER_DETECTOR,3 BF_TEST_WARP="55,me,41.0,-19.9,0" \
  BF_TEST_VISION="h_e4a66d22,1" BF_TEST_HEALTH=5000 BF_TEST_AI_GOALS="56,h_e4a66d22,115:30@49" BF_TEST_TRIGGER=56.45-56.75 \
  BF_BRAIN_LOG=1 BF_HEARING_LOG=2 BF_HINT_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
```

### Verified (#450)

(`BF_MUTE=1 BF_BACKGROUND=1`, 15 fps captures and the logs, the branch against main's exe fde22bc with the same hooks:
`tools/capture_diff.py frames` and `state` and a diff of the logs; no footage: the rule is the code's.)

* **e23's trigger** (the first command above): the dashing footsteps are refused twice (29.07 and 29.60 s: "P1 13 of
  EVT_SOUND_WEAPON_FIRE (48), P2 9 of EVT_SOUND_QUIET_UNIDENTIFIED (52), F 9, M 9"), Tex's shot at 36.0 s is taken at 36.13 s
  ("hears EVT_SOUND_WEAPON_FIRE (48) about h_e187e355 ... P1 13, P2 13, F 13, M 13"), EVENT_MATCH starts timer196, whose pulse
  at 41.13 s fires the ai-trigger h_ffc20f92: GOAL_ATTACK_COVER is pushed on the three copies and refused. Main's exe never
  fires it.
* **The tutorial's event156** (the second command, 450 frames): the trigger hears EVT_ENEMY_SEEN about TUTORIAL_terrorist_3 at **1.13 s,
  as main's stub did** (P1 10, P2 18, F 1, M 18), and the log lines outside the AI-event ones (1686 in both runs) are line for line
  main's but that one and two warnings' timestamps.
* **Unchanged against main** (frames compared picture by picture, `state` lines, and the log lines that aren't the new AI-event
  ones): the tutorial's start (600 frames: 0 of 600 pictures differ, every state field the same), its first patrol at take07's spot
  (`BF_TEST_GOTO=44,91,32.67,93.7 BF_TEST_PANEL=a,1`, 700 frames: 0 differ), e23's alarm staging (750: 0 differ) and kill staging (750:
  0 differ), sdm_e34 with `BF_AUTOPILOT=1` (500: 0 differ, every state line the same), e34 with it (500: 0 differ; the log has
  event272's music cue at 13.07 s, on the first shot at a guard, EVT_SHOT_AT 24 at 20.15 against 18; the music is muted in these
  runs and nothing on screen changes), and #453's five stagings (the e13 repro with the natural path, 900: 0 differ; e34's hide
  posts and friend's death at 12 s, 750 each: 0 differ, the music cue at 12.13 and 12.20 s; the tutorial's USER1 draws and e23's
  hide point, 750 each: 0 differ and no log line of the hide changes). In every pair the `state` lines differ only in entity ids,
  and the log lines that differ are the new AI-event ones, the triggers' verdicts and what the music cue starts.
* **e23's take06 staging** (the Ugly at its cover point, 750 frames) is main's up to 33.9 s and then **differs by design**: the
  plate at 28.67 s spawns the Molotov Mutant h_14b9e823, the first shot it hears (29.27 s, an Ugly's round at Tex) fires the
  trigger at 29.33 s, and at 34.33 s the ai-trigger pushes GOAL_ATTACK_COVER on h_e187e355 and h_e880d3c3 (the third copy,
  h_14b9e823, was destroyed at 32.60 s: "has no brain or is dead: no goals"); the demo refuses the goal and their own goals start
  again, a cover pick for one, the walk home for the other. The frames first differ at picture 515 and the states from 34.40 s.
* **The scripted goal's exit** (the third command, 1000 frames, six runs; e23's Supermutant h_e4a66d22 made blind so that no
  fight fills its queue, GUTTERBALL pushed at 56 s with `115:30@49`, which on its own runs 1.07 s and ends at 57.07 s):
  no sound: "the queue's front is 1, the exit event's 10: not reached", ends at 57.07 s; **Tex's shot at 56.53 s**, heard 5.3 m off
  (48 at 13): "the queue's front is 13, the exit event's 10: **reached**", "reached its exit event ...: GOAL_FINISHED 1 from it (no
  trigger listens), popped" at 56.53 s, and the Supermutant's own goals start again and draw GOAL_INVESTIGATE for the shot;
  **Tex's dash** instead (footsteps 52 at 9, heard 11.2 and 7.7 m off): "the queue's front is 9, the exit event's 10: not reached",
  the goal runs to 57.07 s; the shot with **`/unlock`**: reached at 56.53 s, "it unlocks the goal (+0x88 bit 8)", runs on to
  57.07 s (the heard shot, waiting, is "0.5 s late: dropped"); the id test (`@48/none`): reached at 56.53 s when the queue holds
  the shot's id, not at 56.00 s; `@52/none` with the dash: reached at 56.07 s, the first footstep.
* The unit tests: `play_event_filter.rs` (the five filters and the default, the refusals, the exit test's two readings, the heap),
  `play_hints.rs` (the verdict-driven `event_update`), `play_ai_triggers.rs` (the hook's exit spec, an unlocked record).

### Not done

* **The queue's pieces.** The throw's posts, the fallback's EVT_TGT_TOO_CLOSE and the cover goal's events aren't in `Heap`
  (nor relayed); a record whose event has no entry (the game queues it at 1e-7, FUN_0003dbb0) isn't in it either. Only the
  mode-0 personality table is read (FUN_0003a990 reads the brain's current mode's).
* **EVT_ENEMY_SEEN** is relayed the frame a character's target goes from none to one, as the stub for 49 was; the game's target
  pick posts it each time none is queued (FUN_0004a860 at 0x4aadd), so a trigger enabled while a character already has its
  target hears it only at the next new one. The brain-less squad and the test map's NPCs aren't read by a filter (no brain).
* **The relays come a frame late** and in the order the demo's modules ran, not the game's message order.
* **An unlocked scripted goal** isn't replaced by the events the goal machine takes over it (see above); no level's script
  reaches it, as none of its 12 records is a goal the demo runs.
* **Footage.** e23's trigger and the exits have none: the code settles the rule. A take with Tex firing near the three copies,
  logging brain+0x44 and the timer, would confirm the five seconds.
