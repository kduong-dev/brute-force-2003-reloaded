*Part of [brain/](README.md), the former page `brain.md`.*

## Not done

* GOAL_ALERT and the identified contact (#389, #434): what isn't, or is a guess, is listed on
  [alert.md](alert.md) ("Not done, or a guess"): the stand-up from a crouch's timing, the first steps a frame late at
  15 fps, the overlay's look (not filmed), the squad's alert state, the scripted ALERTs of e16.

* A deathmatch bot's brain (#854): what isn't, or was found on the way, is listed on [bots.md](bots.md) ("Not done, or
  found on the way"): the corner width of #850's patch, mp2's ramp-foot crack and mp1's walkway skip (not met), one
  ledge grace width for every type (the game's is 0.8 x the type's radius), and
  healing and pickups (#864, #865). Its hunt and roam (#810: [bots.md](bots.md), "The hunt and the roam") leave the
  fight's stands that outrank it, what #939's way round a wall doesn't cover (a target no point sees, a leg to a point
  it can't walk: bots.md, "Not done"), and mp7's bots on its raised floors standing in their base goal until #858 (since, they leave by the pads, but
  for a bot fighting from one whose approach is over its budget; mp4's hunt since #851's walk grid). Its difficulty is
  done (#809: [bots.md](bots.md), "A bot's difficulty").

* The scripted goals at a point (#655): what isn't, or is a guess, is listed on [scripted-points.md](scripted-points.md)
  ("Not done"): the view's turn toward GOAL_ATTACK's look, IDLE's turn to open space, an IDLE with no point and an ATTACK
  with a record object (#235), the dormancy (#660), the run up m01_a's ramps 15% fast.

* EVT_HEALTH_LOW (5) for the level's characters: the game posts theirs from the damage handler (0x3e756-0x3e834,
  which skips squad brains), and what their personalities draw for it isn't in the demo. The squad's own heal is
  #329's ([squad/heal.md](../squad/heal.md)).

* #26: ATTACK_REPOS (h_0bb586cf's EVT_SHOT_BLOCKAGE goal: REPOSITION_LOS_TO_TGT's walk with fire;
  its start 0x2aab0 isn't read), investigating bodies (the noises are heard since #387: [hearing.md](hearing.md)).
* Of the idle variations (#620, [idle-vary.md](idle-vary.md) "Not done, or a guess"): the look-around's rise (the game's about 1 s from
  0.5 s after the pick, the demo's 0.2 s crossfade: the MOTION's 0.3 s `transition` isn't blended), GOAL_IDLE's facing turn at each start
  and its make-room step, the Shrike Hounds' head-look sweep (104 and 105 stand and walk as 97 and 100), `tired-idle` (the tiredness
  char+0x574), char+0x578 from damage to a player's character and FOLLOW's state 13, the spawn's `locomotion` on the goal record
  (the demo holds a `locomotion 1` spawn off its home as a stand under which the idle never runs, as #336 reads the record; a guess,
  and the hold ends only when a later RETURN_HOME ends otherwise), the followers' kneel (the Confed marines keep main's `rp_crouch_idle`
  until there is footage of the game's), the squad's holds (`draw_pause`, which differ
  from FOLLOW's inline IDLE_VARY: no redraw-once, a forced first kneel, no 60 s lock).
* Of the hearing (#387, [hearing.md](hearing.md)): (the cautious idle QG_RESET_CAUTIOUS_IDLE_TIMER starts, char+0x578 = 20 s of the motion
  set's `cautious-idle`, is modelled since #620), a missile's
  blast (FUN_0004d490 at 75 m) and an AI thrower's grenade as noises, the goals a heard event draws that the demo doesn't run
  (struck out: GOAL_TURN, 112, h_fee60d0c's answer to 48 and 52; GOAL_FOLLOW_HOLD_BACK, 132, h_e9b4c523's, the squad's follow
  personality's parent; GOAL_PURSUE, 10, the grenade's EVT_USER0), the route's first point as the game's route code picks it
  (take05 / take10's Ugly turned south, the demo's north), the idle gap of 0.10-0.24 s before CLOSE's first step, the standing
  enemy's body following its view (FUN_00119fa0; a body with no arm chain, the hounds', turns its feet to its aim since
  #655), GOAL_TURN's end at the push stage for anyone but a deathmatch bot (#951) and its corridor stand (FUN_00033b00), the
  controlled character as a listener (the squad's own brains would get the noises), and the squad AI's shots naming its target
  to a friend (its target isn't a brain's here). (Done in #444: a brain's walk backs up after a turn with FUN_001195c0's pick,
  and every enemy's body follows its move at the game's step, 288-720 degrees a second: [hearing.md](hearing.md) "CLOSE".) (ATTACK_VARY's strafes, crouches and dodges and
  `default`'s REPOSITION_LOS_TO_TGT are #385's: [vary.md](vary.md); the grenade throw is #386's:
  [throw.md](throw.md), what it leaves is listed there.)
* Of ATTACK_VARY's behaviours and the restarts (#385, #405; [restarts.md](restarts.md)): the goals
  the demo doesn't push, whose end would start the attack goal again too: DIVE (GRENADE_NEAR 28)
  (HIDE, event 93 at 27, which ATTACK_VARY's update posts as it fails with its target beyond the held
  gun's reach and unreachable, 0x2d94f-0x2d958, is #453's: [hide.md](hide.md)); GOAL_DODGE_RND (61, h_0bb586cf's EVT_SHOT_AT goal; its start 0x406f0 isn't
  read, so it's taken as refused and the entry comes to its NOOP); EVT_SHOT_AT's quick goal h_17b8a295
  (char+0x578 = 20 and a 4 s timer, not identified); ATTACK_GUARD_CROUCH's crouch (`default`'s goal at
  the home area's edge: the demo's 43 stands and fires); the goal record's 4 s (+0x84) that ends a goal
  resumed past it (0x37e07: the demo's restarts always start the goal); the line 0f79cae7 at a fire
  draw (#36); WALK_LATERAL's and WALK_BACK's walk (no enemy entry draws them; they'd walk as the runs do
  but at the walk); the feelers' rise on a slope for the dodges' 5 m test (FUN_00115b00); the gate's
  tick of the fire timer only when the demo has a target to fire at (the game's ticks it whenever the
  attack check gets past its reason 5, the target seen or not); the view's turn onto the look before a
  walk's first round (FUN_0004dc10: the demo's aim is on the target at once); the take's muzzle-blocked stand at e23's ledge (the
  demo's corridor to Tex below the ledge's edge isn't blocked there, so its ledge Ugly fires where the
  game's holds, take01 11.6-15.2 s, and posts no EVT_SHOT_BLOCKAGE: #244's corridor, not this goal's).
  **The test map's floor:** an NPC's strafes (3 m straight, no points) can take it where a pillar blocks
  its muzzle line, and there it holds fire with its fire timer standing still until the target moves: the
  game's answer is EVT_SHOT_BLOCKAGE's reposition, which needs world points, and a test map NPC has no
  brain to post it (the Red Hand 20 m from Tex: 38 s so from 21 s on; the 2.4 m walks before the third
  round hadn't met it).
* Of the cover (#384), not done: the squad's side (a squad record's 10 s re-pick, the leader's EVT_ORDER_* broadcasts, FUN_0002fa90's
  turns out of cover: no level character has a squad record); the arrival's slow-down
  (FUN_0002fba0); the look the pick sets toward its route (brain+0x478, the sensor's vtable +0x3c,
  brain+0x3c4 bit 14); the threat score's Molotov runner and grenadier cases; FUN_00023d00's second
  gun (the held gun's reach only); the flank test as the game's (it reads FUN_0004d140's answer
  alone, which is 1 out of reach too, and the ray only in state 2; the demo's needs the target in
  reach and the ray clear, from the target's hips and head since #244's fix round:
  `Sensor::sees_at`); the timed re-pick's gate
  for a pushed goal (+0x88 bit 13: the demo's pushed goals stand the cover goal aside, its end called,
  restarts.md, but for the cover grenadier's push, which pauses the cover goal, and the gate isn't
  modelled for it); FUN_000237b0's carrying on of the
  last seen place by the target's velocity (the sensor keeps no velocity: the peek's side takes the
  place itself); a crouch-walking type's walk kept crouched (FUN_0004d970 keeps the crouch at a walk
  for one; the demo's walk stands it up); a dodge sent while a hit reaction is due is dropped
  (logged). Guessed or inferred: the names of
  bits h_18ed19af and h_f9f3561f (read by their use: the crouch, the crouched fire), a dead
  character's brain letting its point go (the goal's end, inferred). As read and left so: the pop-up
  (state 8) and the crouched fire at a h_f9f3561f point (9) end only when the character is flanked
  (only state 7 counts the peek timer down); DEBUG1 left in ATTACK_VARY doesn't try cover again by
  itself (its update's retry is dead as compiled, answers-385 §2.3: the demo's every-frame retry
  went in #385's second round); with no target the peek's side is decided by the point's place (the coin's offset isn't added to
  it, 0x3057b). The draw again after a refusal uses the same number (the game draws a fresh one).
  Footage: C1-C5 (todo/26's shot list: the cover cycle's timings and peeks with the 23 s re-pick,
  the 8 m rule, the three hits, the flank with its +30 degrees, DEBUG1's half-hit-points cover)
  aren't filmed, nor answers-384's peek with the grenades off or a live read of the hips (the restart
  across a throw is take06's, [throw.md](throw.md)).
* Of the calls for help (#388): the look left and right (GOAL_INVESTIGATE_GUARD's update states 0 and 1, not
  reached as read: the game's guard has no look-around either), the alarm's bark (the turn's rate is the aim frame's since #387: 1.2-1.3 s for 160-175
  degrees, as the takes), the turn made standing (FUN_00033b00) and its end by the steering's character push, the shot list's
  K1 and K2 (never filmed): [calling-for-help.md](calling-for-help.md) has the list and the guesses.
* Of the fallback (#383): the Shadoon's rocks (118) and pound (117, which needs the Shadoon's skill class; the Supermutant's
  pound, 116, is #374's: [NPC skills](../skills/npc-skills.md)), which its entry draws
  first; the crouch-to-stand wait before the walk; the line fe56cd97; a squad type's walk (it has no
  drive). (MOVE_BACK's draw, ATTACK_VARY's RUN_BACK / WALK_BACK, and the 85 that stays queued under a
  preemption and starts the fallback again when it ends are #385's.) What a refused restart does with
  its event isn't read (the demo drops it with the goal).
* Of the goals on routes (#336): the follow-ups in [nav.md](../nav/not-done.md)'s "Not done" (e40's patroller
  called home each round of a chain that leaves its 15 m area, terrorist 6's pauses at two corners
  on its way home, e23's ledge Ugly stepping off its ledge on its way home).
* Of the sight ray and the muzzle corridor (#244): the pair table's schedule (FUN_00057890's
  intervals, five pairs an update, the bits kept between, the ray cast only while one has the
  other in reach) for every brain but a deathmatch bot's (#564; the bots' is #928's,
  [pair-table.md](pair-table.md), with its own not-modelled list): the rest read the ray and the muzzle bit every frame, where the game's bit
  trails the geometry by 0.083 s x 1-1.7 with a target (0.53 s alerted, 1.5 s neither), and
  shows the raise through it for a retest; the reach and the field of view from the game's
  points (the reach from the owner's position record to the target's; the fov test, 0x3d300,
  from the head node's place, char+0x3e8, along its matrix's Z column at the target's root
  node: the demo keeps its eye and looks along its aim or facing, at the target's hips); the ray
  cast at once when a contact is added or in GOAL_ATTACK_COVER's update; a body lying dead or thrown
  as a third character in the muzzle corridor (the game's meets its ragdoll, 0x1148f0); the refused gun's sinking to
  the character's own view after 0.2 s (#923, [sight-and-contacts.md](sight-and-contacts.md)); **the squad's
  EVT_SHOT_BLOCKED_BY_FRIEND** (34, to the shooter whose round struck one of its squad), which draws GOAL_REPOSITION_LOS_TO_TGT in Cover Me
  and Fire At Will ([alert-and-the-fight.md](alert-and-the-fight.md)): the squad here runs none of the attack goals, so a member
  that has struck Tex with its line to the target's head clear stays where it is and can strike him again; what steps aside instead is the
  one in **your** line (`squad_ai`'s FIRE_LANE, Reloaded's own). (EVT_SHOT_BLOCKAGE's
  goal, REPOSITION_LOS_TO_TGT, runs since #385's third round: [vary.md](vary.md).) And what the
  two takes show that the ray and the corridor don't
  explain: take07's first-patrol leader stands ~41 m from Tex and fires from 0.4 s after it's
  seen, where the demo's walks in to 26 m (the attack goal's mapping, #26) and, at take07's own
  spot, fires its hips-aimed rounds into the slope from there; take08's lava-yard terrorists fire
  from their homes for 25 s without a hit and then move (ATTACK_COVER's re-pick at 23 s, #384's),
  where the demo's 30 stops 26 m off on its run home and hits Tex from 6.7 s.
* The patrol's 4 s timers in FUN_0002b490 (brain+0x1e0 / +0x1e8, and a 0x1f / 0x20 call on the
  character for a type with type+0x1a8 bit 15) aren't read.
* A shot's EVT_SHOT_AT radius is the squad's 1.5 m (a guess); grenades and blasts don't tell a
  brain who threw them, but for the gunfire a brain re-posts for the controlled character's grenade (#387,
  [hearing.md](hearing.md)), whose contact is the thrower.
* A warp's FUN_0004c5e0 for a living character (it checks the home point again, FUN_0014f7a0,
  and goes through a world list at [0x469ab0]+0x1348; then the hostiles that had it as a contact
  get EVT_TGT_DISAPPEARED: its row in [code-map/ai.md](../code-map/ai.md)) isn't done.
* The marines' wingman follow (#331, [confed-marines.md](confed-marines.md)) sets them off at
  d0, 11.2 m, 1.2 and 2.0 s after Tex's first step against take11's about 1.5 and 2.1 s: within
  the take's sampling, without the game's ~0.15 s reaction lag (not traced).
* Of the scripted goals (#428, [scripted-goals.md](scripted-goals.md)): every goal of the ai-triggers' lists but
  GUTTERBALL and GROUNDSHAKE (taken as refused: PURSUE, SURPRISE, IDLE and TURN to a point, ATTACK, THROW_GRENADE
  at a point ...), GOAL_FINISHED's send, the hold mark, and take04's first bowl's pace. The exit events and the
  event-triggers' filters (#450) are done but for the limits in [event-filters.md](event-filters.md) ("Not done"): the
  throw's and the fallback's posts aren't in the queue the filters read, EVT_ENEMY_SEEN comes at a target's first frame, an
  unlocked scripted goal isn't replaced by the events taken over it, EVT_FIRST_ENEMY_SEEN (23) and EVT_KILLED_BY_PC (36) are never
  relayed (nine event-triggers wait on them), the relays follow the demo's delivery conditions where the game relays at the handler's
  head, and the handler's two early exits (a deathmatch, a dormant brain's refused messages) aren't modelled.
