*Part of [nav/](README.md).*

## The script walks: a cutscene's 105 (#337)

`src/bin/play_script_walk.rs`, the fourth slice of #242. A script's USER_EVENT **105** (`105, 4, v0, v1,
v2, v3, n:point names`) sends a character along a list of world points: the openings' squads to their
places, m09_b's marine the length of the level to Chapter 3's spot, m01_a's feral, the e-missions'
briefings; 60 events in 18 scripts. Until #337 the demo walked them in straight lines at the event's
pace, a point "done" within a guessed 0.6 m and given up after a guessed 1 s without progress; since
#337 a 105 is **the brain's route walk on the event's points**, the squad's and the enemies' walk
([squad-on-routes.md](squad-on-routes.md), [enemies-on-routes.md](enemies-on-routes.md)) with the
event's route, pace and avoidance flag. The reading of the game is the analyst's
(`todo/m09-axe-doors/marine-answer.md` §1; the rows are in [code-map/cutscenes.md](../code-map/cutscenes.md):
0x171f7a, FUN_000182c0, FUN_00012680, FUN_00036010, FUN_001716e0, 0x1760b0, 0x1724f0, FUN_00018330);
this page says what the demo does with it and what was checked.

**What the game does**

* **The event** (0x171f7a): the character is handed to the script's movement (FUN_001294a0: char+0x834
  bits 0 and 1), the brain keeps v2 in its avoidance bits (FUN_001716e0) and v1 as the move mode
  (brain+0x460), and {the script's player, its interface, the record} at brain+0x49c.. (FUN_00171710)
  for the arrival. FUN_000182c0 then **copies the event's points into the brain's route** (brain+0x930:
  FUN_00012680 -> FUN_00058c50): no search runs, the first entry isn't dropped, the index is 0, and the
  brain's mode becomes 7. v0 would pause the script until the arrival and v3 is FUN_000120d0's; both are 0
  in all 60 events, so neither is modelled. v1 is 3 (run) in 41 events, 2 (walk) in 14, 4 (dash) in 3
  (m03_a_end) and 1 (creep) in 2 (the tutorial's vsquad_short); v2 is 1 in 56 and 0 in 4
  (m09_x_level_over).
* **The AI update** (FUN_0001afe0) runs its route steps in every mode, before the goal: the pace record's
  ramp (FUN_00058670), the catch-up to the own point (FUN_00041870 / FUN_00041ff0) and the **stuck rule**
  FUN_000426b0 (2.0 s without coming closer: a one-point walk ends where it stands, a longer one is
  planned again by the A* search to its last point, a third stuck at one own point puts the character on
  its route's current point, [squad-on-routes.md](squad-on-routes.md) "Stuck"). Mode 7 then calls the
  goal's update **FUN_00036010**: the route walked by FUN_00026d80 at **2.0 m** (a point's own radius
  h_e6564e8a when it has one over 0), the direction made by FUN_000255d0 (the AI's avoidance), the move by
  FUN_0004d970 at mode 0 = v1 with its fifth argument set, so FUN_0004d840 slows it near the route's end:
  **a walk within 3.2 m of the last point**, at most a run within 6.0 m.
* **The pace record** starts a brain at level 1, a stand, with its timer at 0.3 s (FUN_00058530) and
  climbs one level each time the timer runs out, its step 1.0 s outside the follow (FUN_00058670; the
  follow's 0.17 s belongs to brains in FOLLOW and WINGMAN, [steering.md](steering.md)), so **a fresh
  brain stands 0.3 s, walks 1.0 s and then moves at the event's mode**. m09_b's marine is one (spawned in
  the tick of his 105).
* **The speed**: while the world's cutscene bit is set (a script's 122, cleared by its 123) a character with
  an active brain moves by the clip's root displacement (FUN_0012cb40); once it clears, by its type's speeds
  (FUN_0012c6c0). m09_b's marine goes at the clip's 4.73 m/s to the 123 at 9.0 s and at the type's 5.5 m/s
  after it (marine-answer.md §1.4).
* **v2** is FUN_000255d0's character stage: it runs (the characters within 1.5 m and 90 degrees ahead push
  the direction) when v2 is 1 and is skipped when v2 is 0: FUN_001716e0 stores `v2 == 0` into bit 1 of
  brain+0x3c4, which FUN_000255d0 tests clear before that stage. (The code map's first reading had it the
  other way round; its FUN_001716e0 row is corrected.)
* **The arrival**: FUN_00026d80 has the route done within the radius of its last point; FUN_00036010 then
  calls the player kept at brain+0x49c (0x1760b0), which runs the event's end callback (0x1724f0 ->
  FUN_00018330: the brain's earlier mode back and the idle motion asked). That is the callback take01
  hit at e34's three arrivals. The script's end calls it for every walk still going, which then **stops
  where the character stands**.
* **A second 105 on a brain already in mode 7 changes nothing**: FUN_000182c0 leaves it alone (the hold
  is marked again, the route and the pace stay).
* **A 119's hold under a walk cuts it** (FUN_00129470 clears bit 1, FUN_00129530 switches the brain off).
  m09_x_intro's 119s (`119, 3, 1, 0, ..., 1, 0, 1`: v0 set, v1 clear) are such holds, 6.5, 8.0, 9.5 and
  10.0 s into the script, while its four 105 walks are still going.

**What the demo does**

* **The route** (`script_walk::begin`, `routes::copy`): at the walk's first step with the level's graph the
  event's points become the walker's entries as they are (the graph's point of that name, or a bare position
  for an object the script placed), `dest` the last point's for the stuck handling's re-plan. No search and
  no dropped first entry; no `Dest` is made for a bare position.
* **The frame** (`script_walk::step`, called from play.rs's squad loop for a held member and from
  `update_player` before `step_player` for the controlled character; no new system): the pace record's
  ramp (`routes::pace_ramp`), the avoidance's timers and, for v2 = 1, the characters near it
  (`routes::near`), the AI update's steps (`routes::ai_update`: the catch-up, the stuck handling, the
  one-point walk's end), the route walk at the arrival radius (`routes::step` with `nav::ARRIVE`, 2.0 m, a
  point's own radius over 0), then the move: for a character of a type of its own (`enemies::enemy`: the
  marine, the ferals) `goals::go` with the event's mode held to the pace level, for a squad
  type `stick` (`avoid::steer`, the pace near the end, the view turn and the move turn of
  [steering.md](steering.md)). The character's facing is its walk's (`face_yaw`), not a heading it had
  before.
* **The pace**: `fast_pace` is false for a brain with a 105's walk whatever command mode the demo keeps for
  it (a squad member's mode 7 isn't FOLLOW), so the record's step is 1.0 s and its distances 3.2 / 6.0 m.
  The record is the router's own, as it stands at the event: a character whose record hasn't climbed (a
  fresh spawn, the held members of an opening) starts with 0.3 s of standing and 1.0 s at a walk; one still
  up from the follow (e34's Flint, warped 19 m away at 19.9 s) goes at once. Mode 1 (creep) puts the stick
  at nothing: a stand (the game's 0.01).
* **The speed**: unchanged machinery: `speeds_of` returns none in a cutscene (the clip's root speed:
  play_speed.rs), the type's once the 123 has cleared the bit (play_enemies.rs `steer`).
* **The arrival** (`arrived`): the route done ends the walk where the character stands within the radius
  (the log says how far it is from its last point), its walk and route cleared, its motion stopped, held
  until the script lets go of it. `end_pass` (the 105 case) and `let_go` and the hand-over to the player
  call `script_walk::stop`: the walk ends where the character stands, as before #337.
* **A second 105** on a character that still walks doesn't replace the walk (`Walk::is_empty` in
  `walk_105`); the log says so.
* **Not modelled**: v0's pause and the brain's mode back at the arrival (no 105 has v0; the demo's hold
  already stands the character), FUN_00036010's look at a point's object (FUN_0001fdd0), a 119's hold
  cutting a walk (below), jump points (below), mode 1 against footage.

**Hooks.** `BF_SCRIPT_LOG=1` (play_script.rs) prints each 105 (its pace, from where, how far its last
point is) and, from `script_walk`, "<name>'s walk is done at (x, y, z), d m from its last point"; the end
pass says "its walk is cut where it stands, d m short of its last point". `BF_ROUTE_LOG=1` logs the route
("route (a 105's points) from ... : n entries"), the points reached, the stuck handling and the detours
as for the squad's walks. `BF_GAIT_LOG=1` prints each walker's motion, speed and place every frame,
**the marine and the ferals included** (a 105 walker is a route walker: `walks_routes`). With
`BF_CAPTURE_EARLY=1` the frames 0-7 are all at sim time 0 and frame n is at (n - 7) / 15 s from then on
(find the frame of a script time from `BF_MOVE_LOG=frame` or `BF_GAIT_LOG`, not as n / 15).

**Verified** (2026-12-05, branch against main b918e84 built to `bf_main/bf_play_b918e84.exe`; the take
numbers are from `todo/232-campaign-cutscenes`)

* **m09_b startup, the marine** (`BF_MAP=m09_b BF_CAPTURE_EARLY=1 BF_SCRIPT_LOG=1 BF_ROUTE_LOG=1
  BF_GAIT_LOG=1 BF_CAPTURE_FRAMES=200`): the route is the seven event points in the event's order
  (wpoint14 ... wpoint2108, alert_point1), reached at 3.93, 5.13, 6.00, 7.73 and 8.93 s, alert_point1
  (-395.3, 120.3) within 2.0 m at **10.73 s**; he stands at (-396.87, 120.89), **1.7 m short of
  alert_point1** from about 11.0 s (the take: 1.6-2.5 m in front of B1's plane, stopped upright from
  11.16 s; main ran on to 0.3 m of the point and stopped at 10.33 s, about a second early). At 10.13 s he is
  4.6 m short of the point (marine-answer.md's reading of the game: about 5.9 m; main 1.6 m). His speed is
  4.73 m/s (the clip's root) to 9.0 s, then 5.5 (the type's run), as the analysis has the game's. Against the
  take he still stops about 0.3-0.5 s early (the red fade from 11.0 s hides the end in both, so it isn't
  tighter than that). The four squad members' walks (7 m each, run) end at 3.07-3.27 s, 0.9-1.0 m from
  their points (main: 1.4-1.8 s).
* **m09_a's opening** (acceptance 2; the level's start, no hooks, `BF_SCRIPT_LOG=1`): **no walk stalls in
  either build**. Main's four are done at 17.33 (Tex), 18.47 (Hawk), 18.73 (Brutus) and 20.00 s (Flint);
  the branch's at 18.20, 19.60 and 19.60 s, Tex, Brutus and Hawk within 2.0 m of their points, and Flint,
  who sets off at 15.33 s 20.6 m away, cut by the script's end at 20.07 s 4.0 m short (the stand and the
  walk's start cost him about two seconds). The old note in
  cutscenes.md ("two of its four 105 walks are given up stuck, 13.4 and 16.1 m short") no longer holds on
  main either, whose log has no stuck line for it.
* **e34's opening against take01's arrivals** (`BF_MAP=e34`, the opening's own start): the branch's
  walks end at 21.40 s (Brutus), 21.47 (Hawk), 22.73 (Flint) and 22.93 (Tex), 0.9-1.0 m from their
  points (the points' own radius: 1.0 m); main's at 21.53, 21.60, 22.87 and 23.00 s. Take01's callbacks
  (the script's clock) are Brutus 21.80, Hawk 22.46 and Tex 23.09 s, Flint cut by the stop. So the
  arrivals are 0.4, 1.0 and 0.2 s early (main 0.3, 0.9 and 0.1; Hawk's second is the largest and its
  cause isn't traced), and the **places they stand at are the game's to 0.1 m**:
  Tex (-83.3, -82.8) against the tap's (-83.4, -82.8), Brutus (-87.1, -84.1) against (-87.2, -84.2),
  Hawk (-89.4, -87.9) against (-89.5, -87.8).
* **m09_x_intro against take03** (`BF_MAP=m09_x`, the level's own start, `BF_CAPTURE_EARLY=1`; the
  take's video second is v = 15.71 + 1.04 x script second): the four arrive at 6.93 / 8.87 / 9.87 / 11.80 s (Tex, Brutus,
  Flint, Hawk; main 6.00 / 8.07 / 9.00 / 9.73) within 1.9-2.0 m of their last points. The game's 119 holds at
  6.5 / 8.0 / 9.5 / 10.0 s cut its four walks (take03 shows Brutus about 4.9 m and Hawk about 3.6 m
  short of their last points when they stand), which the demo doesn't do. On the way, Tex's blob in the take
  and the demo's feet log put the branch's Tex 0.5-0.8 s behind the take's at the same places (main's came
  in about 1.5 s ahead of it, cutscenes.md); the gap is the run speed below.
* **The other scripts** (acceptance 3; each with `BF_SCRIPT=<name>,1 BF_MAP=<map> BF_SCRIPT_LOG=1
  BF_ROUTE_LOG=1 BF_CAPTURE_EARLY=1`, 420 frames, against main): m09_c_startup's four runners (4 m)
  stand 0.9-1.0 m from their points at 28.2-28.7 s (main 27.0-27.7); e06_to_e10_briefing's two ferals
  (11-14 m) arrive at 7.5 and 8.0 s, 0.8 m from their points (main 7.8, 8.5); m09_x_level_over (v2 = 0,
  25-31 m) arrive at 6.07-7.73 s within 1.9-2.0 m (main 5.5-7.0); m09_b_zone_out's four (20 m): Hawk
  is done at 7.60 s and the other three are cut by the script's end at 8.33 s 0.9-2.6 m short (main's four
  were done at 6.2-7.2 s; the harness starts the script twice in both builds, the first run cut at 2.33 s,
  so these are the second's times); e05_start's two (3-4 m) are done at 12.33 and 14.93 s (main 10.87,
  15.47), e16_startup's four (2-3 m) at 2.47-5.53 s (main 2.60-5.73), e23_startup's three at 8.67-9.60 s
  and Flint (4.8 m) is cut 2.6 m short by the end at 10.20 s (main had him done at 9.87); E01_Startup's
  Tex and Brutus (9 and 10 m) begin 1.5 and 0.8 s before the script ends and are cut 7.1 and 9.2 m short
  (main 6.8 and 9.1); the tutorial's vsquad_short names marines that aren't in the world ("not in the
  world: nothing", as in main, so mode 1 isn't exercised); m09_b_marine_success's two runners (32-36 m)
  are cut by its end at 11.0 s while running. **m09_A_levelover, run from the level's start** (the squad
  isn't where the game's script finds it): the four stop at the door step of door_point8 -> door_point9
  ("the corridor between them blocked": the door is shut in that run) until the script's end; main gave
  them up at the same door.
* **Regression against main, 90 frames each, 0 frames different** (`python tools/capture_diff.py frames`):
  `BF_MAP=tutorial` (the default start); `BF_MAP=sdm_e34 BF_TEST_GOTO=0,0,0,-20 BF_TEST_FIRE=1`;
  `BF_MAP=e34 BF_TEST_GOTO=-53.56,30.81,-40,20` (e34 after its opening). Unit tests: `cargo test` (the
  walk's seven in play_script_walk.rs and play_script.rs's two walk tests, changed to the new walk: 124 lib
  and 615 bf_play tests pass).

**Not done, and what is only a reading**

* **The 0.3 s stand is a reading** (FUN_00058530's timer, the brain being new at the 105), checked
  against the marine only through the analyst's arithmetic (marine-answer.md §1.4: the start accounts for
  about 4.2 m of his 4.3 m lag at 10.13 s; the demo's marine is 1.3 m from the game's by that reading). A
  squad member whose brain has run before may start the walk from the level its pace record has kept; the
  demo's members start from the record's own state at the 105 (a stand, for the held ones of the
  openings).
* **A 119 hold cuts a walk, which the demo doesn't do.** Adding it to `flags_119` is one call
  (`script_walk::stop`), but the demo's runners are slower than the game's (below), so cutting m09_x_intro's
  walks at the game's times would leave Hawk and Flint much farther short than the take's 3.6 m.
* **The cutscene run speed.** take03 has the four squad members running at 6.2-6.9 m/s (one stretch near
  8) where the demo's clip root is 4.8; the marine, who isn't a squad type, matches the root. The numbers
  fit the squad type's speeds x 0.8 (a run 6.24, a dash 6.8), or the root x the follow record's 1.25
  (FUN_00048270's factor into char+0x720, FUN_0012cb40's cutscene branch), or the dash clip. Which is
  open: a question for the code (FUN_0012cb40, FUN_0012cd10's caller, whether the cutscene bit really
  switches the move to the root for a squad member) and a shot.
* **Jump points.** The jump steps (FUN_00026520 / FUN_000267b0) aren't in the demo's routes
  ([not-done.md](not-done.md)), and m03_a_end's four walks (mode 4) run through jump_down_point2 and
  jump_dest_point1: three stall at the ledge and end where they stand after the stuck rule's 2 s (10.6, 12.9
  and 7.7 m from their last points, as main's did), and Tex's detour finds no route over it, so he is cut
  12.7 m short at the script's end, where main's straight walk had carried him on to his last point (by
  giving the ledge up and walking over it).
* Mode 1 (creep) as a stand is the reading of FUN_0004d970 (the stick at 0.01); its two events name
  marines that aren't in the world, so no footage or run shows it.
