*Part of [brain/](README.md).*

## GOAL_ALERT, and the contact identified (#389, #434)

`src/bin/play_alert.rs` (the goal), `src/bin/play_brain.rs` (the identified bit, the alert state, the event's post),
`src/bin/play_routes.rs` (`fast_pace`), from `think`: part G of #26 and its pace ticket. Read from the scan and the
contact's perception (FUN_00044140, FUN_00043000, FUN_00054f90 with FUN_00054e00 and FUN_00054ec0, the clock
FUN_00054950), the alert state (FUN_00047730), the pace ramp (FUN_00058670), GOAL_ALERT's start 0x2bc90 and update
FUN_0002bf60, its motion (0x40770, 0x407e0, CT_ALERT 0x122216) and the goal machine round it (FUN_0003b580,
FUN_00055c00, FUN_000377b0): every one is in [code-map/ai.md](../code-map/ai.md) and
[code-map/characters-and-motion.md](../code-map/characters-and-motion.md). The reading is
`todo/389-alert/answers.md` (Q1-Q9 and §12, #434); the spec is `todo/389-alert/spec.md`, measured from take01 there
and take06 / take08 of `todo/132-mutants`.

### Identified: the contact's sight clock and its bit

A brain doesn't know an enemy at once: it has it **identified** (the contact entry's +0x80 bit 2) when it is near or
has been watched long enough, and only then does its alert state go up and GOAL_ALERT come.

* **The clock** (the entry's +0xc, FUN_00054950 in the map update after the scan): each step the contact is seen (the
  sensor's yes and the head-to-head ray clear: `Sensor::scan`) adds the step's time, one step without sight puts it
  back to 0. A goal's start doesn't touch it. `Contact::sight`.
* **The test** (FUN_00054f90, from FUN_00043000 at 0x4315e, each step for a contact not yet identified, on the clock as
  the last step left it; `identifies`): **under 15 m apart** (3D, hips to hips, strictly) at once; else when
  **stealth(contact) - 0.5 x the clock <= perception(watcher)**. Once set it stays (`Contact::identified`).
* **The scores**: the watcher's perception (FUN_00054e00) is its type's `<ai h_f1c85c44>` (0.5 on every enemy, 1 on the
  squad), **-0.25 / +0.25 / +0.5** by its alert state 0 / 1 / 2, and **+0.25 while its 4 s timer runs** (below). The
  seen character's stealth (FUN_00054ec0, `brain::stealth`, carried in the frame's sight list as `Seen::stealth`) is its
  type's `<ai h_09c1a3e9>` (Tex 2.5, Brutus 3, Flint 4, Hawk 8, the enemies 0.5), plus its motion's term in the code's
  order: crouched **+0.5**, crouch-walking **+0.25**, standing idle **+0.1**, walking 0, running **-0.1**, dashing **-0.5**,
  anything else (a jump, a dodge) 0; plus **0.5 when its own world point has `h_09aeb0fa`** (+0x24 bit 13: 14 of e23's
  points, none of the tutorial's or e34's; `Router::own_hides`). So beyond 15 m an enemy needs **2 x (stealth -
  perception)** seconds of unbroken sight: a standing Tex 4.7 s, crouched 5.5, running 4.3, dashing 3.5; Brutus 5.7,
  Flint 7.7, Hawk 15.7.
* **The 4 s timer** (the awareness record's, [brain+0x1b0]+0x10): QG_RESET_CAUTIOUS_IDLE_TIMER (h_17b8a295, the name
  recovered by hashing) starts it as an entry that carries it is taken: `default`'s EVT_ENEMY_SEEN (each draw of the
  attack goal), its EVT_SHOT_AT, EVT_DAMAGE_HEAVY and EVT_USER1, the calls' entries. `Sensor::cautious_start`. A first
  sighting draws the attack goal at once, so the timer runs out before a standing Tex's 4.2 s and it is 4.7 s after all.
* **The alert state** (brain+0x770, FUN_00047730 at the top of every AI update, before the goals; `Sensor::alert_step`):
  0 until some contact is identified, then **1**; **2** while the attack check has passed in the last 5 s
  (brain+0x784, the time since the last pass: the demo's pass is a round fired), back to 1 after 5 s without; back to
  **0 when the contact map empties**. It follows the bit one step later. Its readers: the perception above, the sight
  reach (FUN_000481c0: x1.15 for **every** candidate once it is set, not only a known contact: `Sensor::engaged`), the
  pace ramp's fast settings (#434, below), the chatter's alert condition (`play_chatter.rs` `alert_value`: 10 at 0, 0 at
  1 and 2) and, from 1 to 2, the line e8d6caf7 (Kingman's set alone has it). The demo keeps it for the level's brains
  and the test map's NPCs set to fight; the squad's AI and the controlled character stay at 0.
* **EVT_FIRST_ENEMY_KNOWN** (88; `first_known`): posted **once in a brain's life** (brain+0x3c4 bit 5, cleared only by
  the brain's init) by the scan for the first contact seen this step and identified (0x44346-0x443e5), or by the quick
  goal ADD OBJ TO CONTACTS as it adds a character (0x3a7e9), which runs when its EVT_USER1 entry is taken: a friend's
  death named the killer (`learned`). **A hit or a near miss posts none**: on a brain that knew no enemy their USER2
  (100: the stun or knock-down) or USER9 (99: INVESTIGATE_GUARD) is the front of the queue, so USER1 (15.1, a one-shot)
  goes at the step's end and its quick goal never runs (`Brain::attacked`); the demo's contact for the shooter is
  identified and posts the event by the scan's rule, once seen. The event goes to the goal queue at the personality
  entry's priority; only **h_e399930f** has one (26, decay 0, GOAL_ALERT). Without an entry nothing comes of it, and
  the bit is set all the same.

### Who alerts

h_e399930f's entry is the only one in `common/ai/personality.xml`: e23's Ugly Mutant h_f4d2c7bd (in the camp group)
and its three spawn copies h_eef1a370, h_f5f8f2ca and h_f02db275 (83302960 and 832fe760 of the takes), and e16's two
militia. Its other entries are its parent h_f0330ad7's (`default`'s line and one entry more).

### The take

The goal machine takes the event at once over anything under 26: the fight's EVT_ENEMY_SEEN (18), PATH_TOWARD_HOME
(20.19), the fallback (20.17), EVT_SHOT_AT (20.15), the damage events (21, -20.2), the throw's (21.5, 21.75), the calls
(14.x). **Not** over a dodge, a stun or a knock-down (class 0x30), a grenade throw (0x22) or a scripted goal, nor
**behind an event over 26 still due**, which is the front of the queue and taken first (a hit's USER2 waits 0.3 s before
its reaction plays: `enemies::pending_over`): the event waits them out (`alert::run`, and `think`'s order). A second hit
of the same id merges into the one due (FUN_000161b0, `enemies::State::queue`: two pellets of one shot draw one
reaction), and one over 26 that waited for a reaction is taken when the reaction ends, ALERT's event queued or not
(`enemies::step`), so the wait always ends. While it waits or runs the one-shot events under it go at the step's end
(FUN_0001b4b0): the calls (`alarm::outrank` takes 26), EVT_SHOT_AT (`restart::outranked`), the throw's (`throw::take`)
and a hit's, due or waiting for a reaction (`enemies::step`, `settle`; a hit's event under 26 still due is only queued,
so ALERT is taken over it). Above 26 the demo has USER9's INVESTIGATE_GUARD (99) and the
involuntary EVT_USER2 (100: a hit while it knew no enemy draws a stun or a knock-down): either erases a running ALERT,
and the event, not consumed, draws it again from its start once it is over (`alert::erase`: the route reset, the flood,
the LONG post and state 0 again). On e23 with the squad on, 832fe760 shot from behind identifies Tex (11.4 m) 0.2 s
after the hit and posts the event, which waits behind the hit's USER2 and its stun, and **alerts once**, as the stun
ends (Verified).

* **Within 15 m** the contact is identified in the frame of its first sight, so ALERT is the brain's first goal: no
  attack goal and no call for help before it (take06, take01's 832fe760, take08's fe760). The demo tests a new contact
  in the frame it is made, a step before the game, so the order holds.
* **Beyond 15 m** the attack goal comes first (DEBUG1: the cover pick, its call, the crouch) and ALERT takes over once
  the clock is up: the attack goal's end is called (DEBUG1's lets its cover point go), its record erased
  (FUN_00055c00), and **when ALERT is over the attack goal is drawn afresh** from the still-queued EVT_ENEMY_SEEN, in
  the same step: a new cover pick, whose first act is its call (`Out::Ended`, `Goals::redraw_attack`).

### The goal

* **The start** (0x2bc90): the timers A (1.0 s), B (3.0 s) and C (2.0 s); the alert point, the first `<alert-point>`
  (kind 9, `nav::kind::ALERT`) a flood from the own world point meets, valid and within 80 m of the hips (FUN_000594a0
  with the kind filter 0x3a400c over FUN_00020100(0, 80.0, FLT_MAX)); a route to it. **No point within 80 m, or no
  route, refuses**: nothing is posted, the event is dropped, the goal that ran goes on, and the brain never alerts
  again (bit 5 stays set). A scripted record's occupied point refuses too (+0x88 bit 2): an event-drawn record never has
  it. Then the route is started and **EVT_ALARM_LONG_RANGE is posted at 40 m with the enemy as its contact**.
* **The update** (FUN_0002bf60): no target or no contact entry for its enemy: done at once. **Timer B** (on the brain's
  timer list, ticked every AI update) run out: armed again, **EVT_ALARM_CLOSE_RANGE at 15 m** with the point the enemy
  was last seen at, in every state. Then:
  * **state 0**, until A runs out (1.0 s less a step): it stands, the pace record's mode asked untouched (no move is
    asked), its look on the target (turned at the type's turn-rate x 1.8: 162 degrees a second for the Ugly) and the
    attack check at **25 degrees**: the gun up, a round only when the target is seen within 25 degrees of the view. A
    crouch it had in cover stays;
  * **state 1**: the gun down (char+0x7dc = 0), the look let go, the route walked at **2.0 m** (a point's own radius over
    it) **at the run** (mode 3, held to the pace level, slowed near the end: it arrives at a walk). The view turns from
    the enemy to the way at the same rate, and the motion is picked against it, so it **backs and side-steps off** before
    it runs (take01's BACKSTEP then MOVE_RIGHT_BACK_SLOW; `goals::go_facing`). **Every 2.0 s of walking (C) the alert
    motion**: CT_ALERT puts the type's `alert` overlay (its motion set's overlay of motion-type 1: the Ugly's
    `Sc_w1_alert`, 3.50 s) in the pending slot, the line `sound_alarm` is asked, and each update asks a stand last, so
    the pace level steps down a notch at a time (0.17 s for an alerted brain) and **it stands while the overlay plays**,
    the walk itself going on; when the overlay is over C is armed again and it runs on. A type without the overlay never
    stands. The walk's end goes to state 2;
  * **state 2**: it stands (GOAL_IDLE) until its body is idle, then **EVT_ALARM_LONG_RANGE at 40 m with a bare position**
    (the enemy's last-seen place, FUN_00023a80), which GOAL_INVESTIGATE can't go to and refuses; state 3;
  * **state 3**: done once the alert motion's flag is clear.
* **The end**: the route reset; its own event popped; then PATH_TOWARD_HOME when the run took it out of its home area
  (take01's and take08's 832fe760), else the fresh attack goal. The attack goal erased under ALERT takes its own state
  with it (the approach, the pursuit, the stuck handling's ATTACK_GUARD, the goals pushed over it: `Goals::attack_erased`)
  and the fight is held (`fight_held`): if its contacts go while ALERT or the walk home after it runs, the fight's end
  runs all the same (`fight_ended`, `fight_over`), so nothing of it outlives into the next fight.
* **The scripted ALERT** (#655; e16's ai-triggers list goal 16 six times, none with an object, two with a `world-point`:
  [scripted-points.md](scripted-points.md)): the same start with the record's point (else the alert point search) and
  the post of 38 at 40 m about the record's object, none (0x2bea6); the update finds no contact entry for a null key
  (FUN_000388b0) and returns 2 before any state work (0x2bfdd-0x2bfed), so the record pops at its first update and its
  end resets the route. It never aims, runs or plays its motion (play_alert.rs `scripted_start`, `scripted_update`).

| post | event | radius | subject | when |
|---|---|---|---|---|
| the start | EVT_ALARM_LONG_RANGE (38) | 40 m | the enemy (contact) | the take's step |
| timer B | EVT_ALARM_CLOSE_RANGE (37) | 15 m | the enemy's world point when last seen | every 3.0 s from the start |
| state 2 | EVT_ALARM_LONG_RANGE (38) | 40 m | a bare position | the body idle at the point |

The posts go through play_alarm.rs's `post`/`deliver` ([calling-for-help.md](calling-for-help.md)): an idle or patrolling
`default` friend answers the first two with GOAL_INVESTIGATE (take01's Molotov Mutant at 27.2 m), a busy one drops them.

### The pace ramp's fast settings (#434)

FUN_00058670 (each AI update, before the goal) takes **0.17 s a notch and the end's walk and run distances 2.7 and 4.0 m**
for a squad brain in FOLLOW or WINGMAN **or any brain whose alert state isn't 0** (0x586aa-0x586bc), else 1.0 s and
3.2 / 6.0 m (`routes::fast_pace`). So an enemy runs up to its dash in tenths of a second once it has an enemy
identified: at once within 15 m, and after the clock beyond. A start beyond 15 m keeps the 1.0 s notches **for its
first seconds**, until the clock is up.

### Test hooks

* `BF_BRAIN_LOG=1` (or `BF_ALARM_LOG=1` for the goal's lines): each contact identified and how ("within 15 m", or the
  scores and the clock), each alert state change and why, EVT_FIRST_ENEMY_KNOWN's post and its priority, GOAL_ALERT's
  start (the point, how far, its route, the goal it ends) or its refusal and why, timer A, each alert motion, the
  overlay's start and end, the walk's end and how far from the point, state 3, the end; the posts and who they reached
  (play_alarm.rs's lines). `BF_GOAL_WATCH=<s>` names its state (`ALERT: aims`, `runs to its alert point`, `stands for
  its alert motion`, `arrives`, `ends its alert motion`) and now prints each row's drive motion and alert state.
  `BF_CHATTER_LOG=1` shows `sound_alarm` through the gate.
* `BF_TEST_PERSONALITY=<name>,<h_personality>[;...]`: the level character whose brain is named `name` (contains, any
  case) runs that personality from its spawn: the refusal's staging (below).

```sh
# take01's staging: Tex 19.1 m from the Ugly h_eef1a370 (83302960), 11.5 m from h_f5f8f2ca (832fe760), no squad
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="25,me,-57.7,64.8,0" BF_TEST_PUT="25,h_eef1a370,-64.12,46.83;25,h_f5f8f2ca,-51.12,55.33" BF_TEST_TURN=25.5,20 BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_ALARM_LOG=1 BF_GOAL_WATCH=0.1 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# take06's: Tex 4.2 m from the standing Ugly: ALERT at first sight, the short run
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="24,me,-63.59,51.01,26" BF_TEST_PUT="24.5,h_eef1a370,-64.12,46.83,0" BF_TEST_TURN=25.5,10 BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_GOAL_WATCH=0.05 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# the refusal: a tutorial Red Hand given the alert personality, put 12 m from Tex (the tutorial has no alert point)
BF_MAP=tutorial BF_TEST_GOTO=89,-55,89,-55 "BF_TRIGGER_FIRE=trigger_router_spawn_first_patrol,USER1,1" BF_TEST_PUT="5,TUTORIAL_terrorist_2,89,-67,180" BF_TEST_PERSONALITY="TUTORIAL_terrorist_2,h_e399930f" BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_ALARM_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# a shot from behind: the squad on, Tex warped at 25 s turned from the camp; a squad member's round hits 832fe760 (h_f5f8f2ca) from
# behind: it identifies Tex, is stunned and alerts once
BF_MAP=e23 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="25,me,-57.7,64.8,180" BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_ALARM_LOG=1 BF_ENEMY_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# Tex opening fire from 19 m: no squad, the Frag Ugly put facing away, the others put far off; its fight first, ALERT after the clock
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="25,me,-57.7,64.8,0" BF_TEST_PUT="24.5,h_eef1a370,-64.12,46.83,20,5000;24.5,h_f5f8f2ca,-26,94;24.5,h_e2d31cac,-28,92;24.5,h_e880d3c3,-34,94;24.5,h_e8008de4,-36,96;28.5,h_14b9e823,-30,90;28.5,h_e187e355,-32,92" BF_TEST_AIM_HOSTILE=26 BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_ALARM_LOG=1 BF_ENEMY_LOG=1 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# state 0's turn: take01's staging with 832fe760 put 55 degrees off Tex and no turn hook
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="25,me,-57.7,64.8,0" BF_TEST_PUT="25,h_eef1a370,-64.12,46.83,-160;25,h_f5f8f2ca,-51.12,55.33,90" BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_ALARM_LOG=1 BF_GOAL_WATCH=0.05 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# two pellets in one frame (the review's run3): Brutus with the Bower 20 at the Frag Ugly 5 m off, facing away; one knock-down,
# then ALERT. Add BF_TEST_RESERVE=0 BF_TEST_CLIP=2 and put the Ugly at 150 hp for the HEAVY queued during it, dropped under ALERT
BF_MAP=e23 BF_NO_SQUAD=1 BF_CHARACTER=brutus BF_TEST_WEAPON="Bower 20" BF_TEST_AIM=1 BF_CAMERA_PITCH=0 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="25,me,-64.12,51.83,0" BF_TEST_PUT="24.5,h_eef1a370,-64.12,46.83,20,5000;24.5,h_f5f8f2ca,-26,94;24.5,h_e2d31cac,-28,92;24.5,h_e880d3c3,-34,94;24.5,h_e8008de4,-36,96;28.5,h_14b9e823,-30,90;28.5,h_e187e355,-32,92" BF_TEST_AIM_HOSTILE=26 BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_ALARM_LOG=1 BF_ENEMY_LOG=1 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
```

To see the alert overlay, add `BF_VIEW_YAW=0.7 BF_CAMERA_DISTANCE=6 BF_NO_HUD=1` to take01's recipe (the drawn view turned off Tex's
back, with a capture): 832fe760's first stand is at the right of the picture, frames 426-486 at 15 fps (about 28.4-32.4 s).

### Verified

(`BF_MUTE=1 BF_BACKGROUND=1`, 15 fps captures, the logs above; the takes' times by their app clock, as spec.md §0 and
answers.md §13 correct them.)

* **take01's staging.** 832fe760 (Tex 11.5 m): identified at its first sight, **ALERT in the same frame**, no attack goal
  and no call before it; the LONG post reaches the Molotov Mutant 25.2 m off, which goes INVESTIGATE (take01's at 27.2 m),
  the ledge Ugly (its 7 m home area refuses it) and 83302960 (fighting: dropped). **State 0 1.00 s** of the goal's
  clock (0.93 s wall: 1.0 less a step; take01 0.97 / 0.945 s), **C at 3.00 s** (take01 2.97-3.0), the alert overlay 28.47-32.00
  (**3.53 s**; take01's first stand 3.35-3.55 s), **CLOSE at +3.0, +6.0, +9.0, +12.0 s** (take01 2.990, 5.968, 8.967,
  11.969), the arrival **1.97 m from h_19d1507d at (-63.84, 44.91)** (take08's fe760 1.97 m at (-64, 45)) as C runs out a
  second time, the state-2 post at +8.67 s and the end at **+12.2 s** with its second overlay (take08's fe760, the same
  start: 12.5 s by the clock; take01's walked away first and posted at 13.7), then PATH_TOWARD_HOME as both takes'.
  83302960 (Tex 19.1 m): DEBUG1 first (the cover pick, the crouch), identified **4.73 s** of unbroken sight later ("its
  stealth 2.60 - 0.5 x 4.73 s <= its perception 0.25"), **ALERT 4.80 s after its DEBUG1 start** (take01 5.18 s with a
  break of sight, take08 4.8-5.1 s by the clock), out of its cover; the point 4.0 m off, BACKSTEP, MOVE_LEFT_BACK_SLOW,
  RUN, WALK, the walk's end 1.92 m off (take01 1.81 m), the state-2 post at +2.13 s and **a fresh DEBUG1 (a new cover point,
  h_157fd721) a step after it** (take01: post 2.418 s, DEBUG1 2.518 s).
* **take06's staging** (Tex 3.9 m, the Ugly standing): ALERT at first sight; BACKSTEP +1.07 s, RUN +1.53 s, WALK +1.73 s,
  the walk's end 1.99 m off, **done +2.13 s** (take06: BACKSTEP +0.99, RUN +1.23, WALK +1.60, done +1.85 s, its start
  between two 8 Hz rows).
* **The overlay** (`BF_VIEW_YAW=0.7`): 832fe760 runs, slows to a stand and plays `Sc_w1_alert` with its gun down: the upper
  body turns, the left arm swings forward and the right goes out to its side, back to the stance, and it runs on.
* **The line**: `sound_alarm` through the gate at each alert motion, refused by the 25 % roll the first time and said the
  second (variant 084ce83d, priority 4 after the 15 m step, 21 m from Tex).
* **The refusal** (the tutorial recipe): "GOAL_ALERT refused (no alert point within 80 m ...): nothing posted", "the event
  is dropped (brain+0x3c4 bit 5 stays set)"; its walk home went on, its attack goal came later as usual.
* **#434, the fast ramp**: take09's staging (`BF_TEST_NPC` recipe of [skills/npc-skills.md](../skills/npc-skills.md),
  9.2 m): WALK at once, **RUN +0.27 s, DASH +0.47 s**, the toggle **+1.07 s** after the goal (main: WALK, RUN +1.13 s, no
  dash, the toggle +1.67 s). take09's DASH came about 1.0 s in and its toggle 1.52-1.71 s, after a 0.5 s back-step the
  recipe's mutant, facing the player, doesn't make: 0.47 + 0.5 and 1.07 + 0.5. take08's staging (the take01 recipe
  without h_f5f8f2ca's put): its Molotov Mutant hears 832fe760's LONG post, INVESTIGATEs, is identified at 12.7 m and goes
  **from RUN to DASH 0.07 s after its ATTACK_MOLOTOV starts** (take08: under 0.5 s); its second Molotov Mutant, 29 m off and
  not identified, **WALK 1.0 s, RUN 1.0 s, DASH** (take08: the 1.0 s exactly). #431's throw-then-run (22.5 m): unchanged to the
  identification at 14.6 m in its dash, then the fast end distances keep the dash to 4 m: the toggle 0.13 s sooner (3.27 s
  after the restart against 3.40).
* **Unchanged** against main's exe 498359d: the tutorial's first patrol (300 frames: **0 differ**; 50 s of its behaviour
  lines the same, the leader identified at 20.93 s by its scores); #388's take08 first pair (the same 60 lines but the
  Molotov's toggle, 0.14 s sooner, as above); #385's ledge Ugly ATTACK_VARY cycle (its lines and `vary` rows the same; the
  alerter walking back from far off now alerts). #386's throws by the Frag Ugly h_eef1a370 come after its ALERT now (the
  entrenched throw at 27.60 s on its clock, after ALERT's 7.8 s, where main's came at 25.87): the game's order, as take06
  shows; #386's recipes but take06's own give it the parent personality since the review round (above).
* **The review round** (the same recipes and these, against main's exe 498359d):
  * **A shot from behind** (the recipe above, the squad on): 832fe760 is hit at 29.13 s by
    a squad member 16.8 m off (DEBUG1, as main), identifies Tex 11.4 m off at 29.33 s and posts the event; the hit's USER2
    is due then and its stun plays 29.47-30.73 s; **ALERT starts once, at 30.73 s, with one LONG post** (main throws a
    grenade at 30.73 s instead). No ALERT before the stun, none erased.
  * **Tex opening fire from 19 m** (no squad, the Frag Ugly put facing away, `BF_TEST_AIM_HOSTILE=26`): the same lines as
    main to 30.53 s, the cover and fight first (DEBUG1, ATTACK_COVER done, ATTACK_VARY failing at its home area's edge,
    DEBUG1 again at 27.87 s); identified at 30.53 s after **4.27 s** of unbroken sight, its perception 0.50: the 4 s timer
    the second DEBUG1 draw started still runs (+0.25), so 2 x (2.6 - 0.5) = 4.2 s and a step, where take01's 83302960
    (the timer run out, 0.25) needs 4.7 s. ALERT then: the point 0.7 m off, done 1.27 s later, the attack goal drawn afresh.
  * **State 0's turn**: 832fe760 put 55 degrees off Tex (heading 90, no turn hook): its view turns at 162 degrees a second
    and it fires in its state 0: its alert state goes 1 -> 2 (a round the step before) **0.47 s into state 0**, at
    25.40 s; in the take01 recipe 0.33 s in. take01's 832fe760 fired none in its state 0 (its view about 115 degrees
    off, inferred from the take, with breaks of sight): see Not done.
  * take01's staging: both alerters' numbers as above (identified 4.73 s, the overlay 28.47-32.00, CLOSE every 3.00 s, the
    arrival 1.97 m); take06's: the same as round one; the tutorial's first patrol: 300 frames, **0 differ**.
  * #386's throws with the Frag Ugly given its parent personality (`BF_TEST_PERSONALITY="h_eef1a370,h_f0330ad7"`, the
    recipes of [test-hooks.md](test-hooks.md)): the ENTRENCHED throws at 25.87 and 37.87 s as main; MOVE_BACK taken over at
    22.33 s ("MOVE_BACK over: GOAL_THROW_GRENADE takes over"), the use at 22.53, done 23.60 s; the cover grenadier's push at
    16.93 s (14.5 m, power 0.36), done 18.27 s ("its cover goal goes on"): #386's numbers. The crouch recipe gives main's
    lines (the throw plays at 31.13 s: on main too the Ugly hasn't reached its crouch, see test-hooks.md).
* **The third round** (against main's exe 498359d; Brutus with the Bower 20 at the Frag Ugly 5 m off, facing away, no
  squad: the review's run3, `BF_CHARACTER=brutus BF_TEST_WEAPON="Bower 20" BF_TEST_AIM=1 BF_TEST_WARP="25,me,-64.12,51.83,0"`,
  the Ugly put as in the 19 m recipe, `BF_TEST_AIM_HOSTILE=26`):
  * **Two pellets in one frame** (two EVT_USER2 at 26.00 s): the second merges into the one due ("merged into the one queued
    (FUN_000161b0)"), **one knock-down** (26.33-31.80 s), EVT_FIRST_ENEMY_KNOWN queued meanwhile, and **ALERT at 31.80 s**,
    done 2.40 s later. b5febd6 queued the copy and its ALERT waited for good (the review); main stuns it again at 31.87 s.
  * **A one-shot queued during the reaction** (the same with `BF_TEST_RESERVE=0 BF_TEST_CLIP=2`, the Ugly at 150 hp so it
    lives): the second shell's EVT_DAMAGE_HEAVY waits for the knock-down; ALERT starts as it ends (31.80 s) and the HEAVY is
    dropped ("event 15 (21) dropped: GOAL_ALERT outranks it"), nothing drawn after ALERT. Main stuns it after the knock-down
    and draws the HEAVY at 33.47 s.
  * The shot from behind, take01's two alerters: the same lines as the review round; the tutorial's first patrol, 300 frames,
    **0 differ**.
* Unit tests: the identification's distances and times (4.7, 4.2, 5.5, 3.5 s), the alert state's steps, the stealth
  terms, the goal's timers at the 1/15 s step, `outrank` with 26, the bare position's refusal, the fast ramp for an alerted
  NPC.

### Not done, or a guess

* **The stand-up from a crouch** isn't timed as the game's: take01's 83302960 rose 0.47 s (mot 46) before its first step;
  the demo's ALERT from a crouch is 0.3 s quicker (2.20 s to its fresh DEBUG1 against 2.52).
* **The first steps** come one frame later than the game's at the demo's 15 fps (the stand's level climbs the frame after
  the run is asked), and the back-step phase lasts longer (0.46 s against take06's 0.24 s): the view's turn from the
  enemy is the code's 162 degrees a second; why take06's is shorter isn't read.
* **The alert overlay's look** isn't filmed (the spec's shot list); the clip is the game's own.
* **The attack check's pass** (brain+0x784) is a round fired in Reloaded; the angle is Reloaded's own `ai_fire`, the
  burst gate the game's since #569 (state 0 asks it with GOAL_ALERT's id: the timer branch, [burst-gate.md](burst-gate.md)).
  A fresh brain reads "fired within 5 s" (+0x784 starts at 0, 0x16bbb) and goes 1 -> 2 -> 1 in its first seconds: the
  code's.
* **The cautious idle** (char+0x578 = 20 in alert states 1-3 and in the quick goal) is modelled since #620
  (`Sensor::idle_cautious`, set by `alert_step` and `cautious_start`: an enemy in an alert state with no target looks around at its next
  idle clip's end, [idle-vary.md](idle-vary.md); a PAUSE still zeroes it after the alert step, as the game's order has it; damage to a
  player's character and FOLLOW's state 13 don't set it here). The 4 s timer isn't started by EVT_DAMAGED_NO_ENEMIES /
  EVT_SHOT_AT_NO_ENEMIES (`brain::attacked` registers the shooter without the entries).
* **The squad's alert state** isn't kept (their AI has no brain here): FOLLOW and WINGMAN take the fast ramp anyway; a
  member in GUARD or MOVE_OUT with an enemy identified would take it in the game, not here. The chatter's `fighting` count
  (FUN_0001b460) and EVT_TGT_TOO_CLOSE's post also read the bit (within 3 m always set), not changed.
* **A throw's ENTRENCHED counter** is reset while ALERT runs (the demo's `sense` counts in a fight only); the game's counts
  on, its posts dropped under 26.
* **A refused start** calls no end in the demo: the game's FUN_0003b750 ends the running goal first and the snapshot
  restores it, its cover point left unclaimed.
* **The stuck handling over ALERT**: the game's FUN_00024540 pushes ATTACK_GUARD over a stuck walk and marks the goal under
  it done (+0x88 bit 1); what that does to ALERT and its event isn't traced. The demo doesn't push it while ALERT runs
  (`goals::stuck_guard`) and re-routes ALERT's walk instead.
* **State 0's first round** depends on the facing at the sighting: the demo's 832fe760 fires in its state 0 in both
  stagings, take01's didn't; its facing in the take is inferred, not measured.
* **The gun at ALERT's start.** take01's 832fe760 was walking (IDLE_VARY, mot 47) when it saw Tex; for the goal's first
  0.35 s (three 8 Hz rows) it played MOVE_RIGHT_SLOW (mot 33) with the gun down (char+0x7dc 0.00) and the attack check's
  reason (brain+0x3b8) not written, then stood (mot 19) with the gun raised (4.27: the npc in-time 0.3 s the demo has too)
  and refused (11, 9) for the rest of state 0, no round: its first round could not have come before about +0.65 s. The
  demo raises the gun in the start's frame (`ai_fire`'s raise, #140) and fires at +0.33 s (BF_SHOT_LOG, take01's recipe,
  whose put leaves 832fe760 standing). What keeps FUN_00024f80 from its raise (before reason 4) in those 0.35 s isn't
  traced: the Ugly's walking motions can aim (ms_mutant's MOVE_RIGHT_SLOW has aim="true"), so it isn't `can_aim`'s;
  a code question.
* **A hit during its own reaction**: the reaction's event stays queued while it plays and the reaction's pop takes the front
  event of its id (FUN_000230d0 at 0x379ae), so in the game a hit of that id during the reaction merges into it and goes
  with it; the demo merges only into an event still due or waiting, and takes a hit queued during the reaction after it
  (main's way, the cooldowns mostly refusing it; play_enemies.rs `damaged`).
* **A scripted goal over INVESTIGATE** (the calls' goal, not ALERT's) ends it for good; the game's starts it again at the
  pop ([calling-for-help.md](calling-for-help.md), Not done). ALERT keeps its event and starts again (`alert::interrupted`).
* **The scripted ALERTs** (#655, above) pop in the frame they start, where the game's last to the brain's next AI step;
  what a friend draws from their 38 with no subject is a guess (the demo's `default` draws INVESTIGATE and refuses it
  for want of a point). The per-goal seen clocks the start zeroes (0x23f20) and the hook 0x2c400 (nothing reads what
  it writes) aren't modelled.
