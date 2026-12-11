*Part of [brain/](README.md).*

## Scripted goals: an ai-trigger's list on the brain (#428)

`src/bin/play_ai_triggers.rs`. A level's ai-trigger ([triggers/ai-triggers.md](../triggers/ai-triggers.md))
pushes its goal list onto the brains of the characters it names, over whatever they are doing; this is
what the brain does with it: the records on its goal stack, GOAL_ATTACK_SM_GUTTERBALL (115, the
Supermutant's Roller), and the brain's own goal started again from under them, which gives take04's
back-to-back pounds. Read from default.xbe (the rows are in [code-map/ai.md](../code-map/ai.md) and
[code-map/levels-and-triggers.md](../code-map/levels-and-triggers.md)), todo/132-mutants/answers-374.md §1-§2,
and take04 of todo/132-mutants.

### What the game does

* **The push** (FUN_00203830): the list's records whose Type isn't 0, from the last to the first, become
  goal records (FUN_00022dc0 / FUN_000556e0) pushed with FUN_00055d30 onto the brain's goal stack
  (brain+0x41c), so the first is on top: its id the Type (+0x5c), its target the record's object (+0x58),
  its point the world point (+0x14, +0x18 = 1), its timeout +0x8c, its exit event and filter +0x98 / +0x9c,
  +0x88 bit 13 set and bit 12 cleared, bit 1 unless h_f1ab4905, bit 2 h_ebbd515f, bit 9 h_142eee21, the
  record's place in the list + 1 in bits 3-7. The goal running is ended (the goal table's +0x10) and the top
  record started (+0); a start that refuses is popped and the next one down started, down to the goal that
  ran before.
* **The goal under them is started again**: FUN_00055d30 isn't FUN_00024540's push (which clears +0x88 bits
  17-19 on the goal under and refuses over an uninterruptible one): the goal under keeps its bits 17-19,
  so when the last scripted record pops, FUN_000377b0's pop calls its start again (0x37cf0-0x37df3).
* **While they run**: the goal machine takes no event (FUN_0003abe0's queue loop at 0x3b3bc-0x3b3e1: the
  running goal has bit 13 and not bit 8), so the brain's own event-drawn goals (the fight's, a hit's
  reaction, the pound's EVT_TGT_TOO_CLOSE) wait. A record's timeout is counted down while bit 1 is set and it
  isn't under 0, over a frame longer than FLT_EPSILON, and the goal ended once it is under 0
  (0x3ac9b-0x3ace8): the character then sends GOAL_FINISHED (23, its id the record's place + 1) to the
  triggers listening to it (0x3ad36-0x3ad77) and the record pops; an exit event ends it (or, with bit 9,
  unlocks it: bit 8) when FUN_0004c970's test of the brain's queue with the filter passes (0x3acea-0x3ad2e;
  since #450 modelled: [event-filters.md](event-filters.md)). The block is skipped for a goal whose class has bit 5
  (FUN_000560c0's table: GUTTERBALL and GROUNDSHAKE are class 2, so their exit is tested).
* **GOAL_ATTACK_SM_GUTTERBALL** (115; the goal holder's vtable 0x3a47b8 +0x5e8 start 0x372e0, +0x5ec end
  0x37310, +0x5f0 update 0x37330): **start**, FUN_000356b0(brain, index 4, group 3): an item in the inventory's
  group 3 at index 4 (the Roller h_fba7c475: group-type 3, h_e5f51266 4) with a count, else refused.
  **Update** (the move output zeroed: it stands, fires nothing): the timer holder+0x34 ticked; running, done
  (2) once it runs out, else 1; not running, the route reset, the Roller asked for (FUN_0014d680, the
  selection request inv+0x1c0 / +0x1c4 = (3, 4)), and once that is the current selection (inv+0x1b8 /
  +0x1bc: the character's tick, FUN_0014db60, makes the request current unless an item use holds the
  inventory, +0x1c8 bit 0) the use, FUN_00035770(3) -> FUN_00121170: IOU_PLACE_ON_GROUND plays the type's
  OMT_PLACE_ITEM_HIGH overlay (ms_mutant's `gutter_ball`, 1.47 s; the hand reaches the Roller at 0.07 s and
  lets it go at its 19f8311b, 0.73 s) and the timer is set to 1.0 s. **End**: the timer stopped. Its
  personality draws it nowhere in the campaign: only e23's and m03_b's ai-triggers push it.
* **The interleave of take04** (answers-374 §2.5): GUTTERBALL pushed over the running pound (116) about a
  second into it; the pound's end does nothing (0x2d5e40), so its clip plays on; GUTTERBALL's use comes at
  once (the Roller is the selection already) but its overlay can't play over the pound's `ground_pound`
  (block-overlay), so nothing is set down; its timer ends it 1 s on, just after the clip's end has switched
  the skill off, and the pound's goal is started again from under it: the toggle (idle_stop has a transition
  45) and a new pound, with no EVT_TGT_TOO_CLOSE post. Period: the push's second plus GUTTERBALL's second.

### What the demo does

* **The stack** (`Goals::script`, `ai_triggers::Stack`): `push` (from the trigger's OPERATE, play_triggers.rs
  `ai_goals`) lays the records on it, the first on top, each with its world point's place, its timeout and
  its place in the list. The brain's step (play_brain.rs `think`, before any goal of its own: `ai_triggers::run`)
  starts the top record if it isn't (the brain's own goals ended first, the first time a record covers them:
  the cover goal's end, a walk away's, the throw's, the approach and the walk home given up and their routes
  reset, as a throw ends them; the pound's goal left as it is, its end doing nothing), counts its timeout
  (FUN_0003abe0's rule), runs its update, and pops it when it is done, fails or times out, the record under
  it started again. A refused start pops it and the next is tried. With none left the brain's own goals go
  on, and **the pound's goal is started again** (`fallback::restart_pound`: `pound_start`, the toggle; refused,
  the goal is popped and its queued EVT_TGT_TOO_CLOSE drawn again on the next pass, `fallback::State::redraw`).
* **While a record runs** the brain's own goals and their posts don't run (the fallback's re-arm timer, the
  throw's clocks wait, as they do under PATH_TOWARD_HOME), and a hit's reaction waits in its queue
  (play_enemies.rs `step`: the event is taken once the records are gone). The character stands and fires
  nothing; under the scripted pound its gun as the brain's own pound has it.
* **GUTTERBALL** (`gutter_start`, `gutter_update`): the Roller among the placement's items (`throw::State::stock`:
  the Supermutant's ten), the selection asked for and switched by the next step unless a throw, a place or a
  use holds the inventory (one frame: the take's GUTTERBALLs over a pound last 0.98-1.18 s), then the use:
  **the place overlay of the character's type** (play.rs `place_names`: OMT_PLACE_ITEM_HIGH, the
  Supermutant's `Sc_w1_gutter_ball`, the squad's and most others' `place_hi` as before), the Roller let go
  from the hand at the clip's 19f8311b as an AI's (`Player::ai_throw`: its side the Supermutant's, its owner
  the Supermutant, its first point 50 m along its body's forward: play_grenade.rs `launch_grenades`), the
  count one less. **The Roller is the real rolling mine** of #79 ([grenades/roller.md](../grenades/roller.md)):
  it finds the nearest hostile in sight within 50 m at its first check, rolls to it and goes off within
  2.5 m. When the body refuses the overlay (a skill's whole-body motion: the pound; a hit reaction; a dodge,
  a jump, the stand-up; another use) nothing is set down, the count stays and the timer runs all the same.
* **GOAL_ATTACK_SM_GROUNDSHAKE** pushed by a script runs as the brain's own (`pound_start`, `pound_busy`).
* **GOAL_ATTACK and ATTACK_VARY at a world point with no record object, GOAL_IDLE at a point, HOME_POINT_SET and CLEAR
  and the dormancy check's two** run since #655 (m01_a's escort): [scripted-points.md](scripted-points.md).
* **Every other goal** is taken as refused (logged "isn't run by the demo"): see Not done.

### Test hooks

* `BF_TEST_AI_GOALS=<s>,<name>,<goal>[:<timeout>][@<exit>[/<filter>][/unlock]][,<goal>...][;...]`: at s seconds the
  level character whose brain is named `name` (contains, any case; BF_BRAIN_LOG's names, the spawn copies'
  `h_xxxxxxxx`) gets that goal list pushed as an ai-trigger with no settings would push it: `BF_TEST_AI_GOALS=56,h_e4a66d22,115`
  has e23's Supermutant bowl a Roller. `@<exit>` gives the goal the exit event `exit` (an EVT_ number) with the filter
  `ge` (h_08267484, the default: the front of the brain's queue at least as important as the exit event), `gt`, `le`, `lt`,
  `same` or `none`, and `/unlock` the unlock bit (#450, [event-filters.md](event-filters.md): `115:30@49` ends on a heard shot,
  not on a footstep).
* `BF_BRAIN_LOG=1`: the push and the trigger's settings, each start (and refusal), the use (or why nothing
  is set down), the timeout, each pop, the brain's own goals ended and started again ("GOAL_ATTACK_SM_GROUNDSHAKE
  starts again from under the scripted goal"). `BF_GOAL_WATCH` reads "ATTACK_SM_GUTTERBALL (scripted)" (and since #655
  "ATTACK (scripted)", "ATTACK_VARY (scripted)", "IDLE (scripted)").
  `BF_ROLLER_LOG=1`: the Roller's let-go, checks and blast.
* e23's Supermutant: `BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8
  BF_TRIGGER_FIRE=h_f8b26376,ENTER_DETECTOR,3` spawns it at 3 s; it walks home through two of its plates
  (31.0 s and 38.0 s), bowling a Roller at each. With `BF_TEST_WARP=55,me,38.0,-19.9,0 BF_TEST_TURN=56,25
  BF_TEST_HEALTH=5000` it pounds at Tex from 56.0 s (#374's recipe), and
  `BF_TRIGGER_FIRE=...;h_1db3254f,ENTER_DETECTOR,57.0;h_1db3254f,ENTER_DETECTOR,59.07;...` pushes GUTTERBALL a
  second into each pound, as take04's plate did.

### Verified (#428)

(`bf_play --test` on e23 with `BF_MUTE=1 BF_BACKGROUND=1`, 15 fps captures and `BF_BRAIN_LOG`, `BF_TRIGGER_LOG`,
`BF_SKILL_LOG`, `BF_ROLLER_LOG`; against todo/132-mutants take04 and its watch csv, and main's exe dfc969c.)

* **The plates fire it** (the recipe above, no other hook): the Supermutant, spawned at 3.07 s, walks home through
  plate h_e21b5696 at 31.00 s ("ENTER_DETECTOR [h_e4a66d22] to h_0fdbd8ac", "OPERATE on ENTER_DETECTOR: its goal list
  to h_f8b26376"): GUTTERBALL is pushed over RETURN_HOME, starts (a Roller in its inventory), uses its Roller at
  31.00 (the place overlay, 1.47 s; 9 left), lets it go at 31.80 and is done at 32.07 (1.07 s), RETURN_HOME planned
  again; plate h_1d100e40 does the same at 38.07 (8 left), and it is home at 39.53 (main's exe: 36.93). No hostile
  within 50 m, each Roller rolls to its point 50 m along the Supermutant's facing (the first goes off there 6.67 s
  after its let-go). take03's frozen Supermutant was in GUTTERBALL at its first row for this reason: it had walked
  through a plate on its way home (answers-374 §1.4).
* **The bowl** (`BF_TEST_WARP=55,me,41.0,-19.9,0 BF_TEST_AI_GOALS=56,h_e4a66d22,115`, a free camera 6 m south of the
  Supermutant at home): the frames show the left hand raised over the head, the bowler's crouch with the Roller at
  the ground, the let-go and the ball rolling off, and the Supermutant standing up again, take04's movements at 15.0-16.4
  video s (its first GUTTERBALL, over ATTACK_GUARD_CROUCH). The Roller finds Tex, 7.1 m off, at its first check
  (57.80 s, 1.0 s after its let-go), turns to him and goes off 3.40 s after its let-go; the Supermutant, 5 m from the
  blast, loses 7%. take04's first Roller went off about 0.7 s after its let-go, a metre from the Supermutant (Tex -122,
  the Supermutant -218), at the moment its pound's burst came (gt ~16.18): the burst set it off, which the demo's Roller
  doesn't take (its 1 hp to a blast: #79's Not done, [grenades/roller.md](../grenades/roller.md)).
* **The interleave** (#374's recipe with GUTTERBALL pushed by `h_1db3254f` at 57.00, 59.07, 61.07 and 63.20 s, a
  second into each pound as take04's plate pushed it 0.98-1.17 s in): the pound's toggles at **56.00, 58.07, 60.13,
  62.13 and 64.27 s, 2.07, 2.06, 2.00 and 2.14 s apart** (take04: 2.15, 2.09, 1.96, 2.16); each GUTTERBALL over a pound
  "uses its Roller but its skill's motion blocks overlays: nothing is set down" and is done 1.06-1.07 s after it
  started (take04: 0.98-1.18), just after the clip's end switched the skill off (58.00, 60.07, 62.13, 64.13), and
  "GOAL_ATTACK_SM_GROUNDSHAKE starts again from under the scripted goal": the toggle and a new pound with no
  EVT_TGT_TOO_CLOSE post (the 85 stays queued, "not posted ... one is queued while its GOAL_ATTACK_SM_GROUNDSHAKE runs").
  The last pound, with nothing pushed over it, ends the ordinary way at 66.27 s (the redraw, ATTACK_FALLBACK: the link
  walk from 2.4 m), as take04's 23.57 one ended with the crouch and its next pound 3.3 s on.
* **Unchanged against main** (dfc969c; the logs line for line but the load timings and the listener line's place,
  the frames compared with `tools/capture_diff.py frames`): the test map's pounding Supermutant (#374's
  `BF_TEST_NPC="0.5,supermutant@e23,enemy,fight,0,-3"` with the player walking in: 300 of 300 frames the same, the
  3.07 s cycle as it was), e23's F1 staging (`BF_TEST_WARP=25,me,-57.7,64.8,180`, the Molotov Mutants: 300 of 300; the
  log has one new pair, the opening's `trigger_ai275` reaching nobody at 1.93 s), the squad's own Roller on e34 (the
  #79 take09 staging: 240 of 240, the Roller's log the same) and the tutorial's base (120 of 120). #374's e23 recipe:
  the same pound and fallback (the walk's end one frame later, 61.93 against 61.87 s, from 0.1 m further along: the
  Supermutant reached home after its two GUTTERBALLs).
* Unit tests: the list on the stack the first record on top and Type 0 skipped, a pop starting the record under again
  with its own timeout, the selection held while an item use runs (play_ai_triggers.rs), the pound started again from
  under a scripted goal and its event drawn again when that is refused (play_fallback.rs), e23's GUTTERBALL trigger read
  (bf/triggers.rs).

### Not done

* **Every goal of the lists but GUTTERBALL, GROUNDSHAKE and #655's** ([scripted-points.md](scripted-points.md): ATTACK
  and ATTACK_VARY at a point with no record object, IDLE at a point, HOME_POINT_SET and CLEAR, the dormancy check's
  two): the demo takes their starts as refused, so a list of them is popped at once (the brain's own goals ended and
  started again, as the game's push does before a start). On e23 that is the rest of the three grenade volleys (their
  GOAL_IDLE 0.1 s at a point runs since #655; then GOAL_TURN and four GOAL_THROW_GRENADE at world points: the throw's
  start can throw at the record's point, 0x34d5c, with a 1 s cooldown after; TURN to a point isn't in the demo),
  ATTACK_COVER (h_ffc20f92) and SURPRISE (h_e9d12498); over the campaign PURSUE (216 records), SURPRISE (146),
  THROW_GRENADE (31), ATTACK_COVER (29), an IDLE with no point (20), an ATTACK with a record object (6, #235) and
  fifteen more ids. Each is its goal's own work.
* **take04's cadence by itself**: the demo's plate tests the character's upright cylinder at its place (0.4 m), so a
  standing Supermutant fires a plate once; take04's stood 6 mm outside h_e21b5696's corner (its 0.5 m capsule) and its
  pounds took it in and out ([triggers/ai-triggers.md](../triggers/ai-triggers.md)). The interleave above is staged
  with `BF_TRIGGER_FIRE` at take04's moment; what the game's body does at the plate's edge isn't read.
* **take04's first bowl was slower**: about 1.18 game s from the Roller appearing in the hand (the reach, 0.07 s into
  the clip) to its let-go, where the clip's 19f8311b is at 0.73 s and FUN_00150290 plays it at 1 (its type's and its
  skill's factors are 1.0); and its first GUTTERBALL lasted 1.96 s (the use came ~0.95 s after the start, over a
  DODGE_SHORT_LEFT): the selection's wait (+0x1c8 bit 0 held by something the demo doesn't have) isn't traced. The
  demo's first lasts 1.07 s like the rest.
* **The exit event** (#450, [event-filters.md](event-filters.md): FUN_0004c970 asks the brain's queue; 83 of the 803 records
  have one: since #655 45 of them run, the 33 IDLEs at a point, m05_b's ATTACK_VARY, e05's five INVESTIGATEs and e16's six
  ALERTs, [scripted-points.md](scripted-points.md);
  `BF_TEST_AI_GOALS` puts one on any goal), **GOAL_FINISHED**
  (sent from the character at a timeout or exit end: nothing in the data listens), the fire's **hold mark** (char+0x834
  bits 0 and 1 after a push: an AI character's brain stays on; a player's character would lose its controller, which
  the demo's controlled character, with no brain to push to, can't show), **brain+0x3c4 bit 1** (h_0886701d false on
  2 triggers: the steering's character stage off) aren't modelled. (**brain+0x460**, `Stack::locomotion`, is GOAL_IDLE's
  walk's mode since #655.)
* **A record's own goal state across a restart**: the game's start runs again over the record's fields as they were
  (its timeout counts on); the demo's GUTTERBALL restarted from under a newer push uses a Roller again, as the game's
  update would (its timer was stopped by its end).
* **take04's first pound came while its place overlay still played** (the toggle at gt 15.21, the Roller let go at
  ~15.47): the game's toggle refuses an overlay only with both overlay slots busy (0x13b871-0x13b8a5), where the demo's
  gate (play_molotov_mutant.rs `has_transition`, the pound's too) refuses while a throw or a place is under way: in
  the demo a pound drawn in the 0.47 s after a GUTTERBALL that set its Roller down is refused (the fallback, or the
  next post).
* **While a record runs** the brain's own posts wait in the demo (the fallback's 1.5 s re-arm and the throw's clocks
  stand still, as under PATH_TOWARD_HOME); the game's sense step goes on posting into the queue, whose events are taken
  once the records are gone. A hit's reaction waits in both.
* **The level's characters a script pushes to that the demo doesn't make**: e23's opening Supermutant h_f33d1fdf (its
  pound at 2.0 s of the startup script) and m08_b's squad (four ai-triggers set its command mode to GUARD: the squad has
  no brain in the demo).
