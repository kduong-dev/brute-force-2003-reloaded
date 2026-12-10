*Part of [triggers/](README.md).*

## AI triggers: a level's goal lists for its characters (#428)

The ai-trigger (h_e035e1e6: `src/bf/triggers.rs` `AiTrigger`, `src/bin/play_triggers.rs` `ai`,
`src/bin/play_ai_triggers.rs`) is how a level's designer tells its characters what to do: on its OPERATE
it hands a list of goals to the brains of the characters it names, over whatever they were doing. 591 in
the campaign (none in the tutorial or the multiplayer maps). What the brain does with the list (the goal
stack, GOAL_ATTACK_SM_GUTTERBALL, the pound started again from under it) is
[brain/scripted-goals.md](../brain/scripted-goals.md)'s; the goals that walk to a world point or move the home (#655,
m01_a's escort) are [brain/scripted-points.md](../brain/scripted-points.md)'s. Read from default.xbe (the rows are in
[code-map/levels-and-triggers.md](../code-map/levels-and-triggers.md) and [code-map/ai.md](../code-map/ai.md))
and todo/132-mutants/answers-374.md §1.3.

### What the game does

* **The class** (vtable 0x395980; constructor 0x1fc9d0, parser FUN_00203550, handler 0x204a30, update
  0x204ae0): the base's attributes, then `personality` (+0x44), `player-command` (+0x40, -1),
  `alignment` (+0x74, -1), `event` (+0x5c), `world-point` (+0x60), h_f27d26c9 (+0x70: the spawn-triggers'
  `locomotion`), seven flags (+0x48 bits 0-3: h_ed64ffe3, h_e4d873b1, h_0886701d (on by default),
  h_0366699f; +0x78 bit 0 h_074c8d0d; +0x80 bits 0-1 h_ee4ba31f, h_f6b6639a), its objects (h_0b6b92ba) and
  its **goal list** `<h_066f7e0f>` ("goals"), loaded by FUN_00203350: each record `Type` (the goal's id),
  `timeout`, `world-point`, `exit-event`, h_e6e48951 (the exit event's filter), h_0b6b92ba (an object: the
  goal's target) and three flags (h_ebbd515f, h_f1ab4905, h_142eee21).
* **OPERATE** (0x204a30 -> FUN_00203830): for each object (a spawn-trigger stands for its copy) that has
  a brain: the settings (the move mode brain+0x460 from h_f27d26c9, the steering's character stage from
  h_0886701d, the team from `alignment`, a squad type's command mode from `player-command`; with a
  `personality` the brain's goal stack popped to its bottom and its event queues emptied; h_ed64ffe3 pops it too,
  but stops at a scripted goal its exit event unlocked, which stays, locked again (FUN_00039980, #450), and
  h_e4d873b1 pops it to the bottom whatever is unlocked (FUN_00039f00)), then the list pushed onto the brain's goal stack, **the first record on
  top**, and started at once (the running goal's end first; a start that refuses pops it and starts the
  next). A record of Type 0 is skipped: most lists are six records with the unused ones 0. Other actions
  are the base's. The fire doesn't hand the `personality` name to the brain anywhere (only the pop).
* **The update** (0x204ae0): until its FIRST_UPDATE has gone, one with h_074c8d0d empties its objects list
  (58 of the 591: m02, m04, m07_a), so it acts on what a subject relay binds to it.
* **What the lists hold** (803 records over the 591): PURSUE (216), SURPRISE (146), IDLE at a point (139),
  ATTACK (70), HOME_POINT_SET (54), DORMANT_CHECK_DISABLE (38), THROW_GRENADE at a point (31), ATTACK_COVER
  (29), SEER_PRAY (13), WORK_MOTION (9), TURN (7), INVESTIGATE (7), TELEPORT (7), ALERT (6), **GUTTERBALL
  (5: e23's four and m03_b's one)**, HOME_POINT_CLEAR (4), ATTACK_GUARD, PATROL, FLEE, ATTACK_VARY, COWER
  (3 each), ATTACK_GUARD_CROUCH (2), ABORT_SPECIAL_USE, INVESTIGATE_GUARD, ATTACK_FALLBACK, **GROUNDSHAKE**,
  HOUND_ATTACK (1 each). 576 records have no timeout (-1), 313 a world point, 222 an object, 12 an exit
  event; `event` is 0 on all 591.

### e23's (the Supermutant's level)

* **GUTTERBALL**: four ai-triggers (h_0fdbd8ac, h_00a36b1d, h_1db3254f, h_f2d87522), each answering
  ENTER_DETECTOR (any number of times) from one plate-detector (h_e21b5696, h_ecd5a90c, h_1d100e40,
  h_eaccb6e4: boxes of half-extents 6 x 2 x 6, the last 8 x 2 x 8, round (46.9, -34.7), (29.8, -50.7),
  (30.1, -17.7), (5.3, -36.4), each filtered on the Supermutant's type h_ece04235), push
  GOAL_ATTACK_SM_GUTTERBALL (115, no timeout) on the Supermutant (its spawn-trigger h_f8b26376's copy). Each
  plate also sends its ENTER_DETECTOR to a dialog-trigger (the Supermutant's line h_1cef8366) and to a router
  that feeds two timers, 0.1 s (its pulse disables the plate) and 10 s (its pulse, through a router's
  USER_SIGNAL1, enables it again).
* **The plates never switch off.** Each timer answers ENTER_DETECTOR with two entries, OPERATE then
  TIMER_FULL_RESET (h_1fcba809, h_e9a15c86 ...), and the timer's handler (0x200190) carries out every entry
  that answers, in the list's order (FUN_001feb60 walks it forward; the entry loader 0x15e06e appends each
  one, FUN_000cdae0): started, then stopped and reloaded at once. So no pulse ever comes, the 0.1 s DISABLE
  never happens, and **a plate fires its GUTTERBALL every time the Supermutant comes into it** (in again
  after 0.2 s out, the detector's rule). The designers' 10 s rest isn't there in the game. The demo runs the
  timers the same way and gets the same (read from the code; the order is the data's).
* **What fired take04's every ~2 s** (the analyst's open question, answers-374 §4): take04's Supermutant
  stood at (43.61, -26.44) for the whole interleave, which is 6.506 m along plate h_e21b5696's first axis and
  6.003 m along its third (the transform's columns, as `level::transform` reads them): **6 mm outside the
  corner of its box grown by the Supermutant's body radius** (its type's `cylinder-extents` 0.5 m). The game tests the character's body against the plate's phantom, so
  a body that close comes in and goes out of the box as its clips move it; with the plates never off, each
  pound's coming back in pushed a GUTTERBALL (1.0 to 1.2 s after each toggle: the pound's slam at 0.97 s).
  An inference from the numbers and the timer finding, not a live read: a breakpoint on FUN_00203830 with the
  plate's occupants would settle it. The demo's detector tests its upright cylinder (BODY_RADIUS 0.4) at the
  character's place, which doesn't move during a pound, so the demo can't come back in that way: a standing
  Supermutant fires a plate once (see "What the demo does").
* **The other scripted goals of e23** (the demo runs only the volleys' first record, since #655,
  [brain/scripted-goals.md](../brain/scripted-goals.md)): three ai-triggers (h_14b415d9, h_16bce081, h_fbdf45b4) on
  SPAWNED from three spawn-triggers' copies (two Ugly types), a grenade volley: GOAL_IDLE 0.1 s at a point (counted
  from its arrival, h_f1ab4905: [brain/scripted-points.md](../brain/scripted-points.md)), GOAL_TURN to a point, then
  GOAL_THROW_GRENADE at four world points, 4 s each; h_ffc20f92 (TIMER_PULSE, three spawn copies, both pops,
  locomotion 4): ATTACK_COVER; h_e9d12498 (ENTER_DETECTOR): SURPRISE at a point; h_eb529976 (DESTROYED):
  IDLE at a point with exit-event 4 then ATTACK, but it names no object, so it reaches nobody. **h_0e6d9487
  (`trigger_ai275`: GROUNDSHAKE 116 on USER_SIGNAL1, to the second Supermutant h_f33d1fdf) is the opening's**:
  e23's startup script (`e23_startup.gscr`) sends it USER_SIGNAL1 at 2.0 s ("103, 1, 11") during its
  `cam_supermutant` shot, so the intro's Supermutant pounds for the camera, and `trigger_destroyer276`
  (h_06588737) removes it at 9.457 s. h_f33d1fdf is a placed character no spawn-trigger names, which the
  demo doesn't make (the level's characters are its spawn copies and the squad), so the push reaches no one
  ("h_f33d1fdf isn't in the world: no goals") and the opening shows no pound.
* **m03_b**: h_13509634 gives GUTTERBALL (timeout 0.1) to the mutant h_11e151d4 (its five Rollers).

### m01_a's (the colonist escort, #655)

* **The colonists' orders**: each of the four Feral colonists (spawn-triggers h_0bef7cc6, h_10e62d7c, h_19e11dea,
  h_fd858849) has three ai-triggers of its own, locomotion 4 (brain+0x460: the dash for GOAL_IDLE's walk). The first
  (router h_0a26b17a, on the FINISHED of the line Tex's squad plate h_ff3ce667 starts, 5.6 s on) and the second (squad
  plate detector_plate269) push [GOAL_ATTACK (h_10e62d7c's: GOAL_ATTACK_VARY), timeout 1, h_f1ab4905, at a world point;
  HOME_POINT_SET, timeout 5, at the same point; DORMANT_CHECK_DISABLE]; the third (squad plate detector_plate270, and
  again at the escort's end, router h_eff468f2) GOAL_IDLE with no timeout at the Starport's point h_1c912179. Between
  them the colonist plates detector_plate261 and h_e930d5d6 (filtered on the colonist type h_1c993909) enable the next
  squad plate and spawn a feral pair.
* **The rest**: the ambush ferals' h_f511ba2e and h_e8124c51 (GOAL_IDLE 0.1 s at a point, on P_start); the militia's
  h_1fbbd017 and h_fbdf45b4 (DORMANT_CHECK_DISABLE as the level starts), h_f31b1deb (GOAL_ATTACK, HOME_POINT_SET and
  DORMANT_CHECK_DISABLE at the Starport) and h_fa1c2d7d (HOME_POINT_SET 5 there), each fired twice; h_e53a62bb and
  h_ec3d522d (plate h_16541ba0: the two militia, h_facf239c's and h_f3c8130a's copies, take GOAL_IDLE 0.1 s with
  h_f1ab4905 to a point, HOME_POINT_SET 5 there and DORMANT_CHECK_DISABLE); h_f2d87522 (plate h_120281a8: GOAL_ATTACK_VARY
  with no timeout to the Starport's point h_1c912179 for h_f3c8130a's copy); h_f293a50c (USER_SIGNAL1, a script's:
  DORMANT_CHECK_DISABLE, then GOAL_IDLE with no timeout at the Starport for h_0f1b6e60's copy, spawned at the first
  update); h_1fcef4f5 gives one character team 0. What the brains do with them, and the chain against the takes:
  [brain/scripted-points.md](../brain/scripted-points.md).

### What the demo does

* `bf/triggers.rs` reads the class (`Class::Ai`, `AiTrigger`, `ScriptedGoal`) with the constructor's values
  where the data gives none.
* `play_triggers.rs`: the handler (`ai`, 0x204a30): OPERATE asks the world (`Act::AiGoals`, carried out after
  the triggers' updates with the objects as they were at the OPERATE, as a warp's) and counts the use; the
  other actions are the base's. Each object resolves as a warp's does (a spawn-trigger to its copy); one in
  the world with a brain gets the list (`ai_goals` -> `ai_triggers::push`), one without a brain or not in the
  world is skipped (logged). The update (`ai_update`) empties the objects of an h_074c8d0d trigger until its
  FIRST_UPDATE, the objects it listed no longer heard.
* `play_ai_triggers.rs` `push`: the settings (the team, the pops, the queues emptied, a squad type's command
  mode, brain+0x460: GOAL_IDLE's walk's mode since #655) and the list on the brain's stack, the first record on top:
  the brain's next step starts it ([brain/scripted-goals.md](../brain/scripted-goals.md),
  [brain/scripted-points.md](../brain/scripted-points.md)).

### Test hooks

* `BF_TRIGGER_LOG=1`: the OPERATE and whom it reaches ("OPERATE on ENTER_DETECTOR: its goal list to
  h_e4a66d22"), the objects an h_074c8d0d trigger lets go. `BF_BRAIN_LOG=1`: the push on the brain (its
  settings and the list, "the first on top").
* `BF_TRIGGER_FIRE=h_0fdbd8ac,ENTER_DETECTOR,<s>` fires e23's first GUTTERBALL trigger at s seconds as its
  plate would; `BF_TEST_AI_GOALS` ([brain/scripted-goals.md](../brain/scripted-goals.md)) pushes a list of
  one's own on a named level character.

### Verified (#428)

(`bf_play --test`, `BF_MUTE=1 BF_BACKGROUND=1`, `BF_TRIGGER_LOG=1 BF_BRAIN_LOG=1`; the brain's side, the interleave
against take04 and the comparisons with main's exe are [brain/scripted-goals.md](../brain/scripted-goals.md)'s.)

* e23 (`BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TRIGGER_FIRE=h_f8b26376,ENTER_DETECTOR,3`): the
  Supermutant's walk home enters plate h_e21b5696 at 31.00 s and h_1d100e40 at 38.07 s; each sends ENTER_DETECTOR (and
  ENTER_DETECTOR_FIRST) to its GUTTERBALL ai-trigger, its router and its dialog-trigger (the Supermutant's lines
  dxud_supermut_us01010 and _us01016); the ai-trigger's OPERATE reaches h_f8b26376's copy and pushes the list; the
  router starts and stops its two timers in the same event, as the game's handler does, so no TIMER_PULSE ever disables
  the plate (the log has none). It leaves h_e21b5696 at 34.60 s (EXIT_DETECTOR, EMPTIED_DETECTOR).
* e23's opening (`BF_TEST_WARP` without `BF_TEST_GOTO`, the startup script playing): "a script sends USER_SIGNAL1 to
  trigger_ai275 (ai)" at 1.93 s, its list to h_f33d1fdf, "isn't in the world: no goals".
* Other levels (#428): e40 had none of its ai-triggers fire in its first 60 s; no other level was run then. Since #655
  the goals at a point (GOAL_ATTACK, ATTACK_VARY, IDLE and INVESTIGATE at a world point, ALERT, HOME_POINT_SET and
  CLEAR, the dormancy check's two) run wherever a list holds them: of the levels the demo loads, on e01, e05, e13, e16,
  e23, e34 and e40 as well as m01_a ([brain/scripted-points.md](../brain/scripted-points.md): "Verified" has the runs,
  among them e05's Red Hands and e16's ALERT; "Not done" e16's skipped holds and e05's walks off their ledge).
  The ai-triggers that change a team (`alignment`): e34's h_f2bee9ed (its two hounds' spawn copies, team 2 to 1, then
  GOAL_HOUND_ATTACK, on a timer's pulse) and m01_a's h_1fcef4f5 (one character to team 0); the others name characters
  of the team they give. Not run.
* m01_a's escort end to end (#655): the orders, the plates, the saves, three deaths and NPC Brutus's against takes
  01-05 of todo/234-npc-squads: [brain/scripted-points.md](../brain/scripted-points.md) "Verified".

### Not done

* The goals of the lists the demo doesn't run, and the fire's GOAL_FINISHED and hold mark:
  [brain/scripted-goals.md](../brain/scripted-goals.md), "Not done" (and #655's goals' own:
  [brain/scripted-points.md](../brain/scripted-points.md)). The exit events are tested since #450 (the filters of
  the level's event-triggers too: [brain/event-filters.md](../brain/event-filters.md)). Since #655 45 of the 83 records
  with one run: the 33 IDLEs at a point (e05, e16, e23, e40, m02_a, m03_c, m05_d, m08_a, m08_b), m05_b's ATTACK_VARY
  h_fc7cb6e1, e05's five INVESTIGATEs and e16's six ALERTs. e05's two IDLEs, with no timeout and an exit event their
  personality gives no priority, hold their Red Hands at their points for good, as the game's do
  ([brain/scripted-points.md](../brain/scripted-points.md)).
* A detector tests the demo's upright cylinder (BODY_RADIUS) at the character's place, not its type's capsule
  (`cylinder-extents`: the Supermutant's 0.5 m) moving with its clips, so take04's re-entries at the plate's edge
  aren't made (above).
* m08_b's four ai-triggers set the squad's command mode to GUARD (`player-command` 3): the squad's members have no
  brain in the demo, so they reach no one.
