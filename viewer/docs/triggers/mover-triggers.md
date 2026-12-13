*Part of [triggers/](README.md).*

## Mover-triggers (#747): m02's bridges rise

`src/bf/triggers.rs` reads them (`Class::Mover`, `MoverTrigger`, `mover`); `src/bin/play_mover_triggers.rs`,
a child of play_triggers.rs, runs them (`Mover`, `Triggers::mover`, `mover_update`, `put_movers`). The
class `mover-trigger` (h_01e11372; the levels name theirs `trigger_mover<n>`) moves its first object
along an axis, or turns it about one, from a start-transform over a time. Hunting for Shadoon needs two
of them: m02_a's raises the bridge to the zone's exit as the first cell opens, and m02_c's raises the
spy's bridge before he walks across it. Until #747 Reloaded ran only a mover's base actions, so both
bridges stayed 3 m down, under the lava: on m02_a Tex burned on the way to the exit, and on m02_c the
spy walked into the lava and died, which fails the mission.

Everything here is read from default.xbe (the addresses are in the code's comments and in
[code-map/levels-and-triggers.md](../code-map/levels-and-triggers.md), "Levels and triggers"; the
reading started in todo/295-mission-flow/audit.md, "Gap 2"). **No footage shows a bridge rise yet**, so
the timing on this page is the code's, not a measurement.

### What the game does

**Made and read** (vtable 0x396320). The trigger factory makes it with FUN_001fcc60: the base's
constructor, then every field of the table below 0, the start-transform the identity and no part
(+0x9c -1). Its
parser FUN_002051a0 reads, after the base's attributes (FUN_001fedb0):

| Attribute | Hash | Field | What it is |
|---|---|---|---|
| `move-type` | 0x1048fbd6 | +0x40 | 0 along a world axis, 1 along the object's own axis, 2 turned about a world axis, 3 turned about its own |
| `move-axis` | 0x110b6663 | +0x44 | 0 x, 1 y, 2 z |
| (the end) | h_199862f8 | +0x48 | the amount at the far end (name not recovered) |
| `start-amount` | 0xf8781a79 | +0x4c | the amount at the near end |
| `move-speed` | h_f4d2bb39 | +0x50 | the name recovered by hashing; **the time from one end to the other, in seconds** (0 or less: one second) |
| `amount` | 0xe01a523c | +0x5c | where it stands between the two: metres for types 0 and 1, degrees for 2 and 3 |
| `state` | 0x0f8084c9 | +0x60 | 0 toward the end, 1 toward start-amount |
| `start-transform` | 0x0afc91c1 | +0x64 | what the amount is measured from (12 floats, as a placement's) |
| `part-name` | 0x10db0f04 | +0x94 | a part of the object's model to move instead; the object's own name means the object |
| (running) | h_e6579f99 | +0x98 | it moves each frame while this is set |
| (take the start) | h_e0d3580b | +0x99 | at each MOVE_ action, the object's transform as it stands becomes the start-transform |

**Linked** (0x205110, vtable +0x30): the base's link (FUN_001febb0), then its first object (FUN_001fb020)
and, when the part-name isn't the object's own name and the object has the +0x26 bit 0x40, the part of
its model of that name (FUN_00235d50, into +0x9c). Then the amount is put on the object once
(FUN_00205350). On all 16 movers of the campaign that is where the level places the object (the amount
is 0 and the start-transform the placement, or differs only in what the move-type leaves alone), so the
link moves nothing.

**Its actions** (FUN_002058c0, vtable +0x60). Disabled, the base's actions only. Enabled, for each entry
that answers the signal:

* STOP (4) stops it where it stands (+0x98 cleared);
* MOVE_FORWARD (30), MOVE_FORWARD_LOOP (31), MOVE_FORWARD_OSCILLATE (32), MOVE_BACKWARD (33),
  MOVE_BACKWARD_LOOP (34) and MOVE_BACKWARD_OSCILLATE (35) set its mode (+0xa0, the action less 30)
  and start it (+0x98 set);
* after either, with h_e0d3580b set, running and an object, the object's transform as it stands
  becomes the start-transform;
* the entry is counted (FUN_001feac0).

**Every other action, OPERATE among them, goes to the base's handler, and nothing moves.**

**Each frame** (FUN_00205b20, vtable +0x1c): the base's update first (its FIRST_UPDATE). Then, enabled
and running, the amount steps by (end - start-amount) / move-speed a second, or by the whole of that a
second for a move-speed of 0 or less:

* it steps toward the end at state 0 and toward start-amount at state 1; the BACKWARD modes (3-5) go
  the other way round;
* the step (FUN_00205ac0) says it has got to the limit when the amount reaches it or passes it, from
  either side. From exactly at the limit it says no, so a MOVE_FORWARD given at the end runs on there,
  held by the clamp, and never stops;
* at the limit (the jump table at 0x205c3c) the amount is the limit, and then FORWARD and BACKWARD (0, 3)
  stop; the LOOPs (1, 4) take the amount to the other end and run on; the OSCILLATEs (2, 5) turn the
  state over and run on;
* last, the amount is kept between the two ends (FUN_00205a70) and put on the object (FUN_00205350).
  That happens every frame it runs, at its end too.

**What it moves** (FUN_00205350). It moves the part the link found when there is one: a scalar, an angle
in degrees or a vector on the axis, through FUN_00234dc0. Otherwise it moves the trigger's first object:

* move-type 0: the object's position (vtable +0x48), with the move-axis's coordinate the
  start-transform's plus the amount. The other two coordinates and its turn stay its own;
* move-type 1: the start-transform's position plus the amount along the object's own move-axis. The
  axis is a column of the object's transform as it stands (its vtable +0x40's matrix through
  FUN_0001fd10, FUN_0001fc40 or FUN_0001fdd0, 0x2055a4-0x2055c9), not of the start-transform, as the
  audit had it;
* move-types 2 and 3: the start-transform's turn turned by the amount about the move-axis. Type 2 is the
  turn times the start's (about the world's axis, FUN_002334b0), type 3 the start's times the turn
  (about its own). It is set through vtable +0x4c, and the position stays its own;
* **the angle is taken from degrees to radians twice**: FUN_00205350 multiplies the amount by
  0x3a4fe0 (pi/180), and FUN_0020e020, which builds the turn (FUN_0013e800 about x, FUN_00039380 about
  y, FUN_0020e080 about z), multiplies it by the same again. A turn of 1800 would be 31.4 degrees, not
  five turns round.

### The 16 in the campaign

Read from `decompiled/xml` (`<h_01e11372>`; none in the tutorial or the SDM maps). The bridges' model
type is h_012509b5.

| Level | Mover | Its object | The move | What starts it |
|---|---|---|---|---|
| m02_a | trigger_mover516 (h_12c9d741) | the bridge h_f34644ad, at (-46.51, 14.25, -103.53) | up 3 m in 1 s | ENTER_DETECTOR -> MOVE_FORWARD, from the 103 at 16 s of m02_a_1stcell, the script the first cell's (h_0fc0cc84's) DESTROYED plays |
| m02_c | trigger_mover1086 (h_10ba02d3) | the bridge h_052cb022, at (54.70, 13.71, 56.79) | up 3 m in 20 s | TIMER_PULSE -> MOVE_FORWARD, from timer376, 2 s after the spy's plate |
| m02_c | trigger_mover739 (h_0df0803c) | none listed | (up 3 m in 20 s) | ANY -> OPERATE only: never moves |
| m02_b | trigger_mover1086 (h_10ba02d3) | h_1e25e198, at y 0; no part-name, its start-transform the identity | (up 3 m in 20 s) | ANY -> OPERATE only: never moves |
| m04_a | h_1a3d7ffa, h_01342e40, h_08331ed6, h_f53eb770 | h_1c212c41, h_05055e46, h_0f990146, h_ef8a4b80 | up 7, 7, 7 and 5 m in 3 s | ENTER_DETECTOR -> MOVE_FORWARD |
| m07_b | h_1bc0e3ff | h_e7c3465e (type h_ee4fd171) | turned about y (move-type 2), 1800 in 10 s | ENTER_DETECTOR -> OPERATE only: never turns |
| m07_c | h_17302d8a, h_1e371d1c, h_e680ae24, h_0ff2e1a1 | h_f69a8a0f, h_e3bf82c2, h_01635c74, h_17c34c7d | down 30 m in 12 s | TIMER_PULSE -> MOVE_FORWARD, from the timer h_03188e92 |
| m14_c | h_e0ec952e, h_fbe5c494 | h_090ce6df, h_000bd649 | down 2.2 m in 2 s | USER_SIGNAL1 -> MOVE_FORWARD |
| m14_d | h_f4af237f | h_11965696 (type h_fe3dec33); no part-name | down 6.4 m in 3 s | USER_SIGNAL1 -> MOVE_FORWARD; USER_SIGNAL2 -> MOVE_BACKWARD (back up); CALCULATOR -> DISABLE |

All of them are move-type 0 on y except m07_b's. None sets h_e6579f99 or h_e0d3580b, and every amount
and start-amount is 0. Fourteen name their own object as the part; m02_b's and m14_d's name none.

### What Reloaded does

* **Read.** `bf/triggers.rs` reads the class as `Class::Mover(MoverTrigger)`, with every attribute in
  the table. `MOVE_FORWARD` (30) to `MOVE_BACKWARD_OSCILLATE` (35) are named in `act`.
* **Started.** `Triggers::start` gives each mover a `Mover`. Its first object is found by name among
  the level's placed objects (FUN_001fb020's game object), with its placement. `Mover::new` is the link:
  the amount is put on the object once, and it counts as a move only when that differs from the
  placement (on none of the 16).
* **Its actions.** `Triggers::mover` is FUN_002058c0, one entry at a time: `Mover::act` takes STOP and
  the six MOVE_ actions, and the rest go to the base actions (`base_and_after`) as in the game. A mover
  that only has OPERATE never moves.
* **Each frame.** `Triggers::mover_update` is FUN_00205b20, run by the triggers' update loop like every
  class's update: the base's, then `Mover::step` (the rate, the step `advance`, what each mode does at
  the limit, the clamp `clamp`) while it's enabled and running.
* **What it moves.** `Mover::pose` is FUN_00205350's object path. It is worked out from the transform
  the mover last put the object at, which is the object's own, since nothing else moves these objects
  in play. The turn takes `DEGREE` (0x3a4fe0's float) twice, as the game does.
* **Put in the world.** At the end of `triggers::run`, `Triggers::put_movers` puts each pose the
  updates left on its object, with the object's collision, its model and its scenery record
  (play_moving.rs `move_placed`, [maps/moving-objects.md](../maps/moving-objects.md), #553). This
  happens before the characters step, so a character on the deck stands on it where it is that frame.
  The object's collision is made movable at its first move (`Arena::movable`); one with no collision
  has only its model moved. A sound-trigger whose first object it is plays where the object is now,
  and its voice follows it (`Triggers::object_moved`, FUN_00205fb0), as on an object a script moves:
  m07_c's h_133f6a6c, h_09d28b3b and h_ee50cfe8 are on h_01635c74, which trigger_mover307 sinks
  30 m. Movers wait until the scenery's list is made (`Scenery::is_ready`), because the bridges are
  breakables found by where they stand.
* **No new system.** `put_movers` runs inside `triggers::run`, which takes the level objects' roots,
  the transforms and the scenery as one more parameter, so Update's order is the same as before (#240).

**A character on a rising deck** is lifted by the ground loop (play.rs: a floor that rises under the
feet by less than STEP_UP, 0.5 m, in a frame is stepped onto). It is carried in x and z by
`Arena::carry`, as on BF_TEST_MOVE_OBJECT's slide. m02's bridges rise 0.2 m a frame at most (m02_a's,
at 15 fps), and m07_c's sink 0.17 m a frame.

### Test hooks

* `BF_TRIGGER_LOG=1`: at the start, a line for each mover with its object and its move ("mover
  trigger_mover516: h_f34644ad (object 220 at [-46.51, 14.25, -103.53]), along the world's y from 0
  toward 3 (the whole way, 0 to 3, in 1 s)"); then each MOVE_ or STOP it takes ("t 16.93:
  trigger_mover516 (mover) MOVE_FORWARD on ENTER_DETECTOR: moves h_f34644ad (object 220) along the
  world's y ..."), and each limit it gets to ("t 17.93: trigger_mover516 (mover) has got to 3: it stops
  there").
* `BF_MOVING_LOG=1`: the object a mover found at its first move ("t 17.000: trigger_mover516 (mover)
  moves object 220", with ": it has no collision, only its model moves" or ", no model" when so), then
  each move, with where the object is and how long its collision's move took ("t 17.000:
  trigger_mover516 (mover): object 220 at [-46.509, 14.452, -103.534]: its collision moved in 4.9 us").
* A mover can be started without its cause: `BF_TRIGGER_FIRE=trigger_mover516,ENTER_DETECTOR,0.2`
  (m02_a), `BF_TRIGGER_FIRE=h_10ba02d3,TIMER_PULSE,<s>` (m02_c). On m02_a the first cell's DESTROYED
  starts the script that sends it: `BF_TRIGGER_FIRE=@h_0fc0cc84,DESTROYED,1`.

```sh
# m02_a: the first cell's DESTROYED at 1 s; m02_a_1stcell raises the bridge at 16.93 s, and Tex walks onto it at 19 s
BF_MAP=m02_a BF_TRIGGER_LOG=1 BF_MOVING_LOG=1 BF_TRIGGER_FIRE=@h_0fc0cc84,DESTROYED,1 BF_TEST_GOTO=-40,-108,-63,-85 BF_TEST_GO_AT=19 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=420 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# m02_a: Tex standing on the sunk deck while it rises (the camera on the bridge)
BF_MAP=m02_a BF_MOVE_LOG=frame BF_COMBAT_LOG=1 BF_TRIGGER_FIRE=trigger_mover516,ENTER_DETECTOR,0.2 BF_TEST_GOTO=-46.5,-103.5,-46.5,-103.5 BF_VIEW_AT=-36,31,-112,129,-20 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=60 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# m02_c: the spy's bridge rises from 20.07 s to 40.13 s, and he crosses it from 39.60 s
BF_MAP=m02_c BF_TRIGGER_LOG=1 BF_MOVING_LOG=1 BF_MISSION_LOG=1 BF_COMBAT_LOG=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=1350 BF_CAPTURE_EVERY=10 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
```

### Checked (#747)

The build of ticket-747 with main's bb9029a merged, against main's bb9029a. The timing is the code's,
and these runs confirm Reloaded follows it; no footage of the game's rise exists to compare with. The
m02 runs below were made on the branch before the merge too, and gave the same pictures, frame for
frame (`python tools/capture_diff.py frames`).

* **m02_a, the first cell** (the first command above, with `BF_COMBAT_LOG=1`, 420 frames, every second
  one kept). The cell's DESTROYED at 1.00 s starts trigger_script547, the m02_a_1stcell script, and at
  16.93 s the script sends ENTER_DETECTOR to trigger_mover516: MOVE_FORWARD. The bridge (object 220)
  moves from y 14.452 at 17.000 s to 17.252 by 17.933 s, 0.2 m a frame, and stops there ("has got to
  3: it stops there", at 17.93 s). A move of its collision took 3.6-14.2 µs (331 moves over the first
  runs). Tex, sent from (-40, -108) at 19 s, enters the plate on the bridge, detector_plate926
  (h_f8f71235, at (-46.0, 26.3, -104.0)), at 20.00 s, takes no lava damage and reaches (-62.73, 26.07,
  -85.16) alive (70 hit points: the Fire Hounds' and Seer Slaves' shots). Frames 288-340 show him
  crossing the dark rock deck. While the bridge rises (frames 246-276) a letterbox from another script
  shows the lava geyser h_1afe2d36.
* **The same run on main's build** (bb9029a, and 8bc401a before it): the mover gets its ENTER_DETECTOR
  at 16.93 s and moves nothing; Tex walks into the lava where the deck should be (18 a hit from 19.57
  s) and dies at 19.87 s. Frames 298 and 310 show him burning under the bridge's sunk deck.
* **Carried** (the second command, 60 frames, with `BF_COMBAT_LOG=1`). Put on the sunk deck, Tex
  stands in the lava with his feet at y 22.75, and it burns him: 18 as he is put in, then 0.6 a share
  (STANDARD's squad step). The mover starts at 0.2 s. From 0.267 s the deck lifts his feet 0.2 m a
  frame, from 22.856 to 25.655 at 1.200 s, and there they stay. The deck's top at rest is 22.655, so
  that is its 3 m. The burning stops once his feet are past 24.26 (0.80 s), so the lava's surface there
  is at about 24.3-24.4, and the raised deck stands some 1.3 m over it. Frames 6, 10, 13 and 17 of the
  60 show him in the lava, then the slab coming up out of it with him on top. His feet go up in the
  same frame as the deck. The triggers' log prints the time the frame starts at (`player.sim_time`
  before the player's step), so its `t` is one frame behind the move log's.
* **m02_c, the spy** (the third command, 90 s). The spy reaches detector_plate661 at 18.13 s;
  timer376 fires at 20.07 s, and trigger_mover1086 takes MOVE_FORWARD (the log calls it h_10ba02d3:
  1086 is past the `trigger_mover` numbers it tries). The bridge moves from 20.133 s and gets to 3 at
  40.13 s. timer356 sends the spy on at 39.60 s; he enters the plate h_e133366c at 53.93 s and
  detector_plate594 at 57.60 s, where he says dxmi_seerspy_m02009. He takes no lava damage and is alive
  at the end. No MISSION FAILED comes in the 90 s. On main's build (8bc401a) he walks into the lava and
  dies at 47.2 s. Later in the run the Lesser Priests shoot at him (62 hit points at 89.6 s): their
  ATTACK on him is #235's.
* **m02_c, the bridge seen** (`BF_VIEW_AT=51.9,45,42.1,-169,-53`, the camera 15 m south of the bridge
  and 20 m over it, 810 frames, every 15th kept). Until 40 s the level's letterbox has the view. From
  40 s the bridge stands over the lava river as a dark slab. The spy walks onto its east end at 43 s and
  along it at 44, 45, 46 and 47 s (frames 660-705), and is off its west end by 48 s.
* **m02_c to MISSION SUCCESSFUL.** The spy's later legs wait for the enemies on his way to die: the
  calculators 358, 361 and 363 count 4, 6 and 4 deaths, then send CALCULATOR to the ai-triggers 359
  (h_0a37ae19), 362 (h_e84a2452) and 364 (h_05298167). Those send him to (-61.5, 25.9), (-121.2, 74.1)
  and (-158.2, 134.1), where detector_plate366 (h_f3e05ee7) is. This run fires the three as the
  calculators would and keeps the enemies out:
  `BF_MAP=m02_c BF_TEST_NO_HOSTILES=1 BF_TEST_HEALTH=5000 BF_TRIGGER_LOG=1 BF_MISSION_LOG=1
  BF_TRIGGER_FIRE="h_0a37ae19,CALCULATOR,58;h_e84a2452,CALCULATOR,85;h_05298167,CALCULATOR,112"
  BF_TEST_WARP="140,me,222.6,-93.1,90,66" BF_END_PRESS="a@4;a@6" BF_CAPTURE_FRAMES=2400
  BF_CAPTURE_EVERY=15`.
  * The bridge rises as before, and the spy crosses it and gets to detector_plate594 at 57.60 s.
  * He walks the three legs on his own and enters detector_plate366 at 127.33 s. There
    trigger_gamevar600 (h_09950c47) sets "Rescue the spy" to 1, the score gives +3600, and he is
    farcast out (trigger_destroyer365, 128.40 s).
  * Tex, warped to the Alien Tech at 140 s, takes it at 140.13 s. The level-over follows its timer at
    148.13 s.
  * The end screen (149.20 s, frames 2250-2325) shows MISSION SUCCESSFUL: objectives 2 / 3, cash
    $9600 / $27420, no operatives lost. Continue loads e05.
* **The other movers, logs only** (`BF_TRIGGER_LOG=1 BF_MOVING_LOG=1`, each fired by
  `BF_TRIGGER_FIRE` at 1 s with the signal its entry answers):
  * m04_a's four go up 7, 7, 7 and 5 m and stop at 3.93 s.
  * m07_c's four go down 30 m and stop at 13.00 s. trigger_mover329's object h_17c34c7d has no
    collision, so only its model moves ("it has no collision, only its model moves").
  * m14_c's two go down 2.2 m and stop at 2.93 s.
  * m14_d's goes down 6.4 m on USER_SIGNAL1 and stops at 3.93 s. It goes back up on USER_SIGNAL2
    (MOVE_BACKWARD, fired at 5 s) and stops at 0 at 8.00 s.
  * m07_b's spinner takes its ENTER_DETECTOR as OPERATE and neither turns nor logs a move.
  * Nobody has looked at these levels' frames, or at what starts the movers in play.
* **m07_c, the sounds on a sinking object** (the review of #747). The command:
  `BF_MAP=m07_c BF_TRIGGER_LOG=1 BF_SOUND_LOG=1 BF_MOVING_LOG=1` and
  `BF_TRIGGER_FIRE="h_13dbdc5f,DESTROYED,1.0;...;h_13dbdc5f,DESTROYED,1.7;h_133f6a6c,TIMER_PULSE,10;h_ee50cfe8,TIMER_PULSE,18"`,
  300 frames: eight DESTROYED, from 1.0 to 1.7 s, 0.1 s apart.
  * The eight DESTROYED are the deaths trigger_calculator173 (h_13dbdc5f) counts. It sends CALCULATOR
    at 1.73 s, and its timer308 (h_03188e92) starts the four movers at 4.73 s.
  * trigger_sound191 (h_133f6a6c, Type 1, on h_01635c74) then plays at 10.07 s at [29.1, 73.2, 2.6],
    the object 13 m down.
  * trigger_sound585 (h_ee50cfe8) plays at 18.00 s at [29.1, 56.3, 2.6], 30 m down. The trigger log
    and the voice's `BF_SOUND_LOG` line both give these places.
  * The build before the fix played both at the object's placement, [29.1, 86.3, 2.6].
  * Only the places the sounds start at were seen. A voice's follow (`VoiceAct::Move`) logs nothing,
    and under BF_MUTE no voice plays, so that trigger_sound191's voice goes on down with the object
    over its 5.55 s is the shared path's (#392's), not seen here.
* **No change elsewhere.** The schedule dump (`BF_SCHEDULE_DUMP=1`, m02_a, 3 frames) of the branch
  and of main's bb9029a: the same 745 `SCHED` lines, `triggers::run` at Update 90 in both. The
  tutorial (`BF_TEST_GOTO=-36.4,37.3,-57.3,22.9`, 150 frames) and sdm_e34 (`BF_TEST_GOTO=0,0,0,-20`,
  150 frames), branch against bb9029a: every frame the same, and the `BF_STATE_LOG` lines the same
  but for entity ids (`capture_diff.py state`, exit 0). Neither has a mover.
* **The unit tests** (`cargo test`, play_mover_triggers.rs):
  * m02_a's bridge 3 m up in 1 s, 0.2 m a frame;
  * STOP stops it, and the next MOVE_ goes on from there; a MOVE_FORWARD at the end runs on there;
  * a LOOP starts again from the other end, and an OSCILLATE turns round at each end;
  * BACKWARD runs toward the start (m14_d's USER_SIGNAL2);
  * a move-speed of 0 or less takes a second;
  * move-type 1 goes along the object's own axis;
  * move-types 2 and 3 turn it about the world's axis and its own (1800 is 31.416 degrees);
  * h_e0d3580b takes the start from the object at a MOVE_, not at a STOP;
  * FUN_00205ac0's step from either side and from exactly at the limit, and FUN_00205a70's clamp
    either way round;
  * through the handler: OPERATE moves nothing and isn't counted, MOVE_FORWARD starts it and is
    counted, and disabled it runs only the base actions;
  * the reader (`a_mover_trigger_is_read`, bf/triggers.rs) checks the attributes' hashes and m02_a's
    values.

### Not done here, or not known

* **The part path** (FUN_00205350's part controller, FUN_00234dc0) isn't run: the 14 movers that name
  a part name their own object. m02_b's and m14_d's name none (hash 0). Whether FUN_00235d50 then finds
  a node with a null name in the object's model (the null name, DAT_0046d064, is 0) isn't traced. If it
  does, m14_d's mover moves a part of h_11965696 and not the object. m14_d is the one to check before
  it is played.
* **m07_b's spinner** h_1bc0e3ff has only ENTER_DETECTOR -> OPERATE, which the handler gives to the
  base, so by the code it never turns, and Reloaded doesn't turn it. Were it started, its 1800 would
  turn it 31.4 degrees in 10 s (the double conversion above). A live look at m07_b would settle what
  the game shows.
* **The timing is the code's.** No take shows a bridge rise. The ticket's shot list (m02_a's cell and
  bridge through m02_a_1stcell's 16-20 s; m02_c's bridge over its 20 s) is still to film.
* The movers of m04_a, m07_c and m14_c / m14_d have been run only from the log, by hooks (above).
* **One frame of rounding.** The amount is summed as a 32-bit float each frame, so a limit can come a
  frame late: m07_c's 30 m in 12 s stops on the 181st step at 15 fps, not the 180th. The game sums it
  in its own float code, which hasn't been compared.
* m02_c: the spy's refused COWER and the enemies' ATTACK at him are #235's. The success run above
  stands in for the fights on his way with hooks; in play his later legs wait on the 14 deaths the
  calculators count.
