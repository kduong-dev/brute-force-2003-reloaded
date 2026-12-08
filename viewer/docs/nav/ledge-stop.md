*Part of [nav/](README.md).*

## The AI's drop stop, and e05's ramp (#539)

`src/bin/play.rs`, the ground loop of `update_player` (`ledge_ahead`, `ledge_slide`,
`slide_along`, `stop_log`). Split from #454 (the first ticket of the jump links): e05's Filthy
Mutant "runs in place" on the plain link h_178f663b -> h_1e8856ad (both ordinary points, linked
both ways, each with its own radius 0.3 m, a 21.7 degree rise of 1.95 m over 3.93 m, part of one
15 m ramp that is a single object body, z -58 to -73 at x -38.7) for 5-6 s near (-38.0, -66).

**The stop.** A character the AI steers (a squad member, a level's enemy, a cutscene's walk; not
the controlled one, not one a fall or a slide carries) is kept off a drop by a stand-in the game
doesn't have: the ground within 5 m under points 0.4, 0.8 and 1.2 m ahead along its move, none at
the first or a change over 2.75 m at both the others (FUN_00115b00's numbers, `ledge_ahead`), and
the move is undone ([steep-ground.md](../maps/steep-ground.md), #264: without it m09_a's followers
walked off the start platform down a 72 degree face into the liquid). The game's AI has no such
refusal: FUN_00115b00's verdict is thrown away by its only caller, the feelers (FUN_00018c40), which
read the height change only, to tilt their rays; what keeps its characters off a cliff is the
route over the world points, and for an object's floor (a ramp, a platform: a record of kind 2,
which is always a block) the feelers' own tilted rays, which meet the floor under them at an edge and
steer the move square to its heading. A body the push (0x521c0) or its own turning circle takes
to an edge is held by nothing in the game: its capsule leaves the floor (FUN_0012b950's ledge grace
is 0.8 of its radius) and it falls.

**The cause** (the log, `BF_AI_STOP_LOG=1` with `BF_AVOID_LOG=1` and `BF_GOAL_WATCH`). Not a jump
(no jump code runs on plain points), not the 0.3 m radius or the pass test (FUN_00026d80,
FUN_00025870: a character that walks the link alone, or the squad alone up it, doesn't stall), not
slope collision (the floor is one uniform body). A character that is pushed to the ramp's east
edge, which is an open drop of 3.78 m to the corridor below (no curb, blocker or hinter), where the
stop undoes its move every frame, while the move goes on turning:
* **The ascent** (two Filthy Mutants walking to their cover point, `BF_MAP=e05 BF_NO_SQUAD=1
  BF_TEST_GOTO=-36,-64,-36,-64,30.4 BF_TEST_HEALTH=5000
  BF_TRIGGER_FIRE="h_12562104,ENTER_DETECTOR,1.0;h_e8ffb67c,ENTER_DETECTOR,1.0;h_01c340e2,ENTER_DETECTOR,1.0;h_e2463f99,ENTER_DETECTOR,1.0"`,
  Tex stood in the corridor 2.7 m east of the ramp and 3 m under it, so the walk to the cover point
  at (-53.3, -60.9) goes up it with the target behind the move): the first backs up the ramp at the
  back-step's 1.84 m/s facing its target, the second runs at 4.9 m/s behind it, and within 1.5 m of
  it, in the front 90 degrees of its move, is pushed off it (0x521c0: away from it, 1 over the
  distance) from 2.6 s. The move
  turns at most 200 degrees a second (FUN_00019af0), which at a run is a turn of radius 1.4 m (4.9 m/s over 3.5 radians a second), so it
  swings 0.5 m east in 0.2 s (x -38.56 at 2.8 s, -38.02 at 3.0 s) and is at the edge at (-38.02, -66.52) at 3.0 s. There the feelers,
  tilted down by "the ground -3.78 m ahead", meet the ramp's own floor with all three rays (an
  object: a block) and steer square to the heading, so the move keeps turning (100 degrees in
  0.6 s, from north-east to south) while the stop undoes each of its frames: held from 3.00 to 3.80 s.
  Then the move has to turn back (by 4.0 s it is 1.25 m back down the ramp from the edge), the pace level is at 2,
  a walk, from 4.2 s, and the stuck rule (FUN_000426b0: no step nearer the point than the best,
  which was the distance at the edge, for 2 s) fires at 4.93 s at (-39.0, -66.0); its detour's search
  puts the pace level at 1 for 1 s (FUN_00042280): standing at (-39.04, -66.18) from 5.07 to
  6.13 s. The mutant reaches z -66.9 at 6.67 s, and the upper point's latitude at 7.93 s.
* **The descent** (the squad, `BF_MAP=e05 BF_TEST_NO_HOSTILES=1 BF_TEST_GOTO=-38.7,-73.5,-38.7,-58,38
  "BF_TEST_WARP=0,hawk,-38.7,-76.0,180,38;0,flint,-37.4,-76.0,180,38;0,brutus,-40.0,-76.0,180,38"
  BF_TEST_GO_AT=3`, Tex run down the ramp from the top): a squadmate going down the west half
  (the push log's source, 1.3-1.5 m from Hawk from 5.3 s) sends her, who dashes down behind it, east
  onto the edge. At 6.07 s she stands at (-37.79, -66.99), pushed east into the drop (the source at
  (-39.1, -66.3), 1.48 m: inside the 1.5 m), and held there until the stuck rule ends her route at
  8.00 s ("stuck 2 s short of h_178f663b at (-37.8, -67.0)").

That is the ticket's place and length (near (-38.0, -66), 2-6 s) by the same mechanism: the
character the game would let fall is held on the ledge, its move keeps turning, and the
detour that follows is the game's own rule. What isn't the demo's own is the two characters on one
narrow ramp: the push, the 200 degree turn and the stuck rule are read from the code (FUN_000255d0's
stage 2 at 0x521c0, FUN_00019af0, FUN_000426b0 / FUN_00042280) and the back-step's speed is the
type's.

**The fix.** A drop is a wall to slide along, as a real wall is: the game's sweep leaves a body
pressed into one moving along it (FUN_00153810's response, FUN_00151170: impulses along the contact
normals, no friction). `ledge_slide` takes back only the part of the
move that goes over the edge. `ledge_ahead` refuses a whole arc of directions round the move
(its probes reach 1.2 m ahead); `slide_along` turns the move in steps of 10 degrees each way until
the probe is clear, takes the middle of the refused arc for the edge's normal, and keeps the move's
part across that. Two limits:
* the part along the edge must be at least half the move (the move 30 degrees or more off the
  normal; `LEDGE_SLIDE_MIN`, a guess): a move nearly straight at the edge is held, as before. A
  slide of millimetres a frame would be a new best for the stuck rule (no margin, FUN_000426b0) every
  frame, and it would never fire: the tutorial's lava yard marines, held at the edge of a jump, are
  put on the lower point by it (#344);
* the slid step must not be a drop itself (an edge all round, a point of ground: held as before),
  and the other holds, no floor under the character and a liquid that burns ahead, are the whole
  move back as they were.

**The numbers** (the ascent above, the fourth `BF_GOAL_WATCH` row, 15 fps captures; main's build
`616d82b` against the fix):

| | main | the fix |
|---|---|---|
| the stop at the edge | holds it every frame for 0.8 s (3.00-3.80 s), then the detour's 1 s stand | 24 slides and 3 holds (moves within 30 degrees of the edge's normal) from 3.00 to 4.73 s, then a hold at 6.53 s and a slide at 6.67 s |
| passes z -66.9 | 6.67 s | 3.13 s |
| passes the upper point's latitude (z -69.25) | 7.93 s | 5.13 s |
| the stuck rule | fires at 4.93 s | does not fire |

(without the 30 degree rule it passed -69.25 at 4.73 s). The descent: Hawk's own point is h_178f663b
at 6.07 s by the near walk, where main's gets it at 8.13 s after the route ended; her move at 6.07 s,
(0.153, 0.430), slid to (-37.79, -66.56).

In every other staging checked the stop doesn't fire (0 stops in 11 runs on the tutorial, e34,
sdm_e34, m09_a, e13, e23 and m07_a, [verified.md](verified.md)), so every state line is main's.

**The test hook.** `BF_AI_STOP_LOG=1` (bf_play): each frame the stop undoes a steered
character's move (a drop ahead, no floor under it, a liquid that burns ahead): who, where, the move
it made, and the step it was left (`slid to`) or `held`. `stop_log`. With `BF_AVOID_LOG=1` (the
feelers' hits and the push), `BF_GOAL_WATCH` and `BF_ROUTE_LOG=1` it names the cause of a stall at an
edge; a stand-still on a slope with none of its rows is the collision's (`BF_HELD_LOG=1`).

**What isn't known.** The game's own character at the edge isn't filmed: by the code it would be
pushed the same way and not held (the stand-in keeps it on the ramp; in the game it would fall 3.78 m,
and walk back to its route by the stuck rule's detour or re-route). The cover walk's ratio of speeds,
the leader's 1.84 m/s back-step to the follower's 4.9 m/s run, is the type's, as the code gives it
(`play_cover.rs`: the move against the look, FUN_001195c0; a step backed off takes another 0.8 off the
speed, FUN_0012cb40), not seen on this ramp. The game's push, run at the demo's 15 Hz captures, flips
between the plain direction and the push from frame to frame at the edge of its 90 degree cone (the
move, eased, keeps a mean heading between them): the game's AI runs at 30 Hz, so its rhythm is not
the demo's. The level's prisms (FUN_0004cb60), inside which the game's AI routes round a friend
(FUN_00041870) instead of pushing, are unread ([not-done.md](not-done.md)); e05 has none that were
found.
