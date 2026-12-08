*Part of [squad/](README.md), the former page `squad.md`.*

* Hits come from the game's effect library (common/effects-common.ale, read with
  `tools/ale_tool.py`) and the flesh world material (21, WMAT_FLESH_HUMAN). Every hit plays its
  debris bundle: blood_puff (smokecard.tga mist), bloodsplat_s (diffuse_big.tga droplets in a
  jet, under a weak gravity field) and giblet (a blood.tga spatter). Each ammo type adds its own
  hit effect and sound: ballistic sparks (Flint, Hawk), the cutter's long white streaks with a
  pale blue flash light (Brutus) and the laser's orange embers with an orange flash (Tex). The
  emitter / appearance numbers in `play_fx.rs` are those nodes' parameters, read as Freelancer's
  ALE ones (Brute Force hashes their names). Each hit also leaves the character's hit decal on
  the ground past them (h_14410af1: the game's white splat textures tinted 128,34,34,220; about
  1 m across, as in the captures) for 40 s, fading over the last 20. Flint bleeds grey: she's
  synthetic flesh (world material 24, WMAT_FLESH_SYNTHETIC), which the data says through her
  parts' collision: the material most of her parts' triangles carry is 24, the other three's
  21 (#128: `Game::flesh`, read at spawn into `Loaded::flesh`; this was an inference from her
  grey decals before), whose debris bundle h_1f7ca034
  is blood_puff_b, bloodsplat_b and giblet_b - the same nodes in grey and blue-grey, slower
  and smaller - and whose hit sounds for the heavier ammo are metallic. Her hit decal
  (h_02d017b7) is tinted 50,50,50. Each hit and death splat is one of the type's hit decal list
  (h_fb4bfc68), the pool its second list (h_efc2a874); the squad's lists hold one decal each.
  (The Shrikes, flesh 23, lay theirs by the game's own rule and blend: [enemies.md](../enemies.md),
  "Blood"; the squad keeps this reading until #150.)
  Verified with `BF_CHARACTER=1 BF_TEST_SUICIDE=1 -- --test`
  captures against Brutus (`BF_CHARACTER=0`): grey mist and splats for her, red for him; and
  (#128) Brutus killing her on the test map, frame for frame as before the flesh came from the
  data (character-types.md, "Verified").
* A hit on a living squad member (#471, `play_squad_hit.rs`): **the game never knocks it down.** The
  demo used to throw a member that took 15 or more (L-Shot, Bower, a close grenade) into its ragdoll,
  limp for 0.7 s and back up over 0.45 s (#129's reading of a capture, most likely the dodge clip it saw);
  that is gone, and the ragdoll is the dead's alone ([ragdoll.md](../ragdoll.md)). The code has no such
  reaction. Nothing in the damage path moves a living character: the damage handler (0x125600) asks for a
  shove only for a body that was dead before and after the hit, and FUN_00115f90's CBT_DAMAGED case and
  FUN_00125ad0 give the rumble, the HUD's marks, the hurt line and the blood and move nothing.
  CT_KNOCKDOWN (28) and CT_DIZZY (25) have one sender each, the starts of GOAL_KNOCKDOWN (0x40870) and
  GOAL_STUN (0x3f460), which no squad personality lists; the four's motion sets have no MT_KNOCKDOWN or
  MT_DIZZY, and a request for a motion type the current motion has no transition to changes nothing
  (FUN_0012eab0). A blast moves no living character either (FUN_00224a90 gathers a character met through a
  bone body as one entry and no push: only a built ragdoll, a dead body, is pushed). What a hit does
  depends on who took it:
  * **The controlled character**: the hit's own effects (the red marks and the bar, the hurt line, the
    blood and the decal) and nothing more: no goal, no motion. Taking control clears the brain's on bit
    (brain+0x14 bit 1, FUN_00129530 at 0x12961b), and the brain's damage handler (0x3dce0, its CBT_DAMAGED
    case 0x3e528) leaves at once with it clear (todo/145-hawk-actions take14, #73 take10, #28 take20: the
    marks and the bar, and the character carries on).
  * **An AI member**: its brain's reaction, a dodge or nothing. Its brain is a squad brain (brain+0x3c4 bit
    8) that starts in FOLLOW and is never in FREEWILL, so the `default` personality's STUN and KNOCKDOWN
    draws never reach it; its personality is its command mode's ([ai-table.md](ai-table.md)). A hit that
    doesn't kill posts, by the brain's EVT_DAMAGED case (0x3e756): nothing when the attacker is the member
    itself (its own grenade, 0x3e844) or there is none (a fall, a liquid, the trainer's `hit`; in the demo
    also a grenade, a gas cloud, an Energy bolt or a sonic ring thrown by an enemy, a level (a placed mine) or
    no one: they carry no thrower, the hit's `Who::Squad(OTHER)`, which is "no one" and not the squad's fourth
    member, `squad_hit::character_behind`; and a turret's bolt, below);
    EVT_DAMAGED_BY_PC (35) when the attacker is a character of a squad-flag type (type+0x1a8 bit 0: the
    four, a deathmatch class, a marine; the player's or the AI's); EVT_DAMAGED (13) when the brain knows an
    enemy and the attacker is a hostile it can see (with no enemy known, EVT_DAMAGED_NO_ENEMIES, 30, whose
    goal is no dodge; an attacker of the member's own squad, or none, posts it nothing). Two kinds of hit
    come through an object (#492, [scenery.md](../scenery.md), "Who did it"):
    * **An object's blast names whoever broke it.** The effects its break spawns are its killer's
      (FUN_00156300) and their damage areas name that owner as the attacker (FUN_0021ade0), so the blast
      posts what a hit of the killer's own would. A barrel the player shot posts EVT_DAMAGED_BY_PC on each
      member it hurts (a dodge by the mode's odds, below); one the member broke itself posts nothing (the
      member is the attacker, 0x3e844), nor does one hit by nobody (`BF_TEST_HIT`, the trainer's `hit`).
    * **A turret's bolt names nobody.** Its shooter is the turret's weapon, an object (FUN_0022bac0,
      0x22bb84-0x22bb96), so the hit carries no character (`damage::Hit::attacker`) and posts nothing,
      whoever runs the turret. The game's brain does post one event for it (under "What isn't the game's
      yet" below); neither dodges.

  What each command mode's personality makes of the two (`common/ai/personality.xml`; the goal is drawn by
  weight, FUN_00054c40):

  | mode (personality) | EVT_DAMAGED (13), priority 20.2 | EVT_DAMAGED_BY_PC (35) |
  |---|---|---|
  | Cover Me, FOLLOW (h_169b2725) | NOOP 2 : DODGE 1 (a third) | priority 15: DODGE alone (always) |
  | Fire At Will, WINGMAN (h_ea20a17d) | DODGE 1 : NOOP 4 (a fifth) | DODGE 1 : NOOP 2 (a third) |
  | Stand Ground, GUARD (h_155e52d6) | NOOP | priority -15: off |
  | Move To, MOVE_OUT (h_0f69b8b2) | NOOP (priority 20) | no entry |

  So a member the player shoots in Cover Me, the default, dodges whenever it can; on Stand Ground or Move To
  it never does. An event is taken when it is the heap's front and ranks above the running goal's own event
  (FUN_0003abe0): any positive priority over the base goal; a negative one is off; and while the member
  fights, its attack goal's EVT_ENEMY_SEEN (18) stands over EVT_DAMAGED_BY_PC (15) but not over EVT_DAMAGED.
  GOAL_DODGE's start (0x40420) is the enemies' ([enemies.md](../enemies.md): the type's MT_DODGE_LEFT or
  _RIGHT, a coin for the side, 5 m feelers with one flip, both blocked: refused). It sets the DODGE cooldown
  to 3 s; a start that refuses is struck out and the entry drawn again, so Cover Me's lone DODGE inside the
  cooldown drops the event; and the clip, Hawk's cartwheel or Brutus's shoulder roll (`Action::Dodge`), is
  uninterruptible (goal class 0x30). The start of GOAL_DIVE (0x40af0, from EVT_GRENADE_NEAR: the dive the AI
  makes from a grenade, kept) sets the DODGE cooldown, with the STUN, KNOCKDOWN and DIVE ones, to 7 s: a
  member that dives from a grenade doesn't dodge its blast. A shot that passes a member (EVT_SHOT_AT, 1.5 m)
  is still the demo's own draw, the wingman table's 1:7 in every mode ([ai-table.md](ai-table.md)), but it
  keeps the one DODGE cooldown now (`squad_hit::shot_at`, the review's): none is asked while it runs, and an
  ask starts it, so a burst of fire past a member gives a cartwheel each 3 s at most, as a hit's does, not one
  in eight of every round (about one a second under automatic fire, against Friendly Fire.mp4's 3.0-4.7 s).
  That is for the units whose dodge `squad_ai` plays and whose cooldown ticks (`squad_hit::plays_dodge`), the AI
  members and the brain units that follow. They ask none while held in place, while not standing (the hit's start
  refuses that too, so no cooldown is burned on a clip that can't play: a kneeling member gets no cartwheel, and a
  near miss no longer stands it up through the dodge key, as main's draw did) or on Stand Ground or Move To (whose
  goals clear the request every frame, as their personalities have no dodge for a shot). An enemy's brain, held by a
  script or not, and a test map NPC (a following one's request is played, but nothing ticks its cooldown) draw as
  main did, with no cooldown and no held test, so their random streams are untouched by the near miss.

  **The side is the body's.** The feelers probe the member's own sides (`vary::dodge_start_facing(u, u.yaw,
  ...)`) and `Player::dodge_side` carries the choice to `step_player`, which plays that clip whichever way
  the stick's push reads against the body: an AI member's `cam_yaw` is the leader's one frame and its own the
  next, and reading the push in the leader's frame could play the side the feelers had found blocked (the
  review's). A member the demo's AI isn't stepping (`Player::held_in_place`, set on the units whose dodge is
  played: a cutscene's hold or walk, `test_hold`, `BF_TEST_TARGET`'s first squadmate) takes no part: its hit posts
  nothing and its near miss asks nothing; a control switch clears a dodge asked of the member just taken over.

  **What isn't the game's yet, and what went with the knock-down** (the review's list; the first three are not
  done):
  * A thrown grenade, gas cloud or bolt of an enemy, a level or no one names no attacker (above). In the game
    the blast's attacker is its thrower (the leads' reading: a member's own grenade draws nothing, 0x3e844): an
    enemy's would post EVT_DAMAGED (an enemy known), so the member would dodge by its mode's odds; here it takes
    the damage and nothing else.
  * A hostile of a squad-flag type (an SDM bot) that hits a member knowing no enemy posts EVT_DAMAGED_BY_PC
    here, so a Cover Me member dodges. The game also posts EVT_DAMAGED_NO_ENEMIES for it (0x3e8e4-0x3e95c: it
    posts none only for a thrower of the member's own squad), FOLLOW's priority 16 over EVT_DAMAGED_BY_PC's 15,
    whose goal is GOAL_INVESTIGATE_GUARD: the member investigates before it dodges, an SDM bot's first hit.
  * A turret's bolt posts nothing here (#492: it names no character, above). In the game its attacker is the
    turret's weapon (FUN_0022bac0), an object: not the member (0x3e844), and with no character interface
    (vtable +0xec is 0 for an object that isn't a character, the code map's 0x112a10; 0x3e857-0x3e863), so
    neither EVT_DAMAGED_BY_PC (0x3e891-0x3e8df) nor EVT_DAMAGED (0x3e9e4-0x3e9fc) comes. But it isn't null (a null
    attacker leaves at 0x3e8ee-0x3e8f0) and FUN_0004b9c0 says no for an object, so with no enemy known the handler
    goes on to post EVT_DAMAGED_NO_ENEMIES (0x3e8fc-0x3e93b: a friend of its squad would leave at 0x3e903), whose
    goal (FOLLOW's GOAL_INVESTIGATE_GUARD) the demo doesn't make, as for the SDM bot above. Neither dodges. With an enemy known it posts the heavy / light events only, which draw nothing in any
    squad mode. **A friendly turret's bolt is no friend's hit to it either** (#494: the player's own turret, whose
    bolt takes no own-side share): a following member that knows no enemy should investigate it, and the demo's
    does nothing. **A turret's instant ray** (#543) **posts nothing in the game**: its record's attacker is null
    (FUN_00230040 writes 0 to hit+0x34, 0x23018d-0x230194) and the handler leaves a brain that knows no enemy alone
    at 0x3e8ee-0x3e8f0, so the bolt and the ray differ there (#540), where the demo treats them alike.
  * Brain units that follow (play_brain.rs `follows`, the marines) and test map NPCs that follow
    (`follow::npc_follows`) used to sidestep a hit one time in three (`land_player_shot`'s draw, which `squad_ai`
    played); that is gone with it. What is left of their dodges is the near miss's (a following brain unit's under
    the cooldown now) and, for the brain units, ATTACK_VARY's.
  * A member in the middle of a dodge doesn't dive from a grenade that lands: GOAL_DODGE's class is 0x30, and the
    event processing at the tail of FUN_0003abe0 (0x3b37d) takes no new event while the running goal's class has
    0x20 set ([code-map/ai.md](../code-map/ai.md), FUN_000560c0), so EVT_GRENADE_NEAR (28, GOAL_DIVE) waits for
    the clip's end. The demo matches (`step_player` starts a dive from a stand or a kneel and takes the request
    that frame, so a member mid-dodge drops it); whether the game's event is still queued at the clip's end isn't
    traced.
  * Two changes reach enemies and test map NPCs too, not only the squad: the Energy bolt no longer throws a
    living one, and `land_player_shot` no longer makes its `random(3)` / `random(2)` draws on every unit its shot
    leaves standing, which shifts that unit's random stream ([ragdoll.md](../ragdoll.md), "No knock-down").

  Footage: todo/reference/Friendly Fire.mp4 (AI Hawk under the controlled Tex's automatic fire: a cartwheel
  at about 1.2, 4.3, 7.25, 11.95 and 14.95 s, each on the first hit 3 s after the last one's start) and
  Friendly Fire 2 + Death Cam.mp4 (AI Brutus under single shots: a roll at about 1.5 s and 4.8 s) are Cover
  Me's lone DODGE and the 3 s cooldown, and nobody in either goes limp. **Guesses (the demo's):** the member
  "fights" when it sees a hostile now; the attacker of EVT_DAMAGED is "visible" when the member knows it as a
  contact; a member that isn't standing (kneeling, in a clip, in a special use) starts no dodge, since the demo
  plays one from a stand only, and a hit stands a kneeling member up as the dodge key does; a hit the brain
  takes restarts the follow's idle (a fit: Hawk stands upright for the 2.8 s between two cartwheels, where the
  demo's idle would have her kneeling 1.2-2.7 s after the clip); an enemy's hit on a member (EVT_DAMAGED) is
  unfilmed. Not done: EVT_DAMAGED_NO_ENEMIES's GOAL_INVESTIGATE_GUARD, the hit's recoil twitch (FUN_00127ff0)
  and the idle that turns cautious for 20 s after a hit.

  Hooks: `BF_COMBAT_LOG=1` prints each hit and then this module's line for it (the events, the entry's draw,
  the dodge or why none: "not taken", "busy: action Crouched", "the DODGE cooldown, 0.9 s left");
  `BF_TEST_HURT=<member>,<amount>:by=<who>,<s>` hits with a named attacker, a squad member (a friendly hit),
  `foe` (the first living test map NPC) or `npc<n>` ([chatter.md](../chatter.md)). `BF_TEST_EXPLOSION=enemy`
  sets the `=1` blast off as an enemy's grenade would be (thrown by no one, `team: Some(1)`: the members take its
  damage and log "no attacker"); `BF_TEST_NO_LANE=1` keeps the squad in the leader's line of fire (no step out of
  the lane: [the-follow.md](the-follow.md)), so a real burst keeps hitting or passing a member. `BF_TEST_KNOCK` and
  `BF_TEST_NPC_KNOCK` are retired: they print that and do nothing (an enemy's own knock-down clip is
  `BF_TEST_NPC_MOTION=<s>,<n|all>,knockdown`).

  Verified (#471, muted and in the background, 15 fps frames; each run on this build and on a build of main at
  42b4762, the demo's old knock-down):
  * Hits of 15 or more (`-- --test BF_CHARACTER=tex BF_TEST_FULL_SQUAD=1 BF_TEST_GOTO=0,0,0,-40
    BF_TEST_GO_AT=999 BF_TEST_HURT="tex,40,2.0;brutus,30,3.0;hawk,25,4.0;flint,20,5.0"`, with `:by=` the
    squad's attacker on the last three here): main's four go limp, the controlled Tex too; here none does:
    Tex has the marks and the bar only, Brutus rolls, Hawk cartwheels, Flint, kneeling, starts none.
  * An L-Shot hit (e34, Flint controlled, `BF_MAP=sdm_e34 BF_CHARACTER=flint BF_TEST_GOTO=4.3,33,3.1,60
    BF_TEST_GO_AT=999 BF_TEST_FIRE=hip BF_COMBAT_LOG=1`): 18.4 on Tex, who goes limp in main's build
    ("knocked down: tex") and dodges right here; a Bower's 3.4 and 2.4 on Tex (Brutus, `BF_TEST_GOTO=2.1,33,
    2.1,60`) draw the same dodge, then the clip refuses the next.
  * The odds and the cooldown by mode, Tex shooting Hawk each 0.4 s (`BF_TEST_HURT="hawk,1:by=tex,2.0,2.4,..."`,
    `BF_TEST_ORDER=hawk,wingman@1` / `hawk,guard@1` / `hawk,move,1.0,42.0@1` for the others): Cover Me a
    cartwheel on the first hit and the next 3.3 s on (the hits between refused by the clip and the 3 s
    cooldown; the footage's 3.0-4.7 s between cartwheels; 51 hits, 7 cartwheels, 3.2 s apart); Fire At Will
    3 dodges in 26 hits (11 drew DODGE: 3 started, 5 met the clip, 3 the cooldown); Stand Ground "off" at
    each of 26; Move To "no entry" at each of 26 while Hawk walks to the point.
  * An enemy's hit: a Shrike Soldier shooting Hawk (`-- --test BF_TEST_NPC="0.5,shrike soldier@m09_a,enemy,
    fight,-1.6,-26"`) draws EVT_DAMAGED and a dodge; the same hit from a Shrike no enemy is known for (the
    hook's `:by=foe`, 0 enemies known) draws nothing.
  * A grenade (`BF_TEST_THROW=1.0,0.5 BF_TEST_GRENADE_TYPE=Frag`, Tex's hits on Hawk each second): the dive at
    2.93 s sets her DODGE cooldown to 7 s; the hits at 3.5 and 4.5 s find the dive, those from 5.5 to 9.5 s the
    cooldown (4.4 s left, down to 0.4 s), the dodge comes at 10.5 s.
  * Deaths still ragdoll as on main: `BF_TEST_EXPLOSION=1` (a Frag set off 6 m ahead of the standing squad,
    Tex taking 12-13 and three members killed at once): 150 frames, none differs from main's.
  * No hit on the squad, nothing changes (`python tools/capture_diff.py frames`: 0 pictures differ): e34's start
    valley fight (`BF_MAP=e34 BF_SCRIPT=off BF_TEST_GOTO=-83.39,-82.79,-43,-80,27 BF_TEST_GO_AT=4`, 620 frames,
    29 hits on enemies), Fire At Will then Cover Me (`BF_TEST_ORDER="all,fire@1;all,cover@6"`, 450), e34's
    opening cutscene (`BF_MAP=e34`, 330) and a Medkit use (`BF_TEST_HEALTH=40 BF_TEST_MEDKIT=1.0`, 200).

  Round 2 (the review's fixes; this build against a build of main at 24ea32a, #468; the same hooks, muted and in
  the background, 15 fps frames):
  * **A blast thrown by no one** (`-- --test BF_CHARACTER=tex BF_TEST_FULL_SQUAD=1 BF_TEST_GOTO=0,0,0,-40
    BF_TEST_GO_AT=999 BF_TEST_GRENADE_TYPE=Frag BF_TEST_INSTANT_KILL=0 BF_COMBAT_LOG=1`, 120 frames):
    `BF_TEST_EXPLOSION=enemy`: Brutus, Flint and Hawk take 23.4, 18.8 and 10.7 at the first blast and each logs
    "no attacker ... nothing", at every blast after: no dodge. `BF_TEST_EXPLOSION=1` (Tex's grenade): the same hits
    post EVT_DAMAGED_BY_PC and the three dodge at 0.13 s, the later blasts finding the clip or the cooldown. Main's
    build knocks Brutus and Flint down at the third blast, on its non-lethal 23.3 and 19.0 (the first run of a
    non-lethal blast of 15 or more on living AI members: the test map's instant kill hid it): here nothing moves them.
  * **The near miss's cadence**: the unit test `the_near_miss_keeps_the_cooldown` runs 60 s of a shot passing every
    0.05 s past a standing member: each ask comes 3 s after the last at least, where the old draw asked each 0.4 s or
    so. A sustained real-fire run (`BF_MAP=sdm_e34 BF_CHARACTER=tex BF_TEST_GOTO=2.1,33,2.1,60 BF_TEST_GO_AT=999
    BF_TEST_FIRE=hip BF_TEST_NO_LANE=1 BF_AI_LOG=1`, 450 frames) is no check of it: Flint, the member on the line,
    kneels from 3.5 s (the gait log's `Crouched`), so the four "near-miss dodges" the build before logged at 3.7, 7.5,
    12.1 and 17.9 s were stand-ups through the dodge key, no cartwheels, each burning the 3 s cooldown (found in the
    re-review); with the standing test the same run asks none, nor does a Move To member (`BF_TEST_ORDER=flint,move,
    1.5,70@1`: it asked at 1.6 s before, to have `orders::move_out` clear the request). The members on their feet
    under fire are the ones that walk: with Tex running down the line (`BF_TEST_GOTO=2.1,25,2.1,70 BF_TEST_GO_AT=0.3
    BF_TEST_FIRE=hip BF_TEST_NO_LANE=1`) Flint, running in Cover Me, asks at 1.6 s and the cartwheel plays at once
    (the gait log's `Run Dodge { left: true }`); she runs out of the line, so it is the one in 450 frames.
  * **The side**: the unit test `the_side_is_the_bodys` (four body yaws, the camera half a turn off: the place the
    feelers probe lies along the side the motion names). In the game, Hawk hit every 3 s (`BF_TEST_HURT`, the
    leader's camera at `BF_CAMERA_YAW=0` and at `3.1416`, five dodges each, her body at -108 then -180 degrees):
    the side asked and the clip played agree every time, on the build before as well. The geometry that flipped
    it, the member's frame half a turn off its body's, didn't arise in those scenes, so the fix is shown by the
    unit test alone.
  * **No change where no squad member is hit** (`python tools/capture_diff.py frames`, 0 pictures differ from main's
    24ea32a): the 150-frame death blast (`BF_TEST_EXPLOSION=1`, three members killed at once), e34's start valley
    fight (620 frames, 29 hits, all of them the AI's shots, the squad's and the enemies': `land_ai_shot`) and
    e34's opening cutscene (330).

  Round 3 (the re-review's fixes; the same two builds):
  * **Only the units whose dodge is played take the new near miss**: the unit test `the_near_miss_keeps_the_cooldown`
    has an enemy's brain held in place (and kneeling) still draw and keep no cooldown, as on main, a test map NPC
    the same, and a following brain unit held ask none; a kneeling member, one in a clip and ones on Stand Ground
    or Move To ask none and burn no cooldown, and each asks again once it can play (cadence bullet above).
  * **The player's own shots on an enemy differ from main's**, as the listed change says ([ragdoll.md](../ragdoll.md),
    "No knock-down"): Tex's hip fire on a standing Shrike Soldier dummy (`-- --test BF_TEST_INSTANT_KILL=0
    BF_TEST_GOTO=0,8,0,7.3 BF_TEST_NPC="0.3,shrike soldier@m09_a,enemy,dummy,0,3" BF_TEST_FIRE=hip
    BF_CAMERA_PITCH=-0.12 BF_COMBAT_LOG=1`, 300 frames): 276 pictures differ from frame 24 (1.6 s), the first hit's
    knock-down playing clip 24 (2.0 s) in main's build and clip 23 (2.3 s) in this one. A fighting Soldier that
    strafes out of the line (`fight` in place of `dummy`) takes none of the shots there, and that capture is main's.
  * **No change elsewhere** (0 pictures differ from main's 24ea32a, this build): the death blast (150 frames), e34's
    start valley fight (620), e34's opening cutscene (330), Fire At Will then Cover Me (`BF_MAP=e34 BF_SCRIPT=off
    BF_TEST_NO_HOSTILES=1 BF_TEST_GOTO=-60,-79,-60,-79,30 BF_TEST_ORDER="all,fire@1;all,cover@6"`, 450) and a Medkit
    use (`BF_MAP=sdm_e34 BF_TEST_GOTO=-53.96,24.6,-53.96,24.6 BF_TEST_HEALTH=40 BF_TEST_MEDKIT=1.0`, 200).
* Death: the death cry (chatter e1213623 - the captures' deaths match its lines; ed35ffae for a
  fall's), a thud, a
  limp body that stays on a blood pool (the character's other decal, h_16d327fd), blood
  splashed round where they fall (the hit's blood effects sprayed up, and five of their hit
  splats on the ground within 1.4 m: the demo's choice, the game's own death blood isn't
  known; Flint's decals are dark grey, 50,50,50, in the data: she's a synthetic), their memory
  chip beside where they fell (below). Every line goes through the chatter gate and its one
  queue ([chatter.md](../chatter.md): the hurt lines, the death cry, the killer's line). The death
  cry's response picks the nearest teammate for its "X is down" reply ("Brutus is down!",
  "They've taken out Hawk."), whose variants need the alert value 0 where every squad member's
  is 10: so, as the code reads, no reply is heard (the demo said one half the time before #155;
  the xemu take A3 settles it). On the radar the portrait becomes the member's own skull (the characters'
  h_00c51907 icon) and the member's tab and health bar go.
