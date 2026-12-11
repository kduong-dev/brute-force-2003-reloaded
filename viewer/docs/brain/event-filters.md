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

The brain's message handler (0x3dce0) hands the messages it takes to the event-triggers listening to its character
(FUN_001fe440, 0x3dd57-0x3dd80), before its mode test and before the event joins the queue. It returns before that in two
cases, which the demo doesn't model: in a **deathmatch** (the game type record's first word is 0x120785ef, tested at 0x3dcf9;
no multiplayer level has an event-trigger, so no script is missed) and for a brain whose **+0x794 object has its byte +0xd set**
(what sets it isn't read: FUN_00055480 at 0x3dd28-0x3dd43 lets only EVT 1, 8, 13-15, 22, 24, 30, 37-39, 52, 54, 79-81, 86 and 87
through, and 9 and 47-51 when their source is within 35 m, and FUN_00055390 then clears the byte). The demo's brains don't send
themselves messages, so each place that hands one an event also relays it (`alarm::relay`, taken once a frame by
`ai_events`, play_hints.rs, before the triggers' frame; so an event reaches the triggers a frame after the brain got it):

| Event | Where the demo hands it to a brain |
|---|---|
| EVT_SOUND_WEAPON_FIRE 48, EVT_SOUND_QUIET_UNIDENTIFIED 52, the other noises | a noise a brain hears (`alarm::hear`, [hearing.md](hearing.md)) |
| EVT_ALARM_CLOSE_RANGE 37, EVT_ALARM_LONG_RANGE 38, EVT_FRIEND_DEATH_NOISE 86 | a call for help delivered (`alarm::deliver`, [calling-for-help.md](calling-for-help.md)) |
| EVT_USER1 69, EVT_USER9 77, EVT_RETURN_HOME 31, event 93 and the like | an entry's spawn-events (`alarm::spawn`), the hide's post ([hide.md](hide.md)) |
| EVT_DAMAGED 13, then EVT_DAMAGE_LIGHT 14 / HEAVY 15 or EVT_DAMAGED_NO_ENEMIES 30, EVT_USER2 70 | a hit that didn't kill (`enemies::damaged`); a lethal hit, a frozen brain and a controlled character post none |
| EVT_SHOT_AT 24 | a near miss (`brain::attacked`) |
| EVT_TURRET 95 | a hostile turret within 50 m with its ray clear, posted at the first step with none queued (`turret_contacts::sense`; the game posts it again at every step the record isn't the heap's front, see "Not done"; FUN_000435f0 -> FUN_0004dff0, #568; [play/turrets.md](../play/turrets.md) Turrets 8) |
| EVT_FIRST_ENEMY_KNOWN 88 | the contact identified (`brain::first_known`, [alert.md](alert.md)) |
| EVT_ENEMY_SEEN 4 | a brain's target pick posting it (`brain::pick`, FUN_0004a860 at 0x4aadd: a target with no EVT_ENEMY_SEEN about it queued, at its first pick and at each one after a give-up or a switch; #547); for a character without a brain of the demo's (the squad's AI), the frame it gets a target (`ai_events`, the stand-in) |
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
  their reaction (`enemies::held`), EVT_TURRET 95 at its entry's priority (18.5) while it is queued or its ATTACK_GUARD runs
  (`turret_contacts::held`, #568) and the summary of the rest (`alarm::rest`, kept by `think`: the base goal's EVT_BASE 3 at
  1, the fight's EVT_ENEMY_SEEN 4 at 18, a walk home's EVT_RETURN_HOME 31 at 1.5, PATH_TOWARD_HOME's EVT_PAST_HOME_AREA 84 at
  20.19, GOAL_ALERT's EVT_FIRST_ENEMY_KNOWN 88). Its front is the highest priority among them. The snapshot is taken with the
  event itself in it (the game relays before it queues: the event's priority is P2, so M is the same either way).
* **The personality** is the brain's own (`Brain::personality`), read in its first mode's table, which is the only one the
  demo's characters use.

### In the game's data and in the demo

* The campaign has **69 event-triggers** (counted from the decoded levels): EVT_ENEMY_SEEN 4 on 44 (**28 with no filter**: e05 5,
  e10 3, e13 7, e34 1, m03_a 3, m03_b 2, m03_c 6, m05_d 1; **16 with h_08267484**: e05 4, e34 1, m03_a 1, m03_c 7, m04_c 1, m07_a 1,
  m08_a 1), EVT_SOUND_ENEMY_NOISE 49 on 7 with h_08267484 (e05 x3, m02_a, m04_a, m07_b and the tutorial's event156), EVT 36 on 5,
  23 on 4, EVT_DEAD_BODY 20 on 3, EVT 51 on 2, and one each of 48 (e23's h_ea6c8209), 13 (m03_c's h_f797a1b5), 24 (m05_b's
  h_f75180ba, no filter) and 55 (the tutorial's event486).
* **What was live before #450 and what is new.** Main's demo posted the health marks and a stub 49 (the frame a character first saw
  a hostile). So the **7 triggers on 49 and the tutorial's event486 (health 25%) fired in main too**, at the same times when what
  fires them is a first sight (the tutorial's event156: 1.13 s in both); what changed for the 49 ones is the event: any event at
  least as important as the noise (10) about the first object's brain fires them now (a sight, 18, a heard shot, 13, an alarm,
  14.3), where main's fired on the stub alone. The **44 triggers on EVT_ENEMY_SEEN never fired in main** (the stub posted no 4),
  and fire now, whenever a character they list gets a target. Their targets are sounds, dialogs and routers: e34's two switch
  the music: event272, which lists the guards, starts caspian_action20 and stops caspian_mellow8 for the first event about one of
  them with a priority of 18 or more in their personality (a sight, 18; a heard shot, 13, doesn't; a shot that misses one,
  EVT_SHOT_AT 24 at 20.15, does). That is the first shot at a guard in `BF_AUTOPILOT=1`, 13.07 s in, where main's exe has no cue
  at all.
* **m03_c's EVT_DAMAGED trigger h_f797a1b5 is inert.** It lists the spawn-trigger h_1fa5db0d, whose copies run personality
  h_e176c6ce (its chain: h_f0330ad7, `default`), which has **no entry for 13** (`default` has none: of personality.xml's 65, nine
  have one, h_f671c2ea, h_ea000816, h_f5dd2fae, h_0f69b8b2, h_155e52d6, h_169b2725, h_e8f00043, h_ea20a17d and h_f1f9fd24, and four
  children of theirs inherit it), so P1 is -1 and the filter refuses every event. (m05_b's EVT_SHOT_AT trigger has no filter: it fires on the id alone, the
  near miss `brain::attacked` relays.)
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

**The heap the exit reads** is the brain's whole queue, which the game's handler fills whatever goal runs: a goal an ai-trigger
locked only keeps the goal machine from taking the events (0x3b3bc-0x3b3e1), so a contact that comes after the push (EVT_ENEMY_SEEN 4
at 18, the data's commonest exit: 21 of the 83) or GOAL_ALERT's 88 is in it. The demo keeps a summary of the rest of that heap
(`alarm::rest`) and refreshes it in `note_heap`, which `script_step` runs at the head of every step of a brain, ahead of the early
returns of the scripted goals, the follower's wingman goal and the grenade throw. (Noted after them, as it first was, the summary
stayed as it was at the push while a scripted goal ran, and an exit on EVT_ENEMY_SEEN never saw the contact that came later: #450's
review: "Verified (#450)" has the staging, a Supermutant that sees Tex step into view mid-goal.)

**FUN_00039980** (an ai-trigger's h_ed64ffe3, called at 0x203b28: 73 of the campaign's 591 have it, 15 of them with h_e4d873b1 too)
pops the goal stack from the top while it holds two records or more and tests the top record's +0x88 bit 8 **before** each pop: a
record its exit event unlocked stays, **locked again** (bit 8 cleared), with nothing under it touched, even when it is the top one
at the start; with none unlocked it goes down to the bottom as FUN_00039f00 does (h_e4d873b1's, 0x203b34: it doesn't test the bit
and pops an unlocked record too, and runs after it). The pops that end a goal (FUN_00055da0's) mark the record under to be started
again; this one marks none. `pop_unlocked` in play_ai_triggers.rs; BF_BRAIN_LOG says whether it stopped at a record.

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
# the same goal on a Supermutant that can see (#450's review): put at its home facing east (BF_TEST_PUT's heading 270), Tex out of its
# view until 56.3 s, when he steps in at 5.2 m, 0.3 s into the goal's 1.07 s; the exit on EVT_ENEMY_SEEN (`@4`) or on 49 (`@49`) ends it
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TRIGGER_FIRE=h_f8b26376,ENTER_DETECTOR,3 BF_TEST_HEALTH=5000 \
  BF_TEST_PUT="55,h_e4a66d22,35.8,-19.8,270" BF_TEST_WARP="55,me,41.0,-35.0,0;56.3,me,41.0,-19.9,0" BF_TEST_AI_GOALS="56,h_e4a66d22,115:30@4" \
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
  and the log lines that differ are the new AI-event ones, the triggers' verdicts, what the music cue starts and, in the e13
  repro, the five lines of an ai-trigger whose h_ed64ffe3 pops with no scripted goal unlocked (main's "FUN_00039980: no scripted
  goal unlocked" now reads "none of its scripted goals is unlocked"). The review's round re-ran every pair on its final build
  (the new side only, main's side kept: the exe fde22bc is unchanged) with the same numbers.
* **e23's take06 staging** (the Ugly at its cover point, 750 frames) is main's up to 33.9 s and then **differs by design**: the
  plate at 28.67 s spawns the Molotov Mutant h_14b9e823, the first shot it hears (29.27 s, an Ugly's round at Tex) fires the
  trigger at 29.33 s, and at 34.33 s the ai-trigger pushes GOAL_ATTACK_COVER on h_e187e355 and h_e880d3c3 (the third copy,
  h_14b9e823, was destroyed at 32.60 s: "has no brain or is dead: no goals"); the demo refuses the goal and their own goals start
  again, a cover pick for one, the walk home for the other. The first picture that differs at all is 515 (34.33 s, the frame of
  the push: 80 pixels, mean 0.0001 of 255), a one-frame flash follows at 528-530 (mean 0.04, 0.18, 0.35) and the pictures differ
  continuously from 531 (mean 0.013 and growing: 0.019 at 532, 5.5 at 545); the states differ from 34.40 s.
* **The scripted goal's exit** (the third command, 1000 frames, six runs; e23's Supermutant h_e4a66d22 made blind so that no
  fight fills its queue, GUTTERBALL pushed at 56 s with `115:30@49`, which on its own runs 1.07 s and ends at 57.07 s):
  no sound: "the queue's front is 1, the exit event's 10: not reached", ends at 57.07 s; **Tex's shot at 56.53 s**, heard 5.3 m off
  (48 at 13): "the queue's front is 13, the exit event's 10: **reached**", "reached its exit event ...: GOAL_FINISHED 1 from it (no
  trigger listens), popped" at 56.53 s, and the Supermutant's own goals start again and draw GOAL_INVESTIGATE for the shot;
  **Tex's dash** instead (footsteps 52 at 9, heard 11.2 and 7.7 m off): "the queue's front is 9, the exit event's 10: not reached",
  the goal runs to 57.07 s; the shot with **`/unlock`**: reached at 56.53 s, "it unlocks the goal (+0x88 bit 8)", runs on to
  57.07 s (the heard shot, waiting, is "0.5 s late: dropped"); the id test (`@48/none`): reached at 56.53 s when the queue holds
  the shot's id, not at 56.00 s; `@52/none` with the dash: reached at 56.07 s, the first footstep.
* **The same goal on a Supermutant that can see** (the fourth command, 900 frames; #450's review, which found the exit blind to a
  contact that came after the push): put at its home facing east, Tex out of its view and then stepping in at 56.3 s, mid-goal. The
  push at 56.00 s reads "the queue's front is 1, the exit event's 18: not reached"; at **56.27 s** the Supermutant sees Tex at 5.2 m,
  and in the same step "the queue's front is 18, the exit event's 18: **reached**", GOAL_FINISHED, popped, and its own goals start
  again (GOAL_DEBUG1 runs ATTACK_VARY at 56.27 s). `@49` (exit 10): the same, "18 ... 10: reached". Facing away (heading 90): no
  sight in the goal's 1.07 s, "not reached", it ends at 57.07 s (it sees Tex only at 60.67 s, after a hit at 60.33 s). Main's
  exe has no exit test, and the goal runs to 57.07 s. With `note_heap` taken out of `script_step` (a scratch build) the same
  staging reads "the queue's front is 1" all along and the goal runs to 57.07 s, which is what the review found; the unit test
  `a_scripted_goal_on_enemy_seen_ends_when_a_contact_comes` fails the same way.
* The unit tests (data-free: a priority table of their own stands for the personality): `play_event_filter.rs` (the five filters
  and the default, the refusals, the exit test's two readings, the heap gathered through the priorities), `play_hints.rs` (a
  spawn-trigger's first object resolves to its copy, the verdict-driven `event_update`: a refusing verdict sends no EVENT_MATCH and
  a passing one sends it once, the log's reading of a refusal), `play_ai_triggers.rs` (the hook's exit spec, an unlocked record,
  FUN_00039980's pop stopping at an unlocked record, a heard shot reaching an exit on 49 and a footstep not), `play_brain.rs` (a
  scripted goal on EVT_ENEMY_SEEN ends when a contact comes after the push, through `script_step`; the heap noted at the head of
  every step, a follower's too), `play_alarm.rs` (the rest of the brain listed with its priorities, a heard noise relayed once).
  `cargo test`: the bf_play tests 854 (eight of them the review's) and the library's 135 (one more ignored) all pass;
  `a_scripted_goal_on_enemy_seen_ends_when_a_contact_comes` fails when `script_step` doesn't note the heap (checked), and
  `the_heap_is_noted_at_the_head_of_every_step` covers `note_heap` itself, a follower's contacts.

### Verified (#568): EVT_TURRET reaches the scripts

(`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, 15 fps captures and the logs, against main's exe b6784f7 (the one before #566's
fire sound, which the muted runs don't show) with the same hooks; no footage: the rule is the code's, 0x3dce0's head relays every message and the queue holds the 18.5.)

* **What changed**: `turret_contacts::sense` relays the post (`alarm::relay`) and `event_filter::heap` holds EVT_TURRET
  (`turret_contacts::held`) while it is queued or ATTACK_GUARD on the turret runs. The unit test
  `play_turret_contacts.rs` `the_post_is_relayed_and_held_in_the_heap` (a priority table of its own: 95 at 18.5, 4 at 18, 3 at 1):
  one relay at the post and none while the event is queued, the heap's front 18.5 while it is queued and while the goal runs, no
  entry for 95 in the table: none held, back to EVT_BASE's 1 when the turret is gone.
* **The campaign's levels barely meet it**: an enemy gets EVT_TURRET only from a turret hostile to it, and e05's and e16's are
  on its side until the player reprograms or takes them (Turrets 4, 8). e05's characters with a filtered trigger are the
  spawn-triggers' copies the triggers list, so the staging fires the spawn-triggers by hand.
* **The recipe** (e05, the turret put on the squad's side at 1.5 s, the copies of the ten spawn-triggers h_eca0e5d7, h_f7a9b46d,
  h_1cb0fb4a, h_07b9aaf0, h_1c9db7ab, h_159a873d, h_0b193cfd, h_17f1879f, h_e43cd58b and h_f632b4a7 made at 1 s, 240 frames; the
  log names h_1cb0fb4a, h_07b9aaf0 and h_0b193cfd trigger_spawn147, 161 and 162, so the hand-fired run that produced the
  numbers below named those three twice, which changes nothing):

```sh
BF_MAP=e05 BF_CHARACTER=tex BF_NO_SQUAD=1 BF_TEST_HEALTH=99999 BF_TEST_GOTO=42.21,-66.90,42.21,-66.90,47.78   BF_TEST_TURRET_SIDE=1.5,h_e6c32f56,0 BF_TRIGGER_FIRE="h_eca0e5d7,0,1;h_f7a9b46d,0,1;h_1cb0fb4a,0,1;h_07b9aaf0,0,1;h_1c9db7ab,0,1;h_159a873d,0,1;h_0b193cfd,0,1;h_17f1879f,0,1;h_e43cd58b,0,1;h_f632b4a7,0,1"   BF_BRAIN_LOG=1 BF_TRIGGER_LOG=1 BF_HINT_LOG=1 BF_TURRET_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none cargo run --bin bf_play
```

  The copies h_1a3ca3dd (trigger_spawn147's, 43.0 m from the turret) and h_1259998a (h_f632b4a7's, 40.5 m) take the turret and
  post EVT_TURRET at 4.07 and 4.53 s; the logs say "AI event EVT_TURRET (95) about h_1a3ca3dd" at 4.13 s and about h_1259998a at
  4.60 s (the frame after the post, as the other relays). **trigger_event398** (event 4, h_08267484, first object the copy of
  trigger_spawn147) hears the first at 4.20 s: "P1 18 of EVT_ENEMY_SEEN (4), P2 18.5 of EVT_TURRET (95), F 18.5, M 18.5": it
  passes, its EVENT_MATCH starts the music ferix_action2 and its router's USER_SIGNAL3 disables six more triggers. Main's exe hears
  nothing (no relay, no 95 in the heap). The two runs' logs differ in nothing else, and against main at c8f994c 0 of 240 pictures
  differ, the state by entity ids only. (Against b6784f7, before #566, 30 pictures differ from picture 142 and the turret dies at
  9.53 s against 9.93 s: that is #566's fire sounds drawing on the shared random stream, as b6784f7 against c8f994c alone shows the
  same, not this change.) The first staging of Turrets 8
  (the two Red Hand brains h_0319f0f0 and h_f314cb63 taking the turret at 13.53 and 13.60 s, `BF_TEST_TURRET_SIDE=1,h_e6c32f56,0`,
  450 frames) differs by two log lines, their relays, and in no picture or state: the trigger listening to them (event449,
  event-id 4, no filter) matches on the id alone, so 95 doesn't reach it.
* **Unchanged against main's exe** (`tools/capture_diff.py frames` and `state`, `BF_STATE_LOG=1`): Turrets 8's enemies staging above
  (450 frames: 0 differ, the state by entity ids only), e05 at its start (`BF_TEST_FIRE=1`, 150), the tutorial
  (`BF_TEST_GOTO=-15.6,-87.4,-60,-75`, 300), e34 (`BF_TEST_GOTO=-53.56,30.81,-50.69,36.29 BF_TEST_FIRE=1`, 200) and sdm_e34
  (`BF_AUTOPILOT=1`, 300): 0 pictures differ in each, the state lines by entity ids only.
* **Not found**: a filtered e05 trigger that hears 95 *and* is refused by the heap's 18.5 (a P1 over 18.5 on e05's characters), so the
  heap's part beside the relay is covered by the test. On e16 P1 is 9.5, so a 95 relay (P2 18.5) from any of its four listened
  enemies passes it.
* **e16, staged by the tester** (a guard, a copy of h_190c01e3, beside the reprogrammed turret with the player far away, so the
  turret is its first event):

```sh
BF_MAP=e16 BF_CHARACTER=hawk BF_NO_SQUAD=1 BF_TEST_HEALTH=99999 BF_TEST_GOTO=-110,-200,-110,-200 BF_TEST_TURRET_SIDE=1.5,h_efc41fc0,0   BF_TRIGGER_FIRE="h_190c01e3,0,1;h_fe90f0e5,0,1;h_e599a15f,0,1;h_f1c49310,0,1" BF_TEST_PUT=9,h_073fb21a,112,-150,90   BF_BRAIN_LOG=1 BF_TRIGGER_LOG=1 BF_HINT_LOG=1 BF_TURRET_LOG=1 BF_CAPTURE_FRAMES=450
```

  The guard takes the turret at 20.67 s (18.75 m), the relay is at 20.73 s, and h_f6e33490 (event 20) hears 95 at 20.80 s ("P1
  9.5 of EVT 20, P2 18.5 of EVT_TURRET (95)") and passes. That starts the dialog dxen_bratton_e16005 and two 5 s timers, whose router
  h_19d548ab at 25.80 s plays dxen_bratton_e16003, scores trigger_score490 (+2400) and spawns Gunthar Ghent. On main the trigger
  refuses the guard's damage and health events and none of this happens. In ordinary play the same trigger already passes on a guard's
  first EVT_ENEMY_SEEN, so the turret only brings the alert forward when it is a guard's first event. This is the code's reading,
  with no take.

### Not done

* **EVT_TURRET is relayed once per queued record, where the game posts it again at some steps.** While the 95 record isn't the
  heap's front, FUN_000161b0 finds none queued at the next sense step and the game posts (and relays) it again every step: the
  decay's second pass (FUN_0001b4b0) sets FLT_MAX on every 86.86 one-shot record but the front one, so a record behind a higher
  one is removed at once. That is the case under GOAL_ALERT, PATH_TOWARD_HOME, HIDE, a throw, a dodge, a hit reaction, an
  ai-trigger's push or a second turret. The demo's `TurretSense::queued` keeps the record and relays once. A trigger that hears
  every relay (e05's trigger_event398 before trigger_spawn147 has spawned, say) would hear 95 at each of those steps in the game.
* **The queue's pieces.** The throw's posts, the fallback's EVT_TGT_TOO_CLOSE and the cover goal's events aren't in `Heap`
  (nor relayed); a record whose event has no entry (the game queues it at 1e-7, FUN_0003dbb0) isn't in it either. Only the
  mode-0 personality table is read (FUN_0003a990 reads the brain's current mode's).
* **EVT_ENEMY_SEEN** is relayed at each of a brain's posts since #547 (`brain::pick`: FUN_0004a860 posts it whenever its target
  has none queued about it, so after a give-up and at a switch of target too, not only at the first sighting; and a target is
  taken only with its ray and muzzle line clear, so the post can come later than the sighting). A trigger enabled while a
  character already has its target hears it only at the next post. For the squad's AI, which has no brain of the demo's, it
  is still the stand-in: the frame its target goes from none to one. The brain-less squad and the test map's NPCs aren't
  read by a filter (no brain).
* **EVT_FIRST_ENEMY_SEEN (23)** is never relayed. The brain sends it to itself once a life (brain+0x3c4 bit 4) at the first
  EVT_ENEMY_SEEN it takes (0x3e4a4-0x3e4d0, in the handler's case for event 4). Four event-triggers listen for it, with no filter:
  m03_c's h_070f273c, m05_b's h_e55fe196, and m09_a's h_f4a2ddb4 and h_14d60753. They never fire in the demo.
* **EVT_KILLED_BY_PC (36)** is never relayed. A dying brain sends it to itself for a lethal hit by a squad-type attacker (0x3e6c1;
  `enemies::damaged` returns before its relays for a lethal hit). Five event-triggers listen for it, with no filter: m02_a's
  h_1104852a and m04_c's h_e57f92a1, h_011b0702, h_f4a9d631 and h_fdaee6a7. They never fire in the demo.
* **The relays are gated by the demo's delivery conditions**, where the game relays at the handler's head (0x3dd57-0x3dd80), before
  the brain does anything with the message: a heard noise is relayed only to a brain the hearing rule hands it to (not a
  follower's, not held by a script, not walking a script's route: play_hearing.rs), a call only to one that has a brain that isn't a
  follower's (play_alarm.rs `deliver`), so a follower or a brain held by a script would relay it in the game. The handler's two
  early exits (above) aren't modelled either.
* **The relays come a frame late** and in the order the demo's modules ran, not the game's message order.
* **An unlocked scripted goal** isn't replaced by the events the goal machine takes over it (see above); no level's script
  reaches it: of its 12 records the only one the demo runs since #655, e16's h_f87e6064 (GOAL_IDLE at a cover point, no
  timeout, exit event 4), is on a trigger nothing fires (no signal of its own, named by no other trigger).
* **Footage.** e23's trigger and the exits have none: the code settles the rule. A take with Tex firing near the three copies,
  logging brain+0x44 and the timer, would confirm the five seconds.
