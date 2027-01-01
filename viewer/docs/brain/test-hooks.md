*Part of [brain/](README.md), the former page `brain.md`.*

## Test hooks

* `BF_BRAIN_LOG=1`: since #389 also each contact identified and how, each alert state change, EVT_FIRST_ENEMY_KNOWN and
  GOAL_ALERT's events ([alert.md](alert.md)); each brain at its spawn (home, its pace there, sight, field of view,
  accuracy, gun bonus, personality), its base goal and the draw, its patrol route (iD, points,
  where it starts), each point reached, home reached or given up short of (and how far), each
  goal's start, refusal and end (#336), each contact seen (with the heights over their feet the
  sight ray ran between, their hips and its muzzle, #244), the muzzle corridor to each contact
  each time it changes (the head's and the hips', reason 4: "The muzzle corridor"),
  its target and how the pick came to it, each EVT_ENEMY_SEEN it posts and each give-up (EVT_TGT_LOST_SIGHT
  or EVT_SHOT_BLOCKAGE with the clocks, or unseen 10 s; #547), contacts forgotten (and why), a shooter it learns
  of, stopping to fight; since #385's second round each EVT_SHOT_AT draw, each goal run over the
  attack goal (GOAL_DODGE, a hit reaction), each start of the attack goal again under one, and each
  failure of the attack goal drawn again ([restarts.md](restarts.md)), the test map's NPCs set to fight
  too. The copies are named as the triggers' log names them, a deathmatch's bots by their slots (`bot 2 (Brutus, No
  Allegiance)`, #854: [bots.md](bots.md)). The hooks that find a brain by a part of its name (`BF_TEST_GRENADES`,
  `BF_TEST_AI_THROW`, `BF_TEST_GRENADIER`, `BF_TEST_PERSONALITY`: `hunter lord` is enough) take a bot too;
  `BF_TEST_PUT`, which wants the whole name and splits its entries at commas, can't name one. `BF_SIGHT_LOG=1`
  prints the corridor lines for the squad's AI and the NPCs the same way.
* `BF_PAIR_LOG=1` (#928): the world's pair table of a deathmatch's bots, on the player's clock (a frame ahead of the
  brain log's `t=`): each character coming into the table or leaving it, each test (the pair, due or the soonest
  entry's, what it cast, the muzzle lines, the next time and its interval) and the table's size once a second
  ([pair-table.md](pair-table.md)).
* `BF_TEST_AIM_HOSTILE=<s>`: from that time the controlled character's camera turns onto the
  nearest living hostile it can see (within 120 m, nothing of the world in between: its chest,
  else its head over cover) and it aims and fires at it: the takes' aim helper
  (todo/28-tutorial/notes.md), to stage a fight. With `BF_TEST_GOTO` it walks on meanwhile,
  toward the hostile while it aims (the walk follows the camera). It runs after the other input
  hooks (its fire wins over `BF_TEST_TRIGGER`'s) and after the free camera's input gate. With a
  gun that has a scope it aims through the scope's first level, as the other hooks' aim does
  (play.md, The scope), and leaves the scope it went into once no hostile is in sight. The player
  in a hummer's passenger's seat takes it too (#679: its look passes the hummer it rides, and no
  scope in the cab's seat; [play/vehicles.md](../play/vehicles.md#vehicles-the-riders-shoot-679)).
* `BF_GOAL_WATCH=<s>` (#336): every s seconds a row for each level character with a brain
  (not following) and each test map NPC set to fight: its goal (ATTACK_FALLBACK and MOVE_BACK
  since #383, GOAL_ALERT's state since #389), where it is and its facing (degrees, the demo's yaw), its own point, its route's
  entry, its target and how far, its pace, the motion it plays, and since #389 its drive's motion (the walk, run
  or dash a goal's move asks) and its alert state (brain+0x770) ([nav.md](../nav/test-hooks.md), test hooks).
* `BF_TEST_PERSONALITY=<name>,<h_personality>[;...]` (#389): the level character whose brain is named `name` (contains,
  any case) runs that personality from its spawn, its hit reactions too: GOAL_ALERT's refusal staged in the tutorial,
  which has no alert point ([alert.md](alert.md) has the recipe and the ALERT ones), and #386's throw recipes below,
  whose Frag Ugly gets its parent h_f0330ad7 so that no GOAL_ALERT comes first.
* `BF_TEST_MOVE_BACK=<s>[,<name>[,<x>,<z>]]` (#383): at s seconds a level character with a brain (not
  following) whose name contains `name` (any when empty), the nearest to (x, z) when they're given,
  starts GOAL_MOVE_BACK, which no personality draws (ATTACK_VARY's RUN_BACK takes the same walk, `BF_TEST_VARY=91`, #385); with a target in sight it backs off facing and
  firing at it. `BF_BRAIN_LOG=1` also logs the post (and one kept by the cover's hook or held while
  the walk runs), the draw, the start with its route (or why it was refused) and the end (and why);
  `BF_ROUTE_LOG=1` the route's points.
* `BF_TEST_AI_GOALS=<s>,<name>,<goal>[:<timeout>][@<exit>[/<filter>][/unlock]][,<goal>...][;...]` (#428, #450): at s seconds the
  level character whose brain is named `name` (contains, any case: BF_BRAIN_LOG's names) gets that goal list pushed as an
  ai-trigger with no settings of its own would push it (the first goal on top; each timeout -1, none, when not
  given): `BF_TEST_AI_GOALS=56,h_e4a66d22,115` has e23's Supermutant bowl a Roller ([scripted-goals.md](scripted-goals.md)).
  `@<exit>` gives the goal the exit event `exit` (an EVT_ number) with the filter `ge` (h_08267484, the default: the front of the
  brain's queue at least as important as the exit event), `gt`, `le`, `lt` (the other compares, read alike), `same` or `none` (the
  queue holds the id), and `/unlock` sets the record's bit 9: `115:30@49` ends on a heard shot (48 at 13 against 49's 10) and not on
  a footstep (52 at 9), [event-filters.md](event-filters.md) has the staging. `BF_HINT_LOG=1` and `BF_TRIGGER_LOG=1` print what the
  event-triggers hear and refuse, with the priorities their filters read, `BF_BRAIN_LOG=1` the exit test.
  A level's own ai-trigger is fired with `BF_TRIGGER_FIRE` ([triggers/test-hooks.md](../triggers/test-hooks.md)).
* `BF_TEST_FALLBACK_REFUSE=1` (#383): ATTACK_FALLBACK's start refuses as if the link walk found no 7 m
  way, so the entry's draw comes to its second goal, ATTACK_COVER's pick (a level's geometry rarely
  gives a refusal where a cover point could be had: e23's ledge is a dead end, but its Ugly has no
  cover point inside its home area).
* The tutorial's panels (#224) stop the clock until closed: `BF_TEST_PANEL=a,1` closes each
  after 1 s (in the first patrol's run below the WEAPONS panel comes up at ~17 s).
* `BF_COVER_LOG=1` (#384): the cover goals' events: each pick (the point, how far, from the
  target, its cone and bits), DEBUG1's halves with FUN_00036970's numbers (the hit points' share,
  its own threat at 25 m, its target's, the sum), the states, the peeks, the exits, the hits that
  blow the cover. `=2` also why each cover point the flood met was passed over (the cone's angle to
  two decimals), and a row every half second of each cover goal (`cover t=...`:
  its state, point, how far off it, the hold, the time at the point, the peek and re-pick timers,
  the crouch, the motion, where it is, its facing and how far its target); since #453 the same
  for GOAL_HIDE's search ("hide candidate h_... (x, z) kind K: why", [hide.md](hide.md)).
* `BF_VARY_LOG=1` (#385): ATTACK_VARY's behaviours ([vary.md](vary.md)): once, what the character's
  type can do (MT_CROUCH, the dodges, the short dodges; its h_03a79b6a / h_11300061 times); each draw
  (the event, the goal, its seconds, the state it comes to, or why its start refused it); the states;
  the fire timer running out; the pause timer running out into the fire timer ("ATTACK_VARY's pause
  timer out: the fire timer at 2 s (FUN_000126f0 at 0x1b258)", #385's third round); a dodge's end and
  the timer it starts; the approach taken up again. (`BF_BRAIN_LOG=1` says GOAL_REPOSITION_LOS_TO_TGT's
  start, its point or why it refused, and its end.)
  `=2` also a row every half second (`vary t=...`: the state, the behaviours held, the two timers,
  the pace, the crouch, whether it fires, where it is).
* `BF_TEST_VARY=<goal>[,<goal>...]` (#385): every ATTACK_VARY draw tries these ATTACK_DATA goals first,
  in order, through their starts, whatever the entry's weights (89 STAND_STILL, 90 RUN_LATERAL, 91
  RUN_BACK, 92 WALK_LATERAL, 93 WALK_BACK, 94 DODGE, 95 CROUCH, 96 DODGE_SHORT, 124 RUN_FORWARD): to see
  a behaviour the data draws rarely or never (`default` lists no DODGE or RUN_BACK). A goal the type
  can't do is refused and logged, and the entry's own draw follows.
* `BF_TEST_TURN=<s>[,<r>]` (#384): at s every level character with a brain within r m (60 by
  default) of the controlled character turns to face it at once: the takes' `!yaw` staging, so
  its sensor can see him.
* `BF_TEST_PUT=<s>,<name>,<x>,<z>[,<heading>[,<hp>]][;...]` (#384): at s the level character whose
  brain is named `name` (as BF_BRAIN_LOG names it) is put on the floor at x, z (its heading in
  degrees, 0 facing -z; its hit points, now and at most): the takes' `!place` and `hp`.
* `BF_THROW_LOG=1` (#386, or `BF_BRAIN_LOG=1`): the grenade throw's events ([throw.md](throw.md)): each
  EVT_TGT_ENTRENCHED (with the cover point) and EVT_TGT_IN_GROUP post (the cluster's size, the member nearest
  its centre), what the draw does with it (kept by the cover's hook, no personality entry over the fight's 18,
  refused with the gate that said no: cooldown, no grenade, the throw point's distance and place, the height, a
  friend within 18 m, the world's ray), the start (how the throw point was found, how far, the power), the use
  (the grenade and how many are left, or why nothing is thrown), the friends told within 30 m and the end.
  A cover grenadier's walk asks every frame until its throw starts, so its refused pushes are logged at
  most every 0.5 s. `BF_GRENADE_LOG=1` adds each grenade's launch, landing and blast (an AI thrower's
  distances are from the hand it left).
* `BF_TEST_GRENADES=<name>,<label>:<n>[,<label>:<n>...][;...]` (#386): at its first frame the level
  character whose brain is named `name` is given `n` grenades of the type labelled `label` (Frag, Gas,
  Molotov ...): the tutorial's terrorists carry none. e23's Uglys carry the placement's (the Frag Ugly
  h_eef1a370 four Frags, the ledge Ugly h_e8008de4 eight Molotovs).
* `BF_TEST_AI_THROW=<s>,<name>[;...]` (#386): at s seconds the level character whose brain is named `name`
  and has a target is posted EVT_TGT_IN_GROUP for that target, as the sense step posts it for a group in
  sight; the draw and the start's gates are the game's, so it throws only from 11 m (9 m for the cover
  grenadier) to 40 m, with no friend within 18 m of the target. For a throw at a moment of the test's
  choosing, from a crouch at a cover point for one.
* `BF_TEST_GRENADIER=<name>[;...]` (#386): the level character whose brain is named `name` is a cover
  grenadier (brain+0x464 bit 2) from its first frame, which only e23's ledge Ugly is by its
  personality (h_032b0602): its cover goal's pushes of the throw from the walk, state 7 and state 8 can
  then be run on open ground (the ledge Ugly's own pushes at Tex on the plain below it were all refused by
  the throw's first world ray in the runs).
* `BF_TEST_SQUAD_BRAINS=1` (#855): each character of a match's other squads (set to fight, with no brain)
  gets a deathmatch bot's brain as it is made, and again after a round makes it again, named
  "squad bot <n> (<type>)" (`BF_TEST_GRENADES=squad bot,Frag:3` finds them). A squad deathmatch's squads
  have one from the match's start since #936 (play_bots.rs `give_squad_brains`), so there the hook changes
  nothing; their AI's throws still need `BF_TEST_GRENADES` ([throw.md](throw.md)).

* `BF_ALARM_LOG=1` (#388, or `BF_BRAIN_LOG=1`): the calls for help ([calling-for-help.md](calling-for-help.md)): each call a
  brain makes (which goal's start, or its death, and what it is about), who it reached and who it didn't with the
  distances ("told h_e2d31cac 8.6 m; not: h_eef1a370 17.2 m (too far)", hostile and no-brain friends too), and what each friend
  does with it: its priority against what outranks it, the draw, a refusal and why (outside its home area, no point, no
  route), the turn and the run, the point CLOSE asks for again at the turn's end, a goal that a fight or the walk home erases (it isn't
  started again), the end, a one-shot call dropped.
* `BF_TEST_ALARM=<s>,<name>[,long|death|cant][;...]` (#388): at s seconds the level character whose brain is named `name`
  (contains, any case: mind `TUTORIAL_terrorist_3` also matches `_30`) posts EVT_ALARM_CLOSE_RANGE at 15 m with the controlled
  character's own world point as its subject, as its attack goal's start would; `long` posts EVT_ALARM_LONG_RANGE at 40 m with
  the controlled character as the contact (GOAL_ALERT's, #389); `death` posts EVT_FRIEND_DEATH_NOISE at 15 m with him as its
  killer, without the character dying; `cant` (#453) posts EVT_DEBUG1 (93, EVT_CANT_ATTACK's place holder) to its own brain about
  the controlled character, as an attack goal does when its target is out of its gun's reach and can't be approached: the
  GOAL_HIDE it draws ([hide.md](hide.md)). A call to stage without a fight. A real kill is staged with `BF_TEST_PUT`'s hit points
  and `BF_TEST_AIM_HOSTILE`.
* `BF_TEST_REACH=<name>,<m>[;...]` (#453): from then on the level character whose brain is named `name` (contains, any case) takes m
  metres for its held gun's reach in the attack goals' reach test (FUN_00023d00: `vary::gun_reach`, the cover goal's too), whatever the
  gun's own is. The Fire Hounds' breath reaches 90 m, so a target 12-34 m off is within it and the game stands and breathes; this stages
  a target beyond it, and the attack goals' own posts of EVT_DEBUG1 then draw GOAL_HIDE ([hide.md](hide.md): on e13, `h_0a5fd36d,20`
  with the ticket's repro). Logged once each.
* `BF_TEST_MUZZLE_CUT=<name>,<s>[;...]` (#547): from s seconds on, the level character whose brain is named `name` (contains,
  any case; `h_` matches every one) has its muzzle line to every contact cut: the pair table's muzzle bit reads blocked
  wherever the corridor would be clear (`Sensor::cut`, the brain log's `cut by BF_TEST_MUZZLE_CUT`). A stand-in for a spot whose
  line never clears: the target pick gives the target up 3.75 s on and takes no contact back, so the character holds with no
  target ([vary.md](vary.md) "REPOSITION can loop"). Logged once each.
* `BF_IDLE_LOG=1|2|3` (#620, [idle-vary.md](idle-vary.md)): a calm enemy's GOAL_IDLE_VARY: each start (0x27df0), draw (the behaviour,
  prev, the seconds, "the first draw equal to the last: drawn once more"), a RETURN_HOME drawn within 2 m of home or refused ("drawn again"), the
  walks' starts, arrivals and refusals, the 60 s lock, and each idle MOTION pick of `play_idle_pick.rs` ("the idle pick takes
  cautious-idle (the look-around) ..."); `=2` also a row every half second per brain (the behaviour, the dwell and run times, the cautious
  timer, the idle MOTION and the seconds into its clip, the posture, the muzzle over its feet and ahead of them), `=3` every frame's.
* `BF_TEST_IDLE=<behaviour>[,<behaviour>...]` (#620): each character's idle draws take these behaviours (97 PAUSE, 98 PAUSE_CAUTIOUS, 99
  PAUSE_CROUCH, 100 WALK_RANDOM, 101 RETURN_HOME, 104, 105) in turn, the k-th draw the k-th entry round and round, through their set-ups,
  whatever the weights and the redraw rules: `98` the look-around, `97,97,97,98` a hanging gun for three draws and then the look-around
  (take01's staging, [idle-vary.md](idle-vary.md)). A behaviour the type can't do is refused as in the game (a walk with no 7 m link
  walk becomes a PAUSE).

* `BF_HEARING_LOG=1` (#387, [hearing.md](hearing.md)): each gun's round's noise and each noise that reaches a brain: who made it
  and why ("a round of its Saryl-45", "moving (DASH: gait 1 x footprint force 1 x skill 1 x 15)", a grenade's re-post), the event, its
  radius, who heard it with the distance and its limit R x 50 / h ("heard by h_eef1a370 8.3 m (within 60.0)"), a friend that got the
  shooter's target instead ("about Contact(Squad(3))"), and who didn't within twice the limit (beyond it, a friend whose shooter has no
  target, one with no brain to take it); each grenade's EVT_GRENADE_EXPLODED and the brains that re-post it. `=2` every noise, the
  footsteps nobody heard included. What the brain then does is `BF_ALARM_LOG`'s (the queue, the draw, the line e36f9a08, the turn and
  CLOSE).
* `BF_TEST_HEARING=<name>,<h>[;...]` (#387): from then on the level character whose brain is named `name` (contains, any case) hears
  with the hearing value h (the takes' sensor edit: the flag byte +6 set, +0x28 = h): take02's 25 and 100, or 1000000 for one that
  hears nothing. `BF_TEST_VISION=<name>,<m>[;...]`: its sight distance is m (the S2 takes' blind Ugly: 1; not 0, which lets the gun's
  reach stand in, `Sensor::vision`). Both logged once each.
* `BF_TURN_LOG=1` (#444, [hearing.md](hearing.md) "The turn" and "CLOSE"): each frame a level character's goal walks or holds it
  (`goals::walk`) one line, `t=.. turn <unit>: own|turn|gaze level L/asked aim .. body .. move .. mt .. [back] speed .. at (x, z)`:
  the aim (the persistent view, `Avoid::view`: `-` with none), the body's yaw, the move (the stick's yaw, `-` for none), the pace
  level and the mode asked, the motion FUN_001195c0's pick came to (`back` its backward case, `-` a stand) and the speed. Degrees
  in the demo's yaw (0 down -z, positive to the left); the takes' watch logs have the game's `face` and `aim`: face = -yaw - 90.
  `turn` is GOAL_TURN's walk (the move along the view), `own` a route walk with its own pick, `gaze` a walk that faces a point.

```sh
# the first patrol from its plate: the script, the walk past the camera, the fight
BF_MAP=tutorial BF_TEST_GOTO=44,91,34.4,94.3 BF_TEST_PANEL=a,1 BF_BRAIN_LOG=1 BF_COMBAT_LOG=1 BF_TEST_AIM_HOSTILE=14 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# the first patrol walked to and fro, Tex far away at the mine field
BF_MAP=tutorial BF_TEST_GOTO=89,-55,89,-55 "BF_TRIGGER_FIRE=trigger_router_spawn_first_patrol,USER1,1" BF_BRAIN_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#336) every spawn router of the tutorial fired, Tex away: the walks home by route, the patrols
BF_MAP=tutorial BF_TEST_GOTO=89,-55,89,-55 "BF_TRIGGER_FIRE=trigger_router103,ENTER_DETECTOR,1;trigger_router38,ENTER_DETECTOR,1;trigger_router50,ENTER_DETECTOR,1;trigger_router22,ENTER_DETECTOR,1;trigger_router473,ENTER_DETECTOR,1;trigger_router_spawn_first_patrol,USER1,1;h_020415dc,ENTER_DETECTOR,1" BF_BRAIN_LOG=1 BF_ROUTE_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#336) e23 staged as todo/132-mutants' F1: Tex warped in once the four live mutants are home
BF_MAP=e23 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 "BF_TEST_WARP=25,me,-57.7,64.8,180" BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_GOAL_WATCH=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#384) take06's staging: Tex warped 4.2 m from the Ugly's take position at 24 s (the warp sets him on the block there; he drops to the ground), the Ugly put there facing away at 24.5 s and turned to him at 25.5 s, no squad: its cover at h_157fd721
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="24,me,-63.59,51.01,26" BF_TEST_PUT="24.5,h_eef1a370,-64.12,46.83,0" BF_TEST_TURN=25.5,10 BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_COVER_LOG=1 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#384) the same with 500 hit points and Tex's aim helper from 33 s (the other Ugly near Tex given 1 hit point, the helper's first kill): three hits blow the cover
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="24,me,-63.59,51.01,26" BF_TEST_PUT="24.5,h_eef1a370,-64.12,46.83,0,500;24.5,h_f5f8f2ca,-51.5,55.5,,1" BF_TEST_TURN=25.5,10 BF_TEST_AIM_HOSTILE=33 BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_COVER_LOG=1 BF_COMBAT_LOG=1 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#384) the same with Tex walking off south-east from 37 s: flanked
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-53,31 BF_TEST_GO_AT=37 BF_TEST_WARP="24,me,-63.59,51.01,26" BF_TEST_PUT="24.5,h_eef1a370,-64.12,46.83,0,500;24.5,h_f5f8f2ca,-30,90" BF_TEST_TURN=25.5,10 BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_COVER_LOG=1 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#384) take08's staging (F1): the Ugly 83302960 at its take position, the mutants within 20 m turned to Tex
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="25,me,-57.7,64.8,0" BF_TEST_PUT="25,h_eef1a370,-64.12,46.83" BF_TEST_TURN=25.5,20 BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_COVER_LOG=1 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#383 with #384) take07's staging (F2b) on take06's: the Ugly takes h_157fd721 and crouches by 30 s; Tex is warped 1.5 m from it at 36 s: the cover's hook keeps the first EVT_TGT_TOO_CLOSE, the cover fails on its 8 m rule, the next, 1.5 s on, draws ATTACK_FALLBACK, which ends the cover; (#385) PATH_TOWARD_HOME takes it home and the fallback starts again from the queued event. Since #385 the cover's failure starts ATTACK_VARY's draws: BF_TEST_VARY=95 holds them to CROUCH, what take07's Ugly did (a RUN_LATERAL, half the draws, takes it out of its home area before the second post)
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="24,me,-63.59,51.01,26;36,me,-66.09,38.82,25" BF_TEST_PUT="24.5,h_eef1a370,-64.12,46.83,0" BF_TEST_TURN=25.5,10 BF_TEST_VARY=95 BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_COVER_LOG=1 BF_ROUTE_LOG=1 BF_GOAL_WATCH=0.25 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#383) the same with ATTACK_FALLBACK refused: the draw comes to ATTACK_COVER's pick (BF_COVER_LOG=2 says why no point passes: Tex stands between the Ugly and them)
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="24,me,-63.59,51.01,26;36,me,-66.09,38.82,25" BF_TEST_PUT="24.5,h_eef1a370,-64.12,46.83,0" BF_TEST_TURN=25.5,10 BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_COVER_LOG=2 BF_TEST_FALLBACK_REFUSE=1 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#383) the fallback on e23: Tex warped 2 m north of the third Ugly (home (-71.6, 46.2), facing north
# at 20 s, so he's inside its 60 degrees) at 22 s; the squad off, or it joins in
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP=22,me,-71.6,44.2,180 BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_ROUTE_LOG=1 BF_GOAL_WATCH=0.25 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#383) the tutorial's wall sentry (TUTORIAL_terrorist_5, a guard personality) with Tex 2 m from its post
BF_MAP=tutorial BF_NO_SQUAD=1 BF_TEST_GOTO=89,-55,89,-55 BF_TEST_WARP=8,me,-49.6,-10.0,270 BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_ROUTE_LOG=1 BF_GOAL_WATCH=0.5 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#383) the test map: a Filthy Mutant set to fight 2 m from Tex falls back straight, firing
BF_TEST_GOTO=4.5,30,4.5,30 BF_TEST_NPC="0.5,h_0b5f6e21,enemy,fight,4.5,28" BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_GOAL_WATCH=0.5 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play -- --test
# (#385) ATTACK_VARY on e23: Tex warped 15 m north of the ledge Ugly (h_e8008de4, h_032b0602: no cover point in its 7 m home area, so ATTACK_VARY), every mutant within 40 m turned to him: its dodges, crouches, stands and strafes, firing in its fire windows
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="24,me,-61.0,47.5,0" BF_TEST_TURN=25.5,40 BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_VARY_LOG=1 BF_GOAL_WATCH=0.25 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#385) the test map: an Ugly Mutant set to fight 20 m from Tex (no cover for an NPC: DEBUG1 runs ATTACK_VARY), every draw a dodge first (BF_TEST_VARY: the type has MT_DODGE_LEFT / _RIGHT)
BF_TEST_GOTO=4.5,30,4.5,30 BF_TEST_NPC="0.5,ugly mutant@e23,enemy,fight,4.5,10" BF_TEST_VARY=94 BF_TEST_HEALTH=5000 BF_VARY_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play -- --test
# (#385, #405) the goals run over the attack goal: the same NPC with Tex shooting at it (the instant kill off, 5000 hp): EVT_SHOT_AT's draws, its GOAL_DODGE and the hit reactions, each with its attack goal's start again after
BF_TEST_GOTO=4.5,30,4.5,30 BF_TEST_NPC="0.5,ugly mutant@e23,enemy,fight,4.5,10" BF_TEST_NPC_HP=1.0,all,5000 BF_TEST_TOGGLE_KILL=0.2 BF_TEST_AIM_HOSTILE=2 BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_VARY_LOG=2 BF_GOAL_WATCH=0.5 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play -- --test
# (#385, #405) the e23 ledge Ugly with Tex 23 m north shooting at it (5000 hp, put where it stands)
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP=24,me,-60.0,55.0,0 BF_TEST_PUT="23.0,h_e8008de4,-62.2,32.36,,5000" BF_TEST_TURN=25.5,40 BF_TEST_AIM_HOSTILE=26 BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_VARY_LOG=2 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#385, third round) take01's staging: the ledge Ugly put on its ledge spot, Tex 20 m below at take01's place, the other mutants put far off (they walk back
# later); its ATTACK_VARY cycle in BF_VARY_LOG=2's rows and "pause timer out" lines. Add BF_TEST_AIM_HOSTILE=26 for take02's (Tex shooting at it).
# (#548) With the Ugly's heading 185 in the BF_TEST_PUT (turned to Tex at once, no BF_TEST_TURN) the log's "sees Squad(3) ... its muzzle X m" is its lowered gun's
# height over its feet: 0.78 m before the muzzle had the model's lift, 0.66 m with it (the game's own, read live: 0.65), and the corridor to Tex's head clears at 0.78
# and is cut at 0.66, so the Ugly never takes Tex here; the game's doesn't either from the hanging gun, it picks when an idle variant lifts it (verified.md "#548").
# Since #620 the demo's does too: its idle draws the crouch at 13.47 s, it sees Tex at 23.93 s with the muzzle at 0.77 m and takes him that frame (idle-vary.md "Verified")
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="24,me,-60.31,52.36,0" BF_TEST_PUT="23.0,h_e8008de4,-62.10,32.28,,5000;24.5,h_e2d31cac,-28,92;24.5,h_f5f8f2ca,-26,94;24.5,h_e880d3c3,-34,94;24.5,h_eef1a370,-36,96;28.5,h_14b9e823,-30,90;28.5,h_e187e355,-32,92" BF_TEST_TURN=25.5,40 BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_VARY_LOG=2 BF_COMBAT_LOG=1 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#385, third round) the plate: the second terrorist runs DEBUG1's ATTACK_VARY half (no point faces Tex for it) and its EVT_SHOT_BLOCKAGE (32.7 s) draws GOAL_REPOSITION_LOS_TO_TGT
BF_MAP=tutorial BF_TEST_GOTO=44,91,34.4,94.3 BF_TEST_PANEL=a,1 BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_VARY_LOG=2 BF_COMBAT_LOG=1 BF_COVER_LOG=1 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#385, third round) take04's staging: the first patrol's `_2` kept 90 m off (put again every 6 s), Tex where take04's stood: `_18` alone takes h_1e75e701
BF_MAP=tutorial BF_TEST_GOTO=44,91,32.7,93.7 BF_TEST_PANEL=a,1 BF_TEST_PUT="4,TUTORIAL_terrorist_2,90,20;10,TUTORIAL_terrorist_2,90,20;16,TUTORIAL_terrorist_2,90,20;22,TUTORIAL_terrorist_2,90,20" BF_BRAIN_LOG=1 BF_COVER_LOG=1 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#452) e34's Heavies on their ledge, Tex warped to (-9.07, -41.01) at 13.47 s (he slides to about x = -13.7 by 26 s) and the level's mutants fired by
# their triggers: h_e745ecea goes round the cycle "stop 26.1 m off, muzzle line cut by a bump -> EVT_SHOT_BLOCKAGE 3.8 s on -> REPOSITION to h_100b0ead 3.1-3.5 m
# back -> ATTACK_VARY's approach again" (grep REPOSITION: 8 starts in 67 s; the `done` lines print the distance and the muzzle-blocked clock; BF_COVER_LOG=2
# adds the cover pick's refusals, BF_GOAL_WATCH the goal rows; BF_CAPTURE_EVERY=50 keeps the PNGs few, 11 s of wall time; BF_VIEW_AT=17.2,33.2,-51.4,111.7,-6
# looks at the ledge from behind). The loop is the game's code's too where the new point's line clears now and then. Since #547 the posts are the target
# pick's give-ups (grep "gives\|target \|REPOSITION"): 8 REPOSITION starts, 2 walked to their end, the others ended by the pick's EVT_ENEMY_SEEN when a
# frame of the flicker clears the lines; from 40.5 s every Heavy holds a spot with clear lines: vary.md "REPOSITION can loop". Add
# BF_TEST_MUZZLE_CUT="h_,20" for a line that never clears: each Heavy gives Tex up 3.75 s on (h_e745ecea 21.47 s), walks its REPOSITION and, with no
# target, walks home and stands (IDLE_VARY), forgetting Tex 15 s unseen. Add BF_TEST_ALARM=25.6,h_e745ecea,cant for a goal over a REPOSITION
# (#547's review): its GOAL_HIDE starts "over its REPOSITION or PURSUE" at 25.53 s, which waits set aside with its event (17.4) until the
# Heavy forgets Tex at 36.47 s, when the fight's end takes it
BF_MAP=e34 BF_TEST_WARP="13.47,me,-9.07,-41.01,-41" BF_TRIGGER_FIRE="h_154291c9,0,3.0;h_19dcd8d6,0,3.0;h_02d5896c,0,3.0;h_0bd2b9fa,0,3.0;h_ee85eb1b,0,3.0;h_fc8b8a37,0,3.0;h_13ef6bc7,0,3.0" BF_TEST_HEALTH=5000 BF_NO_SQUAD=1 BF_TEST_TURN="13.97,40" BF_BRAIN_LOG=1 BF_ROUTE_LOG=2 BF_GOAL_WATCH=0.25 BF_MUTE=1 BF_BACKGROUND=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=1000 BF_CAPTURE_EVERY=50 cargo run --bin bf_play
# (#386) take06's staging with the squad on: the Frag Ugly's IN_GROUP throws at the squad's cluster (the squad shoots it
# meanwhile; its first throw comes on its walk to cover, ~28.7-29.7 s). The other mutants put far off at 28.5 s, once their
# spawn triggers have fired (h_e187e355 27.3 s, h_14b9e823 28.3 s), so none stands within 18 m of the throw point (the friend guard):
BF_MAP=e23 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="24,me,-63.59,51.01,26" BF_TEST_PUT="24.5,h_eef1a370,-64.12,46.83,0,900;28.5,h_14b9e823,-30,90;28.5,h_f5f8f2ca,-28,92;28.5,h_e2d31cac,-26,94;28.5,h_e187e355,-32,92" BF_TEST_TURN=25.5,10 BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_THROW_LOG=1 BF_GRENADE_LOG=1 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#386) the EVT_TGT_ENTRENCHED throw on a clean stage: no squad, Tex on his cover point (-65.3, 54.8) from 24 s facing the Frag
# Ugly, which is put 17 m north-west of him at (-71.4, 38.5), every other level mutant put far off: the post every 3 s (kept by the
# Ugly's cover goal while it holds the point), the throw from its 6 m side point at about 26 s (and, at 15 Hz, again at 38.3 s);
# the parent personality h_f0330ad7 (#389): with its own h_e399930f it runs GOAL_ALERT from 16.8 s and throws first at 27.6 s
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-65.3,54.8,-65.3,54.8 BF_TEST_WARP="24,me,-65.3,54.8,20" BF_TEST_PUT="24.5,h_eef1a370,-71.4,38.5,0,900;24.5,h_14b9e823,-30,90;24.5,h_e2d31cac,-28,92;24.5,h_f5f8f2ca,-26,94;24.5,h_e187e355,-32,92;24.5,h_e880d3c3,-34,94;24.5,h_e8008de4,-36,96" BF_TEST_TURN=25.5,30 BF_TEST_HEALTH=5000 BF_TEST_PERSONALITY="h_eef1a370,h_f0330ad7" BF_BRAIN_LOG=1 BF_THROW_LOG=1 BF_GRENADE_LOG=1 BF_COVER_LOG=1 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#386) a throw from take06's crouch: no squad, the Ugly crouched at h_157fd721 from 30 s, EVT_TGT_IN_GROUP posted at 31 s: the goal
# ends the cover, the stand-up has begun when the use comes and nothing is thrown; DEBUG1 starts again and finds its point 0.67 m off.
# The parent personality h_f0330ad7 (#389), or GOAL_ALERT comes first. (On main 498359d the Ugly is still 0.9 m from the point at
# 30.5 s and the throw at 31.13 s plays: the staging has drifted since #386, not checked which change)
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="24,me,-63.59,51.01,26" BF_TEST_PUT="24.5,h_eef1a370,-64.12,46.83,0,900;24.5,h_e8008de4,-36,96;28.5,h_14b9e823,-30,90;28.5,h_f5f8f2ca,-28,92;28.5,h_e2d31cac,-26,94;28.5,h_e187e355,-32,92" BF_TEST_TURN=25.5,10 BF_TEST_HEALTH=5000 BF_TEST_AI_THROW=31,h_eef1a370 BF_TEST_PERSONALITY="h_eef1a370,h_f0330ad7" BF_BRAIN_LOG=1 BF_THROW_LOG=1 BF_COVER_LOG=2 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#386) a throw that takes over a walk away: no squad, Tex at (-65.3, 58.0), the other mutants put away (again at 21.5 s: they walk
# back); the Frag Ugly takes h_e4690f7a, GOAL_MOVE_BACK starts for it at 22 s and EVT_TGT_IN_GROUP is posted at 22.4 s: "MOVE_BACK over:
# GOAL_THROW_GRENADE takes over". Since #389 the Frag Ugly (personality h_e399930f) runs GOAL_ALERT at its first sighting of Tex,
# which would cover the walk and the throw: BF_TEST_PERSONALITY gives it its parent h_f0330ad7 (the same lines without event 88)
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-65.3,58.0,-65.3,58.0 BF_TEST_PUT="9,h_e187e355,-30,90;9,h_14b9e823,-28,92;9,h_e2d31cac,-26,94;9,h_e880d3c3,-34,94;12.5,h_e8008de4,-36,96;13.5,h_f5f8f2ca,-32,92;21.5,h_e187e355,-30,90;21.5,h_14b9e823,-28,92;21.5,h_e2d31cac,-26,94;21.5,h_e880d3c3,-34,94;21.5,h_e8008de4,-36,96;21.5,h_f5f8f2ca,-32,92" BF_TEST_HEALTH=5000 BF_TEST_MOVE_BACK=22,Ugly,-68,46.6 BF_TEST_AI_THROW=22.4,h_eef1a370 BF_TEST_PERSONALITY="h_eef1a370,h_f0330ad7" BF_BRAIN_LOG=1 BF_THROW_LOG=1 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#386) a cover grenadier on open ground: the Frag Ugly made one (BF_TEST_GRENADIER), Tex 11.7 m from its cover point; its walk to the
# point pushes the throw at 16.9 s (14.5 m, power 0.36) and the cover goal goes on after it; the parent personality h_f0330ad7
# again (BF_TEST_PERSONALITY, #389), or GOAL_ALERT's run to the alert point takes the walk's place
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-65.3,58.0,-65.3,58.0 BF_TEST_PUT="9,h_e187e355,-30,90;9,h_14b9e823,-28,92;9,h_e2d31cac,-26,94;9,h_e880d3c3,-34,94;12.5,h_e8008de4,-36,96;13.5,h_f5f8f2ca,-32,92" BF_TEST_HEALTH=5000 BF_TEST_GRENADIER=h_eef1a370 BF_TEST_PERSONALITY="h_eef1a370,h_f0330ad7" BF_BRAIN_LOG=1 BF_THROW_LOG=1 BF_COVER_LOG=1 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#388) take08's first pair: Tex warped to (-57.7, 64.8) at 25 s; the ledge Ugly (h_e8008de4, its 7 m home area) put at its home facing him
# (it sees him 33 m off, its cover pick finds no point and its ATTACK_VARY starts: both call), the Molotov Mutant (h_e2d31cac, a 100 m
# area) put 8.6 m from it facing away: it draws GOAL_INVESTIGATE, turns 1.2 s toward the first point of its route to Tex's point, runs,
# and is erased by its own fight at 27.33 s; the Ugly's later calls reach nobody (18.9 m)
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="25,me,-57.7,64.8,0" BF_TEST_PUT="24.5,h_e8008de4,-62.4,32.5,188;24.5,h_e2d31cac,-68,37,0" BF_TEST_HEALTH=5000 BF_ALARM_LOG=1 BF_BRAIN_LOG=1 BF_GOAL_WATCH=0.5 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#388) a kill: the Molotov Mutant (1 hit point) put 13 m from Tex, the Frag Ugly 12.5 m from it facing away, Tex's aim helper from 27 s:
# EVT_FRIEND_DEATH_NOISE at the Mutant's death reaches the Ugly, which draws NOOP, spawns USER9 / USER1 / RETURN_HOME, turns (USER9's
# INVESTIGATE_GUARD, 99) and loses USER1
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="25,me,-57.7,64.8,0" BF_TEST_PUT="24.5,h_e2d31cac,-68,52,180,1;24.5,h_eef1a370,-66,42,0;24.5,h_e8008de4,-30,90;24.5,h_f5f8f2ca,-26,94" BF_TEST_AIM_HOSTILE=27 BF_TEST_HEALTH=5000 BF_ALARM_LOG=1 BF_BRAIN_LOG=1 BF_COMBAT_LOG=1 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#388) the tutorial's bases with every spawn router fired, Tex far off: a call from _3 and then its death noise (the guard _16 drops the
# call at -1; _1's 15 m area refuses the point; _29 turns toward the killer's point)
BF_MAP=tutorial BF_TEST_GOTO=89,-55,89,-55 BF_TEST_PANEL=a,1 BF_TRIGGER_FIRE='trigger_router103,ENTER_DETECTOR,1;trigger_router38,ENTER_DETECTOR,1;trigger_router50,ENTER_DETECTOR,1;trigger_router22,ENTER_DETECTOR,1;trigger_router473,ENTER_DETECTOR,1;trigger_router_spawn_first_patrol,USER1,1;h_020415dc,ENTER_DETECTOR,1' BF_TEST_ALARM='8,TUTORIAL_terrorist_3;10,TUTORIAL_terrorist_3,death' BF_ALARM_LOG=1 BF_BRAIN_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#388) a shot in the back: the first patrol's two terrorists put 4 m apart facing away (heading 180) with Tex warped 8 m behind the rear one,
# whose contact is made by the shot, unseen: its call carries Tex's own point (h_e86ea0dd) and the front one turns toward the way to it
BF_MAP=tutorial BF_NO_SQUAD=1 BF_TEST_GOTO=89,-55,89,-55 BF_TRIGGER_FIRE='trigger_router_spawn_first_patrol,USER1,1' BF_TEST_WARP="13,me,10,50,180" BF_TEST_PUT="13.5,TUTORIAL_terrorist_18,10,58,180,900;13.5,TUTORIAL_terrorist_2,10,62,180,900" BF_TEST_HEALTH=5000 BF_TEST_AIM_HOSTILE=14 BF_TEST_PANEL=a,1 BF_ALARM_LOG=1 BF_BRAIN_LOG=1 BF_COMBAT_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#388) CLOSE's start asks for the contact's point again: a long-range call about Tex at 10 s, Tex warped away at 10.3 s during the friend's
# 1.1 s turn: "CLOSE's start asks for the point again (0x32ad5): h_fea14f4f (-31.3, 59.9) now, h_10df1d8d (18.0, 34.6) when the goal began"
BF_MAP=tutorial BF_NO_SQUAD=1 BF_TEST_GOTO=89,-55,89,-55 BF_TRIGGER_FIRE='trigger_router_spawn_first_patrol,USER1,1' BF_TEST_WARP="8,me,12,20,0;10.3,me,-20,60,0" BF_TEST_ALARM='10,TUTORIAL_terrorist_2,long' BF_TEST_HEALTH=5000 BF_TEST_PANEL=a,1 BF_ALARM_LOG=1 BF_BRAIN_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#387) the hearing takes of todo/387-hearing on e23: the level-start Ugly h_eef1a370 put where the takes' 83302960 stood, the other
# mutants deaf and blind (the takes froze them). OTHERS stands for
# BF_TEST_VISION="h_e8008de4,0.01;h_f5f8f2ca,0.01;h_e2d31cac,0.01;h_e187e355,0.01;h_14b9e823,0.01;h_e880d3c3,0.01" with
# BF_TEST_HEARING the same names at 1000000. take04: Tex 8 m behind it fires one round at 27 s and is warped away at 27.6 s: INVESTIGATE,
# the turn (1.2-1.3 s), CLOSE toward his new point (the first leg east, behind the view: the Ugly backs up 1.2 s, #444), then it runs;
# PATH_TOWARD_HOME at the leash's edge 1.86 s in (the game's 3.0: hearing.md, take04's way home), home 1.77 m from the centre
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_PUT="24,h_eef1a370,-64.12,46.83,-95" BF_TEST_WARP="24.5,me,-71.79,43.62,33;27.6,me,-50,96" OTHERS BF_TEST_TRIGGER=27.0-27.3 BF_TEST_HEALTH=5000 BF_ALARM_LOG=1 BF_HEARING_LOG=1 BF_GOAL_WATCH=0.1 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# take08: the blind Ugly at the leash's centre facing west, Tex 8 m east firing north (the goal far off, BF_TEST_GO_AT=999 holds him): the
# whole INVESTIGATE_CLOSE, done 2 m short of his point, then standing
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-63.4,300 BF_TEST_GO_AT=999 BF_TEST_PUT="24,h_eef1a370,-71.4,44.4,90" BF_TEST_WARP="24.5,me,-63.36,44.2,90" BF_TEST_VISION="h_eef1a370,1;..." OTHERS BF_TEST_TRIGGER=27.0-27.3 BF_TEST_HEALTH=5000 BF_ALARM_LOG=1 BF_HEARING_LOG=1 BF_GOAL_WATCH=0.1 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#444) take09's second shot: the blind Ugly (its view on its body: put facing -20.7, the take's face -69.3) 3.7 m south of Tex at
# (-72.99, 49.8), who fires north at 27 s: the turn 1.2 s, then CLOSE's first leg lies 150 degrees behind the view and the Ugly backs up
# (BACKSTEP, MOVE_LEFT_BACK_SLOW 0.6 s, 0.68 m; the take's 0.52-0.56 s, 0.70-0.81 m) and swings round at 720 degrees a second. The feelers
# off, BF_AVOID_OFF=1: the demo's meet a boulder there that the game's did not (hearing.md)
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-72.99,300 BF_TEST_GO_AT=999 BF_TEST_PUT="24,h_eef1a370,-72.12,46.15,-20.7" BF_TEST_WARP="24.5,me,-72.99,49.8,0" BF_TEST_VISION="h_eef1a370,1;..." OTHERS BF_TEST_TRIGGER=27.0-27.3 BF_TEST_HEALTH=5000 BF_AVOID_OFF=1 BF_TURN_LOG=1 BF_ALARM_LOG=1 BF_HEARING_LOG=1 BF_ROUTE_LOG=1 BF_GOAL_WATCH=0.1 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#444) e34's opening Shrike Hounds: their first walks start behind their view and they back off in their BACKSTEP whichever
# side the pick asks (ms_hound has no side-back steps: its MOTIONs send those requests to BACKSTEP), the body held on the move's
# reverse, then swing forward once (BF_TURN_LOG's mt and back; the two hounds 0.3-0.5 s and 1.23-1.6 s in)
BF_MAP=e34 BF_TEST_GOTO=-83.39,-82.79,-83.39,-82.79,27 BF_TEST_HEALTH=5000 BF_TURN_LOG=1 BF_CAPTURE=<dir> BF_CAPTURE_FPS=30 BF_CAPTURE_FRAMES=150 BF_VIEW_AT=-98.0,34.5,-87.5,0,-90 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#444) e05's opening: the Red Hands with their guns up run facing their move, the gait leaving the body the drive turns
# (BF_GAIT_LOG's body and move; a Red Hand runs off after its back step about 23-25 s in)
BF_MAP=e05 BF_TEST_GOTO=43.96,-59.89,43.70,-59.74,48.5 BF_TEST_HEALTH=5000 BF_GAIT_LOG=1 BF_TURN_LOG=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=900 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#444, round 3) the same run's dashes: no turn-log row at the dash's level (level 4/4) plays MOVE_LEFT / MOVE_RIGHT, the side step
# the pick commands while dashing being played as the dash (nav/steering.md "The pick")
# (#444, round 3) e34's fight: Tex walks to (-43, -80) from 4 s; the Shrike Hound round (-40, -78), its INVESTIGATE and RETURN_HOME
# changing places on the weapon-fire noises, backs off against the view the last goal left (BF_TURN_LOG's aim turns on across the
# changes, no jump; back-offs of 0.67 s at most)
BF_MAP=e34 BF_SCRIPT=off BF_TEST_GOTO=-83.39,-82.79,-43,-80,27 BF_TEST_GO_AT=4 BF_TEST_HEALTH=5000 BF_TURN_LOG=1 BF_GOAL_WATCH=0.2 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=620 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#444) the squad's walk for a character of an enemy's type: a Confed Marine in the squad on the test map, Tex warped past it at
# 3 and 8 s: it backs off and side-steps (#363's pick against the view its stick turns) for about 0.5 s, then sprints after him
BF_TEST_GOTO=0,30,0,30 "BF_TEST_SQUAD=confed marine@mp_common/dm" "BF_TEST_WARP=3,me,-16,30,90;8,me,12,30,-90" BF_GAIT_LOG=1 BF_CAPTURE=<dir> BF_CAPTURE_FPS=30 BF_CAPTURE_FRAMES=360 BF_VIEW_AT=-9.4,6,23.4,0,-90 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play -- --test
# take05: Tex runs from the start at 24 s, dashing (the timer half run out), and is warped 8 m behind the blind Ugly at 24.5 s, dashing on
# west-south-west: his first post 12.9 m off draws INVESTIGATE_GUARD (1.2 s), the later ones are beyond 15 m
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-89.4,36.5 BF_TEST_GO_AT=24.0 BF_TEST_SPRINT=24.0 BF_TEST_PUT="23.5,h_eef1a370,-64.12,46.83,-95" BF_TEST_WARP="24.5,me,-71.79,43.62,67" BF_TEST_VISION="h_eef1a370,1;..." OTHERS BF_TEST_HEALTH=5000 BF_ALARM_LOG=1 BF_HEARING_LOG=2 BF_GOAL_WATCH=0.1 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# take01: a shot 19.8 m off, its point outside the 9 m area: heard, refused, nothing moves
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_PUT="23.5,h_eef1a370,-69.85,45.27,30" BF_TEST_WARP="24,me,-58.09,61.23,0" OTHERS BF_TEST_TRIGGER=26.0-26.3 BF_TEST_HEALTH=5000 BF_ALARM_LOG=1 BF_HEARING_LOG=1 BF_GOAL_WATCH=1 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# take02's rule: four mutants at the take's places round Tex, hearing 100, 100, 25 and the type's 50, one round at 25 s (take03's: the
# take's other places, every one at the type's 50)
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="24,me,-58.09,61.23,0" BF_TEST_PUT="24.2,h_f5f8f2ca,-73.63,48.79,0;24.2,h_eef1a370,-52.63,21.79,0;24.2,h_e8008de4,-73.11,-17.17,0;24.2,h_e2d31cac,-57.33,-8.77,0" BF_TEST_VISION="h_eef1a370,0.01;..." BF_TEST_HEARING="h_f5f8f2ca,100;h_eef1a370,100;h_e8008de4,25;h_e187e355,1000000;h_14b9e823,1000000;h_e880d3c3,1000000" BF_TEST_TRIGGER=25.0-25.3 BF_TEST_HEALTH=5000 BF_HEARING_LOG=1 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# a grenade's gunfire: BF_TEST_EXPLOSION drops Tex's grenades 6 m ahead of him every 1.5 s; the brains within 50 m of each blast re-post it
# as his gunfire at 80 m
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_PUT="24,h_eef1a370,-64.12,46.83,-95" BF_TEST_WARP="24.5,me,-71.79,43.62,33" OTHERS BF_TEST_EXPLOSION=1 BF_TEST_HEALTH=5000 BF_ALARM_LOG=1 BF_HEARING_LOG=1 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# take20: Tex throws an Energy grenade west-south-west at 26 s (a tap), the blind Ugly 2.4 m from him as at the take's blast, three blind
# mutants put at the take's far listeners' places (they walk home meanwhile: the take froze them), the rest deaf and blind; the Ugly's own
# re-post is queued before its 9 and asks e36f9a08 once, then GOAL_ALERT (the take's PURSUE is struck out)
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GRENADE_TYPE=Energy BF_TEST_GOTO=-56.5,101.8,-166.8,12.2 BF_TEST_GO_AT=999 BF_TEST_PUT="24,h_eef1a370,-74.20,43.52,90;24,h_e8008de4,-63.69,-12.73,0;24,h_f5f8f2ca,-28.46,14.81,0;24,h_e2d31cac,-45.21,-14.68,0" BF_TEST_WARP="24.5,me,-71.79,43.62,72" BF_TEST_VISION="h_eef1a370,1;h_e8008de4,0.01;h_f5f8f2ca,0.01;h_e2d31cac,0.01;h_e187e355,0.01;h_14b9e823,0.01;h_e880d3c3,0.01" BF_TEST_HEARING="h_e187e355,1000000;h_14b9e823,1000000;h_e880d3c3,1000000" BF_TEST_THROW=26.0,0.2 BF_TEST_HEALTH=5000 BF_ALARM_LOG=1 BF_BRAIN_LOG=1 BF_HEARING_LOG=1 BF_GRENADE_LOG=1 BF_NO_FADE=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# (#620) e23 with nobody disturbed, 240 s: the calm mutants' draws, walks, walks home and the 60 s lock in BF_IDLE_LOG=1's lines (the ledge Ugly: PAUSE_CROUCH 21 s from 13.47 s, the 60 s lock at 121.33 s)
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_IDLE_LOG=1 BF_BRAIN_LOG=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=3600 BF_CAPTURE_EVERY=15 BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none cargo run --bin bf_play
# (#620) take01's staging (#548's recipe above) with the look-around forced: the ledge Ugly sees Tex at 23.93 s with its muzzle at 1.60 m and takes him that frame (without BF_TEST_IDLE it is in the crouch it drew at 13.47 s, 0.77 m, and takes him the same frame; BF_TEST_IDLE=97,97,97,98 hangs the gun and the pick comes 3.5 s on)
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="24,me,-60.31,52.36,0" BF_TEST_PUT="23.0,h_e8008de4,-62.10,32.28,185,5000;24.5,h_e2d31cac,-28,92;24.5,h_f5f8f2ca,-26,94;24.5,h_e880d3c3,-34,94;24.5,h_eef1a370,-36,96;28.5,h_14b9e823,-30,90;28.5,h_e187e355,-32,92" BF_TEST_HEALTH=5000 BF_TEST_IDLE=98 BF_IDLE_LOG=2 BF_BRAIN_LOG=1 BF_NO_FADE=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=1000 BF_CAPTURE_EVERY=1000 BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none cargo run --bin bf_play
```
