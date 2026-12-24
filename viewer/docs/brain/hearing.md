*Part of [brain/](README.md).*

## Hearing (#387)

`src/bin/play_hearing.rs` (the noises and who hears them), with the receiving half in `src/bin/play_alarm.rs`
([calling-for-help.md](calling-for-help.md): the queue, the draw, GOAL_INVESTIGATE and INVESTIGATE_GUARD): part E of #26.
Read from the gun's noise 0x22de10 (from the fire loop FUN_0022f2a0), the movement noise FUN_0001aeb0, the hearing rule
FUN_0004d230, a grenade's blast (0x149704 -> FUN_0004d490, the handler's case 9 at 0x3eaea), the handler's
EVT_SOUND_WEAPON_FIRE case 0x3dedb and GOAL_TURN (0x33c80, FUN_00019ed0, 0x10fbf0): every one is in
[code-map/ai.md](../code-map/ai.md) or [weapons-and-projectiles.md](../code-map/weapons-and-projectiles.md). The analyst's
reading is `todo/387-hearing/answers.md`; the footage is that folder's takes, timed by the app clock: 01-05 the rule, the
leash and the first turns (measured in its `spec.md`), and from its `notes.md` "Results of take06-take21": 06 a frozen
control, 07-09 the blind Ugly's whole INVESTIGATE_CLOSE and the second shot, 10-13 the unpinned GUARD, 14-15 the leash's
edge, 16 a held trigger, 17-18 the gaits, 19-20 a grenade, 21 a Bower 20.

* **A gun's round.** Each round the fire loop counts (play.rs's, in the block that also takes the round from the clip:
  the game's 0x22de10 runs in the same block, every round of a gun with a burst count of 1 or a delayed burst, once for a
  zero-delay burst at its last round) posts **EVT_SOUND_WEAPON_FIRE (48)** with the holder as the event's contact, at the
  weapon's **`noise-factor`** (h_0d3ef82b, the name recovered by hashing; `WeaponDef::noise_factor`): 60 for the Saryl-45
  and the MK-ASLT, 20 for the mutants' LZR-10, 10-100 in the data. take01-04: R 60.00 at each round of Tex's Saryl-45
  (one round a press: the HUD reads 30 / 200 then 29 / 200); take16: the trigger held 3 s, 5 rounds and 5 posts 0.41 s apart
  (no throttle), the Ion Beamer's 60 too; take21: Brutus's Bower 20, a zero-delay burst, one post at 70.
* **Moving.** Every brain's AI update (and the off-update of the character a player drives) runs FUN_0001aeb0: in a frame
  whose motion state moves it counts a brain timer down (brain+0x9a4, started at **1.0 s** by the brain's initialisation),
  and when it runs out it starts it again at **0.5 s** and posts **EVT_SOUND_QUIET_UNIDENTIFIED (52)** with the mover as the
  contact, at gait x `<footprint force>` (`CharacterType::footprint_force`, type+0x21c) x the skill's noise factor
  (`skills::noise`: a stealthed Hawk's quarter) x 15. The gaits: MT_DASH 1.0, a running state 0.8 (the run, the run back,
  the running side steps), a walking state 0.3 (the walk, the back step, the slow side steps), MT_CROUCH_WALK 0.15;
  anything else (standing, crouched still, a jump, a dodge, a hit reaction) posts nothing and leaves the timer, so a move
  never posts in its first frame. Force 1 (Tex, Brutus, every mutant): dash 15, run 12, walk 4.5, crouch-walk 2.25; Flint
  0.8, the hounds 0.5, Hawk 0.4, the Priests and the Shadoon 0. The demo's motion is the drive's for a brain's walk (MT_WALK,
  MT_RUN, MT_DASH, the fallback's backing motions) and the gait for anyone else (`hearing::gait`). It runs for every
  character with an own world point not held by a script (the AI update's gate), the squad's AI included (they have brains
  in the game). take01 / 04 / 05: an Ugly's walk 4.50, its run 12.00, Tex's dash 15.00, every 0.50 s (495-552 ms);
  take17 / 18: Tex and Brutus 4.5 / 12 / 15 / 2.25 (walk, run, dash, crouch-walk), Hawk 1.8 / 6 / 0.9 and stealthed a quarter
  of it (0.45 walking, 1.5 dashing), Flint 3.6 / 12 (dash) / 1.8; nothing standing.
* **A hummer's engine** (#558, `play_vehicle_ai.rs` `watch`, `hearing::engine`; [play/vehicles.md](../play/vehicles.md#vehicles-6-the-ai-and-a-driven-hummer-558)):
  **the demo's own**, the game having no drivable vehicle. While the player's hummer moves at 0.3 m/s or more, its driver posts the
  movement noise's event, EVT_SOUND_QUIET_UNIDENTIFIED (52), with himself as the contact, on the movement noise's 0.5 s timer
  (counted down while it moves), at 15 + 3 x the speed metres (15 at a crawl, a dash's footstep; 60 at the top speed of 15 m/s, a
  rifle's round): invented numbers. It is heard from the driver's seat (`Noise::at`), not from his body, which is parked beside the
  hummer; the rest is the game's rule as for any noise (FUN_0004d230: the hostile listeners within the radius x 50 / their hearing),
  and the INVESTIGATE_GUARD it draws. Staged on e16 (a level character put 20 m off and blinded): heard at 19.4 m within 22.5 at 2.49
  m/s, its turn to the noise 0.8 s. The horn (#645) posts nothing.
* **A grenade.** As a grenade goes off (0x149704) FUN_0004d490 sends **EVT_GRENADE_EXPLODED (9)** to every living
  character within the explosion's own `noise-factor` (50 on every grenade explosion of the data: the loader copies the
  parse record's +0x290 to the type's +0x2c0, 0x22b19d) of the blast, 3D and inclusive (the filter's test 0x5df70), the
  thrower left out (take19 / 20's Energy grenade: delivered at 50.2 m, not at 56.2). The brain handler's case 9 (0x3eaea)
  goes on only when the event's projectile gives a thrower (FUN_00043190: its +0x1e4; it refuses a projectile whose type's
  +0x164 is 8, a grenade kind not identified and not modelled) **whom the listener's sensor calls hostile**; any other
  listener's case leaves at once and **queues nothing** (0x3eaf5, 0x3eb21, 0x3eb2d and 0x3eb54 all jump to 0x3e2ad, past
  the queue's call at 0x3e2a7). For a hostile thrower it makes him the event's contact (FUN_00012250 at 0x3eb5e) and
  **re-posts EVT_SOUND_WEAPON_FIRE at 80 m with the thrower as its source**, through the hearing rule: measured from the
  thrower, once for each such brain (take20: listeners 56-67 m off that the blast didn't reach heard it; a frozen listener
  re-posts nothing, take19); then the 9 joins its queue (`hearing::blast`). The re-post's FUN_0004d230 calls each listener's
  handler at once (FUN_0004b8f0), the poster's own included, so **its 48 is queued before its 9**: the front then, it asks
  the line e36f9a08 (take20: one bark at the delivery). The demo delivers the re-post at once too, before the 9. When several
  hostile brains near the blast re-post, a brain gets the 48 once for each, in the same frame; the game's handler runs the
  48 case for each delivery and asks the line every time a 48 is the queue's front (0x3defb-0x3df03, no once-a-step guard);
  every e36f9a08 block has `replay-delay` 60, so the gate refuses the repeats. The demo asks it once a step, which differs
  only in the rolls of a set whose `probability` is under 100 (the squad's and the Confed marines', whose brains take no
  events in the demo). `default`'s entry for the 9 (16.5, over the re-post's 13): NOOP with ADD OBJ TO
  CONTACTS (the thrower: a contact, and its first EVT_FIRST_ENEMY_KNOWN) and QG_RESET_CAUTIOUS_IDLE_TIMER, spawning EVT_USER0
  ("pursue contact": GOAL_PURSUE at 17) and RETURN_HOME. take20's blind Ugly 8.5 m off drew **PURSUE**, not INVESTIGATE,
  walked 1.7 m toward Tex for 0.94 s, then IDLE_VARY and a short RETURN_HOME. The demo strikes PURSUE out (the goal machine
  runs no pursuit of its own; the contact learned makes the brain fight, whose pursuit is play_goals.rs's), and a brain that
  hasn't posted its EVT_FIRST_ENEMY_KNOWN yet runs GOAL_ALERT first when its personality has one (below, "Differences").
  The demo does it for the controlled character's grenades (its grenade doesn't know an AI thrower, only its side: the
  brains that would answer an AI's are the squad's, which have none here).
* **Who hears it** (FUN_0004d230, `hearing::deliver`, at the end of `update_player` after the calls'): every other
  character alive and in the world, in the character list's order (the game walks its two world lists, +0x68 then +0x74;
  who is in which isn't traced). First the team test, the source's side against the listener's (the source's sensor
  +0xc0): a **footstep (52) reaches hostile listeners only**; a **shot (48) reaches a listener its shooter's side isn't
  hostile to only when the shooter's brain has a target**, and then the event itself is changed (FUN_00012250: its contact
  becomes **the shooter's target**; FUN_00022ca0: a position event at the shooter's place) **for that listener and every
  one after it**, hostile ones included. So a friend's shot names its target, and the friend's GOAL_INVESTIGATE goes to the
  target's own point. Then the distance: heard when **`d^2 x (h x 0.02)^2 < R^2`** (strict; `hearing::heard`), d 3D
  between the two node positions (the hips: the shooter's, not the muzzle's), h the listener's **hearing value**: the
  placement's `hearing` (h_0016dad0) when its h_fd7e60ff is set, else the type's `hearing-range` (h_e95020d4; the sensor's
  getter 0x10fbc0, `Sensor::hearing`). So **d < R x 50 / h: a larger value hears less far**, and 0 hears everything. 50 on
  every e23 mutant and the Red Hand (a 60 m shot is heard 60 m off), 25 on the squad's types, 60 Brutus, 100 / 150 some
  hounds; 73 placements in 20 levels set their own (none in e23: its Uglys' 37.5 and 25 go unused). Delivery is at once and
  whatever the listener's brain mode: the listener's brain decides. One held by a script (as a frozen one: its brain is
  off and its handler drops the event) takes nothing, so `deliver` doesn't hand it the event (take06's frozen Ugly got the
  shot and did nothing; the grenade's case 9 the same, take19). One with no brain that takes events (the controlled
  character, the squad's AI, a follower, the test map's NPCs) hears it and nothing comes of it.
* **What it does** (play_alarm.rs, as for a call). The event joins the brain's queue with its personality entry's
  priority: `default` (through h_ff1e6600) **48 at 13 -> GOAL_INVESTIGATE**, with the quick goal
  QG_RESET_CAUTIOUS_IDLE_TIMER (the 4 s of perception +0.25, run before the start whatever it answers), and **52 at 9 ->
  INVESTIGATE_GUARD**, both one-shots; the guards' h_e1cd5297 both with INVESTIGATE_GUARD (13). The fight's 18,
  PATH_TOWARD_HOME's 20.19, GOAL_ALERT's 26 and a running call's goal (14.1-14.3) outrank both: **a brain fighting,
  walking back or already investigating a call drops a heard shot**. (A deathmatch bot passes over the noises of whom its hunt
  knows of: Reloaded's own, #951, [bots.md](bots.md), "What it hears of whom it knows of".) A shot it has an entry for and holds as its queue's
  front makes it say **e36f9a08** ("I hear gunfire", the handler's 48 case at 0x3df26, at the delivery, once a step in the
  demo: a grenade's re-posts, above; the speaker's chatter set decides: take07-09's Ugly said it at the first shot, the gate
  refused take07's and take09's later ones). GOAL_INVESTIGATE's start
  **refuses a point outside the home area** (take01: a shot 19.8 m off, Tex's point 21.5 m from the leash centre: heard, no
  goal, nothing moves for 26 s; take14: refused for Tex's own world point 9.9 and 10.0 m from the centre, taken at 7.8: the
  test reads the shooter's own point, not where he stands); INVESTIGATE_GUARD's has no such test (take15: a dash from the
  9.9 m point turned the Ugly). A brain still on its way to its home-point has its leash off (FUN_00023630: anywhere), so it
  investigates any shot it hears.
* **The turn** (GOAL_TURN, INVESTIGATE's first act and GUARD's whole). Corrected from #388's: its test (0x33d15, as
  FUN_000337f0's) reads the +0x1b4 object's vtable +0x30, **0x10fbf0: the aim frame char+0x5bc**, not the body. The AI
  update's FUN_00019ed0 turns that frame toward the steering (the place 10 m along the stored way) at the **view's rate:
  type+0x2d0 x char+0x7ec, 200 degrees a second for a squad type and 1.8 x the type's turn-rate for the rest** (0x17737: 162
  for the mutants' 90; `Sensor::view_rate`), and with the turn route at brain+0x684 set it moves the character **forward
  along the frame** (char+0x5e8 = (0, 0, -|dir|); `avoid::along_view`, `goals::go_turn`), whose body FUN_001195c0 turns
  after it at 400 degrees a second (#444: the step of 0x11d7fb is k x 400 x dt with k = clamp(delta x 2/pi, 0.4 x char+0x7ec,
  1), so **288 degrees a second with under 65 degrees to go, up to 400 at 90, 720 beyond 90**: take09's windows of exactly
  28.8 and 72.0 degrees per 100 ms; `avoid::body_turn`, which every enemy's body now takes, `enemies::steer`). So the walk
  bends round with the view and ends with it, the body a few degrees behind. When the feelers answer (the stage-1 branch,
  0x33d76) the update asks the steering again without them and stands that frame: the view goes on turning toward the plain
  way and the walk waits (`avoid::steer_without_feelers`, `Aim::Along`). A direction the character push made, in either call,
  ends the goal at once with no move asked (0x33dc6, 0x33da4, 0x33dad; `goals::go_turn`): a deathmatch bot's alone (#951,
  [bots.md](bots.md), "A look-around"). Not modelled: that end for anyone else, whose view the push turns off the way for as long
  as it acts, and FUN_00033b00's stand in a corridor. The takes: 161-173 degrees in **1.18-1.29 s** (take05's and take10-12's
  GUARD, take08's and take09's INVESTIGATE), 97 in 0.79 s (take07), 68 in 0.57 (take09's third shot), 13 in 0.10 (take14);
  take04's 171 in 0.86 s was the *body's* rows (it follows the move, #444's spec 2.4): from INVESTIGATE's first row to CLOSE's
  first BACKSTEP is 1.14 s; 1.4-1.8 m from where it stood, the body 6.5-15 degrees behind the aim at the end. The demo:
  **1.2-1.3 s** for 165-175, 1.4-1.6 m, the body 3-4 degrees off. No time limit (`TURN_LIMIT`, 5 s, is the demo's guard).
* **CLOSE** (INVESTIGATE's second act): its start asks for the point again (0x32ad5: the shooter's own point as it is
  then: take04's Tex teleported 50 m away during the turn and the Ugly set off east toward his new place), plans a route,
  runs it (mode 3, the pace near its end) and is done at its end; **then the brain's base goal takes up again where it
  stands** (IDLE_VARY's pop-restart: no look around, no walk home; the event is popped with the goal).
  **The turn's last frame commands no move** (#444: the update answers 2 at the facing test, 0x33d22, without FUN_000255d0 or
  FUN_0004d970, and INVESTIGATE_GUARD's update calls CLOSE's start in the same frame; CLOSE walks from the next, the idle gap
  of 0.10-0.24 s the takes show before the first step is not modelled), so CLOSE's first move has no steering direction behind
  it, FUN_00019af0 takes the route's first leg as it is, and FUN_001195c0's pick runs against the view the turn left: **a first
  leg 113.6 degrees or more behind the view backs the Ugly up** (BACKSTEP while the body is within 45 degrees of the view, then
  MOVE_LEFT_ / MOVE_RIGHT_BACK_SLOW at 0.8 x the walk) until the view has come round to within 66.4 degrees of the move, and
  the body then swings after it at 720 degrees a second and it walks forward (`Aim::Own`, `fallback::picked_mt`). take09's
  second shot and its wander: 0.52-0.56 s and 0.70-0.81 m, the plateau 1.70-1.73 m/s, forward at 66.0 degrees (71.1 the row
  before; 64.6 and 71.9 in the wander), the swing 120 degrees in 0.25 s; the demo (`BF_TURN_LOG`, the recipe in [test-hooks.md](test-hooks.md)): 0.6 s, 0.68 m, 1.67
  m/s, forward at 55.9 (66.7 the frame before), the swing 48 degrees a frame. take04's (Tex warped away, the first leg east,
  the view west): BACKSTEP one row, MOVE_RIGHT_BACK_SLOW 0.68 s, 0.72 m in all, then WALK; the demo backs the same way but for 1.2
  s (BACKSTEP, LEFT, BACKSTEP, RIGHT, as the move swings round its route's first entries: the route is the demo's own plan, see
  "The route's first point" below) and then runs. Where the first leg is within 47 degrees of the view (take09's first and
  third shots, take08) nothing backs. take08 (a blind
  Ugly, Tex 8 m east and still): the turn 1.18 s, CLOSE 1.70 s along the route (h_1144277c, h_19d1507d), the run from 0.16
  s in, the walk for its last 0.35 s, done 2.2 m short of Tex's point at (-65.86, 43.03), then IDLE_VARY standing there (goal
  11 in all 2.88 s; take07's 2.15 and take09's 3.02); the demo, staged the same: the same route, the run from 0.2 s, done
  1.53 s in at (-65.77, 42.99) (2.66 s in all), standing at (-65.44, 43.00).
* **INVESTIGATE_GUARD's memory** (brain+0x65c, corrected from #388's): its clock brain+0x658 **counts up** (take08: 1.19
  at the turn's end, 2.91 at CLOSE's, never set 999999 + the level's time), so the memory is read only within **1.0 s** of
  the last facing point: take09's second shot from the same spot, 8 s later and on nearly the same bearing (119 degrees
  against 111), turned the Ugly again. A start the draw refuses leaves the memory as it was (FUN_0003b750's restore:
  take13's GUARD that needed no turn kept none).

**The takes against the demo** (e23, the level-start Ugly h_eef1a370 put where the takes' 83302960 stood, the other
mutants made deaf and blind with the hooks below: the takes froze them; the recipes are in [test-hooks.md](test-hooks.md)):

| | the takes | the demo |
|---|---|---|
| the rule (take02 / 03: four listeners, one 60 m shot) | h 25 at 79.8 m, h 100 at 19.9 m heard; h 100 at 39.8, h 50 at 70.0 not; h 50 at 39.8 and 55.3 heard, 63.8 and 70.0 not | the same yes / no for each (78.4 / 18.3 / 38.5 / 70.0; 39.8 / 54.6 / 62.8 / 68.5 m on the demo's floors) |
| a shot 8 m behind (take04) | heard at 8.0 m, INVESTIGATE 0.10 s on, the turn 0.86 s (the body's rows; 1.14 s to CLOSE's first step), 1.6 m, CLOSE toward Tex's new place (the backing 0.78 s: BACKSTEP, MOVE_RIGHT_BACK_SLOW; then WALK), PATH_TOWARD_HOME at the leash edge 3.0 s into INVESTIGATE (gt 3.28 -> 6.28), home 2.05 m from the centre | heard at 8.3 m, INVESTIGATE the next frame (0.07 s), the turn 1.2 s, 1.6 m, CLOSE to h_1bd1478c (Tex's new point), the backing 1.2 s, PATH_TOWARD_HOME at the leash edge **1.86 s in (2.86 before #444)**, home 1.77 m from the centre (see take04's way home, under the table) |
| a dash 10 m behind (take05, take10) | heard at 10.4 m, GUARD (13, not 11), 1.2-1.3 s, 1.5-1.8 m, then IDLE_VARY where it stands; later posts at 15.2 m and farther not heard | heard at 12.9 m (Tex already dashing at the staging's warp), GUARD 1.2 s, 1.5 m, then standing; 18-27 m not heard |
| a shot outside the leash (take01) | heard at 19.8 m, nothing for 26 s | heard at 19.8 m, "refused, the point h_e4dbbaae is outside its home area", nothing for 27 s |
| the whole CLOSE (take08) | above | above |
| a grenade (take20) | the 9 to the Ugly alone (the blast's 50 m), its re-post from Tex at 80 m to listeners 56-67 m off, one bark at the delivery, then PURSUE 0.94 s, 1.7 m toward Tex | the 9 to the Ugly alone, 47.2 m off (the grenade rolled down the slope, 37 m out), its re-post from Tex at 80 m heard 2.4-64 m off, its 48 queued before its 9 and one bark, then GOAL_ALERT (Tex identified 2.4 m off) |

**take04's way home after #444.** The turn (1.3 s, the body 3 degrees off) and the backing's sequence are the game's;
PATH_TOWARD_HOME comes **1.1 s sooner** than the game's (the brain's goal start 1.86 s after the shot, INVESTIGATE's whole
life 3.0 s in the game). Read against the take's rows (its aim column was not logged, so the first reason is inferred):
(1) the game's Ugly began the turn with its **view ahead of its body** (the idle wander before the shot leaves it up to 45
degrees ahead; its first moves go at 77-80 degrees while the body is at 21, 50, 68, 78) and walked 1.2 m further west than
the demo's, so its CLOSE began at (-65.20, 48.12), 7.2 m from the leash centre, with 1.9 m to the leash edge (9.1-9.15 m),
where the demo's begins at (-64.09, 48.42), 8.35 m out, with 0.75 m to go; the demo's Ugly starts with its view on its body
(no wander, `Avoid::view`'s spawn value is the body's facing: a guess); (2) the game's CLOSE backs 0.78 s and then **walks**
(1.45 m/s over 1.07 s, the pace stays WALK until gt 7.26), where the demo's pace level reaches 3 (run) about 0.2 s into CLOSE:
the pace ramp, #434; (3) the idle gap before CLOSE's first step is not modelled. Runs with the Ugly put with its view 40, 60
and 77 degrees ahead of the body (PUT yaw -130, -150, -167) end the turn at 1.0, 0.9 and 0.8 s and reach the leash at
1.7-1.9 s all the same, so the view's start does not make up the difference alone. Main's 2.86 s was the wide loop's
accident: the Ugly circled the route's entries inside the leash for 1.5 s and left it by chance; the game's 3.0 s was a slow
walk, not a loop. The home it reaches is the game's (1.77 m from the centre; 2.05 m in the take).

**The level scripts hear it too** (#450, [event-filters.md](event-filters.md)): the brain's handler relays the messages it takes to
the event-triggers listening to its character (it leaves before the relay in a deathmatch and for a message a dormant brain's
filter refuses, 0x3dcf9 and 0x3dd28-0x3dd43: the demo models neither), and an event-trigger's filter (and a scripted goal's exit event) reads the
priorities of the events in the brain's personality: e23's hearing trigger (event 48, h_08267484) fires on the first heard shot
(48 at 13) and not on a footstep (52 at 9), and the tutorial's event156 (49 at 10) on any event at least that important.

**Not done, or a guess:** the look left and right (GUARD's states 0 and 1, never reached: take07-09's state byte reads only 0
and 2), (the cautious idle QG_RESET_CAUTIOUS_IDLE_TIMER starts, char+0x578 = 20 s of the motion set's `cautious-idle` through the idle
pick 0x116ea0, is modelled since #620: [idle-vary.md](idle-vary.md); a brain that hears, with no target, looks around), a missile's
blast (FUN_0004d490 at 75 m), an AI thrower's grenade, the goals a heard event draws that the demo doesn't run, struck out as
the draw goes on (GOAL_TURN, 112: h_fee60d0c's answer to 48 and 52, m14's placements; GOAL_FOLLOW_HOLD_BACK, 132: h_e9b4c523's,
the squad's follow personality's parent; GOAL_PURSUE, 10: the grenade's EVT_USER0, where the fight's pursuit stands in), the
turn made standing (FUN_00033b00) and its end by the character push, 47, 49, 50 and 51 (nothing in the game posts them, answers
§8). **Timing:** the game takes a footstep in the frame it is delivered and a shot 100 ms later (take07-12; why
isn't traced: a shot is posted from the weapon's update, a footstep from the AI update, which may come before the listener's);
the demo takes both at the listener's next step (one frame, 0.067 s at the capture's 15 fps). **Guesses:** the listener
order (the demo's list, for the in-place change), BF_TEST_* stagings for the takes' trainer edits.

**Differences left** (the tester's, against the takes):
* **The grenade's goal.** take20's unaware Ugly ran GOAL_PURSUE for 0.94 s (EVT_USER0's) and walked 1.7 m toward Tex. The demo's
  runs GOAL_ALERT and then a fight: the thrower the 9's ADD OBJ TO CONTACTS makes its contact is identified at once within
  15 m ([alert.md](alert.md), FUN_00054f90) and so posts EVT_FIRST_ENEMY_KNOWN (88, h_e399930f's GOAL_ALERT at 26), which
  outranks USER0's 17, and the demo strikes PURSUE out anyway. (Why take20's Ugly drew no ALERT isn't logged: its once-a-life
  post spent earlier in the snapshot is a guess.)
* **The idle gap after a turn.** The takes show 0.10-0.24 s between the turn's last frame and CLOSE's first step (take09:
  0.10, 0.16, 0.24 s before the BACKSTEP; part of take09's is the log clock standing still); the game's view holds still
  in it. The demo's CLOSE walks from the frame after the turn, and its view turns toward CLOSE's direction during the
  frames the walk stands. (Code question Q2 of #444's spec: the brain is idle one to three AI frames while CLOSE plans.)
* **The body when it stands** (FUN_00119fa0's follow of the view) is not modelled for the enemies (but for a body with no
  arm chain, the hounds', which turns its feet to its aim standing since #655: play.rs `stand_aim_yaw`): the demo's Ugly that
  stops keeps its last facing, where the game's body goes on toward its view (take09 shot 2's idle gap: the body 151.9 ->
  133.9 over 0.27 s while the aim held at 128.3 -> 114.1).
* **take09 shot 2's geometry meets a boulder in the demo's feelers** (the Ugly at (-72.12, 46.15), the way west) that the
  game's did not meet (its WALK ran on at 2.05 m/s to the turn's end): the demo's feelers answer for the last 0.3 s of the
  turn, which stands there, and for 0.3 s into CLOSE, which then walks off forward with no BACKSTEP (the turn is still
  1.2 s, the position at its end 0.45 m off). Shot 2's recipe in [test-hooks.md](test-hooks.md) runs with `BF_AVOID_OFF=1`
  and gets the game's turn and backing.
* **take04's way home** (above, under the table): the view's start and the pace ramp (#434).
* **The route's first point** is the demo's plan: take05 / 10's Ugly turned south toward a point the game's route code
  picked, the demo's turns north toward (-67.9, 46.6), the first point of its own route. A backing only appears where the
  demo's first leg lies behind the view as the game's does.
* **Who listens.** The controlled character isn't walked as a listener (its brain idles under a player and isn't in the
  list `deliver` walks, where the game's rule walks every character, the controlled one included), and the squad AI's shots
  never name a target to a friend (the squad's AI has no brain here, so `brain::target` gives none), where in the game a
  squad member's shot heard by a friend names the shooter's target.
