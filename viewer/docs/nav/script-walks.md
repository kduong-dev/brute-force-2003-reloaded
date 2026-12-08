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
  an active brain moves by **the clip's root displacement times char+0x720** (FUN_0012cb40's scripted branch,
  0x12cc47-0x12cc94: x and z, no type speeds, no squad 0.8, no FUN_0012c6c0, so the clip plays at rate 1
  and its feet slide a quarter faster at 1.25); once the bit clears, by its type's speeds (FUN_0012c6c0).
  m09_b's marine goes at the clip's 4.73 m/s to the 123 at 9.0 s and at the type's 5.5 m/s after it
  (marine-answer.md §1.4). **char+0x720** is FUN_00048270's, which the AI update runs after the goal in every
  brain mode, mode 7 included (0x1b3cd): for a squad brain the follow's speed record, 1.25 and on (the
  follow, FUN_00020b10, sets it every update; the 105 changes the brain's mode, not its goal, so the record
  stays as the follow left it) at a pace level above a walk, 1.0 at a stand, a walk and within 3.2 m of the
  route's end; 1.0 for the character a player controls (FUN_00018150 puts its record off) and for a brain that
  isn't a squad's. The game's test for that is the squad-brain bit, brain+0x3c4 bit 8, which FUN_00016ff0 sets
  for a type with h_e78efbb2: the record's enable byte is set only in FUN_00017b60's squad branch, so the
  ferals and the colonists keep the movement reset's 1.0, while the confed marines of e01, e05, m01_a and the
  tutorial (h_e78efbb2 true) are squad brains. The demo's stand-in is a type of its own (`enemies::enemy`),
  which gives those marines 1.0. So an AI squad member runs a 105 at 1.25 x its clip's
  root (Tex 6.0 m/s of a 4.81 root) and the player's character at 1.0 (take03's m09_x_intro; m09_a's squad,
  "Verified (#499)").
* **v2** is FUN_000255d0's character stage: it runs (the characters within 1.5 m and 90 degrees ahead push
  the direction) when v2 is 1 and is skipped when v2 is 0: FUN_001716e0 stores `v2 == 0` into bit 1 of
  brain+0x3c4, which FUN_000255d0 tests clear before that stage. (The code map's first reading had it the
  other way round; its FUN_001716e0 row is corrected.)
* **The arrival**: FUN_00026d80 has the route done within the radius of its last point; FUN_00036010 then
  calls the player kept at brain+0x49c (0x1760b0), which runs the event's end callback (0x1724f0 ->
  FUN_00018330: the brain's earlier mode back and the idle motion asked). That is the callback take01
  hit at e34's three arrivals. The script's end calls it for every walk still going, which then **stops
  where the character stands**.
* **A second 105 on a brain already in mode 7**: 0x171f7a still runs everything except FUN_000182c0's
  copy of the route (which leaves a brain already in mode 7 alone): FUN_000120d0 (v3), FUN_001716e0 (v2),
  v1's store at brain+0x460, FUN_001294a0 / FUN_00174dc0 and a new callback triple (FUN_00171710) all happen
  again; the route and the pace record stay. No script of the data sends one (every character of every run
  below gets one 105 per script run), so what the demo does with it (below) is unreached.
* **A 119's hold under a walk cuts it** (#500: the 119 handler 0x17206d tests `(v0 && !v1) || (v9 && !v10)`
  and calls FUN_00129470, which clears char+0x834 bit 1 that the 105 set; FUN_00129530 then switches the
  brain off). m09_x_intro's 119s (`119, 3, 1, 0, ..., 1, 0, 1`: v0 set, v1 clear) are such holds, 6.5, 8.0, 9.5 and
  10.0 s into the script; m09_x_level_over's four (5.008-5.038 s, v9 without v10), m09_b_zone_out's four
  (5.0 s) and m01_a_intro's feral (his 105 at 18.839 s, a hold at 28.354 s) come after their 105s too, so
  **13 of the 60 walks, in four scripts**, are behind such a hold (the tutorial's V-squad has two holds after
  two 105s as well, but those 105s come before their marines exist and are lost), and the ones still going when
  it comes are cut: in m09_x_intro Brutus's (8.0 s) and Hawk's (10.0 s), since Tex and Flint have arrived by
  their holds (6.5 and 9.5 s: the callbacks at 5.771 and 8.624 s), and the feral's walk is done long before his
  (the demo's at 27.13 s). What a hold does:
  FUN_00129530 clears brain+0x14 bit 1 and calls the brain's off method 0x1a390 (the move it asked zeroed, the
  character's command 0 = MT_IDLE); the brain loop then runs the off update 0x1a220 in place of the AI update,
  so nothing steps the route, and FUN_0012cb40 moves a brain-off character by **zero** (0x12ccbe in scripted
  play, 0x12cb74 outside it, m09_x_level_over's case with no 122). The body stops where it is; the legs'
  clips fade to the idle's. The brain keeps its mode 7 and its route. A 119 with v0 and v1 (m09_x_intro's
  12.0 s) hands the character to the script's movement and the brain back on (FUN_001294a0): it doesn't cut.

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
* **The speed** (#499): `speeds_of` returns none in a cutscene, so the character moves by its clip's root, and
  `step_player`'s root step multiplies it by `speed::cutscene_factor`, `Player::speed_boost` (char+0x720) for
  every character but the controlled one; the type's speeds once the 123 has cleared the bit
  (play_enemies.rs `steer`; a squad type at 0.8 x its speed x the factor, as the AI's run). The walk sets
  the factor each frame after its move (`speed_factor`: `speed::record_boost` of the pace level, `Follow::record`
  and the feelers' timer, 1.0 for the controlled character and for a type of its own: the stand-in for a brain that
  isn't a squad's, above), `stop` and a hand-over
  (`orders::taken`: the record off, as FUN_00018150) put it back to 1.0. **Where the demo's order differs**
  from the game's (`follow_ran`): the game's brain loop runs before its script manager in a world update
  (FUN_000d9770 at 0xd9b4f, FUN_00174270 at 0xd9d18), so a squad member's follow has had an update, and set
  its record, before the first script event that reaches it, where the demo's frame runs the script first and
  its 0.0 119s of m09_a and m09_x_intro hold the members before the follow ever ran. A squad member (in FOLLOW
  or WINGMAN) whose follow hasn't run when its walk begins is given the record that first update leaves, 1.25
  and on (the log says so: "its follow hasn't run before the script took it").
* **The arrival** (`arrived`): the route done ends the walk where the character stands within the radius
  (the log says how far it is from its last point), its walk and route cleared, its motion stopped, held
  until the script lets go of it. `end_pass` (the 105 case) and `let_go` and the hand-over to the player
  call `script_walk::stop`: the walk ends where the character stands, as before #337.
* **The cut** (`script_walk::cut`, #500, called by `flags_119` for a 119 that holds by the handler's own test,
  `(v0 && !v1) || (v9 && !v10)`; a hand-over, v0 with v1, doesn't call it): a character with a walk under
  way has it ended where it stands, as `arrived` ends one but with **no arrival** (the walk's end callback is
  the script's end pass, which finds no walk and logs "its walk was done"): `stop` (the walk, the route's walker
  and destination, the avoidance, the brain's walk), the stick, the move asked and the gait put to idle,
  the facing kept. The demo moves a character by its clips' root motion, and the run it was in would fade
  out over `FADE` = 0.2 s with its root still moving the body, about half a stride (0.45-0.6 m) where the game
  moves it not at all; so `cut` marks every clip the character is playing `in_place` (play.rs `Layer::in_place`:
  its root moving nothing, which a 104's clip has too; `script` stays that 104's own clip, for its easing) and the
  body stops dead as the game's does, the legs blending to the idle over the fade. A clip asked for again as the
  top layer (a cut and a release in the same frame) gets its root back (`Layer::wanted_again`). A hold on a
  character without a walk (one that arrived, or is standing in its 0.0 hold) does nothing here, and neither does
  a 119 that holds and releases at once (`flags_119`: the release comes last and the brain is back on in its
  mode 7; no 119 of the data does both). The log: "119: held; its 105 walk is cut where it stands at (x, y, z), d m
  short of its last point" (BF_SCRIPT_LOG=1).
* **A second 105** on a character that still walks leaves the first walk as it is, route, mode and v2
  (`Walk::is_empty` in `walk_105`; the log says so): the demo's choice, not the game's (above), and
  unreachable in the data.
* **The stopgap for jump points: the demo's own, not the game's** (`Lines`, `begin`, `straight`). A route
  with a point of kind 0x1a, 0x1b or 0x1c in it (m03_a_end's four: jump_down_point2 and the jump_dest
  points) is not copied into the router: the points are walked in straight lines as the demo walked every
  105 before #337 (a point reached within 0.6 m in the plane, given up after 1 s without coming 0.1 m
  closer, the last one ends the walk). Where it comes from: the game walks off the ledge at a 0x1b point
  whose next is a 0x1c one (FUN_000267b0 sets brain+0x3c4 bit 12, the hinters let through) and the demo has
  no such pass, and holds an AI-steered walker at a ledge (play.rs `ledge_ahead`); the route walk left
  m03_a_end's Tex standing 1.6 m from jump_dest_point1, which hangs 2 m over where he came down, never
  within the corner rule's 0.6 m of it, cut 12.7 m short at the script's end (the stuck rule's detour found
  nothing: the next entry is the destination itself, the point named twice, so it was taken out of its own
  search), and the other three stalled at the edge. With the stopgap m03_a_end's four are main's walks (the
  same stalls at 5.4, 6.4, 6.6, 7.6, 8.13 and 9.13 s, Tex done at (-111.5, 35.1, 130.6) at 11.07 s,
  0.5 m from his last point; main 11.13 s). The same stopgap takes over a 105 walk whose stuck handling's
  detour finds no route (`straight`, from `routes::stuck`): the rest of its points in straight lines
  instead of the re-route. **It goes when the ledge pass does** (a follow-up ticket: the 0x1b -> 0x1c
  pass, FUN_00026520 / FUN_000267b0, and `ledge_ahead`).
* **Not modelled**: v0's pause and the brain's mode back at the arrival (no 105 has v0; the demo's hold
  already stands the character), FUN_00036010's look at a point's object (FUN_0001fdd0), the resume of a
  cut walk by a later 119 with v0 and v1 (below), the ledge pass (below), mode 1 against footage; a fresh brain's first 0.3 s
  without the push (FUN_00016ff0 sets brain+0x3c4 bit 1 with a timer the AI update clears at 0x1b15c
  unless bit 2, only FUN_001716e0's, is set), which no script of the data rests on.
* **Small choices**: v1 outside 1-4 is a walk (the game keeps brain+0x460, which init sets to 3; no event
  has one). A pending goal reset (`Router::stale`, set at every hand-over) is carried out as the walk
  begins, and the router's stop position (brain+0x1b4) is cleared then: the game zeroes it every AI step
  (0x1b2c5-0x1b2d1). The stuck rule's guard push (FUN_00042620) is skipped for a 105 walker: it is a
  goal, which a brain in mode 7 doesn't run. The walker's view pitch is 0 as the squad's walk's (not
  checked against footage). `stop` drops the walker without `Walker::reset`, which only leaves a
  `DESTINATION` bit nothing reads.

**Hooks.** `BF_SCRIPT_LOG=1` (play_script.rs) prints each 105 (its pace, from where, how far its last
point is) and, from `script_walk`, "<name>'s walk is done at (x, y, z), d m from its last point"; the end
pass says "its walk is cut where it stands, d m short of its last point", and a 119 whose hold cuts a walk
(#500) says "119: held; its 105 walk is cut where it stands at (x, y, z), d m short of its last point"
(after that the end pass finds no walk and says "its walk was done"). `BF_ROUTE_LOG=1` logs the route
("route (a 105's points) from ... : n entries"), the points reached, the stuck handling and the detours
as for the squad's walks. `BF_GAIT_LOG=1` prints each walker's motion, speed and place every frame,
**the marine and the ferals included** (a 105 walker is a route walker: `walks_routes`), and since #499 its
speed factor char+0x720 at the end of the line ("char+0x720 1.25"). With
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
  their points (main: 1.4-1.8 s). Since #488 B1's damage spheres hurt him from 10.6 s (the weak ball alone, and
  he stands through it): [the damage sphere](../triggers/the-damage-sphere.md), "Verified (#488)".
* **m09_a's opening** (acceptance 2; the level's start, no hooks, `BF_SCRIPT_LOG=1`): **no walk stalls in
  either build**. Main's four are done at 17.33 (Tex), 18.47 (Hawk), 18.73 (Brutus) and 20.00 s (Flint);
  the branch's at 18.20, 19.60 and 19.60 s, Tex, Brutus and Hawk within 2.0 m of their points, and Flint,
  who sets off at 15.33 s 20.6 m away, cut by the script's end at 20.07 s 4.0 m short (the stand and the
  walk's start cost him about two seconds; #499's speed brings him to 2.2 m short, below). The old note in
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
  6.5 / 8.0 / 9.5 / 10.0 s cut its walks that are still going (take03 shows Brutus about 4.9 m and Hawk
  about 3.6 m short of their last points when they stand), which the demo didn't do then; **since #500 it
  does**, to Brutus's and Hawk's (Tex and Flint have arrived by their holds): "Verified (#500)", below. On the way, Tex's blob in the take
  and the demo's feet log put the branch's Tex 0.5-0.8 s behind the take's at the same places (main's came
  in about 1.5 s ahead of it, cutscenes.md); the gap was the run speed (closed by #499, below).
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
  them up at the same door. **The fix round's check** (13 scripts, the same hooks, the walks' lines
  of the log: routes, reached, stuck, done and cut, the search's microseconds aside): all of them are
  line for line the first build of the branch's, but m03_a_end's, which is the stopgap's below.
* **m03_a_end** (`BF_MAP=m03_a BF_SCRIPT=m03_a_end,1 BF_CAPTURE_EARLY=1`, 330 frames, against main): the
  stopgap logs the four routes' jump points at 1.13 s; the walks end as main's (Hawk 6.40, Flint 7.60,
  Brutus 9.13 s, 10.6 / 13.1 / 7.8 m short; Tex done at 11.07 s against main's 11.13, 0.5 m from his last
  point), and the lower shot at 11.1 s shows him arriving as main's does. The controlled character's walk
  now starts in the event's own frame (it is stepped in `update_player`, after the script's update, where
  `read_input` stepped it before), one frame (0.067 s) earlier than main's, which is the 0.06 s; 223 of the
  330 frames differ from main's, by 0.13 mean at most (the LOADING cover's frames 208-213, 0.18, apart),
  Tex's start a frame ahead.
* **A pending goal reset** (the review's blocker: control handed to Flint at 1 s, then the script at 3 s:
  `BF_MAP=m09_x BF_TEST_SELECT=1,1 BF_SCRIPT=m09_x_level_over,3 BF_SCRIPT_LOG=1 BF_ROUTE_LOG=1
  BF_CAPTURE_EARLY=1`, 240 frames). The first build of the branch has "flint: route (a 105's points) ...
  7 entries" and, in the same frame at 3.40 s, "flint's walk is done at (-296.6, 20.0, 263.2), 31.0 m
  from its last point": the controlled character's walk dropped at its first step, so he stands the whole
  cutscene. Now the same frame has "flint: reached h_ed6e2463 ... within 1.0 m", no done line, and the
  script's restart at 3.93 s finds the walk under way ("its walk is cut where it stands, 30.4 m short of its
  last point"); the second run of the script, where the flag was long consumed, is the same in both. The
  unit test `a_pending_goal_reset_doesnt_end_the_walk` fails without the fix.
* **Regression against main, 90 frames each, 0 frames different** (`python tools/capture_diff.py frames`):
  `BF_MAP=tutorial` (the default start); `BF_MAP=sdm_e34 BF_TEST_GOTO=0,0,0,-20 BF_TEST_FIRE=1`;
  `BF_MAP=e34 BF_TEST_GOTO=-53.56,30.81,-40,20` (e34 after its opening). Unit tests: `cargo test` (the
  walk's twelve in play_script_walk.rs and play_script.rs's two walk tests, changed to the new walk: 124
  lib and 620 bf_play tests pass).

**Verified (#499: the squad's cutscene run speed)** (2026-12-06, the branch against main cf6a157 built to
`bf_main/bf_play_cf6a157.exe`; the logs at 60 fps, `BF_CAPTURE_FPS=60 BF_CAPTURE_EVERY=10000
BF_CAPTURE_EARLY=1 BF_SCRIPT_LOG=1 BF_GAIT_LOG=1`, **`BF_CHARACTER=brutus` where the take's player is Brutus**:
with Tex controlled, Tex runs at 1.0 and Brutus at 1.25, the game's rule and not take03; the script's time is
the sim time plus about 0.03 s)

* **m09_x_intro against take03's callbacks** (`BF_MAP=m09_x BF_CHARACTER=brutus`, the game's script log:
  Tex's 105 at 0.1 s and its callback at 5.771 s, Flint's at 2.0 s and 8.624 s): the demo's walks are done
  5.85 s (Tex) and 6.80 s (Flint) after their 105s, the game's 5.671 and 6.618 s: **0.18 s late each** (at 15 fps
  0.13 and 0.12 s); main's were 1.13 and 1.31 s late (6.80 and 7.93 s). The run speeds are the clips' roots
  x 1.25: Tex 5.99 m/s (root 4.81), Flint 5.42 (4.35), Hawk 6.14 (5.03), the factor 1.0 and the root for
  Brutus, the player. Brutus and Hawk are cut by the game's 119 holds at 8.0 and 10.0 s (the demo does
  that since #500, below), so no callback of theirs to compare. **The 0.0 119s hold Tex, Flint and Hawk in the
  demo** (the spawns' acts run before the script in the demo's frame; the game's miss them, "no hit" in
  take03's events), so their follow never ran and their record was none: the log's "its follow hasn't run
  before the script took it" is `follow_ran` giving them the first update's record, 1.25 and on; without it
  the factor stayed at 1.0. Frames at script seconds 3.5-7.5 against take03's (video v = 15.71 + 1.0403 x
  script second): at 4.3, 4.6 and 4.9 s the branch's Tex comes toward the camera as the take's does (a stride
  or less behind it at 4.3 s, the 0.18 s), where main's is still at mid distance at 4.9 s.
* **m09_a's opening against the game's runs** (`todo/m09-axe-doors` take03 / log04 / log05, the level's own
  start, `BF_CHARACTER=brutus`): the game's squad runs at Tex 5.9, Flint 5.4, Hawk 6.1 m/s and Brutus, the
  player, 4.5, and its walks end about 2.0 m short, at 17.67 (Tex), 19.24 (Hawk), 19.59 (Brutus) and 20.09 s
  (Flint). The demo: 6.04, 5.44, 6.30 and 4.55 m/s, within 2.1 m of the points at 17.63, 19.13, 19.50 and
  20.15 s (done at 17.70, 19.20 and 19.55 s; main 18.22, 19.53 and 19.55). **Flint's gap**: main cut him 4.4
  m short at the script's end (20.07 s); now he is 2.2 m short at it, the game's arrival being 2.0-2.08 m
  from the point at 20.09 s, so he reaches his point: the missing quarter of his speed was the gap. The
  demo's walks begin to move 0.29-0.33 s after the event and reach the run 1.37-1.39 s after it (the game's
  first move 0.41-0.55 s, not changed here).
* **m09_b startup** (`BF_MAP=m09_b BF_CHARACTER=brutus`): the four squad walks (one point, 6.5-7.8 m) are done
  at 3.03 (Flint), 3.05 (Hawk), 3.20 (Tex) and 3.23 s (Brutus), main's 3.13, 3.13, 3.27 and 3.23: the three the AI
  runs 0.07-0.10 s sooner, Brutus unchanged. The game's callbacks are 3.098 (Flint), 3.198 (Tex), 3.298
  (Brutus) and 3.398 s (Hawk), spaced exactly 0.1 s, which no arrival times would be; the demo's four are
  within 0.1 s of them but Hawk's, 0.3 s earlier (0.25 in main). The marine is the same (done at 10.70 s).
* **e34, m01_a, m03_a_end: as #337 left them.** e34's opening (`BF_MAP=e34 BF_CHARACTER=brutus`, 28 s) and
  m01_a's (`BF_MAP=m01_a`, 45 s): every line of the script, route and gait logs, every character's, is
  identical to main's (the search's microseconds and the new column aside). m03_a_end (`BF_MAP=m03_a
  BF_SCRIPT=m03_a_end,1`, 330 frames): the walks' lines are identical, and 326 of the 330 frames; the four
  that differ (208, 209, 210, 212 / 213) are the LOADING cover's spinner, which differs the same way between two
  runs of main.
* **The other scripts** (`BF_SCRIPT=<name>,1`, against main): m09_c_startup, e16_startup, e05_start, e23_startup,
  e06_to_e10_briefing and E01_Startup have the same lines as main (their runs are short, or the ferals': no
  factor). m09_b_zone_out (the second run, Tex controlled): Hawk is done at 7.07 s (main 7.72), Flint at 7.58 (8.35),
  Tex is cut 1.2 m short as in main, Brutus 4.7 m short (4.0). m09_x_level_over (outside a cutscene: below).
  m09_A_levelover from the level's start (the squad isn't where its script finds it): the same stall at the
  shut door in both, in another order. No take of these.
* **m09_x_level_over, outside a cutscene** (`BF_MAP=m09_x BF_SCRIPT=m09_x_level_over,3`, Tex controlled; no
  122, so the type's speeds move them): Brutus is done at 8.12 s (main 8.82), Hawk 8.23 (8.68), Flint is cut
  16.2 m short as in main, and **Tex, the controlled character the script holds, 8.92 s (main 8.10)**: a held
  character is moved through FUN_0012cb40 like the AI's, 0.8 x the type's run, FUN_0012cd10 using the stick's
  speed (FUN_0012c6c0) only while the player's controller is on, which a script's hold switches off
  (FUN_00174cd0, FUN_00129530). Read from the code, unfilmed.
* **Regression against main, 90 frames each, 0 frames different**: `BF_MAP=tutorial` (the default start);
  `BF_MAP=sdm_e34 BF_TEST_GOTO=0,0,0,-20 BF_TEST_FIRE=1`; `BF_MAP=e34 BF_TEST_GOTO=-53.56,30.81,-40,20`.
  `cargo test`: 127 lib and 633 bf_play tests pass, six new (`a_squad_walker_runs_at_the_follows_record`,
  `the_controlled_the_types_of_their_own_and_a_record_off_have_no_factor`,
  `a_member_taken_before_its_follow_ran_has_the_first_updates_record`, `a_walk_takes_only_a_record_of_one_or_less`,
  `a_cutscene_moves_an_ai_character_by_its_factor`, `the_follow_has_run_once_started_and_not_after_a_restart`).

**Verified (#500: a 119's hold cuts the walk)** (2026-12-06, the branch against main 494f291 built to
`bf_main/bf_play_494f291.exe`; `BF_SCRIPT_LOG=1 BF_ROUTE_LOG=1 BF_GAIT_LOG=1`, `BF_CHARACTER=brutus` for
m09_x_intro as in take03. **Hawk's cut shows only at 60 fps**, `BF_CAPTURE_FPS=60 BF_CAPTURE_EVERY=10000` or
live, the second bullet: take its numbers from there, and use the default 15 fps for pictures of Brutus's)

* **m09_x_intro against take03's tap** (`BF_MAP=m09_x BF_CHARACTER=brutus BF_CAPTURE_FPS=60 BF_CAPTURE_EVERY=10000
  BF_CAPTURE_EARLY=1 BF_CAPTURE_FRAMES=900`; the script log
  `todo/232-campaign-cutscenes/take03-m09x-intro-and-m09b-startup.script.log` has the character's place at each
  event's hit): the 8.0 s hold finds Brutus at (94.4, -97.1), **5.05 m short of wpoint481** (94.02, -92.06),
  and the 10.0 s hold finds Hawk at (94.4, -101.6), **4.32 m short of wpoint1001** (98.61, -102.58). The demo
  cuts Brutus at 7.98 s at (94.2, 34.8, -97.1), 5.1 m short, and **stands him at (94.24, -97.13), 5.07 m**, for the
  rest of the run; Hawk at 9.98 s at (94.5, 34.7, -101.5), 4.3 m short, **standing at (94.48, -101.54), 4.26 m**:
  both within 0.2 m of the tap's places. (The tap has both at the same places at the 12.0 s 119s, Brutus 4 s
  later and Hawk 2 s: they didn't move.) The ticket's figures, 4.9 and 3.6 m, were read off the take's frames at
  v 27.5: Brutus's is within 0.2 m of this, Hawk's 0.7 m under the tap's 4.32 m, which the tap (positions at
  the event itself) settles. Tex and Flint have arrived by their holds (6.5 and 9.5 s) and have no walk to cut:
  their lines are main's.
* **Hawk's cut needs the 60 fps frame step.** At the default 15 fps and at 30 fps his corner slow-down
  (FUN_0004d840, `corner_pace` in play_routes.rs; `BF_ROUTE_LOG=2` has "hawk: slows at a corner ... 6.0 m off its
  end" at 8.43 s at 60 fps, his pace level back up at 9.95 s, and at the others only "walks near its way's end")
  doesn't fire, and he arrives at 9.73 s (15 fps) or 9.70 s (30 fps), 1.9-2.0 m from his last point and 0.2-0.3 s
  before his hold: "hawk's walk is done", no cut line. At 60 fps he is cut at 9.98 s, 4.3 m short, as the tap has
  him, where main's goes on and arrives at 10.77 s. Brutus is cut at all three rates (5.0-5.1 m short). That a walk's
  pace depends on the frame step is main's (its Hawk arrives at 9.73 s at 15 fps too), not #500's: "Not done".
* **Pictures** (`BF_CAPTURE_EARLY=1`, 200 frames at the default 15 fps, which show Brutus's cut and not Hawk's): 72 of
  200 differ from main's, from frame 128 (8.07 s), the first after Brutus's cut: he stops in his idle stance on the
  spot where main's runs on out of the frame; take03's Brutus stops the same way, his run giving way to the idle
  stance within about 0.3 s of the tap's hit (v 24.04) and standing where he was, with no glide on. (Why the layers'
  `in_place` flag: without it the run fades out over FADE = 0.2 s with its root still moving the body, half a
  fade's travel, 0.1 s x the speed: 0.45 m at Brutus's 4.5 m/s, 0.6 m at Hawk's 6; by arithmetic, not measured.
  `in_place` is the field the root step reads; a 104's clip has it too, and `script` stays the 104's own clip's.)
* **m09_x_level_over, unfilmed** (`BF_MAP=m09_x BF_SCRIPT=m09_x_level_over,3`, Tex controlled, no 122; the
  second run of the script, which starts at 3.87 s, its holds at 8.87 s; the same without `BF_CAPTURE_EARLY` and at 60
  fps, where the holds are at 8.78 s): Tex's hold (5.008 s) cuts his walk at (-280.2, 18.7, 281.9), 2.2 m short of his
  last point, where main's finishes it 0.13 s later at 2.0 m (9.00 s); Flint's (5.028 s) at (-289.9, 20.0, 270.3),
  **22.0 m short** (22.1 at 60 fps), where main walked him on to 16.1 m short by the script's end (11.87 s); Brutus
  and Hawk had arrived (8.07 and 8.27 s) and aren't cut. Tex, the controlled character, is cut like the others.
* **m09_b_zone_out, unfilmed** (`BF_MAP=m09_b BF_SCRIPT=m09_b_zone_out,1`, Tex controlled; the harness starts the
  script twice in both builds, the first run being cut at 2.33 s by the second's start; these are the second's
  holds, 5.0 s into it at 7.27 s): Tex is cut at (-13.4, 7.4, -341.5), 3.0 m short of his last point; Brutus at
  (-14.1, 7.4, -342.2), 4.1 m; Flint at (-18.1, 7.4, -347.5), 4.7 m; Hawk is done at 7.00 s and isn't cut. Main
  let the three go on to the script's end at 8.33 s, 1.1-1.5 m short. **At 60 fps the places are others**: Tex
  3.1 m, Brutus 8.4 m, Flint 1.4 m short, Hawk done at 7.07 s (the walks' own frame-step dependence again).
* **No other script changes.** A scan of every script for a cutting 119 after a 105 on the same entity finds
  m09_x_intro, m09_x_level_over and m09_b_zone_out (four each), m01_a_intro's feral (his walk is done at 27.13 s,
  the hold at 28.354 s finds none) and the tutorial's V-squad (two marines whose 105s at 0.259 s are lost: "not in
  the world"). e34's opening (`BF_MAP=e34 BF_CHARACTER=brutus`, 420 frames), m01_a's (`BF_MAP=m01_a`, 675
  frames), m09_a's (`BF_CHARACTER=brutus`, 330 frames), m09_b's startup (`BF_MAP=m09_b BF_CHARACTER=brutus`,
  150 frames), m03_a_end (`BF_MAP=m03_a BF_SCRIPT=m03_a_end,1`, 330 frames) and the V-squad (`BF_MAP=tutorial
  BF_TEST_GOTO=-15.6,-87.4,-15.6,-87.4 BF_SCRIPT=tutorial_farcast_vsquad_short,1`, 240 frames): every line of the
  script, route and gait logs equal to main's (the route search's microseconds aside), and the frames **0
  different** in all but m03_a_end's four (209-212, the LOADING cover's spinner, which differs the same way between
  two runs of main). e34's and m01_a's openings play the 104 clips, which the `in_place` field now carries.
* **Regression against main, 90 frames each, 0 frames different**: `BF_MAP=tutorial` (the default start);
  `BF_MAP=sdm_e34 BF_TEST_GOTO=0,0,0,-20 BF_TEST_FIRE=1`; `BF_MAP=e34 BF_TEST_GOTO=-53.56,30.81,-40,20`.
  `cargo test`: 127 lib and 637 bf_play tests pass, four new (`a_hold_cuts_a_running_walk_where_it_stands`,
  `a_hold_with_no_walk_cuts_nothing`, `a_cut_clip_wanted_again_moves_the_body_again`,
  `a_119_hold_cuts_a_walk_and_a_hand_over_does_not`: the last fails with the cut switched off).

**Not done, and what is only a reading**

* **The 0.3 s stand is a reading** (FUN_00058530's timer, the brain being new at the 105), checked
  against the marine only through the analyst's arithmetic (marine-answer.md §1.4: the start accounts for
  about 4.2 m of his 4.3 m lag at 10.13 s; the demo's marine is 1.3 m from the game's by that reading). A
  squad member whose brain has run before may start the walk from the level its pace record has kept; the
  demo's members start from the record's own state at the 105 (a stand, for the held ones of the
  openings).
* **What the cut (#500) leaves**: (1) **The later 119s' resume.** The game's brain keeps its mode 7 and its route
  under a hold, so m09_x_intro's 12.0 s 119s (v0 with v1: FUN_001294a0, the brain back on) should walk the
  character on for the frames until the script's end 0.04 s later; the tap has Brutus and Hawk 0.3 m on at the
  end burst ((94.4, -96.8) and (94.7, -101.7)), which the demo's cut walks, gone with the cut, don't do (inferred
  from the code, not seen: [code-map/cutscenes.md](../code-map/cutscenes.md) FUN_00129470). (2) **Tex goes on
  after his arrival in take03**: from the callback at 5.771 s (100.9, -97.1) to his hold at 6.5 s (99.3, -98.6),
  2.2 m, which a brain whose earlier mode came back at the callback (FUN_00018330, the follow's) would do and
  the demo's arrival doesn't (it stands the character, held: "the brain's mode back at the arrival", above).
  (3) The script's end pass logs "its walk was done" for a walk the hold cut earlier (it finds no walk): the
  log's text only. (4) The cut places of m09_x_level_over and m09_b_zone_out are the demo's, unfilmed.
  (5) **A walk's pace depends on the frame step** (main's, which #500's check turned up): Hawk's corner slow-down
  (FUN_0004d840, `corner_pace`) fires at 60 fps and not at 15 or 30, so at the default 15 fps he arrives 0.2 s before
  his hold and is not cut ("Verified (#500)"), and m09_b_zone_out's cut places differ between 15 and 60 fps (Brutus 4.1
  and 8.4 m short). The take's Hawk is cut 4.32 m short, as the 60 fps demo's; why the rule fires at one frame step
  and not the other is not traced. (6) **A walker of a type of its own, cut or stopped, glides about 0.7 m**:
  play_enemies.rs `glide` slides a driven enemy to a stop at SLOW_DOWN (7.0 a second, 0.7 m from a 5 m/s run) once its
  drive is gone, where the game moves a brain-off character by zero (FUN_0012cb40). No data case: the data's walkers
  of a type of their own, m01_a's feral and m09_b's marine, are not walking at a cutting 119 (the feral's walk is done at
  27.13 s, his hold at 28.354 s), but `stop` ends any such walk the same way (the script's end pass). (7) **Outside
  scripted play** (m09_x_level_over, no 122) FUN_0012cb40's move is zero too (0x12cb74) but it leaves the velocity
  char+0x470 / +0x478 where scripted play zeroes it (0x12ccc6-0x12ccee): whether anything of it shows is unread; the
  demo stops the body dead.
* **The cutscene run speed is done (#499); what it still guesses.** (1) The demo's walks end **0.18 s after the
  game's** in m09_x_intro (Tex and Flint), and m09_a's four come within 0.1 s either way: the start's phases
  (the stand and the walk before the run) are the demo's reading, `Router::cap`'s ramp, and the first move
  comes 0.1-0.2 s sooner than m09_a's game logs have it. (2) `follow_ran` stands in for the game's frame order
  (above): the demo's script still holds Tex, Flint and Hawk at 0.0 in m09_x_intro where the game's 119s miss
  them, so what they do before their 105s (idle in formation) is not the game's, and no frame of take03 before
  3.0 s shows them. Moving the script after the AI would remove the stand-in and move every script by a
  frame, which the first frames of the other openings would show. (3) A squad member that isn't walking a 105
  but moves in a cutscene (a follower the script doesn't hold) gets its follow's factor too, as the game's
  (`cutscene_factor` takes `speed_boost` of every character but the controlled one). e34's opening has such
  members: Hawk follows, unheld, inside the cutscene until her 105 at 19.05 s (she stands, the gait log shows no
  step of hers before 19.13 s), and Tex and Flint move before theirs, at most 2.5 m/s; the char+0x720 column
  reads 1.00 for all three over the whole opening, so their logs are identical to main's, and what a follower
  does at a run inside a cutscene isn't filmed. (4) The demo's stopgap walks (`Lines`, m03_a_end's four) keep main's speed, the clip's root. (5) A held,
  controlled character moves by the AI's rule outside a cutscene (0.8 x the type's run, above): read from the
  code, unfilmed (m09_x_level_over's four walks).
* **The ledge pass** (a follow-up ticket). Not the missing jump steps: no m03_a_end route has a 0x1a
  take-off point. What m03_a_end's four walks (mode 4) lack is the game's 0x1b -> 0x1c pass (FUN_000267b0
  sets brain+0x3c4 bit 12 at the 0x1b point, the hinters let the walker through and it walks off the
  edge), and what holds them at the edge is the demo's `ledge_ahead` (play.rs; a slide along the edge for
  an oblique move since #539, [ledge-stop.md](ledge-stop.md)). The stopgap above stands
  in for both until the pass exists. The tutorial's lava yard (h_0656d0f4 -> h_03090779, [not-done.md](not-done.md))
  is the same pass.
* **A latent camera issue** (e23_startup, the tester's check): one frame of dark bark at frame 174
  (11.13 s). Tex's stop is 1.46 m further back than main's (direction_point1 has no radius, so the 2.0 m rule
  applies), which exposes the follow camera's wall pull-in for a frame. Not for this ticket.
* Mode 1 (creep) as a stand is the reading of FUN_0004d970 (the stick at 0.01); its two events name
  marines that aren't in the world, so no footage or run shows it.
