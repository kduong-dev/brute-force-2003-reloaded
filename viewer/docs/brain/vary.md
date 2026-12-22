*Part of [brain/](README.md), the former page `brain.md`.*

## ATTACK_VARY's behaviours (#385)

`src/bin/play_vary.rs` (`Goals::vary`), from `goals::fight`: what GOAL_ATTACK_VARY (8), and GOAL_DEBUG1's
(120) ATTACK_VARY half, do once their approach has stopped; part C of #26. Read from ATTACK_VARY's update
FUN_0002d710 (its states 2 and 5-10), the draws FUN_0002ce60 / FUN_0002cd20 / FUN_0002ced0, MOVE_LATERAL's
start 0x297e0, GOAL_DODGE's start 0x40420 and DODGE_SHORT's 0x40630 with FUN_0003fff0, FUN_0004cbc0, and
the attack check's burst gate FUN_00024950 ([code-map.md](../code-map/ai.md), "AI");
`todo/26-enemy-behaviour/leads.md` §4, with the corrections below. Every enemy's personality inherits
`default`'s two entries (no other enemy personality has its own):

| event | goals (weight, seconds) |
|---|---|
| EVT_ATTACK_DATA_FIRE_TRUE (61) | STAND_STILL 2 (2 s), CROUCH 1 (5 s), RUN_LATERAL 3 (4 s) |
| EVT_ATTACK_DATA_FIRE_FALSE (62) | DODGE_SHORT 2 (1 s), RUN_LATERAL 2 (2 s) |

(the seconds are each goal's quick goal h_ed46a645; the fire-false entry lists a CROUCH of 4 s without a
weight, never drawn).

* **The fire and pause timers.** Before it fires, the attack check (FUN_00024f80, past its reasons 1, 2, 0,
  4 and 5) asks its burst gate FUN_00024950 (since #569 for every goal and every AI character, its page
  [burst-gate.md](burst-gate.md); inside a window ATTACK_VARY now fires at the gun's own cadence, where it had
  `ai_fire`'s random bursts). In ATTACK_COVER and DEBUG1's cover half the gate sets the
  brain's fire timer (brain+0x398) to the type's `<ai>` h_03a79b6a (2 s on the Red Hand and every mutant),
  stops the pause timer (brain+0x3a8) and fires; ATTACK_FALLBACK's update sets the fire timer to 1 s and
  stops the pause timer every frame (0x317a8-0x317ce); within 60 m the goals 5, 7, 14, 15 and 43 fire
  always. In ATTACK_VARY the gate counts the fire timer down by the frame's time and fires while it runs;
  when it runs out it stops it and starts the pause timer at the type's h_11300061 (2 s), and the gun is
  lowered while it holds (char+0x7dc = 0). **The AI update counts the pause timer down** (FUN_000126f0,
  called every AI frame at 0x1b258 with the fire timer's record in EDI, before the goal machine and the
  goal's update, whatever the goal; `Vary::ai_step`): when it has run out (bits 0 and 1) it is stopped
  and the fire timer started at the type's h_03a79b6a (2 s), so a pause lasts the seconds of its pause
  behaviour and the fire comes back by itself. (The first reading had "nothing ticks it": the timer is
  handed to FUN_000126f0 as brain+0x398 + 0x10, so a search for its own offsets missed it. The xemu agent's
  write watchpoint on brain+0x3ac hit the tick from 0x1b25d, and every watch of todo/385-vary-stand shows
  the pause counting down and the fire timer at 2.00 when it ends.) The brain's init starts the pause
  timer at h_03a79b6a (FUN_00016ff0, 0x1751e-0x17536), so 2 s after its spawn its fire timer runs, and a
  fight begun later draws a fire behaviour first (take01: CROUCH, fire-true, at its first ATTACK_VARY frame;
  a test map NPC fighting from its spawn draws a pause one first). **The gate alone counts the fire timer
  down**: while the attack check refuses before it, its reason 4 (the muzzle line blocked: the target not
  "visible", brain+0x3b8 = 4 in the watch), the fire timer stands still with time left, nothing is due and
  nothing fires. That is the one hold the takes show (take01 11.6-15.2 s and take02 8.8-13.5 s, the ledge
  Ugly with Tex below its platform's edge), and EVT_SHOT_BLOCKAGE ends it 3.75 s on (its goal
  REPOSITION_LOS_TO_TGT, then the attack goal drawn again: "Back to the approach" below).
* **The draw** (FUN_0002ce60, each frame of states 2 and 5-10): with no fire behaviour held (brain+0x4ec 0)
  and the fire timer running, EVT_ATTACK_DATA_FIRE_TRUE is due, the pause behaviour dropped; else with no
  pause behaviour held (+0x4f0 0) and the pause timer running, EVT_ATTACK_DATA_FIRE_FALSE, the fire
  behaviour dropped. The set-up (FUN_0002ced0 with FUN_0002cd20): the entry's goals by weight
  (FUN_00054c40), the drawn goal's seconds into whichever timer runs (the fire timer first), the gun
  lowered for a fire-false draw, the character stood up, and the goal's start; one that refuses is struck
  out and the draw made again, down to the entry's first weight-0 goal in the entry's order (FUN_00054c40's
  fallback; until #569 `EventEntry::draw` took the lowest id), and STAND_STILL with nothing left, for the
  seconds of the entry's first quick-goal record (FUN_0003a920 asked for goal 0: `default`'s fire-false
  DODGE_SHORT 1 s, take01's fire-false STAND of 1 s at 47.1 s, RUN_LATERAL and DODGE_SHORT refused; until
  #569 the last struck goal's seconds stayed: 1 s there only when DODGE_SHORT was struck last). ATTACK_VARY's
  start (FUN_0002c9d0) drops both behaviours (holder+0x4ac / +0x4b0); the timers are the brain's and stay.
  **The state** is holder+0x4a8, which is brain+0x4e8 (FUN_0002d710's switch at 0x2d92b reads
  `[holder+0x4a8]`; the watch reads 1, 2, 5, 7 and 10 there while brain+0x4a8 stays 0): 1 the approach,
  2 STAND, 5 MOVE_LATERAL, 6 MOVE_BACK, 7 CROUCH, 8 the forward run, 9 DODGE, 10 DODGE_SHORT.
* **The behaviours** (the goal record's +0x94 is their pace: 3 a run, 2 a walk):
  * STAND_STILL (89): stands (state 2), the route reset.
  * CROUCH (95): crouches (state 7, FUN_0003f0e0(1) each frame) and fires from the crouch.
  * RUN / WALK_LATERAL (90 / 92): MOVE_LATERAL's start 0x297e0: **a coin for the side** (the leads' "dot
    test" was this coin), the body's right or left (its transform's first column), and the link walk
    (`Graph::away`, [nav/link-walk.md](../nav/link-walk.md)) within cos 0.6 of it, whole legs passed
    until they are over the lateral length, 3 m (brain+0x4f4, which the draw sets), walked to within the
    walk radius brain+0x4f8 (state 5). **A run is as long as the level's points make it**, not 3 m: the
    takes' runs that ran out were 6.0 m (take01 48.1-51.5 s, a back-side walk at 1.8 m/s: the Ugly has no
    running back-side motions), 4.3 and 7.3 m (take03's `_2`, 3.5-3.9 m/s), 5.8 m (take06), 3.1 m
    (take09) and 2.6 m (take05), the rest cut short by a draw; the demo's on take01's ground 6.2 m, the
    same way (-61.1, 32.2) to (-67.3, 31.3), and 2 to 6 m on the tutorial's. On the test map's floor (no
    points) the demo walks straight, out to the length past the walk radius (3 m covered; 2.4 m before
    #385's third round).
  * RUN / WALK_BACK (91 / 93): MOVE_BACK's start (FUN_00029a00: the link walk 7 m behind it), the same
    walk (state 6).
  * DODGE (94) and DODGE_SHORT (96): GOAL_DODGE's start 0x40420 and DODGE_SHORT's 0x40630: a type with the
    motions (MT_DODGE_LEFT / _RIGHT for the one, MT_DODGE_SHORT_* for the other), the DODGE cooldown
    (brain+0x104, 3 s after any dodge, the cover's peeks' too) off and, for the short one, not crouched; a
    coin for the side; FUN_0003fff0's feelers 5 m along it (FUN_00018c40 with the forced length brain+0x364
    = 5 on its three rays; the other side when blocked, none when both are; the feelers are off at the
    pace level 1, so a character standing takes the coin's side); CT_DODGE_* (FUN_00040280 /
    FUN_00040510: the cooldowns DODGE 3, STUN and KNOCKDOWN 2 s) and the stand. It waits for the motion
    (states 9 / 10, 0x37790); **at its end the other timer is started at 1 s** (a pause running is stopped
    and the fire timer started, 0x2d9ce-0x2da5a), so the next draw is the other kind. A DODGE_SHORT drawn
    as a pause behaviour has 1 s, which as a rule runs out before its clip (1.1-2 s) does: the fire timer
    starts then and a fire behaviour is drawn while the clip plays on (take01 at 8.9 s and 37.0 s). The data's sets
    without the motions: ms_hound, ms_kingman and ms_hunter_lord have no short dodges (nor a crouch:
    their CROUCH stands), ms_shadoon no short dodges, ms_shadoon_head none. (The demo's stands during
    the wait keep the dodge's drive, `vary::stand_keeping_dodge`: a test map NPC sent one before its
    model was in would lose it otherwise.)
  * RUN_FORWARD (124): a route to the target of more than one entry (state 8), walked to within 2 m. No
    enemy entry draws it (only the squad's personalities list it, at weight 0).
  * Each move but the stands is taken only when its end has a clear line to the target (FUN_0004cbc0: the
    sight mask's ray from the end's place, raised by the character's height over its own point, to the
    target's hips, 0.05 m longer); refused, it is struck out and the draw made again.
* **The moves fire.** In every state but the approach FUN_0002d710's tail (LAB_0002de36) puts the look on
  the target (brain+0x488, across) and calls the attack check at 25 degrees, so the strafes and the
  back-offs fire as they go while the fire timer runs; the move is FUN_0004d970 at the pace, neither held to
  the pace level nor slowed near its end (0x2e1d1: the update's last call wins over MOVE_LATERAL's own
  `(.., 3, 1, 1)`). The approach (state 1) alone holds fire (#336). The campaign Hunter Lord has no
  MT_RUN: its MOTIONs' transitions send a run request to its WALK, so its runs walk
  (`goals::run_stand_in`, for every goal's walk; before #385 a run asked of it had no clip and never
  moved it).
* **The walk radius.** The lateral and back draws set brain+0x4f8 to 0.6 (and brain+0x4f4 to 3), and nothing
  puts the constructor's 1.5 back: ATTACK_FALLBACK's walk, the same update 0x29920, arrives within 0.6 m of
  its points from the first such draw on (`play_fallback.rs` reads `Vary::walk_radius`).
* **Back to the approach.** In state 2 with no draw due, a target beyond the stand-off whose approach may go
  (FUN_00023ee0) starts the approach again, standing up; in any state, a target beyond the held gun's reach
  (FUN_00023d00) does. At its home area's edge with the target outward the update fails before its states
  (FUN_00024080 at 0x2d866) and the attack goal is drawn again, its start refusing there too: `default`
  comes to ATTACK_GUARD_CROUCH ([restarts.md](restarts.md); #385's second round: before, the demo stood
  and fired as ATTACK_VARY). Beyond the gun's reach with the target unreachable the update fails and
  posts HIDE (event 93), which the demo runs since #453 ([hide.md](hide.md); before it stood there). **A muzzle line blocked 3.75 s**
  (the reason-4 hold) posts EVT_SHOT_BLOCKAGE, and a ray blocked as long EVT_TGT_LOST_SIGHT (FUN_0002e330):
  `default` draws GOAL_REPOSITION_LOS_TO_TGT (110) for both, weight 1 before GOAL_PURSUE's 0 (#385's third
  round, play_goals.rs `reposition_start`, `reposition_walk`): its start (0x2a1e0, FUN_0002a110) takes the
  first link of the character's own point that is valid, over 1.5 m from it ([0x3a53c0] = 2.25 on the
  squared distance) and with a clear line to the target (FUN_0004cbc0 from the point), a one-entry route;
  its update (FUN_0002a870) looks at the target and runs the route (FUN_00026d80 at 1 m, FUN_0004d970 mode 3)
  without an attack check, done at its end; its end (0x45f70) resets the route and the look. Then the attack
  goal is drawn again, from the EVT_ENEMY_SEEN the target pick posts once the lines clear (#547, below; take01
  14.5-15.1 s and take02 13.5-14.0 s: goal 110 for 0.5-0.6 s and 0.5 m, then ATTACK_COVER, the ledge Ugly's
  first draw, from which it fires); no point: the pursuit, as before.
* **REPOSITION can loop (#452): the game's code goes round it too where the new point's line clears now and
  then; since #547 the demo goes round it only there.** e34's Shrike Heavies (of the three, h_e745ecea
  runs the personality h_eed3a76a, as do the two Soldiers; h_f949aed9 and h_eb47cff5 run h_032b0602: the
  brain log has all of them draw ATTACK_COVER, refused, then ATTACK_VARY from EVT_ENEMY_SEEN, and REPOSITION
  from EVT_SHOT_BLOCKAGE) with Tex 25-28 m off across a bump in the ground go round one cycle (the repro in
  [test-hooks.md](test-hooks.md); in #452's run, before #547, for as long as the fight lasted: three Heavies
  and two Soldiers reposition in its 67 s, h_e745ecea eight times, 5.1-6.1 s apart; Tex, warped to (-9.07, -41.01), slides to about
  (-13.7, -41.0) by 26 s, so the distances below are to that):
  * the approach stops 26.0-26.2 m from Tex (ATTACK_VARY's state 1, FUN_0002d710: (FUN_00023da0 + 3 x
    FUN_00023e40) / 4 = 26.25 m for the 15 / 30 m types, as GOAL_ATTACK's FUN_0002e9c0), crouches there, and
    both of its lines to Tex are cut by the ground. The muzzle line: a bump about 11-13 m out near
    (-0.4, -45.0), 32.1-32.6 high (world y), within a few decimetres of the line (the muzzle is at 30.4-31.0
    with the pose, Tex's hips at 33.8 and head at 34.6: he stands some 3 m higher; found with a throwaway
    print in `corridor`); the corridor to the head and to the hips both blocked (reason 4), so nothing fires.
    **The sight ray, head to head, is cut as well**: its blocked clock stood at 3.3-3.6 s of each 3.75 s spell
    at seven of h_e745ecea's eight posts (2.6 s at the fifth), so EVT_TGT_LOST_SIGHT, whose clock is the
    ray's, was 0.15-0.45 s from posting too (1.15 s at the fifth); the ray's blocker wasn't printed. The ray
    doesn't use the muzzle's height, so the cut is no artefact of it;
  * 3.75 s on, EVT_SHOT_BLOCKAGE: REPOSITION to the own point's first link with a clear sight ray, h_100b0ead
    (13.7, -47.7), "B" below, 3.1-3.5 m back and 28.0-28.5 m from Tex, done 1.9-2.2 s later (B is a cover
    point too: the cover pick lists it "0.35 m off", under its 0.75 m minimum);
  * the attack goal is drawn again (since #547 only from the target pick's EVT_ENEMY_SEEN, below):
    ATTACK_COVER is refused (that point is too near and every other fails the cone test, `BF_COVER_LOG=2`:
    "an enemy 47.67 deg off its facing (cone 30)"), so ATTACK_VARY, whose start
    takes the approach whatever the distance (FUN_0002c9d0: state 1 when FUN_00023ee0 lets it and FUN_0002e800
    finds a route, no distance test), and the approach walks the Heavy the 2 m back to the same stop spot, the
    own point h_1c9577e3 again.

  #452's run, h_e745ecea: posts at 25.47, 31.47, 37.40, 43.27, 48.33, 54.33, 60.47, 66.60 s; dones at 27.67, 33.40, 39.27,
  45.20, 50.27, 56.47, 62.67 s; approach stops at 28.67, 34.40, 40.27, 46.20, 51.27, 57.93, 64.27 s. The other
  two Heavies repeat the cycle between h_f56744a9 (8.1, -43.5) and h_100b0ead, three starts each in the run,
  with one pick each that finds no link (h_f949aed9 at 32.80, h_eb47cff5 at 40.60: "refused: no link of its
  point h_1ed65295 ...", which draws GOAL_PURSUE); the two Soldiers reposition once each.

  **Since #547** (the same repro): the posts are the target pick's give-ups (FUN_0004a780 asking FUN_0002e330,
  play_brain.rs `pick`), and the attack goal comes back only when the pick takes Tex again. h_e745ecea gives
  him up three times (EVT_SHOT_BLOCKAGE at 25.13, 32.87 and 37.80 s, the muzzle line blocked 3.8 s), each a
  REPOSITION to B. The first walks to its end (27.27 s) with no EVT_ENEMY_SEEN queued, so the heap's front is
  its base goal for 1.4 s, until a frame of B's flicker sets the bits 3 and 4 again and the pick takes Tex
  back (28.67 s: a new EVT_ENEMY_SEEN, the attack goal from its start, the approach to the stop spot); the
  other two end mid-walk (33.53 and 39.07 s), when the pick's post deletes the EVT_SHOT_BLOCKAGE REPOSITION
  runs on (FUN_0004a860, FUN_000395d0 at 0x4ab3f). From 40.5 s it holds a stop spot whose lines are clear (the corridor clear
  at 40.60 s, the attack check passing at 41.27 s) and fires to the run's end. h_f949aed9 repositions twice
  (25.13 s, and at 30.53 s on EVT_TGT_LOST_SIGHT), h_eb47cff5 once (37.20 s), the Soldier h_1c1efc38 twice
  (25.93 and 57.33 s): eight REPOSITIONs in the run, two of them walked to their end (main before #547, the
  same hooks: ten, nine walked to their end, h_f949aed9 seven times to 63.93 s, 5.0-8.8 s apart).

  **The game's half of the chain** (read in the code, not seen): the pick (FUN_0002a110) has no memory of
  earlier picks and **tests no muzzle line**, only FUN_0004cbc0's sight filter (characters left out) along the
  ray from the candidate point, raised by the hips' height over the own point's, to the target's hips; the
  update (FUN_0002a870) has no attack check. So the ticket's "the new point passes the sight ray but the
  muzzle stays blocked" is the game's pair of tests: the ray starts at the point raised to the hips' height,
  the corridor at the gun's muzzle 0, which follows the pose (a run lowers it by half a metre), and over the
  bump a few decimetres decide it, so at B the corridor flickers (the brain log's `muzzle corridor` lines:
  27.27 blocked, 27.33 head clear, 27.60 blocked, 27.67 head clear, 27.73 blocked) and then stays blocked
  until the next post, 3.75 s after its last clear frame. The loop needs the ground (a stop spot whose lines
  are cut) and a link behind it **farther than the approach's 26.25 m stop**; it does not need one past the
  30 m stand-off, and B, 28.0-28.5 m off, is inside it. ATTACK_VARY's state 2 would not walk back in from
  there (it takes the approach again only for a target beyond the stand-off: FUN_00023ee0, then FUN_00023e40
  against the distance, 0x2ddfa-0x2de07), but the attack goal drawn afresh starts with the approach whatever
  the distance (FUN_0002c9d0), and state 1 walks until 26.25 m.

  **What redraws the attack goal in the game, and where the demo differs.** In the game the attack goal is
  drawn again after REPOSITION only through the EVT_ENEMY_SEEN that the target pick FUN_0004a860 posts when it
  keeps or takes a contact and none is queued (0x4aadd-0x4aafa; the personality's entry for event 4 is
  ATTACK_COVER, then ATTACK_VARY). Nothing else resumes it: REPOSITION (110) is a class-2 goal, without bit 5
  in FUN_000560c0's table, so FUN_00055c00, which FUN_0003b580 runs after a drawn goal's start (0x3b72d),
  erases the ATTACK_VARY under it, where a goal with bit 5 (a dodge, a stun) leaves the one under it to be
  restarted when it ends (FUN_000377b0, 0x37d85: the demo's `Goals::restart_attack`,
  [restarts.md](restarts.md)). The goal machine runs the pick every AI frame under any goal whose class has no
  bit 5, REPOSITION's too (FUN_000377b0, 0x37820-0x37833), and the pick's first step, FUN_0004a780, calls
  FUN_0002e330 (the post) only **while the brain's event heap holds an EVT_ENEMY_SEEN** (FUN_00023110 with
  the id 4: 0x4a7fb-0x4a80f), the own brain isn't in a dodge, stun, knock-down or cover goal (FUN_0002e2e0)
  and the kept entry's ray bit 3 or muzzle bit 4 is clear. On a post (7 or 0x21; or the entry unseen over
  10 s) the EVT_ENEMY_SEEN about the target is deleted (FUN_0003d920(contact, 4): by FUN_0004a780 at
  0x4a833-0x4a83b, and for a 7 first by the message handler's case, 0x3ebf8) and the kept entry dropped, and
  the re-pick FUN_0004ab70 takes a contact again only if its entry has bits 0, 3 and 4 set (marked, ray
  clear, muzzle line clear: the nearest such one, scorer 0x49af0 at 0x49b82-0x49ba9; a squad AI's scorer
  0x49a70 wants bits 2, 3 and 4 and takes the highest threat). So a second post needs the line to clear at a
  pair-table test (FUN_00057890, FUN_00057a30: 0.083 s x 1 to 1.7 apart while either targets the other,
  0.53 s once either is alerted), which sets the bits and zeroes the muzzle clock (+0x38), then a fresh EVT_ENEMY_SEEN from the pick,
  and 3.75 s again: in effect **one post per spell**. In this repro B's line does clear for moments (the
  flicker above), so the game would very likely go round too, as the demo does since #547.
  **Where a point's muzzle line never clears, the Heavy holds there with no target** (the pick finds no
  contact with bits 0, 3 and 4, no EVT_ENEMY_SEEN is posted, nothing draws the attack goal), and so does the
  demo since #547 (play_brain.rs `pick`; before, its `sense` kept or re-picked a blocked target at once and
  `reposition_walk` drew the attack goal again at the route's end whatever the pick did). Staged with
  BF_TEST_MUZZLE_CUT ([test-hooks.md](test-hooks.md): every muzzle line in e34 cut from 20 s): h_e745ecea
  gives Tex up at 21.47 s (EVT_SHOT_BLOCKAGE), walks its REPOSITION to h_f56744a9 (done at 25.00 s), then
  takes the heap's front, the walk home (its home 25 m off, reached at 38.00 s), stands (IDLE_VARY) and
  forgets Tex at 40.93 s, unseen 15 s; h_f949aed9 (home at 23.73 s) and h_eb47cff5 (41.87 s) the same. With
  one brain's line cut (`BF_TEST_MUZZLE_CUT=h_e745ecea,20`) the friends' calls, no longer outranked by a
  fight's 18, draw its INVESTIGATE to Tex's place, where it walks round him with no target (the hook cuts
  the line at any distance; a real cut would clear on the way). The `done` line prints how far the target
  is and the muzzle-blocked clock of that frame (0 on a clear frame: one sample of a flicker, not the line's
  state), and that the heap's front comes next: the base goal, as an EVT_ENEMY_SEEN posted on the way would
  have ended the walk.

  **Not seen in the game**: no footage of a blocked e34 Heavy (take01 and take02 of todo/385-vary-stand are one
  REPOSITION of 0.5 m and then the cover draw; an e34 take is optional, todo/452-reposition-loop/leads.md §2),
  so that the retail terrain and muzzle height cut the line at this spot is the demo's reading of its
  collision. **Not modelled:** the demo reads the ray and the muzzle corridor every frame where the game's
  bits follow its pair-table tests (FUN_00057a30, every FUN_00057890 interval: 0.083 s for a pair where
  either targets the other, 0.53 s for others once either brain is alerted, 1.5 s before), so the demo's pick
  takes a contact back on the first clear frame of a flicker, where the game's takes it back only if a test
  lands on one. (Before #547 the demo also ran its blocked-shot test while REPOSITION walked, printing an
  `EVT_SHOT_BLOCKAGE` mid-walk that drew nothing; the give-up now runs only in FUN_0002e330's goals, 7, 8, 14,
  51 and 120, `Goals::loses_sight`, and only while an EVT_ENEMY_SEEN is queued.)
* **What it comes to for `default`:** the enemy fires for the 2, 5 or 4 s of its fire behaviour, standing,
  crouched or strafing, holds fire for the 1 or 2 s of its pause behaviour (a short dodge, a strafe, or a
  stand when both are refused), and fires again when the pause runs out: take01's ledge Ugly, idle Tex 20 m
  below, CROUCH 5 s, DODGE_SHORT 1 s, STAND 2 s, ..., the fire timer running in 86% of its ATTACK_VARY rows
  and never stopped for more than 1.1 s in a row (take02 under fire 82%, 1.1 s; take03's `_2` 79%, 2.1 s;
  the F2b runs 63-100%, at most 4.3 s). It holds longer only while the attack check refuses before the gate
  (reason 4), until EVT_SHOT_BLOCKAGE's reposition. A goal run over it (EVT_SHOT_AT's GOAL_DODGE, a hit
  reaction, ATTACK_FALLBACK, PATH_TOWARD_HOME, a grenade throw) starts it again when it is over
  ([restarts.md](restarts.md)): its start drops the behaviours and keeps the timers, and the pause the AI
  update counts down brings the fire back within 2 s (take02: STAND fire-true with the fire timer at 2.00
  within 0.6 s of the hit at 37.4 s).

**Fire on the move elsewhere (#385).** The cover goal's walk to its point fires at 20 degrees with the look
on the target unless it dashes (FUN_0002fd40 0x31341-0x3139d, the leads' §3.3; the burst gate's cover branch
keeps it firing), and its walk back from a peek (state 3) at 35 degrees of the look it has (0x30f38); the step
out (4) doesn't fire. The walk's pick that backs off takes 0.8 off the speed (FUN_0012cb40's backward case,
as ATTACK_FALLBACK's walk). The demo turns the aim onto the target at once where the game's view turns to the
look first (FUN_0004dc10's angle on the gun's aim).

**#383's review, in `play_fallback.rs`:** the EVT_TGT_TOO_CLOSE a goal was drawn from stays queued while that
goal is on the stack and goes with its own end (FUN_000377b0's done path pops the front event when it is the
ending goal's, FUN_000230d0 at 0x379ae), for the ATTACK_COVER its draw comes to as for ATTACK_FALLBACK; an
ATTACK_FALLBACK that PATH_TOWARD_HOME or a hit reaction runs over keeps it queued and starts again when that
goal is over (FUN_000377b0 restarts the goal under a popped one, 0x37d85; take07's 18.56, 26.05 and 41.93 s);
the event is taken before the attack goal's draw when both are due (its 20.17 over EVT_ENEMY_SEEN's 18); the
cover drawn from it clears the approach's stop point; and the fallback's start ending the cover is the demo's
stand-in for the game's suspend and restart, not a call the game makes ("The fallback").

**Corrections to the leads** (todo/26 §4 and the code map's rows before #385): FUN_0002ce60's handshake is
FUN_00024950's fire and pause timers, the gate counting the fire timer down and the AI update the pause
(FUN_000126f0, #385's third round: the second round's "the pause is never counted down" was wrong);
MOVE_LATERAL's side and GOAL_DODGE's are coins (0x29810-0x29856, 0x40464-0x404a4), not dot tests; a drawn
goal FUN_0002ced0 doesn't know (125 RUN_ANY) stands (state 2) rather than being drawn again; the drawn
behaviour's seconds go into the timer that runs, so a fire behaviour's seconds are how long it fires and a
pause behaviour's how long it holds; GOAL_DODGE's start is gated by the DODGE cooldown and its side by a 5 m
feeler (FUN_0003fff0 returns 0 when clear); ATTACK_VARY's start sets the goal record's +0x84 to 4 s, which
only the goal machine's restart path reads (0x37e07: a goal restarted under a popped one with +0x84 run down
to 0 is ended at once), not a lifetime of a running ATTACK_VARY; its state is brain+0x4e8 (holder+0x4a8),
not brain+0x4a8; a lateral run is the link walk's whole legs over 3 m, 2.6 to 7.3 m in the takes, not 3 m.
