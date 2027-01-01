*Part of [nav/](README.md), the former page `nav.md`.*

## Not done

* The script 105 walks are done since #337 ("The script walks", [script-walks.md](script-walks.md); what they still
  lack is listed there: the later 119s' resume of a cut walk (a 119's hold cuts one since #500), jump points, v0's pause; the squad's cutscene run speed is done, #499). Of #336: the goals the demo's brain has no
  draw for (INVESTIGATE, GOTO, SNIPE, SCOUT; HIDE is #453's, with its own route to a hide or cover point:
  [hide.md](../brain/hide.md); GOAL_IDLE's route to an event's point, as no
  event posts one), ATTACK_VARY's state 2 (strafes, dodges, #26), the
  approach 3 to an event's point (+0x88 bit 13), the
  pursuer's and the approach's chatter (#36), the patrol's 4 s timers. The follow's route-point
  states (6-16: WINGMAN's first entry walking a route to a point ahead of its leader on his path,
  FUN_0001adf0, FUN_0005acb0; [squad.md](../squad/the-follow.md) "The follow").
  The per-type capsule (#173: the squad's lf 0.35 m against the demo's 0.4). The prisms
  (FUN_0004cb60's records) and brain+0x3c8.
* Follow-ups from #336's runs: e40's patroller h_f490d291 turns back at its loop's fourth point
  every round (its 15 m home area against a loop reaching 19.5 m from home: the code's rule as
  read, not seen in footage). TUTORIAL_terrorist_6 pauses 3.4 s at two corners of its 66.5 m route
  home (the stuck handling's 2 s, then its detour). e23's ledge Ugly (h_e8008de4, home on a ledge at
  y 24.8) steps off the ledge on PATH_TOWARD_HOME's one-leg route home (the corridor rays don't
  see a drop) and stays stuck below until the stuck handling puts it on the route's point.
* The motion's open ends (#363): the game's members fight from attack goals (#33 take10: goal 120
  DEBUG1 from when each sees the enemy), which run and walk; the demo's keep the follow's dash,
  and a member dashing with a target holds fire (the game's dash can't aim, its MOTIONs'
  `h_174cc57f`, #952; the demo's sprint plays the ready run with the gun raised, as the player's does
  after a shot). The facing override (brain+0x488, the follow's look-point near a cover point,
  FUN_00022790). The body's turn (the game's 400 degrees a second x k; the demo's 9 rad/s). The
  aim-points block (0x11d271-0x11d45e) behind the game's upper-body aim on the move. The shot
  list's live reads (`todo/363-squad-combat-freeze/shotlist.md` A-E: the gait against a member's own
  view in a fight, the push's sway, a corner's side step, a reversal's backpedal at 0.64 x) aren't
  filmed.
* The avoidance's open ends (#344): the side-step's two world lists ([world+0xa4], [world+0x12c]:
  a live read at 0x529d0 / 0x527f7 would say what they hold; the stage has nothing to step round
  until then); FUN_00019ed0's other branch, for a brain with FOLLOW_HOLD_BACK's route at
  brain+0x684 (the move straight along the facing; the demo has no such goal); FUN_00019af0's
  bit 14 of brain+0x3c4 (its setter not traced); FUN_00052120's height extents; brain+0x3c4
  bit 1 (skips the push: the constructor's `or 0x82` (FUN_00016ff0) sets it in a fresh brain and arms a 0.3 s timer, the AI update clears it at 0x1b15c when the timer runs out unless bit 2 is set, and only FUN_001716e0 (a 105's v2, #337, the demo's `Walk::avoid`) sets bit 2; so a fresh brain skips the push stage for its first 0.3 s only, and the demo's default AI, which pushes from the start, is right after that: the first 0.3 s are not modelled, nothing in the data rests on them);
  FUN_00018c40's other callers (0x2a61c, 0x2a66e with a forced 3.0 m; 0x2addb, 0x2aec5). The walk's
  speed (the clip's 1.6-1.9 m/s where the game's follows the stick, #350) makes the feelers' and
  the hard turn's walks slower than the game's. The level's prisms (FUN_0004cb60's records, the
  level record's +0x114), inside which the game's AI runs instead of dashing and drops to a walk at
  a feeler's hit: without them the demo's members dash through buildings, and with the move's turn
  at 200 degrees a second a member dashing at a doorway at an angle can miss it and go round
  (#344's fix round, sdm_e34's door pair h_f519ca12 / h_117d5fb1 with three members close behind
  the leader's dash: Hawk round the building, 20 s where she went through in 2 with the free turn,
  `BF_AVOID_FREE_TURN=1`). The jump steps (FUN_00026520 / FUN_000267b0: bit 12, the hinters and the
  feelers off between a jump's points), so the demo's routes still lead to a drop they can't take
  (the stuck handling puts the member down, `progress`). Footage: todo/344's shot list (the
  feelers' hits, the pace level, a dash past a squadmate) isn't filmed.
* FUN_00059f70's and FUN_00059d40's temporary points; the 20 m look at a route's end (route+0x14,
  FUN_0001fdd0); the kinds' own steps at a point reached (patrol points, jumps; the doors' since
  #346, but its world-button branch, dead in the data); the prisms (bit 10). Of the pace near a
  route's points (FUN_0004d840, done for Move To since #344's second fix round, `pace_near`): its
  first branch, by a position of the brain's own at brain+0x1b4 (its setter not found), and
  FUN_00058590's +0x24 (set to -1); MOVE_OUT's run (mode 3) while it faces a target of its aim
  record (FUN_00045fa0's first block). The follow's walk doesn't call it (state 0 passes
  FUN_0004d970 no fifth argument, 0x22377), so it slows no follower at a corner or a door.
* Footage of a squad member at a door (todo/346's shot list A and B: the stand, the door's state
  when it's reached, the stuck steps at a door that stays shut) isn't filmed.
* Kind 0x13's and the save points' set-valid (kept by the game elsewhere); the cover points' bit 5
  is kept (`Node::cover`), which the cover pick reads (#384).
* Footage: take01 (e13, the squad round the pit, its routes logged) is the one take; Move To across a pit, the tutorial's lava yard and the blocker and stuck shots (shotlist.md A1, A3-A5, B, C) aren't filmed.
* The AI's drop stop (#539, [ledge-stop.md](ledge-stop.md)) is still the demo's stand-in, not the
  game's rule: the game's AI has no refusal (FUN_00018c40 throws FUN_00115b00's verdict away), so a
  character the push or its own turn takes to an edge would walk off it and fall (the demo has that
  fall: `Action::JumpFall`, "walked off a ledge", in play.rs's ground loop; that fall isn't
  filmed either). The stop stays because dropping it reopens #264's walk-offs, m09_a's followers
  down the start platform's 72 degree face, which the game's routes over the world points
  prevent and the demo's brains don't all walk yet. Since #539 a move at a drop slides along the
  edge (`ledge_slide`) instead of being held, when at least 0.3 of it is along the edge
  (`LEDGE_SLIDE_MIN`, a guess); a move within 17.5 degrees of the edge's normal, a drop all round
  and a slid step with no floor under it are held whole as before. Not tested: a character whose
  route leads over a drop and was held there by the old stop until the stuck rule put it on the
  next point creeps along the edge toward the point nearest its target until the share falls to
  the limit, so the rule (no margin, FUN_000426b0) fires after 2 to 11 s in the #539 review's model
  of a straight edge (a script, not the demo) where the old stop gave it 2 s. The jump links' edges
  are where it would show (the review counted 43 drop points on e05, 17 take-offs each on m08_b and
  m09_b, 54 on sdm_e40); the tutorial's lava yard isn't one (its marines are held by "no floor
  under it": 0 slides in the tester's runs). The push at the edge of its front half (the bearing
  under 90 degrees from the heading) flips from frame to frame at the demo's 15 Hz captures (the
  game's AI frame is 30 Hz): how the game's pair of characters sorts itself out on a ramp isn't
  filmed (with three friends standing at the ramp's top a fourth mutant is pushed about and held until the stuck rule fires, 20.5 s in the #563 run, [ledge-stop.md](ledge-stop.md)). e05's ramp had no prism in the level data that was found, so FUN_00041870's route round
  a friend doesn't apply to it.
* The deathmatch arenas' prune and patch (#850; [graph.md](graph.md), its "Not done" has the
  details). mp7's three raised floors, each reached by a teleporter pad, stayed off the big component
  till #858 (start_point1, 2, 5 and 15, each joined only to its own floor's points), whose pads join
  them ([graph.md](graph.md#the-teleporter-pads-858-reloadeds-own), with its own "Not done": when a
  bot takes a pad is #810's, a fall onto a plate, what is left for a bot behind a pad since #944 (mp6's at
  (11.4, 5.0) has a narrow way out on foot that it doesn't take, and a nook it is held in for 2 to 3 s; the first turn of
  GOAL_INVESTIGATE can walk at a plate for up to 5 s; one that went by the pad can run off the back of the plate as it
  comes back and go round a second time, and nothing bounds that; one held at a plate's corner in front of it can be sent
  through the pad and back; a route or a dodge that replaces one just as the bot steps on leaves it warped off its route,
  4 of 466 warps), the wait's limits,
  the warp's reset of the own point,
  the warp's fade-in, the squad deathmatch maps' graphs). mp2's ramp down from its plateau and
  mp7's west floor have walk points of Reloaded's own (`OWN_POINTS`), placed by hand from the floor
  grid: another arena whose data leaves out a way on foot would need its own. BF_TEST_ROUTE's
  character has no drop stop, so its run could still swing it off a walkway's edge: the hook's limit,
  not the graph's (mp1's walk to start_point3 went off one by a look-ahead skip, which the hook is
  refused since #920, as a bot is). A character the AI steers has the ledge grace in play.rs since
  #854, so a bot isn't held at a seam of the collision on a link the walk test passed. A character's
  middle drops into a crack at mp2's ramp foot, 0.5-1.0 m deep, and the step-up hold keeps it there
  (the route test's walk up from start_point5): the movement's, not the graph's (no bot met it in
  #854's seven-bot runs; one is lifted out since #915, brain/bots.md). A route planned again every frame never got past a corner point, whose rule
  takes two steps (mp2's Molotov Mutant stood at h_fa005356): fixed in #854, the route kept from frame
  to frame. #850's patch
  tests a corridor's sides at 0.4 m where the walk's corner rule tests 0.8 m, so a patched link can
  end at a corner where the rule fires; with the route kept, such a hold lasts at most 1.6 s
  ([brain/bots.md](../brain/bots.md)).
  Routes go over the pads since #858 as warps: a way onto a pad goes to its entry, which the walk
  leaves by the warp. mp2's ramp chain hangs off the plateau pad (h_19b2adb7), so till #944, which joins the
  plateau's two ends round the pad's plate, a walk up the ramp ended on it and was warped to h_fdd63814, and a route to
  the plateau went by h_fdd63814's pad ([graph.md](graph.md), "Not done" and "Round a plate").
  bf_level's `BF_ROUTE` reads the graph unpatched.
* The made maps' walk graphs (#720): the open ends are on their page ([made-maps.md](made-maps.md#not-done)).
