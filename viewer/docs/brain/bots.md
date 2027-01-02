*Part of [brain/](README.md).*

## A deathmatch bot's brain (#854)

`src/bin/play_brain.rs` (`bot`, `personality_of`), `src/bin/play_bots.rs` (`give_brains`, `give_brain`).
The game's deathmatch runs no AI at all (todo/dm-bots/leads.md §1.1): its players are people.
Reloaded's bots (#852, [menu.md](../menu.md#dm-slots)) fight with the brain a level's character runs
(`think`: the rest of this folder), Reloaded's own use of it. Before #854 a bot ran a test map NPC's
fight (play_goals.rs `npc_fight`: the attack goal's approach and its stand-and-fire alone; with no
contact it stood where it started).

* **Made where the bot is made.** play.rs `begin_play` gives each bot its brain once `start_slots` has
  stood it on its point (`give_brains`). A respawn that makes a bot again (#853, play_slots.rs
  `respawn`) gives it a fresh brain once `respawn_on` has put it on its new point (`give_brain`), as
  the game's FUN_0008ada0 gives the character it makes again a new brain (FUN_00017b60).
* **The set-up** is the game's for a character of a squad type (FUN_00017b60, which a squad member's
  creation FUN_0008ada0 calls too; all twenty deathmatch types are squad types, type+0x1a8 bit 0),
  but for its home and its mode:
  * **No home**, Reloaded's own (the product owner's call on #854's review). The game's squad brain
    takes the character's own world point as its home (0x17bf0: brain+0x1ec = char+0x24c), but the
    game's deathmatch has no AI to give a bot's home a use. With it, a bot shot by an enemy it didn't
    know was sent back to where it started once the fight was over (`default`'s GOAL_RETURN_HOME for
    EVT_RETURN_HOME: five times on three arenas in #854's first round, each from its home already), and
    one that idled walked back there (GOAL_IDLE_VARY's walk home: mp8's Seer Slave from 9.7 s to 20 s,
    five points back toward its start). The brain starts as GOAL_HOME_POINT_CLEAR (0x36e40) leaves
    one (`home_gone`): a shot sends it nowhere, IDLE_VARY's walk home is refused (it draws again, and pauses after 64 refusals),
    and nothing tests the home area (FUN_00023630 answers inside with no home: EVT_PAST_HOME_AREA,
    GOAL_PURSUE's start). A respawn's new brain has none either.
  * **Its leash** is the squad brain's all the same: on (0x17c0b: brain+0x21c bit 1) with no bound
    (its radii, brain+0x214 and +0x218, are FLT_MAX: 0x17d2d-0x17d3a; the leads' reading of #659's
    -1). With no home it holds anywhere.
  * **Its sight** is its type's (`vision-range`, `half-fov`, its perception, stealth and hearing: there is
    no placement to override them), and so is **its accuracy** (h_12a04758, with no placement bonus).
  * **FREEWILL**, Reloaded's own. The game's fresh squad brain is in FOLLOW (FUN_00016ff0, brain+0x58 = 1
    at 0x17d26). A bot has no squad to follow (`Brain::follows` is false, its side is its team's in the
    match), so it runs its type's personality-freewill.
* **Its personality** is looked up as FUN_00018390 looks up a mode's (`personality_of`): the name if
  personality.xml has it, else the type's own (0x12df10's AI settings, whose first word FUN_0001ff70
  copies from the parse record: read as the same personality-freewill, inferred), else `default`
  (0x1077c687). Six of the game's twenty types name a personality-freewill that personality.xml lacks:
  mp_tex and the Confed Marine (h_066f2bf6), the Feral Colonist, the Feral Outcast and the Outcast Shaman
  (h_115ad7f3), and the Hunter Lord (h_145901da). They run `default`, each with the line
  `bots: bot <k> (<name>, <team>): its type's FREEWILL personality h_<x> isn't in personality.xml:
  `default` (h_1077c687) in its place (FUN_00018390)`. Reloaded's own fourteen name personalities that
  are there (h_f0330ad7 for most, the Supermutant's h_08cf55a2, the Molotov Mutant's h_f082a809, the
  three marines' h_1c0afb07, the Lesser Priest's h_048852ee, the Seer Slave's h_0709f96b). Its hit
  reactions draw from the same personality (`Player::enemy`, play_enemies.rs). `BF_TEST_PERSONALITY`
  names a bot by its label (`bot 1 (Feral Shaman`, contains, any case) as it names a level character;
  for one of the six the `bots:` line then says `BF_TEST_PERSONALITY's (h_<x>) in its place`.
* **What it does** is the brain's: its sight and contacts and the target pick, its personality's goals
  for EVT_ENEMY_SEEN (the cover goals with ATTACK_VARY's strafes, crouches and dodges, GOAL_ATTACK's
  approach on routes, PURSUE, REPOSITION_LOS_TO_TGT, the Molotov Mutant's ATTACK_MOLOTOV), the goals
  pushed over them (GOAL_DODGE for EVT_SHOT_AT, the hit reactions), what it hears (INVESTIGATE), its calls
  for help. What needs points the arenas lack refuses and the draw goes on: no cover point (the cover
  goals run ATTACK_VARY), no hide point (event 93 draws GOAL_HIDE, refused, and the event is dropped), no
  patrol chain. A deathmatch type carries no grenades (leads §4.3), so GOAL_THROW_GRENADE throws only
  what a hook gives (`BF_TEST_GRENADES=hunter lord,Frag:3`).
* **The approach's budget** (FUN_0002e800, #336: a route under the distance x 2.5, 2, 1.75 or 1.5 by
  how far, x 1.2 over a 10 m height difference): a target over it is unreachable for 2 s, and the bot
  stands and fires if it can. On mp2 Shadoon, on the plateau's start_point4, takes Brutus 93 m off, whose
  route of 185 m is over its budget of 140 m, and stands until a target comes up the ramp (20 s into a
  seven-bot match): #852's "Shadoon never moved". A target beyond the held gun's reach as well posts
  event 93 every frame from ATTACK_VARY's start and update (0x2ccf2, 0x2d94f), and with no hide point the
  goal is drawn again the next frame (mp1's Brutus from 0.73 s to 2.7 s): #453's rule, standing. Since #914 a bot closes
  in after 5 s of it: [a fight with nothing to do](#a-fight-with-nothing-to-do-914).

**Two fixes the bots needed, shared with the other characters the AI steers:**

* **A brainless NPC's route lasts** (play_follow.rs `let_go_followed`). play.rs's NPC branch called
  `follow::let_go` every frame, which dropped any route, so `npc_fight`'s approach and pursuit planned
  theirs again every frame, and a fresh route forgets the corner it was held at (FUN_00026d80's corner
  rule takes two steps: the corner point found with its next leg blocked, then closed to 0.6 m,
  `nav::Walker::step`). On main, mp2's seven bots (`BF_MATCH=2,-,7`, 22 s) planned the Molotov Mutant's
  GOAL_PURSUE 419 times, held at a corner 328 of them, Edward Kingman's approach 96 times. Now the
  let-go runs once, when an NPC that followed stops following, and a route lasts until its goal plans
  again (the bots' own brains: the Molotov Mutant's 13 plans in 22 s, 3 s apart). The bots have brains
  now, so this is for the NPCs without one: the test map's NPCs set to fight (and, till #936, a
  squad deathmatch's bot squads and the other team's squad). **Not for one of the squad's four types** (#854's review):
  no drive moves a squad type's brainless NPC (play_goals.rs `go`: its walk moves nothing), so the
  route its fight plans is never walked. Kept, it held a bot squad's Brutus, Hawk and Flint on sdm_e34
  in MOVE_LATERAL at speed 0 until the stuck rule put Brutus on its route's point at 41.0 s, 3.1 m
  onto Hawk (FUN_000425b0; 15 stucks in 60 s against main's none). Such an NPC lets go every frame as
  before, and stands and fires. While a route lasts the way the NPC faces is kept as the one it stands
  facing once the route is done (`Npc::face`), as the frame's let-go kept it, so a test map NPC that
  walked stands facing the way it went, as on main.
* **The ledge grace for a character the AI steers** (play.rs, the ground loop). The game's fall start
  gives every character its capsule's grace (FUN_0012b950 with FUN_00153780: a capsule of 0.8 x the
  type's radius, type+0x1d4, 1.4 m tall at the feet, any walkable triangle in it holding the character
  up). Reloaded's is a floor within 0.8 x the character's own type's capsule radius of its middle and no
  more than GRACE_DROP (0.1 m, Reloaded's own lower bound) under its feet (`LEDGE_GRACE`,
  `ledge_grace_of`, `GRACE_DROP`, `Arena::floor_around`; till #870 0.8 x BODY_RADIUS, 0.32 m, for
  everyone). Reloaded gave it to the controlled
  character only, and held one the AI steers wherever `floor_at` found no floor under its middle ("no
  floor under it"): over the arenas' seams on links the walk test passes (#850's `grace`). Now `here`
  and `floor` take the grace for everyone. On mp2 the seven bots were held
  148 times in 60 s at four places (the Molotov Mutant at (-14.24, 23.35) and (-25.33, 27.38), the
  Hunter Lord at (12.78, 50.39), Edward Kingman at (-9.64, 36.61)), two of them stuck for 2 s; with the
  grace none is, and no bot falls on any arena. A drop ahead (`ledge_ahead`) and a liquid that burns
  still stop them. The grace doesn't let a character fall: where it holds, the floor it finds is the one
  the character stands at.

**Verified** (`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, a scratch `BF_SAVES_DIR`, 1280 x 720 at 15
fps; the recipes below):

```sh
# seven bots on each arena (mp1-mp4, mp6-mp8: the game has no mp5), 60 s: their brains, goals, routes, stops, fights
# and respawns (#853), each respawn's new brain
BF_MAP=mp1 BF_DEATHMATCH=1 BF_MATCH=2,-,7 BF_GOAL_WATCH=1 BF_BRAIN_LOG=1 BF_ROUTE_LOG=1 BF_AI_STOP_LOG=1 BF_COMBAT_LOG=1 \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=900 BF_CAPTURE_EVERY=150 cargo run --bin bf_play
# the player (Red) 5 m in front of bot 1, the Feral Shaman
BF_MAP=mp1 BF_DEATHMATCH=1 BF_MATCH=0.5,-,7 BF_TEAM=red BF_TEST_GOTO=9.8,24.5,9.8,24.5,21 BF_TEST_HEALTH=5000 \
  BF_COMBAT_LOG=1 BF_GOAL_WATCH=0.5 BF_BRAIN_LOG=1 BF_CAPTURE=cap BF_CAPTURE_FRAMES=150 cargo run --bin bf_play
# the six types with no FREEWILL personality
BF_MAP=mp1 BF_DEATHMATCH=1 BF_BOTS="tex;confed marine;feral colonist;feral outcast;outcast shaman;hunter lord" \
  BF_BRAIN_LOG=1 BF_CAPTURE=cap BF_CAPTURE_FRAMES=90 cargo run --bin bf_play
# a throw: the Hunter Lord (`default`) given three Frags, EVT_TGT_IN_GROUP posted at 6 s
BF_MAP=mp1 BF_DEATHMATCH=1 BF_BOTS="feral shaman;brutus;hunter lord;shadoon;molotov mutant;edward kingman;seer slave" \
  BF_TEAM=red BF_TEST_HEALTH=5000 BF_TEST_GRENADES="hunter lord,Frag:3" BF_TEST_AI_THROW="6,hunter lord" \
  BF_BRAIN_LOG=1 BF_GOAL_WATCH=0.25 BF_CAPTURE=cap BF_CAPTURE_FRAMES=180 cargo run --bin bf_play
# a squad deathmatch's bot squads (#854's review): two beside the player's squad on sdm_e34, 60 s (`2,-,1,1,2`: one)
BF_MAP=sdm_e34 BF_MATCH=2,-,2,1,2 BF_BOTS_START=1 BF_ROUTE_LOG=1 BF_GOAL_WATCH=0.25 BF_AI_STOP_LOG=1 BF_COMBAT_LOG=1 \
  BF_TEST_HEALTH=5000 BF_CAPTURE=cap BF_CAPTURE_FRAMES=900 BF_CAPTURE_EVERY=10 cargo run --bin bf_play
```

* **Each bot runs the brain.** Every bot logs its set-up (`t=0.00 brain bot 2 (Brutus, No Allegiance): a
  deathmatch bot's (#854) at (10.2, 26.2, -28.0): no home (Reloaded's own), leash unbounded ..., sight
  50 m, field of view 90 deg, accuracy 50%, gun bonus -1, personality h_ee0bb6d4 (FREEWILL)`), its base
  goal (GOAL_IDLE_VARY, the Molotov Mutant's GOAL_IDLE), its contacts identified and its target. Over
  the seven arenas the goal watch's rows show `-` (the base goal), `attack: approach`, `attack: stands`,
  `attack: crouches`, `attack: MOVE_LATERAL`, `attack: DODGE_SHORT`, `PURSUE`, `REPOSITION_LOS_TO_TGT`,
  `ATTACK_MOLOTOV`, `ATTACK_FALLBACK`, `INVESTIGATE: runs to the point`, `INVESTIGATE: turns`,
  `GOAL_DODGE (EVT_SHOT_AT)`, `a hit reaction`, and with the hook `THROW_GRENADE` (the Hunter Lord from
  6.07 to 7.33 s at Edward Kingman 28.8 m off: `GOAL_THROW_GRENADE starts: its last place (7.4, 27.2,
  11.3), 28.8 m off, power 0.72`). **No bot walks home**: no `RETURN_HOME` row and no route to a home on
  any arena in 60 s, where with a home the first round had eight (five after a shot, each from home
  already, and three of GOAL_IDLE_VARY's, mp8's Seer Slave walking back toward its start from 9.7 s to
  20 s).
* **They fight each other.** Bots killed bots on five arenas in 60 s: mp1 3 (the Seer Slave by the
  Molotov Mutant's burst at 11.8 s, which takes the Mutant too, Brutus by the Feral Shaman at 13.1 s,
  the Molotov Mutant by Brutus at 53.5 s), mp2 4, mp3 7, mp6 7, mp8 6, and the player, who stands
  where he starts with no input, on three of them. mp4 had no walk graph and mp7's raised floors
  are reached only by teleporter pads (#858): their bots fire at what they see from where they stand,
  idle, and turn to what they hear. Since #858 the pads warp them and the routes take the pads
  ([nav/graph.md](../nav/graph.md#the-teleporter-pads-858-reloadeds-own)). Since #851 mp4 has a walk graph made from its ground
  ([nav/graph.md](../nav/graph.md#mp4s-walk-grid-851-reloadeds-own)), and its bots walk it: in the
  first recipe's 60 s (#851's first round, before #810's hunt) they planned 37 routes (main's 7
  plans, all the Molotov Mutant's pursuit, found none: "unreachable (the heap ran dry)"), for
  GOAL_ATTACK's approach, GOAL_PURSUE, GOAL_REPOSITION_LOS_TO_TGT and MOVE_LATERAL (in a fight and
  idling), and they fight: the Molotov Mutant runs the 6 entries of its pursuit from start_point5 up
  the hill toward Edward Kingman and kills him at 5.27 s, and Shadoon kills the Seer Slave at 45.33
  s. With the hunt (#810) they hunt and roam over it too ("The hunt and the roam", below).
* **A respawned bot fights with a new brain** (#853's respawn, play_slots.rs `respawn`). Every bot
  respawn logs a brain where it stands, with no home (mp1 4, mp2 5, mp3 8, mp6 9, mp8 6 in 60 s). On
  mp1 Brutus, killed by the Feral Shaman at 13.1 s, respawns at 19.20 s on start_point12, its brain at
  (14.0, 18.9, -15.2) (`t=19.13 brain bot 2 (Brutus, No Allegiance): a deathmatch bot's (#854) at
  (14.0, 18.9, -15.2): no home ...`, the bot's clock, a frame behind the match's), takes the Feral Shaman
  as its target at once (`attack: approach ... route 2/14 target Npc(1, ...)` at 20.00 s), hits it at
  22.67 s and 23.87 s and kills the Molotov Mutant at 53.47 s.
* **They fight the player.** The Feral Shaman takes the player (`Squad(3)`) as its target at 0.00 s,
  `the approach stops 5.1 m from its target (under 42.50 m): stands and fires`, and hits him 9 times in
  10 s from 2.67 s (`Feral Shaman (NPC 1) -> tex: roll 4.94 x damage-multiplier 0.62 ...`); the frames
  show its laser on him.
* **The six types** each log their `bots:` line and run `default` (the third recipe); the fourteen of
  Reloaded's own (`BF_BOTS="20;...;26"` and `"27;...;33"`) log none. With `BF_TEST_PERSONALITY="hunter
  lord,h_f0330ad7"` the Hunter Lord's line names the hook's (`BF_TEST_PERSONALITY's (h_f0330ad7) in its
  place`) and its brain line says so (`(FREEWILL, BF_TEST_PERSONALITY's in place of its type's
  h_145901da)`).
* **A squad deathmatch's bot squads** (the review's regression, the last recipe, against main aa3a88e0):
  with one bot squad (`2,-,1,1,2`) the 90 pictures are main's and the `state` lines differ in entity ids
  alone; with two (`2,-,2,1,2`) no stuck and no warp in 60 s (the first round had 15 and one warp, main
  none), the squads' Brutus, Flint, Hawk and Tex planning just the routes main plans (19, 14, 13 and
  4), and 83 of 90 pictures differ from 4.67 s: the other team's Hunter Lord and Shrike Heavy, of
  types of their own, walk their approach routes on (main planned theirs 107 and 172 times, here 3 and
  4), so the shots and the effects come at other times. The same on sdm_e13 (`2,-,2,1,2
  BF_BOTS_START=1`): main's three stucks and one warp (the Feral Outcast at 2.27, 4.40 and 6.53 s, put
  on h_fd29f4fc), nothing more; 76 of 90 pictures differ from 9.33 s, the Hunter Lord's 283 plans down
  to 7. sdm_e34 and sdm_e10 with two bot squads at their own points (`2,-,2,1,2`, no `BF_BOTS_START`):
  main's pictures.
* **Against main** (aa3a88e0, built in the same slot with `CARGO_INCREMENTAL=0`; `capture_diff.py`,
  every 15th frame and every frame's `state` line): e01 (`BF_AUTOPILOT=1`, 450 frames), e05
  (`BF_TEST_FIRE=1`, 450), e34 (`BF_TEST_GOTO=-53.56,30.81,-50.69,36.29 BF_TEST_FIRE=1`, 300), the
  tutorial (`BF_TEST_GOTO=-15.6,-87.4,-60,-75`, 300), e23 and m09_a (`BF_AUTOPILOT=1`, 450 each), sdm_e34
  with the autopilot (450), its squad deathmatch (`BF_MATCH=0.5,-,0,1,2`, 450), the same with a bot
  squad (`0.5,-,1,1,2`, 450) and a bot squad at the first points (`2,-,1,1,2 BF_BOTS_START=1`, 450): 0
  pictures differ, and the `state` lines differ in entity ids alone
  ([captures.md](../testtools/captures.md)). sdm_e34 with `BF_TEST_GOTO=0,0,10,10 BF_TEST_FIRE=1`
  (150 frames) differs from 4.67 s, 13 of its 30 pictures: Hawk, following the player up a steep slope,
  is held at the slope's edge ("no floor under it") in both builds, on main at (12.04, 3.90) from 4.67 s
  (58 holds, to 8.53 s), here at (11.61, 3.88) from 4.73 s (27 holds, to 6.47 s). Main held the move
  of 0.43 m (a run's frame) that took her middle past the edge; with the grace a floor within 0.32 m of
  her middle holds her up, the move goes, and the next is held, as the hold undoes whole moves. The
  0.43 m is that move, not the grace's width (hers would be 0.24 m in the game, 0.8 x her type's
  radius). The same grace moves two more holds, too small to see (the round-2 tester's runs): m03_a's
  end script (`BF_SCRIPT=m03_a_end,1`, 100 frames) differs from 4.67 s in 24 pictures by a few pixels at
  the frame's top, Hawk, Brutus and Flint held about 0.45 m further on at the end's ledge (Hawk at z
  145.92 against 146.40); and sdm_e34's test NPCs set to fight (`BF_TEST_NPC` Shrikes) differ from
  7.67 s in 67 of 90 pictures by about 60 px of radar blips, the squad's holds on the slope near (6, -9)
  down from 372 to 104. **Since #870** (the width by type, Hawk's 0.24 m): her hold on the sdm_e34 slope is the same, 27
  holds at (11.61, 3.88) from 4.73 to 6.47 s (the hold undoes whole moves, which sets it, not the width), and after it
  she goes on up to 0.64 m off her old path (Flint up to 0.30 m; `BF_GAIT_LOG=1`); m03_a's end script differs in 16 of
  100 frames by a few pixels (Hawk held at z 145.92 as before, Flint's and Brutus's ends about 0.1 m apart).
* **Unit tests**: play_brain.rs `a_missing_personality_falls_back_to_the_types_own_then_default` and
  `a_deathmatch_bots_brain_is_a_squad_types_set_up_in_freewill` (the set-up with no home, its own point
  not taken for one, and `think` drawing the attack goal for a contact), play_bots.rs
  `each_deathmatch_bot_gets_a_brain_in_freewill`, play_follow.rs
  `an_npc_that_never_followed_keeps_the_route_its_fight_planned` (a type of its own keeps its route and
  its facing, a squad type's route is dropped).

**Not done, or found on the way** (none is new nav machinery for this ticket):

* **The corner width.** #850's patch tests a corridor's sides at 0.4 m, the walk's corner rule at 0.8 m
  (FUN_00026a50, `nav::corner_blocked`), so a patched link can end at a corner where the rule fires. With
  the route kept from frame to frame a corner holds a bot briefly and it goes on: 0 to 10 holds a bot in
  60 s on the seven arenas (#854's second round, with respawns), each over within 1.6 s (the point
  reached, or the goal's next route; the 1.6 s mp1's Brutus at h_1daec4ab, 1.2 m off when held).
* **mp2's ramp-foot crack** (-19.75, 20.56) wasn't met: the Molotov Mutant walked h_07656217 and
  h_ee91855a at the ramp's foot from 9.2 s to 26.9 s and climbed the ramp. The grace doesn't cover a
  crack (`floor_at` finds its bottom).
* **mp1's look-ahead skip over the walkway's ledge** wasn't met as a fall: no bot fell past the drop stop's 2.75 m on any arena (the
  goal watch's heights; in the round-2 tester's 120 s mp1 run the Molotov Mutant stepped off 0.8 m and 2.0 m
  ledges at 41.8 s and 52.7 s, under it), and the drop-ahead stops were 1 to 27 a bot in 60 s in the first round,
  standing at an edge with moves of millimetres while it fires (mp1's Brutus at (8.2, -13.0), Edward
  Kingman at (2.8, 20.7)). With #853's respawns mp1's Molotov Mutant, made again at 17.9 s, was held at
  the walkway's edge 173 times from 32.8 s to 46.4 s, at (2.21, 20.83) and (4.84, 20.29), its moves a run
  off the edge: its GOAL_PURSUE and ATTACK_MOLOTOV took targets on the ground below in turn, each a new
  route over the edge (the target swap below), until it slid along the edge and went on. No fall.
* **A target that changes every frame** (a follow-up, with #244; done since #928 and #868). mp8's Hunter
  Lord planned 112 routes in 60 s, and mp6's Shadoon at 16.7-17.7 s one a frame: the muzzle corridor to one
  of two contacts is clear one frame and blocked the next, so the target pick (FUN_0004ab70) swaps them and
  each swap posts EVT_ENEMY_SEEN and starts the attack goal again. The game reads the ray and the muzzle bit on
  its pair table's schedule ([not-done.md](not-done.md), #244: every 0.083 s x 1-1.7 with a target),
  not every frame; the bots mostly stand and fire through it. **Since #928 the bots read that table**
  ([pair-table.md](pair-table.md)): in mp1's 60 s (the first recipe above) their targets changed 52 times
  against main's 341, two of them a frame after the last change (main's 214) and none back to the one
  before within 0.2 s (main's 192); what changes them now is a pair's test (38), a contact found, given or
  forgotten (10) and the squad type's threat order with no line changed (4). In longer matches some swaps
  back remained, nearly all two bots swapping every frame in step on the threat order with their lines clear
  (180 s: mp3's Brutus and the Hunter Lord, 36 changes each in 2.4 s), because every brain read the others'
  targets from the frame's start. **Since #868** each brain's threat reads them as the brains before it in the
  frame's loop (in Reloaded's own order, the bots' slots) left them, as the game's brains run one after another
  (FUN_000d9770; [sight-and-contacts.md](sight-and-contacts.md), "The target"): no such burst comes, and the swaps
  back within 0.2 s in 180 s fell from 37 to 1 on mp1, 69 to 0 on mp3, 12 to 1 on mp6 and 3 to 2 on mp7, the bots
  fighting as hard ([pair-table.md](pair-table.md), "What it shows", with the recipe). The walkway's case itself (the
  Molotov Mutant held at its edge, 32.8-46.4 s, before #928) no longer comes in this recipe's run, whose
  respawns fall at other times since #928; in that window the bots changed targets 34 times before the table,
  12 with it. #868 changes nothing in this recipe's 60 s but four threat figures in the cover goals' log (a
  target's x1.5 for a pick made earlier in the same frame; each verdict the same in this run, though such an x1.5
  can tip DEBUG1's take-cover test: [pair-table.md](pair-table.md), "Verified for #868").
* **Held at a bridge's edge after a dodge** (mp6's Shadoon, found in #854; now #869's, [held at an
  edge](#held-at-an-edge-869) below). In #854's first round mp6's Shadoon dodged
  (DODGE_LEFT) at 29.0 s to the east edge of the bridge at (-25.4, 35.0), its points down the middle at
  x -28.5, and its approach's moves from there went on pointing off the edge ("no floor under it",
  (0.2, -0.4) a frame) for 10 s: stuck three times, the third stuck put it on its next point h_1c0ca10a
  at 39.47 s. It wasn't the home's doing: the goal watch has GOAL_ATTACK's approach all through (its
  route of 13 entries planned at 29.33 s, then the stuck rule's detours), no walk home. Since #853's
  respawns the match goes another way from the first respawn at 13.9 s and that run no longer meets it;
  #869 reached it again with a warp to the edge.
* **The grace's width goes by type** (#870, the follow-up of this): 0.8 x the character's own type's capsule radius
  (type+0x1d4, objecttypes-common.xml), so Hawk and Flint 0.24 m, Tex 0.32, Brutus 0.4 (`ledge_grace_of`; 0.8 x
  BODY_RADIUS, the 0.32 m everyone had, where a type gives none). The arenas' graph is patched and its grid made with
  the narrowest, 0.24 m (play_nav.rs `GRAPH_GRACE`): at 0.32 m the patch made mp2's link h_016fc5d2 -> h_fc0af493, on
  which a Hawk is held (`BF_MAP=mp2 BF_DEATHMATCH=1 BF_MATCH=1,-,0 BF_CHARACTER=hawk BF_TEST_GOTO=3.2,60.5,3.2,60.5,48
  BF_TEST_ROUTE=h_fc0af493 BF_ROUTE_LOG=1`; with 0.24 m the route goes by h_0868f544 and arrives at 2.4 s). The seven
  arenas' data links are refused as before; the patch's own links change on mp1 (16 added against 18: h_0b584e52, a
  point with no floor found under it within 0.24 m, is off the big component, which has 236 points of 237) and on mp2
  (83 against 87), and on no other arena. A bot's own tests of its way (`ground_way`, `body_way`, `body_on`,
  `body_link`) take its own width. So does the bot's ground (`bot_ground`, `bot_lift`): walking every arena's floors in
  0.1 m steps finds 6 (mp3) to 55 (mp2) spots an arena where 0.24 m doesn't reach the rim that 0.32 m did, slivers 0.5
  to 0.64 m across (on mp6 one runs diagonally from (-6.4, 7.1) to (-8.4, 9.6), 0.7 to 1.6 m deep). A Flint or Hawk
  bot there drops in where there is a floor below (6 to 23 of those spots an arena), as the game's would, or is held
  ("no floor under it"). 12 matches of seven bots for 60 s (mp1, mp2 and mp6, the default roster and one of Flint,
  Hawk, Brutus and Tex; `BF_SLIDE_LOG=1`) met none: the bots walked off where those of the build before did, but
  for one Seer Priest (whose width hasn't changed) at (-33.9, 29.6) on mp2, the match having gone another way.
* **A bot never heals and picks nothing up** (#864, #865). The AI's medkit heal (play_heal.rs: the poll
  FUN_0001ab90, EVT_HEALTH_LOW's GOAL_HEAL) runs for the squad's brainless members alone, and the
  walk-over pickups take only the squad's (play_pickups.rs, `in_squad`): a bot neither uses a medkit
  nor takes a gun, ammo or a medkit off the floor.
* **When it sees no one** it hunts or roams since #810: [the hunt and the roam](#the-hunt-and-the-roam-810) below.
  (Its difficulty, H, is #809's: [a bot's difficulty](#a-bots-difficulty-809) below.)

## Held at an edge (#869)

The drop stop (play.rs `update_player`, [nav/ledge-stop.md](../nav/ledge-stop.md)) is Reloaded's own:
where a move would take a bot where there is no floor, over a drop or into a liquid that burns, the move
is taken back. The game's AI has no such refusal: its characters go over. So a bot whose steering points
over an edge stands there trying.

**What held one** (mp6's bridge, traced on the build before the fix):

* The route's first leg: the plan drops the bot's own point when the corridor to the second point is
  clear (FUN_00041320), a test of walls alone (FUN_000410a0), and the straight way on cuts across a notch
  in the deck.
* The feelers (FUN_00018c40, which the steering FUN_000255d0 runs), tilted down by the drop ahead, meet
  its side as steep terrain and steer the bot off the deck.
* Once down the slope beside the deck, the deck is 0.9 m up, more than a walk's step (one slid on to
  the lower ledge, 5.6 m down).

Nothing gave it up in time. Each re-plan (GOAL_ATTACK's every 4 s) goes from the same spot the same way,
and each new walker starts the stuck rule's (FUN_000426b0) time again: it takes three stucks in a row at
one own point to put a character on (FUN_000425b0). A change of target starts the attack goal, and so its
walker, over again as well. Before #928 a held bot's target could flicker every other frame ("A target that changes
every frame" above), so the stuck rule never fired: a staged Shadoon stood on the lower ledge from 100.1 s
until it was killed at 114.47 s. #928's pair table cut the swaps, but a bot that sees several contacts
still has bursts of them, so the third stuck comes late: a staged Shadoon's attack goal started 8 times
in the 3.4 s from 105.87 s, and the third stuck put it on only at 111.33 s, after 2 s without one.

**The rule** (play_routes.rs `walk_held`, Reloaded's own, bots only; the campaign's characters are as
before): a bot that walks a route for 2.5 s without getting half a metre from one spot is put at its
route's current point, as the stuck rule's third stuck puts it (FUN_000425b0). #869 counted only the
frames the drop stop held, within 1 m of where they began; since #933 the rule asks where the body is,
not what holds it ([below](#held-at-a-wall-a-truss-or-a-shore-933)). The 2.5 s is the frames the bot goes
added up, with no more than 2 s between two, so a detour's stand or a dodge's step doesn't start them
again. It is a little over the stuck rule's 2 s, so that rule's first detour is planned before, but a bot
just off the detour's stand is put 0.2 to 0.7 s later if it's still at the spot (below, "Not done"). Only
the bot's own move counts: one it asks for (the move asked 2 or more, as the stuck rule's `pushing`) or a
dodge, not a push's on one standing or a knock-back's (a hit reaction playing), its legs at 0.5 m/s or more
(one standing at a lip drifts over it and has that undone every frame). A frozen frame (the pause menu, the
item list) counts nothing.

**Verified**, as #869 merged it, on mp6 (`BF_DEATHMATCH=1 BF_MATCH=2,-,7`, 1800 frames, `BF_ROUTE_LOG=1 BF_AI_STOP_LOG=1`),
on the tree with #928, #888, #884/#885 and #881/#883 merged, against main's build (5f25f229), counting held
frames that move 0.5 m/s or more:

* A Shadoon put at the bridge's east edge (`BF_BOTS="Shadoon:none;Brutus:none;-:none;-:none;-:none;-:none;-:none"`,
  `BF_TEST_WARP="20,npc1,-25.4,35.0,-90,31.5"` and the same at 45, 70 and 95 s): after the last warp it
  gets below the deck and runs against its side from about 96 s, and the stop holds it from 105.87 s.
  Without the rule the stuck rule's third stuck puts it on at 111.33 s; with it, it is put on at 110.07 s
  at h_e3616513, runs on and stands to fire a second later (`BF_VIEW_AT=-27.5,39.0,16.0,180,-32` shows
  it). A single warp at 10 s, which held it before #928, no longer does: it stands on the deck and fires.
* 16 seeds (`BF_BOTS_SEED` 852 and 1 to 15): main holds a bot 2.5 s or more 10 times (4 over 4 s, the
  longest 8.6 s, seed 8's Supermutant). With the rule 8 of those end in a put on, after 2.5 to 4.1 s (seed
  2's Molotov Mutant had no route point until 3.1 s; seed 11's Red Hand's count started again after a 2.9 s
  gap), one is the same 2.5 s with no put on, and one doesn't come (its match has gone another way). 8
  of the 16 matches differ from main's, each from its first put on (9 put ons in all).
* Seeds 28 and 31, of the tester's batch of seeds 1 to 31: 31's Seer Follower, held 5.7 s on main, is put
  on after 2.5 s (at 17.73 s); 28 is as main's, with no hold of 2.5 s or more.
* mp1, mp2, mp3, mp4, mp7 and mp8 are line for line as main's (mp3's Molotov Mutant, held 9.9 s before
  #928, isn't held there now).

**Not done, or found on the way**

* It moves the bot as the stuck rule's warp does, to its route's current point: in 11 of the 12 put ons of
  these runs 3.4 to 8.3 m across, from 2.2 m down to 6.1 m up (from below the deck). Seed 15's Shrike
  Heavy, 7.5 m below the deck, goes 16.4 m across and 7.5 m up, to the point where main's third stuck puts
  it 2 s later. Nothing walks it round the edge.
* A bot below the deck that ran against its side was stopped by the wall, not the drop stop, and #869's
  rule didn't count it: in the staged run above the Shadoon did so from about 96 to 105.87 s. #933's does.
* A bot held with no route isn't put anywhere: there is no point to put it at (seen at the edge on the build
  before #928, with seed 28's Supermutant; not there in #933's 132 matches).
* The campaign's AI has the same stop; it isn't changed.
* **The game keeps a route's best distance and stuck time over a re-plan in place** on its first entry
  (FUN_00012680 and FUN_00025730 reset them only when the index changes; FUN_0002e800 plans the attack
  goals' approach straight into brain+0x930), where Reloaded's `Walker::start` starts both afresh on
  every plan. So Reloaded's stuck rule can fire later than the game's after an approach's 4 s re-plan.
  #933 tried the game's way on 15 matches: as many long stays as before (below). Not changed (it would
  change every arena's and level's routes).

### Held at a wall, a truss or a shore (#933)

The drop stop isn't all that holds a walking bot. #869's tester saw bots run in place against mp6's deck
side and the truss over its lower walkway, #939 and #951 name places on mp1, mp4 and mp7, and #869's rule
counted none of them.

**What main had left** (e563e976), from the bots' places over time and not from a rule's count: 132 matches
(`BF_DEATHMATCH=1 BF_MATCH=3,-,7 BF_BRAIN_LOG=1 BF_GOAL_WATCH=0.2 BF_ROUTE_LOG=1 BF_AI_STOP_LOG=1`, 2700
frames). 98 are the bots' own: the default draw and `BF_BOTS_SEED` 1 to 31 on mp6, the default draw and 1 to
10 on mp1, mp2, mp3, mp4, mp7 and mp8. One is the bridge's recipe above. 33 have a player on the map
(`BF_TEST_GOTO` to a spot the bots reach or hear, `BF_TEST_HEALTH=100000`; 17 of them with
`BF_TEAM=blue` and seven named bots on red). A stay is a stretch of 3 s or more in which a bot asks a move
or its legs go and it stays within a box of 1 m by 1 m; it counts as held where, for 40% of it or more, the
body does under 0.5 m/s while the bot goes. (The rest are look-arounds at a noise, turns with a step
between, and walks to and fro in mp6's pit, #942.)

Main had 25 held stays over 4 s, 156 s in all and the longest 16.8 s. The places, and the longest stay there
on this build ("a wall" is whatever solid the logs don't name, a crate or a rock too):

| where | what holds it | main's stays over 4 s | the longest now |
|---|---|---|---|
| mp1 (-24.9, -25), a player behind it | a wall | 16.8, 8.0, 7.4, 7.1, 5.8 s | none of 3 s |
| mp1 (1.6, 29.9) | a wall | 10.8, 6.0, 4.2 s | 4.2 s |
| mp1 (-20.0, -9.2) | a corner tighter than its turn | 5.8, 5.8, 4.2 s | 4.0 s |
| mp3 (-14.8, 11) | a wall | 5.6, 5.0, 4.2 s | none |
| mp3 (21.0, 18.0) | a wall | 4.8 s | none |
| mp4 (20.5, -15.2) | a wall | 4.8 s | none |
| mp6 (10.9, 14.3) | a wall | 5.2 s | 3.4 s |
| mp6 (-40.8, 46.7) | a truss's leg | 4.6 s | 3.2 s |
| mp6 (-7, 36) | the burning trench's edge | 4.2, 4.2 s | 4.0 s |
| mp6 (0.4, 38.7) | a wall | 4.2 s | none |
| mp7 (32.0, -27.6) | the lava's shore | 8.8, 5.8, 4.6 s | 4.0 s |
| mp7 (-50.9, 40.6) | a wall | 8.4 s | none |

Of the ticket's own cases, none was left as it was: the bridge's recipe has no stay over 4 s (3.6 s at the
deck's side, (-26.6, 33.1)), mp6's seeds 28, 31, 13 and 24 none of 3 s, and seeds 18 and 20 have theirs at
other places (the table's). No bot was held at an edge with no route; two were at mp1's wall (3.6 and 7.4 s), where
GOAL_INVESTIGATE turns a bot to a noise at a walk.

**Why the stuck rule is slow there.** It wants 2 s in which the bot comes no nearer, and puts it on only at
the third time in a row at one own point:

* It has no margin (FUN_000426b0, the game's): a body pressed into a wall shakes by up to 0.13 m or slides
  along it at 0.05 m/s, and each hair nearer starts the 2 s again. A Feral Outcast at a truss's leg on mp6
  was stuck only after 4.6 s, a Seer Slave in mp4's pocket 6.6 s after its last.
* Each new goal's route, and each re-plan, starts it again.
* Where a target's own world point is the bot's own, the route is one entry at the target's place
  (FUN_000416a0), with no point to be put at. Each stuck ends the route, and the goal plans the same line
  again: mp1's Tex ran in place for 16.8 s in GOAL_PURSUE, his target 3.7 m off behind a wall.

**The rules** (play_routes.rs; deathmatch bots only, Reloaded's own):

* **The count asks where the body is** (`walk_held`, once the frame's moves and every hold on them are made):
  the rule above, whatever stops the bot: the drop stop, a wall, a truss's leg, a crate, or a liquid that
  burns, where the routes' safety net stands it with its legs still (`shore`). The half metre is less than
  #869's metre, which was for the drop stop's holds alone: a bot turning about at a corner can be 2.6 s
  within a metre and still get on. A second spot is taken half of the 2.5 s into the count and goes on in its
  place when the bot leaves the first one's half metre: a body slides along the wall it's pressed into, and
  mp1's Edward Kingman, half a metre from his first spot after 2 s, had his whole time again (4.8 s at the wall).
* **A quarter of a metre nearer** (`progress`, `HEADWAY`): only that is getting on to a bot's stuck rule. A
  body that shakes, slides, or goes round and round a corner point its turn is too wide for (a Fire Hound at
  mp1's h_0bd7d3f8, 10.8 s) gets the rule's detour after 2 s. In the 132 matches below the count put the bot on
  within 2 s of 15 of the 190 detours and re-routes, before it got away ("Not done"), and not after the other 175.
* **A straight way it was held on is no route** (`no_way`): with no point to be put at, the count ends the
  route instead, and the same way again is refused: a plan at a target on the bot's own world point, while the
  bot is within a metre of there and the target within 2 m of where that way went (as far as one a hunt left
  alone moves to be taken up again, #939). The goals have their answers to no route: GOAL_PURSUE ends, the
  approach marks the target unreachable for 2 s, the close-in (#914) walks to a start point. The hunt has its
  own (#939, below): it isn't refused, and looks for a point that sees its target at once there (#951).

**Tried and left out:** the game's kept best distance and stuck time (above: on 15 matches 15 held stays over
4 s, 76.2 s, became 15, 74.6 s, the longest 8.8 s on both); the count alone, without the quarter metre (the
same stays, but 29 put-ons for 18 on 19 matches); a second count for a wider room (a metre in 3.5 s: it
fired twice in 53 matches, once on a bot turning about); and the feelers off for 1.5 s as a refused bot goes
from its wall, as #939 has a hunt's (of ten, nine left it as soon without, the tenth 0.4 s later).

**Verified** on the same 132 matches:

| | main | this change |
|---|---|---|
| held stays of 3 s or more | 48 (236 s) | 34 (117 s) |
| ... over 4 s | 25 (156 s) | 1 (4.2 s) |
| the other stays over 4 s, the longest | 10, 7.2 s | 11, 8.6 s |
| put on: by the count, by a third stuck | 16, 17 | 36, 3 |
| stuck 2 s | 314 | 298 |
| kills, respawns | 3795, 4020 | 3806, 4044 |
| died with no killer, by their own hand | 20, 315 | 13, 326 |

* **The one over 4 s** is a Militia's at mp1 (seed 6, 76.3 s): a second's stand, 1.8 s against the wall, then the stuck
  rule's detour with its own second's stand; the same on main.
* **The put-ons**: by the count 4.1 m across at the median (main's 4.5), 11.6 m the longest (mp6's seed 3, the Red
  Hand). With `BF_ROUTE_LOG=1` each says so: "its walk held 2.5 s at (10.9, 14.3): put at its route's current point ...",
  "... no way straight on from here, the route is over" and "held on the straight way to its target from here: no route".
* **One bot whose target goes behind mp1's wall** (`BF_MAP=mp1 BF_DEATHMATCH=1 BF_MATCH=2,-,1 BF_TEAM=blue
  BF_BOTS="tex:red" BF_TEST_HEALTH=100000 BF_TEST_GOTO=-28.2,-25.5,-28.2,-25.5,27.0
  BF_TEST_WARP="3,me,-23.9,-24.2,-90,27.5;3.3,npc1,-21.0,-24.0,90,27.5;6,me,-28.2,-25.5,-90,27.5"`, 900 frames; also Flint,
  Shadoon, the Hunter Lord, the Shrike Hound and Edward Kingman). Main's run in place there for 8.5 to 9.7 s, until
  GOAL_PURSUE ends 15 s after they lost sight of him. Now they stop after 2.6 to 3.2 s, and Kingman's second time there is
  4.0 s (4.8 s with one spot). In the pictures (`BF_VIEW_AT=-21.9,29.8,-22.3,45,-28`) main's Tex still runs into the wall at
  19.7 s; the new one stands from 14.5 s and walks off.
* **mp4's pocket under a leaning trunk**, (-4.9, 18.3, 5.7), one bot put before it (`BF_MAP=mp4 BF_DEATHMATCH=1
  BF_BOTS="fire hound" BF_TEST_HEALTH=5000 BF_TEST_GOTO=-2.5,7.5,-2.5,7.5,17.5 BF_TEST_WARP=2.7,npc1,-4.0,8.0,108,19.4`, 900
  frames; also Hawk, Brutus, the Seer Slave, the Shrike Heavy and the Confed Marine): main's stay up to 11.0 s at one spot
  and are out of it 7.0 to 14.5 s after they came, now 3.8 s at most and out after 4.2 to 7.2 s, but for Brutus (below). In
  the pictures (`BF_VIEW_AT=-4.8,21.5,9.8,0,-38`) main's hound runs in place until 10.3 s; the new one is out at 7.7 s.
* **Five matches with the player hidden behind that wall of mp1's** (`BF_TEST_GOTO=-28.2,-25.5,-28.2,-25.5,27.0` and four
  spots near it, seven bots on red), where it comes up again and again: main has 12 held stays over 4 s there (122 s, the
  longest 19.6 s), now 4: 4.4 s three times and 9.0 s once (below). One refused there whose target then stepped out
  (`BF_TEST_WARP=60.75,me,-23.6,-23.0,,27.5`) went for him as soon as it saw him.
* **At 60 fps** (`BF_CAPTURE_FPS=60`, three matches of 7200 frames): main 3 held stays over 4 s, the longest 6.4 s; now
  none, the longest 3.9 s.
* **The campaign is main's**: e34, e06, the tutorial, m05_c and e23 (300 to 450 frames) give the same pictures, routes, stucks
  and log lines, and `BF_STATE_LOG`s that differ in entity ids alone; `BF_SCHEDULE_DUMP=1` the same 781 lines.
* **With main d9d86467 merged in** (#934's rolls, #951's stand) 125 of the 132 play the same line for line; the other seven
  have a player on the map. The one held stay over 4 s is still the only one. Of the 33 with a player main 2b738fcf has 16
  (111 s, the longest 16.8 s), this build none (the longest 4.0 s). The staged runs, the five hidden-player matches, the
  60 fps ones and the campaign's come out as above.
* **The tester's runs**, by its own measure of a held stay: in 70 matches on fresh seeds (eight of bots alone and two with a
  player on each arena, 3 minutes each) main has 7 over 4 s, the longest 7.2 s, this build none, the longest 3.8 s. The five
  hidden-player matches still reach 5.4 s at mp1's wall and 4.2 s at its corner (-20.0, -9.2), main's 19.6 and 6.7 s; one of
  them at 60 fps 5.8 s at the corner, main's 6.6 s.
* **Squad deathmatch is main's**: its bot squads don't have a deathmatch bot's brain (till #936). sdm_e34 with and without a bot squad
  (`BF_MATCH=0.5,-,1,1,2` and `0.5,-,0,1,2`, 450 frames) gives the same pictures as 2b738fcf, and sdm_e34 and sdm_e10 with two
  (`BF_MATCH=3,-,2,1,2 BF_BOTS_START=1`, 2700 frames) the same log line for line.
* **Tests** (each rule taken out fails one or more): play_routes.rs `a_hold_adds_up_at_one_spot`,
  `a_bot_held_at_a_wall_is_put_on_along_its_route`, `a_bot_that_slides_along_a_wall_doesnt_get_its_whole_time_again`,
  `a_bot_held_at_a_burning_shore_is_put_on`, `only_a_bots_own_walk_counts_as_held`, `a_held_straight_way_is_refused` and
  `a_bot_gets_on_by_a_quarter_metre_not_a_hair`; play_goals.rs `a_way_a_bot_was_held_on_is_no_route`; play_bot_close.rs
  `a_target_it_was_held_on_the_way_to_has_no_route`.

**Not done, or found on the way**

* **It's a put, not a way round, and nothing limits its distance.** The bot is moved to the point it was walking to, over
  walls and edges alike, as the game's third stuck moves it: 11.6 m at most in the 132 matches, 10.2 m in the tester's runs
  (54 puts, 2.2 m at the median). Since #1057 its way is looked at again from half a second on, and it mostly walks round before the put comes
  ([below](#held-at-one-spot-by-anything-1057)).
* **The third stuck puts fewer bots on, but more of them far.** Its put (the game's rule, on main too) came 22 times to main's 43
  in the tester's 132 pairs of runs, but 6 times to 2 over more than 12 m, the longest 15.7 m (main's 16.8 m). All were in the
  hidden-player matches at mp1, and five of the six from the corner (-20.0, -9.3), own point h_05f02d07, to the next point,
  14.9 m on (three of them Shadoon's in one match: seed 71, the player at (-28.2, -25.5)). No put clears the count of stucks in
  a row at one own point, the count's own put and a refusal neither: only a stuck at another own point does, in the game too
  (brain+0x9c4; FUN_000426b0 puts and returns with it as it stands). So a bot put on at the corner's point, which walks back in
  (below) and is stuck there again, comes to its third stuck, up to 24 s after its first, and each stuck there after that puts
  it at once. **Since #970** a bot's count starts again after that put
  ([below](#a-held-body-only-and-the-stuck-count-afresh-after-the-third-stucks-put-970)).
* **A detour has little time.** The count isn't begun again for the stuck rule's detour (since #951 it is cut back where the hunt or
  the roam turns about to a new way: `off_the_wall`, below). It goes on with the legs: through the 1 s
  stand where they keep going (7 of the 36 puts in the 132 matches came there), else from the stand's end (8 came 0.2 to 0.7 s
  after it, four of those bots already walking at about 1.5 to 2.3 m/s). Beginning it again there would give each detour its
  turn, for up to 3.5 s more at the spot: not tried. Since #970 a bot walking off isn't put in the frame its body gets on in.
* **mp1's corner by h_05f02d07**, (-20.0, -9.2): the walk between its two points is tighter than a runner's turn. A bot put on
  at the corner's point can walk straight back in: seed 71's Shrike Hound was there for 9.0 s with a put in the middle.
* **A bot that goes to and fro isn't held.** Brutus walks about 2 m back and forth in mp4's pocket for 17 s (main's 14.5 s),
  and bots climb and slide back at mp6's pit (#942) for up to 8.6 s, neither within half a metre of one spot for 2.5 s.
* **A look at a noise** turned a bot with small steps at one spot, up to 7.6 s, and 14.0 s with the player hidden behind
  mp1's wall (main's 10.6 s): the goal's own, not a hold. It has no route, so a bot it turns against a wall isn't put on
  either. Since #951 a bot passes over the noises of whom it hunts, leaves alone or was held on the way to, and its turn is over
  where another character pushes it: none of the stays of 3 s or more in those five matches is such a look now
  ([below](#the-hunt-and-the-roam-810)).
* **Others push it back.** The 9.0 s above are Edward Kingman's: refused after 2.5 s, he turned from the wall for 1.6 s
  against the game's push off a bot 0.8 m beside him (FUN_000255d0's second stage), then stood and looked about.
* **The hunt started at the same wall again**: after GOAL_PURSUE is refused, a bot alone waits for its 3 s of calm, then hunts the
  same target, and took the hunt's own time at the wall (1.5 to 2 s) before it looked for a point that sees him. Since #951 it
  asks for the refused way first (play_routes.rs `held_on`) and looks at once.
* **A detour can plan nothing.** Where the own point #915 picks for a stuck bot (`unreachable_own`) is its route's next
  entry, the detour strikes it out as the own point and then finds no valid next entry, so it makes no search and the bot
  goes on at the same point. One bot in the 132 matches (mp3, seed 23, Flint at 178.66 s): main's is stuck there twice, now
  the count puts it on 0.7 s after the first.

### A held body only, and the stuck count afresh after the third stuck's put (#970)

Two things #933 left, both Reloaded's own (play_routes.rs, deathmatch bots only):

* **No put in the frame the body gets on** (`got_on`). The count asks where the body was over the last 2.5 s, so it could
  run out in the very frame in which a body that had been held got free, and put it on as it walked off. A body that goes
  at HELD_SPEED (0.5 m/s) or more, and not back against a move as fast in the frame before, has got on: neither the put nor
  the straight way's refusal happens in that frame. Each frame's move is judged by its own length (a paused frame keeps the
  last). The test is about the last two frames, not about the distance from where the hold began: a bot that sets off again
  after a detour's stand often goes back past that spot.
* **Passed over, its count stands** (`Passed`, in `walk_held`). A held body can also swing along a wall at 0.6 to 2.7 m/s
  (mp1, mp6), which that test takes for getting on, and such a swing can carry it out of the hold's 0.5 m (HELD_ROOM),
  where the count began again: in a first build of this, mp6's Supermutant (seed 106) was passed over twice at 98.3 s,
  stopped 0.4 m on and was put only at 102.1 s, 7.1 s held in all. So a bot once passed over stays due while its body is
  within 1 m (PASS_ROOM) of where that began, and is put in the next frame in which it doesn't get on. After 1.25 s of
  passed-over frames (PASS_OUT), so that turning about inside the metre can't go on for good, it is put all the same. Past
  the metre it has walked off and the passing over is done, as it is when the hunt sets off by another way (`set_off`) or
  the stuck rule puts it. With no passed-over frame for over 2 s (HELD_GAP) it lapses, and the bot needs a new 2.5 s.
  PASS_ROOM and PASS_OUT are Reloaded's own: the held bodies in the match logs stayed within 0.4 m of their first passed
  spot and those that walked off were over 1 m from it within 0.6 s; Edward Kingman, the slowest walker, takes 0.80 to
  0.87 s to get a metre away in replays of the logs (1.04 s from his slowest start), so a bound of 1 s could put him as he
  walks off, and 2.5 + 1.25 s keeps a hold under 4 s.
* **The stuck rule's own put starts its count again** (`stuck`). The game keeps the count of stucks in a row at one own
  point (brain+0x9c4) through its puts, so every later stick there put the character at once, with no detour
  (FUN_000426b0). A deathmatch bot's starts again after that put: the next stick at that own point detours first, and it
  takes two more to put it again. `walk_held`'s puts leave the count, so a third stick after one of them still puts at
  once (restarting at them too held bots longer: below). The campaign's characters keep the game's count.

`BF_ROUTE_LOG=1` says how far a put moves the bot and how far its body went in that frame (`..., 2.1 m on; its body moved
0.00 m this frame`, then `, back the way it came` for a shake's return or `, passed over long enough` once PASS_OUT is up,
and `, after 0.27 s passed over` where it was passed over before; the third stuck's put says the distance alone), and a
frame passed over says `but its body got on 0.21 m this frame: not put yet (#970)`.

**Verified** against 0.2.1's exe (0e16e09d), 90 matches of 180 s on each (`BF_ROUTE_LOG=1`, `BF_GOAL_WATCH=0.05`): the
ticket's recipe, 19 more with a player hidden behind mp1's wall (five spots, the roster in four orders, the first of which
is the recipe itself) and 70 of bots alone on the seven arenas (seeds 101 to 110). A stay is counted by the definition
above, as the longest stretch that fits it, stretches that overlap as one. The matches ran with PASS_OUT at 1 s; none
passed a bot over for longer than 0.53 s, so the table holds at 1.25 s.

| | 0.2.1 | with #970 |
|---|---|---|
| deaths (bots alone) | 2413 (2323) | 2410 (2323) |
| puts by the count / by the third stuck | 68 / 10 | 58 / 8 |
| frames passed over | none | 51, at most 8 in a row |
| puts over 12 m / again from the same corner | 3 / 0 | 3 / 0 |
| longest put | 14.9 m | 14.9 m |
| stays held over 4 s (bots alone) | 14 (3) | 15 (3) |
| longest stay | 5.7 s | 5.7 s |

* None of the 58 count puts came with the body going on. The 51 passed-over frames were 11 runs: 7 ended with the bot
  walking off (40 frames), 3 with it still held (9 frames: put, or its way refused, 0.07 to 0.27 s after the first) and 1
  with it turning to fight (2). PASS_OUT was never reached.
* The one stay more: two in one match at mp1's wall are new (Flint 4.8 s, Edward Kingman 4.2 s; the match parts from
  0.2.1's at t 25.4, where Kingman is put one frame later) and one of 0.2.1's is gone.
* On the ticket's test build (09c9b49b, with the change put onto it) the recipe has Shadoon put 14.9 m at 50.5, 82.9 and
  98.9 s and Shrike Hound 15.7 m at 66.2 s; with #970 no put is over 12 m and no stay over 4 s (run before the count was
  kept over passed-over frames; replaying its rows, that puts nothing more there). On 0.2.1 the recipe has no long put
  either way (later fixes changed the match).
* The five recipes of #933 (the roster in its own order): the longest stays are the same as 0.2.1's, 5.7 s at the wall
  (-24.9, -25.3) and 3.3 s at the corner (-20.0, -9.3). 0.2.1 itself is past #933's 5.4 s at the wall.
* **Not taken**: starting the count again at every put, `walk_held`'s too. It held more bots over 4 s (19 stays in these
  matches against 16 with the third stuck's put alone, both before the count was kept over passed-over frames): after the
  hold count's put, a third stuck that would have put the bot at once tried a detour first (mp1, seed 101, Feral Outcast,
  4.1 s).
* **Not taken** either: the ticket's "look for a nearer point to land on". A put still lands at the route's current point,
  as the game's does (FUN_000425b0), so three puts over 12 m remain, all the third stuck's and up to 14.9 m, as many as
  in 0.2.1.
* Frame for frame 0.2.1's (`tools/capture_diff.py`, the logs' lines too): the tutorial, e34, e23, e06, m05_c (300 frames
  each), sdm_e34's squad deathmatch with one bot squad and with two (450 and 600) and mp1 with no bots (300).
* **Tests** (a rule taken out, or the count started again for every character or at every put, fails one or more):
  play_routes.rs `a_bot_that_gets_on_isnt_put_in_that_frame`, `a_bot_held_again_after_getting_on_is_put_at_once`,
  `a_passing_over_lapses_after_a_long_stand`,
  `the_last_move_is_judged_by_its_own_frame`, `a_body_gets_on_by_going_and_not_shaking` and
  `the_stuck_rules_own_put_starts_a_bots_count_again`; `walk_held`'s run at 15 and 60 fps.

## Stuck at ledges and deck edges (#915)

#810's check saw bots held at ledges and deck edges and set back by the stuck rule's third stuck
(FUN_000425b0), in 3-minute 7-bot matches before #869: on mp6 the Shadoon skipped a corner off the
deck and was held under it from about 137.5 s until it was set back at 144.67 s; on mp1 the Seer Slave
was held at a ledge at (-38.5, -5) from about 92 to 99 s; on mp6 the Seer Slave stood 7.5 s with "no
floor under it" in INVESTIGATE.

**Re-measured** on main with #869 (546043a4: mp1, mp2, mp3, mp4, mp6, mp7 and mp8, the default
roster and `BF_BOTS_SEED` 1 and 2, 21 matches) and with #914 (3ee22e17: the seven arenas, the default
roster and seeds 1 to 6, 49 matches), `BF_DEATHMATCH=1 BF_MATCH=3,-,7 BF_BRAIN_LOG=1 BF_GOAL_WATCH=0.5
BF_ROUTE_LOG=1 BF_AI_STOP_LOG=1`, 2700 frames:

* The first case's kind is still there. The walk's look-ahead skip (FUN_00026d80) tests the corridor on
  for walls alone (FUN_000410a0): it took a bot on mp1's walkway past its bend straight over the edge
  (seed 2, 152.27 s), and mp6's Edward Kingman from h_1c669d53 past h_1092c3cb down the 59-degree
  slide surface the patch refused a link over (seed 2, 59.73 s; the third stuck set it back at
  94.87 s). The plan's first-entry drop (FUN_00041320) has the same test: it took mp1's Ugly Mutant up
  a 0.6 m step onto the ramp's side, and it ran 15 m along the ramp's foot, 11.5 s off its own point's
  level (seed 1, 124.33 s).
* The second didn't come again: no bot was held at (-38.5, -5).
* The third is cut short by #869's rule now (held 2.5 s, then put on). Its cause was the bot's floor
  test: one test a frame at the move's end took a 15 fps dash's 0.45 m up mp6's hill as a rise of
  0.8 m, over a step (the default roster's Seer Slave, from 91.93 s at (19.6, -34.2), put on at
  94.53 s).
* 546043a4 set bots back 6 times in its 21 matches (3 by #869's rule, 3 third stucks); 3ee22e17 16
  times in its 49 (13 and 3), 7 holds by the stop of 3 s or more. With them the #914 tester's spots,
  where walkers ran in place: mp2's Hunter Lord in a crack from (-44.4, -4.3) to (-44.3, -8.3) (seed
  6: in it from 133.07 s, set back at 165.20 s), bots under mp2's overlapping layers of ground at
  (-49.5, 57.0) (seed 5's Seer Slave 7.7 s from 96.20 s, and again to 152.13 s), at its ramp's foot by
  h_07656217 (seed 3's Confed Marine, 17.60 to 20.07 s), and mp3 near (33, 38) (seed 2's Edward Kingman,
  put on at 162.73 s).

**The rules** (deathmatch bots only, `Brain::is_bot`; Reloaded's own: the game's AI never walks an
arena's points, there being none in its deathmatch; the campaign's characters and the squad
deathmatch's keep the game's rules):

* **No skip or drop off the ground** (play_routes.rs `keep_skipped`, `keep_first`; play_nav.rs
  `ground_way`): before the skip or the drop sends a bot straight on past a point, the straight way on
  from where it stands is walked on the level's ground as the patch walks a link (#850: a floor under
  the point, no step up a character can't take, no drop past the probe's, no slide surface that takes it
  down, the drop probe and the liquids along it). Where it isn't walkable the skip is taken back, the
  point skipped the walk's current entry again, or the own point the drop left out goes back in first.
  Since #920 the bot's body is moved along a skip's way as well (`body_on`), as the patch moves one
  along its links (less the links' own rule on a step up near a wall, #986); the log's line says which
  of the two refused it, "isn't walkable: ... (#915)" or "isn't clear for its body: ... (#920)".
* **Held to a point until the way on is walkable** (play_routes.rs `bot_step`, `hold_corner`). The walk
  counts a point as reached from 2 m off, and the game pairs that with its corner rule (FUN_00026d80,
  brain+0x9dc set at 0x26fe8): with the corridor to the next point blocked, the walk closes to 0.6 m of
  the point first. That corridor looks for walls alone too, so without this the walk went on from 2 m off
  along the very line the skip or the drop had just been refused. Where the straight way on from where a
  bot stands to the next point isn't walkable on the ground, it is held to the point the same way, until
  it is within 0.6 m of it; there it goes on whatever the ground, so no point it can come to holds it for
  good. It is asked at every reach from further off, the pass test's too (FUN_00025870: at a radius under
  1 m a point behind a character counts as passed at any distance), but not at a door's or a jump's point,
  nor at a teleporter pad's entry, which its warp reaches (#858).
* **On to the point itself for its body** (#920, play_routes.rs `hold_to_link`). The walk turns to the
  next point from up to 2 m short of this one, or from 0.6 m of a corner's, along a line off the link
  the patch or the grid tested, and on mp4 that ran a walker into the corner of a boardwalk ramp's walls
  for good ([nav/graph.md](../nav/graph.md#mp4s-walk-grid-851-reloadeds-own), "Off the tested link"). At
  a reach the bot's body is steered from where it stands to the next point, as the patch steers one
  along its links. Where walls hold it over 0.1 m short in all on the way, whether it gets there past
  them or not, and from the point itself it gets there clear of them, the bot goes on to the point: to
  0.6 m of it as at a corner's, and from there till its way on is clear of walls from where it stands,
  or it comes no nearer (past the point, or something else in its way); a route planned anew meanwhile
  keeps the hold. A way that only touches a corner counts, as a run turns in an arc and doesn't keep to
  the line tested: at 15 fps such walks went round the ramp's corner on either side. The ground of the
  way on is the rule above's. A bot that is going from the point already isn't held: the point behind it
  would be the sharpest of corners, which the game takes at a walk for 1.5 s (FUN_000587d0), and one
  that was, 3.1 m past its own, turned back for it and stuck on the way. In 35 seven-bot matches, 11,718
  points reached, bots were held on to one so 85 times, for 0.17 s in the middle and 0.57 s at most, and
  got stuck as often as on main, 70 times to its 69; on mp4, over 50 matches a build, 90 times to its 83,
  which chance makes ([nav/verified.md](../nav/verified.md)).
* **A bot's ground** (play.rs `bot_climb`, `bot_lift`, `bot_ground`, play_nav.rs `on_slide`;
  [nav/ledge-stop.md](../nav/ledge-stop.md)): its feet climb along its move where one test at the end
  finds no floor within a step; a floor in its body's lower half lifts it onto it (the game's body meets
  every floor's triangles, FUN_00152d20); where the floor under its middle is a fall down, the ledge
  grace's floor round its middle holds it first (the game's probe before a fall, FUN_0012b950), and since
  #1057 over a dip no deeper than a step too, where that would hold it
  ([below](#held-at-one-spot-by-anything-1057)); and the drop probe is left off only on a slide surface that
  takes it down.
* **An own point off its level** (play_routes.rs `relevel`): one more than 2.5 m under or 1.5 m over
  the bot (the own point upkeep's widest search's bounds, FUN_0014f860) for over a second is picked
  again, the nearest point in sight within 20 m on its level that its body can walk to and that the
  upkeep keeps (`walkable_point`, `upkeep_stays`), and the route it walks, if any, is planned again from
  it.
* **An own point it can't walk to** (play_routes.rs `unreachable_own`): where a bot has to go to its own
  point first and its body can't walk straight there, its own point becomes the nearest one it can walk
  to. It is asked twice. At a plan whose way on past the own point isn't walkable either
  (`plan_afoot`), the route is planned from the new point: the own point is the nearest in sight, which
  can be up on a walkway the bot stands beside (mp1's Hunter Lord on this change's first round, seed 6,
  86.67 s: on the ramp at (-5.8, 19.8), 1.5 m under h_06c109de). And at a stuck short of it, since the
  detour plans from the own point (FUN_00042280, FUN_0005a440) and so planned the same first leg again
  (mp2's Corporal Stout on 546043a4, seed 1: into a rock's steep slivers at (-43.6, 43.1), stuck at
  113.60, 116.73 and 120.80 s and set back). The count of stucks in a row stays with the point it was
  stuck at, so where the upkeep takes that one back, the third stuck there still puts the bot on
  (FUN_000425b0).

**Verified** with the same 49 matches on this change and on main with #858's teleporter pads (73d8b3f1;
3ee22e17's counts above are from before the pads):

| | main | this change |
|---|---|---|
| set back: by #869's rule, by a third stuck | 12, 3 | 8, 2 |
| ... of them on mp6, on the other six | 5, 10 | 8, 2 |
| died with no killer | 6 | 2 |
| held by the stop 3 s or more | 3 | 3 |
| stood 3 s or more (under 1 m across) with a route and a move asked | 13 (76.3 s) | 7 (28.9 s) |
| over 3 m from the own point's height for 3 s or more | 12 (101.9 s) | 8 (75.5 s) |
| stuck 2 s | 96 | 66 |

The counts are small, so what the set-backs come from says more. Ten of main's 15 are what the rules are
for: straight lines off the ground (mp1 seed 6, 158.33 s; mp2 seed 5, 35.33 s; mp6 seeds 3 and 6, 84.40
and 67.33 s), mp2's layers and ramp's foot (seeds 2, 3 and 6: 87.93, 64.87 and 53.20 s) and own points
off the level after a fall (mp2 seed 2, 64.20 s; mp6 seed 5, 75.73 s; mp8 seed 4, 116.27 s). None of the
ten left is one of those ("Not done" below). (Main's other five: a steep face on mp2, seed 4, and on mp6,
seed 2; the pit under mp6's deck, seed 5; and mp7's Feral Shaman twice, seed 3, pushing at something with
no stop.) mp6 has more of them now because of that pit: on main three bots that slid into it fell on out
of the level and died (seeds 3, 4 and 5, 7.27, 4.87 and 15.67 s), and now a bot stops at its foot and is
put back.

With `BF_ROUTE_LOG=1` the rules fired 180 times (`doesn't skip`, 85 of them two bots' steps in that pit),
89 (`keeps its own point`), 73 (`held at the corner ... isn't walkable`), 10 (`can't walk to its own
point ..., nor straight on past it`), 4 (`can't walk to its own point`, at a stuck) and 3 (`is off its
level`). 54 of the 73 holds ended at the point, after 0.27 s in the middle and 1.13 s at most, 15 with
another route, 3 with a put and 1 with a death. No own point kept first counted as reached in the frame
it was kept; on this change's first round, without the hold, 14 of 97 did. The stop holds no bot within
3 m of the #914 tester's spots (on main 129 frames under mp2's layers). On mp7, 20 of the 21 bots that
start on the floors that only the pads lead off leave by them, at main's times.

The two places its review named:

* mp1's ramp beside the walkway, where the first round's Hunter Lord ran on under its route.
  `BF_MATCH=3,-,1 BF_BOTS_SEED=2 BF_TEST_WARP="0.1,me,10.2,-28.0,,28.5;0.1,bot1,-5.6,21.5,,28.0;2.9,bot1,-5.8,19.8,,26.0"`
  puts a bot there with h_06c109de its own. Its hunt's route starts from h_0e707563 on the ramp at 3.0 s,
  and it is at the ramp's foot (h_0bd7d3f8) at 6.5 s. With the hold but not `plan_afoot` it pushed at the
  walkway's side until it was stuck at 5.07 s, and was there at 10.1 s; main's was stuck at 9.67 s.
* The edge of mp2's deck by h_03f2206f, where the first round's Ugly Mutant was held and put on. Seed 3's
  Red Hand is held to that point from 1.9 m off at 27.87 s, for no floor on the way on, comes to it
  1.13 s later and goes down to h_0af510f9. (Not staged: a bot stands there past the deck's edge on the
  ledge grace, and `BF_TEST_WARP` finds no floor to put one on.)

On the ground itself: at the crack's rim, (-44.96, -4.35) with the feet at 42.56, the floor under the
middle is the crack's bottom (40.54) and `bot_ground`'s the rim (42.59); under the layers, (-49.52, 56.94)
with the feet at 34.06, `bot_lift` lifts the bot onto the upper (34.70). The unit tests: play_nav.rs
`a_way_on_across_a_walkway_s_bend_goes_off_its_edge` and
`a_bot_s_drop_probe_is_off_only_on_a_slide_that_takes_it_down`; play_routes.rs
`a_bot_s_skip_off_a_walkway_s_edge_is_taken_back`, `a_bot_s_first_entry_drop_off_a_walkway_s_edge_is_taken_back`,
`a_bot_is_held_to_a_walkway_s_bend_until_the_way_on_is_walkable`, `a_bot_walks_to_its_own_point_kept_first`,
`a_bot_is_let_go_within_the_corner_radius_of_a_point_with_its_own`,
`a_bot_under_its_own_point_plans_from_one_it_can_walk_to`, `an_own_point_off_its_level`,
`a_pick_the_upkeep_takes_back_two_links_on_doesn_t_stay` and `only_a_route_under_way_is_planned_again`;
play.rs `a_bot_s_feet_climb_a_steep_slope_with_its_move`, `a_bot_under_a_step_s_floor_is_lifted_onto_it`
and `a_bot_stands_over_a_crack_on_its_rims`.

The campaign and the squad deathmatch are frame for frame main's (73d8b3f1's exe, `capture_diff.py
frames`: 0 pictures differ; `state`: the lines differ in entity ids alone): e34 (300 frames,
`BF_TEST_GOTO=-53.56,30.81,-50.69,36.29 BF_TEST_FIRE=1`), the tutorial (300,
`BF_TEST_GOTO=-15.6,-87.4,-60,-75`), e23 (450, `BF_AUTOPILOT=1`) and sdm_e34 (450 each,
`BF_MATCH=0.5,-,0,1,2` and `BF_MATCH=0.5,-,1,1,2`, the second with a bot squad). `BF_SCHEDULE_DUMP=1`
(an mp2 deathmatch): the 781 schedule lines are main's once sorted.

**Not done, or found on the way.** The ten set-backs left come from three things the rules don't reach:

* **A slide off a deck isn't a drop to the stop** (7 of the 10, all on mp6; done in #942,
  [below](#a-slide-off-a-deck-and-a-place-with-no-way-out-942)). The stop's probe
  (`ledge_ahead`, FUN_00115b00's numbers) calls a drop a change of over 2.75 m at both 0.8 and 1.2 m
  ahead; a 59-degree slide surface falls 1.3 and 2.0 m there, so a dodge or a wide turn steps onto one,
  and it carries the bot down. (A running bot turns at 200 degrees a second at most, play_avoid.rs
  `move_turn`: with its next point behind it, it swings 2 to 3 m wide of the line that was tested.)
  * Six are the pit under h_1092c3cb, a slide from the deck (30.9) down to 24.3 at (24 to 27, -20), with
    no point on its foot's level within 17 m. By a dodge: seed 3's Subversive from 5.5 s, its third stuck
    at 28.53 s, and seed 5's Feral Colonist from 2.73 s, put on at 18.80 s. By a run's or a dash's wide
    turn: seed 3's Subversive again, 97.27 s; seed 4's Private Cogburn, 32.13 s; seed 6's Hunter Lord,
    173.20 s; and seed 5's Feral Colonist again, which the stop held at the pit's rim from 19.53 to
    21.80 s and which went down it once its route was planned again, its third stuck at 28.27 s.
  * One is the west deck's edge: seed 3's Confed Marine, by a DODGE_SHORT_LEFT at 163.5 s, went 4.3 m
    down over 1.8 m across in 0.8 s with no stop logged, and was put on at 173.46 s at (-25.8, 32.4).
    (Taken for such a slide from that: its surface wasn't looked up.)
* **The stop takes back the walls' push** (1 of the 10; done in #943, [below](#at-an-edge-against-the-walls-and-the-feelers-943)): on
  the same deck the stop slid seed 3's Red Hand,
  turning wide in a dash, along the edge from 30.53 s (#539, `ledge_slide`), and it ended on a lip 0.6 m
  under the deck's floor, at (-27.0, 17.7). That is over a step, so the deck's side is a wall to it there,
  and its body is in it: `Arena::move_body` pushes it 0.29 m out each frame (Reloaded's own, the game's
  sweep pushes nothing out), over the drop, and the stop takes that back whatever the bot does, a dodge
  and then a dash toward the point it's held to. Put on at 34.13 s. (The player put there is pushed out as
  far, by the deck's object 76: `BF_TEST_WARP="0.5,me,-26.98,17.66,,30.3" BF_HELD_LOG=1` in a deathmatch.)
* **The feelers turn a bot to and fro at one spot** (2 of the 10, mp2 seed 1; done in #943, the same section): FUN_00018c40's rays meet
  an object 0.7 to 2.7 m ahead frame after frame, and its answer flips from hard left to hard right and
  back every frame or two, so the bot's heading stays on a place with no floor and the stop holds it
  there: the Molotov Mutant at (-28.0, 41.2), put on at 63.13 s, and Corporal Stout at (-46.1, 54.7), put
  on at 92.67 s.

The rest:

* The two deaths with no killer left, both on mp6: seed 3's Supermutant (76.67 s) in a liquid that burns
  at (-3.9, -37.1), and seed 6's Militia (132.73 s), by a run's wide turn off the south-east hill at
  (36.9, -38.8). (#942 found bots flying off the hill above that liquid in a dodge.)
* The game's look for a point at a landing: more than 0.1 m off the height it left, FUN_0012b740 runs the
  upkeep's 6-link search (FUN_0014f5c0), more than 1 m the 10-link one with 6 tries, and with nothing
  found sets char+0x250 bit 6, for the nearest point at the upkeep's next refresh. Reloaded has none of
  it, for anyone (nothing sets `OwnPoint::FORCE`); `relevel` stands in for it for bots.
* The route planned again after `relevel` isn't held to its goal's budget (since #943 it is): on this change's first round
  mp6's Sgt. Gonzales (seed 4, 71.73 s) got one of 28 entries, and its attack's approach measured the next
  at 157.8 m against its budget of 87.7 m (72.20 s).
* A route of one entry, to a place, isn't tested: on the first round the hunt walked mp1's Hunter Lord
  (seed 1, from 138.00 s) off the west platform after a target on the ledge under it. (Since #939 a hunt that gets no
  nearer to its target on one goes round to a point that sees him: [the hunt](#the-hunt-and-the-roam-810). The line itself
  still isn't tested, for a ledge or for a wall.)
* Bots go off mp1's west platform (y 35.4 to 35.5) onto that ledge, 4 m under it at about (-45, -28) and
  (-48 to -52, -3), and on into the pit below, by a dodge or a knockdown too; no point is on its level, so
  `relevel` finds none. It was 3 of the first round's 9 set-backs and none of these ten. The game's dodge
  (FUN_0003fff0's feelers) tests for walls, not drops. (Since #942 a bot there is put back up after 3 s.)
* The stop holds every move over a steep face a step or two high ("no floor under it": the face is no
  floor, and the ledge grace takes floors within GRACE_DROP of the feet only): a 1.1 m one on mp6's hill
  at (17, -33) held main's Feral Outcast (seed 2, put on at 152.20 s) and the first round's Red Hand. The
  game's AI would walk off a face that short.
* A held bot's root motion can move it 1.36 m a frame, and the climb and the drop probe leave moves of
  1 m or more alone (the first round's Confed Marine, seed 3, put on at 157.60 s at (29.5, -37.2) on mp6).
  (Since #942 the probe looks at a bot's moves up to 2 m; the climb is as it was.)
* A slide carries a bot off mp1's slide-flagged rim: a sliding bot isn't steered, so the stop leaves it.
* A route found by the link walk (`start`, `Graph::away`) starts without the own point and isn't
  tested (seen on a build of this change: mp3's Confed Marine at (-11, 14.5), seed 3).
* The game's grace before a fall is everyone's; Reloaded gives it to bots alone, so the campaign's
  characters still fall into cracks such as mp2's.
* The stuck rule keeps the game's timings (the detour's -20 and the re-route's -5), so a bot in a pit
  waits 10 to 22 s for its third stuck. (Since #942 one with nowhere to walk to is put at its own point
  after 3 s.)

## At an edge, against the walls and the feelers (#943)

play_routes.rs (`leave_edge`, `plan_again`, `keep_first`, `walk_held`; `Router`'s `within`, `at_edge`, `edge` and `edge_tried`), play.rs (the
ground loop, `stand_on_side`, `keeps_floor`), play_nav.rs (`ground_way`, `body_way_to`, `body_walk`). What #915 left of the stop at an edge:
bots it held that had somewhere to go. Deathmatch bots only and Reloaded's own, as the stop and #915's rules are.

**The faults**, in matches of db880acb (seven bots, 3 minutes, `BF_BOTS_SEED` 1 to 10 on mp2 and 1 to 12 on mp6, the hooks above):

* **On a lip beside a floor, the walls' push.** Off mp6's deck there's a lip 0.6 m down, at (-27.0, 17.7). A body on it is in the deck's side,
  `Arena::move_body` pushes it out over the drop each frame, and the stop took that back with whatever move the bot made. No match of these
  went there; #915's Red Hand did. Put there by the hook below, 13 bots were held for 1.1 to 5.9 s, most of them till the next was put there.
* **The feelers and the stop.** By a drop with an object ahead, the feelers' answer (FUN_00018c40) turns a bot left and right by frames
  about a heading with no floor on it, the turn's rate starts again at each change of side (FUN_00019a20), and it never comes round to its
  point: mp2's Supermutant (seed 2) stood 2.0 s so at (-44.6, 54.0), and the ones at (10.9, 49.0), (-45.9, 54.8) and (-28.9, 41.8) 1.7 to 2.0 s.
* **A way tested from elsewhere.** #915 tests the way on where a point is reached. A run's turn, a fight's step or a push takes the bot off
  that line, and nothing asked again: mp2's Hunter Lord (seed 1) stepped aside in a fight to a point 12.7 m off, was held 3.3 s at the
  edge on the way and put on 8.7 m.
* **A way tested from the wrong floor.** On a rim the ledge grace holds a bot up while the ground under its middle is lower. The test
  started down there, so mp2's Supermutant (seed 8), on the plateau's edge at (11.5, 50.4) with 2.2 m under its middle, was told its way
  was walkable while the stop, which asks from its feet, held it.

**The rules:**

* **Stood on the floor it's in the side of** (`stand_on_side`): held by a drop or for want of a floor, a bot with a floor over a step and within
  two of its feet, round where it stood by the ledge grace, is stood on it where its body has room up there and it's no slide surface.
* **Kept to the floor it's on** (`keeps_floor`): the part of a move that the stop lets go along an edge (`ledge_slide`, #539) is a bot's only where a
  floor within a step of its feet goes on. That slide is how the Red Hand came onto the lip.
* **Its way on tested again** (`leave_edge`): once the stop has taken back the whole of its moves on its route for 0.5 s in a row
  (`EDGE_OUT`), the way to what it walks to is tested from where it stands, for the ground and for its body. Walkable: its feelers go off for 1.5 s, as the
  game's do at a shut door (brain+0x924, FUN_00026820), and it turns to its point. Not walkable: the route is planned again from there (once
  at a spot till #1057, each half second it's held there since), with its own point kept first where its body can't get to the next one (`keep_first`'s `body`). Since #944 a bot whose walk was
  to that own point itself plans from the nearest other point its body can walk to first (`unreachable_own`, as the stuck rule does 2 s later), and
  while it is there its walk doesn't catch the route up to a point its body can't get to (`catch_up`, FUN_00041ff0): the upkeep gives it the old one,
  the nearest, again in the next frame. mp6's Feral Meancast (seed 4, 112.0 s) stood between a pad's plate and a pillar of its arch with his own
  point behind the pillar; he is on his way 1.2 s after the plate stopped him. A bot held beside a pad's plate by anything, and for 0.5 s in all at
  the spot, has its route planned again in the same way, and with no point to walk to it goes by the pad's warp
  ([nav/graph.md](../nav/graph.md#the-teleporter-pads-858-reloadeds-own), "A bot behind a pad").
* **From its feet** (`ground_way`): the drop probe and the burning liquids at the way's start are asked from the feet, as the stop asks them.
* **The walls' turn at a drop** (`body_walk`): in the bots' own checks a step the walls turn out over a drop is the stop's, as it is when they walk.
  mp6's Sgt. Gonzales (seed 4, 101.0 s) dashed for 1.5 s at a wall beside him on the walkway's edge at (27.6, 12.1), which his way on read
  as passing. The links' tests (#850) are as they were, and the arenas' graphs with them.
* **The budget kept** (`plan_again`): a route planned again from an own point picked again (`relevel`) or at an edge is searched within the budget it was found
  in (GOAL_ATTACK's approach's, FUN_0002e800's: the only route with one). With none so short it's over, and the approach marks its target unreachable for
  2 s, as it does for want of a route at its start. (#915's Sgt. Gonzales got one of 28 entries, 157.8 m, for a budget of 87.7 m.)

`BF_ROUTE_LOG=1` tells each: `held 0.5 s at an edge at (...): its way on is walkable: its feelers off 1.5 s (#943)`, `... isn't walkable from
there: <why> (#943)` with the new route's line after it, and `no way from there within its budget of ... m: its route is over (#943)`; `BF_AI_STOP_LOG=1`
the first (`in the side of a floor 0.76 m over its feet at an edge ...: stood on it (#943)`).

**Verified:**

| the same seeds on each build | db880acb | with #943 |
|---|---|---|
| mp2, 10 matches: put on (#869's rule) | 2 | 0 |
| ... held by the stop 1 s or more, 2 s or more | 8 (15.5 s), 5 | 2 (2.2 s), 0 |
| ... stuck 2 s | 10 | 9 |
| mp6, 12 matches: put on | 6, 5 of them from the pit (#942) | 7, 6 of them from the pit |
| ... held by the stop 1 s or more, 2 s or more | 22 (37.6 s), 9 | 14 (22.3 s), 6: 5 of the 6 in the pit |
| ... stood 3 s or more within 1 m, going | 5 (18.6 s) | 0 |
| ... stuck 2 s | 15 | 8 |
| the lip, 13 and 12 bots put there: held there | 1.1 to 5.9 s | 0.1 to 0.8 s |

A hold is a run of the stop's `held` lines for a bot that moves (0.5 m/s or more), with gaps under 0.3 s, within half a metre. The matches part
from each other after the first bot that goes another way, so the counts are of like matches and not of the same ones; what they show is that the long holds on mp2
are gone, and that mp6's were the pit's for the most part, which #942 is about. The lip: `BF_MAP=mp6 BF_DEATHMATCH=1 BF_MATCH=3,-,7 BF_BOTS_SEED=1 BF_TEST_WARP="4,bot1,-26.98,17.66,,30.3;10,bot2,-26.98,17.66,,30.3;..."`, a
bot each 6 s, 1400 frames. All 12 stood on the deck within 0.1 s.

The campaign and the squad deathmatch are db880acb's frame for frame (md5s of the pictures; `capture_diff.py state`: entity ids alone differ): e34, the
tutorial, m05_c and e06 (300 frames each), e23 (450), and sdm_e34 with one bot squad and with two (450 each).

The unit tests, each of which fails without its rule: play.rs `a_bot_at_a_deck_s_edge_keeps_to_the_deck`; play_nav.rs `a_way_on_from_a_rim_is_tested_from_the_feet_on_it`
and `a_wall_that_turns_a_bot_s_body_at_a_drop_holds_it`; play_routes.rs `a_bot_held_at_an_edge_tests_its_way_again`,
`a_bot_held_at_an_edge_gets_its_own_point_back_for_its_body_too`, `the_frames_held_at_an_edge_are_counted_in_a_row` and
`a_route_planned_again_keeps_its_budget`. And four that #915 left out: `a_bot_warped_by_a_pad_isn_t_held_to_its_entry` (`hold_corner`),
`a_bot_on_its_pad_s_plate_doesn_t_go_back_to_its_own_point` (`keep_first`), `a_pad_is_no_point_to_walk_to` (`walkable_point`) and
`stucks_in_a_row_are_counted_at_the_point_stuck_at` (`stuck`'s count with `unreachable_own`).

**Not done, or found on the way:**

* What the logs still show on mp2 is its ramp's foot: three bots walked at the ramp's collision for 3.4 to 4.0 s at (-21, 19.6), on the way from
  h_07656217 to h_ee91855a (one of them on db880acb too). A wall holds them there and not the stop; the stuck rule gets them off.
* A route's first leg is tested for the ground alone at a plan (#915's cost): its body is asked for only after an edge (since #1057, anything) has held it. mp6's Confed Marine
  (seed 3, 100.1 s) was turned by a wall on such a leg and came down a bank at (-36.2, 32.1).

## A slide off a deck, and a place with no way out (#942)

play.rs (`bot_edge`, `slides_off`, `bot_descend`, `BOT_MOVE_MOST`; the ground loop), play_routes.rs (`relevel`, `nowhere_to_walk`, `points_near`). By
h_1092c3cb mp6's deck (30.9) goes over into a 59-degree slide surface, down to 24.3 at x 24 to 27, z -20, and past its foot the ground drops another 7 m: a pit
with no world point on its level. mp1's ledge 4 m under its west platform, about (-45, -28) and (-48 to -52, -3), is another such place. Deathmatch
bots only and Reloaded's own, as the stop at an edge is: whether the game's bots would leave the pit is unknown, as its AI never walks an arena.

**The faults**, in 12 matches of db880acb (seven bots, 3 minutes, `BF_BOTS_SEED` 1 to 12):

* **A slide read as a slope.** The stop's probe calls a drop a change of over 2.75 m at both 0.8 and 1.2 m ahead, and this slide is 1.3 and 2.0 m lower
  there. Bots dodged, dashed and turned wide onto it, and the slide takes a character's move over (FUN_0012c020), so past the rim the stop has no say: 8 times, for 3 to 25 s.
  And the probe was off where a bot's move ended on such a surface, which is the step onto it.
* **No way out.** A bot in the pit plans its routes from the point over its head, and `relevel` (#915) finds none on its level. It stood there, or walked at the
  pit's side until #869's rule or the stuck rule's third stuck put it on: 10 to 22 s.
* **A dodge down a slope that left the ground.** The AI's ground is tested once a frame, where the move ends. A 15 fps dodge moves a bot 1.16 m a frame, which on 32 to 42
  degrees ends over a step under its feet, and that is a ledge walked off. mp6's Seer Priest (seed 5, 50.73 s) flew off the south hill so into the liquid that burns at its
  foot. No stop holds a body in the air, nor did it look at moves of 1 m or more.

**The rules:**

* **A slide down a drop is an edge** (`bot_edge`, `slides_off`): where the ground 0.2 or 0.4 m ahead, or where the move ends if that's further, is a slide surface that takes a body down
  (play_nav.rs `slides_down`), its top level with the feet or up to 2.75 m under them, it is followed the way it falls, 0.2 m at a time, to its foot. Over 2.75 m down, into a liquid that
  burns, or to a foot that is itself at a drop, it is an edge, and the move is held or slid along it as at any other. A shorter one to ground it can stand on is a hop. The bots' tests of
  their way ask the same (play_nav.rs `body_walk`).
* **The probe off only where it stood on a slide**, not where its move ends on one.
* **Longer moves looked at** (`BOT_MOVE_MOST`): up to 2 m a frame, for a drop and for a liquid that burns.
* **Down a slope on its feet** (`bot_descend`): where the frame's test would start a fall, the move is followed in steps of 0.12 m, as the player's is (`ground_walk`), and a bot that has a floor within a
  step of its feet all the way goes down with it. The game's body follows a walkable slope at any pace (FUN_0012cd10). A ledge on the way is a fall as before.
* **Put at its own point** (`relevel`): one off its own point's level for over 1 s, with no point on its own level to walk to and none of the 12 nearest on any level it can get to (`nowhere_to_walk`), is
  put at its own point once that has been so for 3 s (`STRANDED_OUT`), as the game's third stuck puts a character (FUN_000425b0). Not on a slide or in the air. A bot that can climb out, by a ramp, a bank or a step, walks.
  What #869's rule (`walk_held`) had counted of it down there is over with that put, or one put less than a metre across could be put again at once.

`BF_ROUTE_LOG=1` tells the last: `no point it can walk to from (26.6, 25.5, -20.1) for 3 s: put at its own point h_1092c3cb (29.6, 31.5, -21.5) (FUN_000425b0, #942)`.

**Verified:**

| mp6, 12 matches, the same seeds on each build | db880acb | with #943 | with #942 |
|---|---|---|---|
| put on, by #869's rule, a third stuck or `relevel` | 6 | 7 | 2 |
| ... of them from the pit | 5 | 6 | 0 |
| bots in the pit | 8 (92.5 s, the longest 25.4) | 6 (55.5 s, 23.2) | 0 |
| held by the stop 1 s or more, 2 s or more | 22 (37.6 s), 9 | 14 (22.3 s), 6 | 6 (7.8 s), 0 |
| stood 3 s or more within 1 m, going | 5 (18.6 s) | 0 | 3 (11.2 s) |
| stuck 2 s | 15 | 8 | 12 |
| died with no killer | 4 | 6 | 2 |

| the other six arenas, 30 matches (mp1 5, mp2 10, mp3 3, mp4 3, mp7 5, mp8 4), the same seeds on each build | db880acb | with #942 |
|---|---|---|
| put on, by #869's rule, a third stuck or `relevel` | 2, on mp2 | 1, on mp2 |
| held by the stop 1 s or more, 2 s or more | 8 (15.5 s), 5, all on mp2 | 1 (1.2 s), 0 |
| stood 3 s or more within 1 m, going | 1 (3.4 s) | 4 (14.2 s), all at mp2's ramp's foot (#943's "Not done") |
| stuck 2 s | 30 | 32 |
| died with no killer | none | none |

| put there by the hook, a bot each 9 s | db880acb | with #942 |
|---|---|---|
| mp6's pit, 8 bots each | three out after 2.2 to 13.5 s, two killed, three dead with no killer, down the drop at its foot | seven out after 3.2 s, one killed as it was put |
| mp1's ledge, 8 and 9 bots | out after 0.4 to 5.6 s | out after 0.4 to 3.2 s |

As in #943's table the matches part from each other after the first bot that goes another way, so the counts are of like matches. The pit's rows are the change; the
deaths and the other rows are small numbers. mp7's five are db880acb's line for line, and so are eleven more of the other arenas'. The stagings: `BF_MAP=mp6 BF_DEATHMATCH=1 BF_MATCH=3,-,7 BF_BOTS_SEED=1 BF_TEST_WARP="4,bot1,25.5,-20.5,,26.0;13,bot2,26.2,-20.5,,26.0;..."`,
1425 frames, and on mp1 `"4,bot1,-45,-28,,31.9;13,bot2,-50,-3,,31.9;..."`. The campaign and the squad deathmatch are db880acb's frame for frame (#943's seven runs, 2,550 pictures).

The unit tests, each of which fails without its rule: play.rs `a_slide_down_a_drop_is_an_edge_to_a_bot` and `a_bot_s_feet_follow_a_slope_down_with_its_move`; play_nav.rs
`a_wall_that_turns_a_bot_s_body_at_a_drop_holds_it` (its slide); play_routes.rs `a_bot_with_nowhere_to_walk_is_put_at_its_own_point` and `a_stranded_bot_s_time_goes_on_past_a_moment_on_its_level`.

**Not done, or found on the way:**

* The two put on: seed 11's Feral Shaman (116.07 s) turned wide by the ramp to the east deck and ran down the bank under it to the lava's shore at (22.6, 22.1, 16.9), where no point was one he could walk to (the
  new rule's one put of the 12 matches); and seed 3's Gunthar Ghent (35.53 s) dodged off the deck by h_1dda7f86 at 20.8 s, a hop to the bank beside it, slid down that in the pursuit after it and stood
  at the lava's shore from 26.2 s, about 10 s: held there at the last by a fight's step (MOVE_LATERAL) to a point across the lava, which asks for no way there.
* The two dead with no killer were at mp6's liquids that burn. Seed 8's Shrike Soldier (131.67 s) ran along a shore in a wide turn with a third of his health; seed 10's Brutus (168.53 s) dodged to where his feet were
  0.17 m over the lava, and the roll put a part of him into it: the stop reckons with 0.15 m under the feet (play_liquids.rs `PART_REACH`), a standing body's.
* The checks are at the captures' 15 frames a second. At 60 a dodge's move is 0.34 m at most, so there the probe looked at each one, and a slope takes no bot off its feet under some 55 degrees.
* The game's own look for a point at a landing (FUN_0012b740) isn't in Reloaded, as #915 says above; `relevel` stands in for it.

## Held at one spot by anything (#1057)

play_routes.rs (`held_by`, `leave_edge`, `looked_at`, `Hold::due`, `plan_within`, `hold_to_itself`), bf/nav.rs (`Walker::itself`), play.rs (`over_dip`). Half a second after something stops a
bot, #943 looks at its way again where that is the stop at an edge, and #944 where it's beside a teleporter pad. Anywhere else it was left to the stuck rule's 2 s and #869's 2.5 s.
Bots only (`routes::bot`: a deathmatch's, and with #936 a squad deathmatch's other squads) and Reloaded's own, as those are.

**The faults**, in 81 matches of v0.2.2 (seven bots, 3 minutes, `BF_BOTS_SEED` 101 on: 14 on mp2 and mp6, 12 on mp1, mp3, mp7 and mp8, 5 on mp4). Bots were held for 2 s or more 19
times, in a box of 1 m with their legs going, and put on 11 times, none of them at a pad's plate:

* **Beside its leg**, 13 of the 19. A leg is tested along its link, or from where its first point is reached. But a bot takes that corner at a run, and its move turns at 200 degrees a second
  at the most (`move_turn`), which is a circle of 2.1 to 2.4 m: it comes onto the leg to the side of it, where something stands that the leg passes by. Seven ran straight at that: mp4's Feral
  Outcast (seed 105, 11.3 s) and Private Cogburn (32.8 s) at the trunk of object 164, mp6's Hawk (seed 104, 77.5 s) at the post of the shed by the pad at (-40.4, 42.8), and one on mp2, two on
  mp3 and one on mp7. Six were turned left and right there by their feelers, as #943's bots were at an edge: mp1's Flint (seed 105, 5.9 s) in the corner at (0.5, 29.9), where two more were
  held, two on mp2 and one on mp7.
* **At an edge**, 4. #943 looked at the way once at a spot, and the new route began with the same leg: mp6's McTavish (seed 103, 81.9 s) at (-27.0, 5.8), mp2's Sgt. Gonzales (seed 106) and mp1's
  Shrike Soldier (seed 104). To mp2's Hunter Lord (seed 110, 40.4 s) his way was walkable, and his feelers went off three times.
* **Turning to a noise**, 2: GOAL_INVESTIGATE's first turn has no route (#933's "Not done").

Those matches are at the captures' 15 frames a second. At 60, as the game is played (`BF_CAPTURE_FPS=60`), 46 more (seeds 101 on: 14 on mp2, 12 on mp7, four on each of the others) held bots
29 times. Two were in mp1's corner again and one at the post by mp6's pad, but 13 were **in a dip** of mp2's ground, where none was held at 15. Where a bank meets the foot of a rock, or of
the next bank, the ground falls 0.4 to 0.6 m within 0.25 to 0.4 m, and the far side is a face of 0.6 to 0.7 m: at (-20.6, 19.2), on the leg from h_ed785dfa to h_ee91855a, and at (-41.1,
-13.2) and (-43.8, -10.2), on the ways to h_0bffcf16 and h_1140d287. A bot's floor was the one under its middle, so in steps of 0.05 to 0.13 m its feet went down into the dip. The far side
was over a step up from there, which is a wall to it, and put it back out, time and again. A step of 0.2 to 0.5 m goes across.

**The rules:**

* **The same look anywhere** (`held_by`, `leave_edge`): a bot whose walk has got it nowhere for half a second in all at one spot (`SPOT_OUT`; `Hold::count`, as #869's rule counts: half a
  metre, over any change of goal or route), whatever holds it, has its way tested from where it stands, for the ground and for its body, as #943 does. Walkable: its feelers go off for 1.5
  s. Not walkable: its route is planned again from there. So it goes each half second that it is held there after, at an edge too, but **the feelers go off once in a hold**: taken off anew
  at each look they stayed off till the put, and a bot that had run against a wall without them had nothing to turn it off that. Beside a pad's plate it is #944's `leave_plate`, which
  takes them off at each look still, and has no way by the pad any more where there's a point to walk to ([nav/graph.md](../nav/graph.md#the-teleporter-pads-858-reloadeds-own), "A bot
  behind a pad"). A hold counts for a look only while it goes on (`Hold::due`: counted in the last 2 s, and within half a metre of where the bot is), and a look marks both of the two that
  are counted.
* **The first leg for its body** (`plan_within`): a route planned where the bot was held has to begin with a point its body gets to, or it begins with another that is one (`plan_afoot`). #943
  asked that for the drop of the own point and #944 beside a plate. mp4's Edward Kingman, put down at (-2.3, 10.3), had his own point across the trunk.
* **Back to the point itself** (`hold_to_itself`): the corner such a route leads back to is mostly within the 2 m that count as reached (nav.rs `ARRIVE`), so it was reached in the same frame, and
  the bot ran at the same thing again. Now, where its body doesn't get on to the next point from where the first would count as reached, and does along the link from the point, the walk goes to
  0.6 m of the point first. mp6's Hawk was held by the post for 2.2 s without it. **A door's point** too: it counts as reached within 0.5 m, or from any distance once it lies behind the
  move (FUN_00025870). On sdm_e34 the other squad's Feral Outcast, 3 m wide of the door at (-71.1, 0.6), was so sent back to it at each look, had "reached" it a tenth of a second later where he
  stood, and ran at the wall beside the door for 2.6 s till he was put through (at 60 frames a second, in the first and the third round). In the arenas' matches below no bot came to a door's
  point.
* **Over a dip** (play.rs `over_dip`, by `bot_ground`): where the floor under a bot's middle is over a step lower than the ground on one side of it, within its ledge grace, and that isn't over a
  step from its feet, the bot stands on the lower of that and the floor across from it, if it is at its feet. #915 had so for a crack deeper than a step alone. The game's body is a cylinder that
  meets the ground with its whole width (FUN_00152d20), so it doesn't come down into a dip that is narrower. The tests of a bot's way (`Floor::Under`) follow the ground under its middle still, as
  the links' do, so they can find a way over such a dip not walkable that a bot would get along.

`BF_ROUTE_LOG=1` tells each: `held 0.53 s in all at one spot at (...): its way on is walkable: its feelers off 1.5 s (#943)`, at the hold's next looks
`... its feelers left as they are, looked at before (#1057)`, `... isn't walkable from there: <why> (#943)` with the new route's line after it (`route (held at one spot (#1057))`), and
`goes back to h_ea47b9f2 (...) itself: its body doesn't get on to ... from here: <why> (#1057)`.

**Verified:**

| | 81 matches at 15 frames a second: v0.2.2 | with #1057 | 46 at 60: v0.2.2 | with #1057 |
|---|---|---|---|---|
| held 2 s or more (a box of 1 m, the legs going) | 19, the longest 3.6 s | 4, the longest 2.4 s | 29, the longest 4.2 s | 1, the longest 2.2 s |
| put on, by #869's rule or a third stuck | 7 | 1 | 11 | 1 |
| ... by `relevel` (#942) | 4 | 1 | 4 | 3 |
| stuck 2 s | 92 | 65 | 59 | 33 |
| kills | 2,558 | 2,579 | 1,437 | 1,465 |
| died with no killer | 5 | 5 | 1 | 3 |

The matches part from each other after the first bot that goes another way, so the counts are of like matches. In the new 81 the look at one spot came 268 times, at 244 of them the first
half second: the way was walkable 212 times and planned again 56 times, and 7 times the walk went back to the point itself. No bot was sent back to one point three times within 10 s. The
dip's rule changed nothing in the 67 of them that aren't on mp2.

**Put where v0.2.2's matches held them** (`BF_TEST_WARP`: ten characters, each at 18 such spots and eleven places within half a metre of it, 7 s apiece, hunting someone who stands where the
one it was after stood): of the 1,875 put down, 131 were held for 2 s or more on v0.2.2 and 281 were put on; now it's 26 and 160. That leaves out 55 and 50 whom the hook put into a wall or a
trunk, where a body can't move at all. At mp4's trunk 38 of 240 were held, now 4; at mp6's edge at (-27.0, 5.8) 9, now none; by mp3's rock at (8.5, 13.9) 32, now none; in mp7's gap 15, now
none. And by mp2's dips at 60 frames a second (five characters, nine places round each of three spots): of 135 put down without the rule 41 were held for 2 s or more, with it none of 133.

**The feelers once in a hold, a door's point, and the speed after a warp** came after those counts and were checked on v0.2.3's tree, whose other fixes change the arenas' matches too. With the
three in, two of the same 46 matches at 60 frames a second go another way, and the counts stay: 2 held for 2 s or more (the longest 2.2 s), 1 put on, 32 stuck and 2 dead with no killer, and
1,466 kills for 1,463. What they are for is the squad deathmatch: 22 of 180 s (`BF_MATCH=4,-,0,0,1` and `4,-,0,1,0`; 14 at 15 frames a second, on sdm_m03, sdm_e34, sdm_m07, sdm_e13, sdm_e01,
sdm_e10 and sdm_e40, and eight at 60, on the first four).

| The other squad | v0.2.3 without #1057 | the feelers off at each look | now |
|---|---|---|---|
| held 2 s or more | 1, for 2.0 s | 2, for 2.6 s | 0 |
| put on | 5 | 2 | 0 |
| stuck 2 s | 49 | 41 | 37 |
| rounds won, of those finished | 25 of 40 | 25 of 39 | 23 of 39 |

Twenty of the 22 are line for line what they were with the feelers off at each look. Behind three of mp6's pads (`BF_TEST_WARP`, twelve runs of five put down each) nothing differs at all.

Without #936 only a deathmatch has bots, and nothing else changes: e34, the tutorial, e23, m05_c, e06 and m04_a (with its warp), 150 to 450 frames each, two squad deathmatches on sdm_e34 (`BF_MATCH=0.5,-,0,1,2` and `0.5,-,1,1,2`, 450 each),
in which the player stands 64 m and more from the others and sees nobody, and three with a fight from the start (`BF_MATCH=2,-,0,0,1 BF_TEST_FIRE=1`, the player set down some 17 m from the other
squad on sdm_e34, sdm_e40 and sdm_m03, 1,350 each, 26 deaths in all) are v0.2.2's: all 6,750 pictures, every `state` line but for the entity ids, which vary from run to run
([testtools/captures.md](../testtools/captures.md)), and in the fights every line of the AI's logs.

The unit tests, each of which fails without its rule: play_routes.rs `a_bot_held_beside_its_leg_goes_back_to_it`, `a_bot_planned_again_where_it_was_held_goes_to_its_first_point_itself`
(a door's point too), `a_look_takes_the_feelers_off_once_in_a_hold`, `setting_off_by_another_way_cuts_a_hold_back` (the last look's mark with the count),
`a_hold_that_goes_on_in_the_place_of_another_isn_t_due_twice`, `a_hold_of_another_time_or_place_isn_t_due`, `a_bot_a_wall_holds_beside_a_plate_takes_its_pad` (the first leg's body away
from a plate) and `a_bot_held_at_an_edge_tests_its_way_again` (each look); play.rs `a_bot_walks_across_a_dip_that_would_hold_it`.

**Not done, or found on the way:**

* The four holds left at 15 frames a second: mp1's Shrike Soldier (seed 104, 168.9 s) on a rim at (-26.6, -38.2), a slide between him and his own point, 6.4 m off, and no other point that he
  can walk to, for 2.4 s as before, and put on; a Supermutant (seed 109) in mp7's gap between the spikes at (-49.3, 40.9), for 2.2 s, out by himself; and on mp2 the Hunter Lord (seed 110), for
  2.2 s as before, and the Filthy Mutant (seed 108), for the match's last 2.0 s. These two are the captures' step: a dash of 0.47 m a frame that ended each time where the ground has no floor, a
  hole that the way's test, 0.2 m at a time, steps over. At 60 a dash's step is 0.12 m. The one left at 60: mp7's Corporal Stout (seed 111, 37.2 s) at (26.1, -14.1), stepping aside in a
  fight, for 2.2 s; and on v0.2.3's tree mp3's Hawk (seed 104, 115.0 s) at (-27.6, 25.3), so too, for 2.0 s.
* **In the arch over sdm_e34's low plate** the feelers, back after 1.5 s, cost a bot time. (No pad counts for a squad's bots, #936, so the look there is this one, not `leave_plate`.) Held by the
  arch's pillar at (-77.6, -5.8) it has to turn right round to come out, is half way when they are back, and they turn it out by the arch's back, where it is stuck at (-83.0, -4.0) and goes round
  by the doors. Of 44 that the hook put down in there 16 went so, and 8 s after the put the middle one was 9.9 m off. With the feelers off at each look none went so and it was 22.7 m off, three
  of them held for 2 s or more; without #1057 one went so and it was 24.1 m off, seven of them held, for up to 5.6 s; now none is. In the four matches there a bot came within 4.5 m of the plate
  twice, and went by. Taken off once more at the hold's second look, where the bot is still turning to its way (as `setting_off` asks), they cost nothing there, in a build made to try it: 22 m
  again, and six matches played as they were. That isn't in: it wants the whole set of matches again.
* **A dodge down a bank** can leave a bot where it can walk to no point, and `relevel` (#942) puts it at its own point after 3 s, on v0.2.2 as now: at 60 frames a second mp1's Seer
  Priest (seed 104, 111.2 s) from the slide at (-39.4, -5.3), and mp6's Hunter Lord (seed 101, 77.0 s) and Shrike Heavy (seed 102, 127.8 s) from the pit at (17, 24), and at 15
  mp6's Militia (seed 107, 105.5 s) from there.
* **The deaths with no killer** at 60, three where v0.2.2 had one, were all in a liquid that burns (`BF_LIQUID_LOG`), and none of these rules had sent the bot there: on mp7 a dodge took a
  Supermutant (seed 112, 28.8 s) into the pool, and another a Seer Follower (seed 108, 172.5 s) to its edge, from which he stepped in as he set off again; mp6's Feral Colonist (seed 103,
  43.9 s) turned wide at a run, went down the bank by h_ec9b779a and slid into the liquid below it. v0.2.2's one, the Filthy Mutant (seed 101), died at the edge of mp7's pool after a dodge
  as well.
* **The player still goes down into such a dip** and is held at its far side, as on v0.2.2: his floor is the one under his middle. Tex, run straight over the first one
  (`BF_TEST_GOTO=-25.5,22.2,-17,17,36.5`), ran in place at (-20.7, 19.3) from 1.9 s to the run's end, at 60 frames a second and at 15. By the code so would anyone else who
  isn't a deathmatch bot. In the game everyone's body meets the ground with its whole width; not done here, as it would change how the player and the campaign's characters walk.
* Where the hook puts a bot into the wall of a trunk or a rock it stays wedged till #869's rule puts it on (mp4's trunk at (-2.1, 12.4): "a step up 0.08 m would raise the body into a wall";
  [maps/rocks-and-boulders.md](../maps/rocks-and-boulders.md), "object 164's trunk"). By that trunk Edward Kingman was held for 2.0 to 2.5 s in three puts of 24 and the Molotov Mutant in one.
* A Red Hand put up on the rock by mp2's pad, at (-51.0, 31.5) with no floor round it, ran on the spot for 2.8 s. Nobody gets up there from the pad any more ([nav/graph.md](../nav/graph.md),
  "Out at the front").
* At the very edge of a liquid that burns the walk's own stop can hold a bot (play_routes.rs `shore`, which looks 0.4 to 1.2 m ahead) where the look finds its way walkable each time. Once its
  feelers are back they may turn it off the shore, as they do the other squad's Tex on sdm_m07, 2 s on, at (54.0, 64.7). Else only #869's rule gets it on: a Subversive that a dodge had taken
  down to mp7's pool at (28.0, -27.5) (seed 102 at 60 frames a second, 147.3 s; on v0.2.3's tree he dodged another way). v0.2.2's 81 matches have two such by that pool. Nor does the look help
  where the stop at an edge holds a bot for such a liquid: Tex at (-34.3, -45.3) on mp6, for 2.7 s, the player flipped between the two ends of a pair of pads.
* GOAL_INVESTIGATE's first turn has no route to plan again, so its own limit ends it (above and [nav/graph.md](../nav/graph.md)).

## The hunt and the roam (#810)

`src/bin/play_bot_hunt.rs` (`update`, `next_frame`, `Hunt`), play_brain.rs (`Brain::bot`, `sense`, `calm`),
play_idle_vary.rs (`update`'s `locks`), play_goals.rs (`Goals::hunt`), and for #951 play_alarm.rs (`pass_over`, `end_look`),
play_follow.rs (`starts_behind`) and play_pair_table.rs (`out_of_turn`, `cast_now`). Before #810 a bot that knew no one ran its
personality's base goal, GOAL_IDLE_VARY's pauses, look-arounds and short walks (the Molotov Mutant's GOAL_IDLE), and
after 60 s of it crouched for good: on main mp6's Feral Shaman stood from 70.5 s to the end of a 3-minute match. The
game's deathmatch has no AI, so what a calm bot does is Reloaded's own, on the product owner's eight decisions (#810,
2026-12-20) and the analyst's reading (todo/810-bots-on-the-move/leads.md §4.1, its way (b)). It is an add-on to the
campaign brain: a base goal, which every other goal of the brain outranks.

* **Whose**: a deathmatch slot's bot (`Brain::bot`, set by play_brain.rs `bot`, so a respawn's new brain too), and
  since #936 a squad deathmatch's other squads ([below](#the-other-team-hunts-in-squad-deathmatch-936-temporary-until-856),
  temporary). Not the test map's NPCs, the squad or a level's characters: their pictures are main's (below).
* **Its rank** is EVT_BASE's, 1 (17 while it goes after whoever hurt the bot: below, #951). It runs where `calm` runs
  the base goal: with no contact known, and with contacts known but no fight's event queued (the target pick has given
  its target up). So the fight (EVT_ENEMY_SEEN, 18), a heard shot's GOAL_INVESTIGATE (13, FUN_0004d230's hearing), a
  friend's call (14.1-14.3; neither about whom the hunt knows of: below, #951), the dodges, the hit reactions and the
  throws set it aside, and it starts again once they are over, as a base goal's start runs each time a goal above it
  pops (FUN_000377b0 at 0x37d85): `sense` calls `next_frame` each frame, as it does `IdleVary::next_frame`, and a frame
  its update didn't run in starts it again. One goal is different, the look-around (below).
* **When** (decision 2): after `HUNT_DELAY`, 3 s of calm (the frames in a row its update ran, and a counted
  look-around's). Meanwhile the personality's base goal runs (IDLE_VARY's start and its first draw).
* **A look-around** (#913, every bot type's since #937; Reloaded's own): GOAL_INVESTIGATE_GUARD only turns, for a
  second or so (0.1 to 1.3 s in #937's runs). Every bot type draws it for a footstep (EVT_SOUND_QUIET_UNIDENTIFIED,
  52) and, in a team match, for a friend's death (EVT_USER9, 77, at 99; the Priest's for the death's own event, 86, at
  15). The Lesser Priest (his personality h_048852ee, the entries from h_e1cd5297) draws it for a heard shot too
  (EVT_SOUND_WEAPON_FIRE, 48), where every other bot type draws GOAL_INVESTIGATE, which walks to the noise
  (`common/ai/personality.xml`). Each look-around set the hunt aside, so a bot that heard steps again and again, or
  the Priest the shots of a fight elsewhere every 1-2 s, hardly ever hunted. Now a look-around's time counts as calm:
  play_brain.rs `think` calls `look` where the alarm's goal takes a bot's frame, and `look` does nothing unless the
  goal that runs is INVESTIGATE_GUARD, or since #951 a GOAL_INVESTIGATE to the world point the bot has as its own, which has no
  walk to make (`State::looks_around`). With another character within 1.5 m of the bot and ahead of it (or half a metre, anywhere) the
  turn is over at once (#951): the game's GOAL_TURN ends where its steering is the push off such a one (0x33dad; `go_turn`). Reloaded
  hadn't modelled that end, and the push turned the bot's view off the way for as long as the other stood there, up to the turn's
  own guard of 5 s. The delay runs on through the look-around, and past the delay the
  hunt goes on after it at once, its route planned again from the bot's own world point (which can be a way behind
  where it stands: "Not done"); the goal's end resets the route, so a roam after a counted look-around draws a new
  start point. One that starts right after another goal starts the count with its own first frame. It counts and
  doesn't only pause, because turns can follow each other with two frames between: a paused count would crawl. The
  goal itself is the game's and runs as before (the bot still turns to the noise), and every other goal over the hunt,
  the fight, a walk (GOAL_INVESTIGATE's to another point, in its turn as in its run), a hit, still sets it aside. A hit ends a look-around
  (#951, below).
* **Whom** (decisions 1 and 7): the nearest living character hostile to it (`damage::hostile`: in a free-for-all
  everyone else, the player too), by the straight distance; those at one distance in the order of the bot's seeded
  draws (`Player::random`, a shuffle of the tie, so a capture repeats). A candidate with no route is struck out and
  the next one tried: either side with no world point (a map with no walk graph: none of the arenas since #851 gave
  mp4 its walk grid) or no route between their points (mp7's raised floors before #858, whose pads join them since).
  The Lesser Priest, whose
  personality has no PURSUE, hunts too.
* **Where** (decision 3): GOAL_PURSUE's walk (start 0x2c630, update FUN_0002c730): a route to the target's own world
  point (FUN_000416a0, `routes::plan` with `Dest::Character`), walked within 2 m (FUN_00026d80, `nav::ARRIVE`),
  planned again at its end to where the target is now (the game's all-knowing re-plan; from the target's own point,
  the one-entry route to its place). A refused re-plan ends the hunt and the pick runs again. Within 2 m of the
  target at a route's end it heads straight at it. Unless something holds it there:
* **A target it can't see from the last of its way** (#939, Reloaded's own; todo/939-hunt-wall/leads.md). Two characters
  with the same own world point get a route of one entry, the target's place, and nothing tests that line (FUN_000416a0).
  The own point is the nearest one, whatever stands between (FUN_0014f860), so a bot whose target was behind a wall ran
  into the wall, and one over its target's head ran round and round there. The stuck rule ended the route after 2 s, the
  re-plan gave the same line again, and so on for minutes. The campaign's chase does the same but is let off: its contact
  is forgotten after 15 s. Now:
  * **When** (`held_there`): on a leg to a bare place, or with no route left within 2 m of him across, once the bot has got
    no nearer to him for `HELD`, 1.5 s in a row. Its own running over 0.5 m (`HEADWAY`) nearer to where he is now starts the
    count again, and so does a leg to a point; a look-around neither adds its time to the count nor starts it again (since
    #951: its time counted, and a bot that turned to a noise as it ran freely could be sent off before it had come about).
    Most bots sight him by running on, sooner than by a way round, so one that still gets on isn't sent off (the fit is
    below). Whether it has a line to him from there isn't asked: with one the scan can use, it sights him within 1.93 s and
    the fight runs. The 1.5 s come before the stuck rule's 2, which end the route: the next can start with a leg to a point.
    A look that has begun by then goes on all the same (#951). A bot that was held on this same way, from where it stands, before
    the hunt began has had its time at the wall and looks at once (`held_before`, #951): its chase mostly, which #933 ends there
    after 2.5 s ([above](#held-at-a-wall-a-truss-or-a-shore-933)). A teleporter pad on the straight line at him took a bot off,
    76 to 91 m on mp6 and mp8, till #944, since when the line goes round the pad's plate
    ([nav/graph.md](../nav/graph.md#the-teleporter-pads-858-reloadeds-own), "A bot's straight ways"). Over 10 m (`AWAY`) from where the count
    started (a fall onto a plate could still take it there) it stands still until that route has ended:
    from the pad's far side the bot runs on straight at him until the stuck rule ends it, and held there it would have found
    no point that sees him.
  * **The look** (`Search`) takes the world points round the bot's own, fewest links first (`Graph::flood`, as the cover
    goals do), up to 30 m off (`VIEW_WITHIN`, FUN_0002f270's), `VIEW_TESTS`, 16 a frame at most, and takes the first that
    a fight could start from (`Build::sees`): the sight line from head to head clear (FUN_0004cfd0), the line from the gun
    to his head or his hips too (FUN_00057360), and him no more steeply over or under it than the bot's field of view goes
    (0x3d300). Those hold at the point and from where the walk to it can end, 2 m short of it (at mp1's h_1a9db2ef the
    lines are still blocked 0.3 m short), with him within the gun's reach (FUN_00023d00) and the bot's sight of him
    (`Build::sight`, #951: its sight distance, x 1.15 for a contact, x his visibility, FUN_0004d140, so a cloaked Hawk is
    looked for from near by or not at all); never a teleporter pad's own point. The bot is taken as standing there, its head
    at its idle's height and the gun's line from its hips: a gun moves with the pose (the Seer Slave's hand between 0.4 and
    1.4 m over its feet). A point within 15 m of him comes before any farther one, because the target pick takes only an
    identified contact: under 15 m the scan identifies him at once, beyond it takes unbroken sight for a time that goes by
    his stealth and the bot type's perception and is the same from any distance (FUN_00054f90; the times are below).
  * **The point**: the bot runs there, stops within 2 m of it if the lines are clear by then, else at it, and stands turned
    to him. The scan sights him and the fight runs, as ever. The walk's own test of a point run past (FUN_00025870, asked at
    the 0.6 m the walk closes to while the lines aren't clear, and at a start point's own 0.75) counts one behind the bot as
    reached at any distance: then its way is planned again (`came_within`, #951).
  * **How long it stands there** (`Stand`, #951, the product owner's call, 2026-12-23): as long as its scan sees him and has yet
    to identify him (`Sensor::identifying`), wherever he goes meanwhile. The unbroken sight that takes from 15 m or more, by his
    stealth (h_09c1a3e9) and a bot's perception (h_f1c85c44), 0.5 or, for Reloaded's marines (Sgt. Gonzales, Corporal Stout,
    Private Cogburn), 1.0, not alerted (FUN_00054f90):

    | target | standing | crouched | crouched on a point that hides him |
    |---|---|---|---|
    | a deathmatch's character (0.5) | 0.7 s, or at once | 1.5 or 0.5 s | 2.5 or 1.5 s |
    | Reloaded's marines (2.5) | 4.7 or 3.7 s | 5.5 or 4.5 s | 6.5 or 5.5 s |
    | the campaign's Tex (2.5) | as Reloaded's marines | | |
    | the campaign's Hawk (8.0) | 15.7 or 14.7 s | 16.5 or 15.5 s | 17.5 or 16.5 s |

    A player has a campaign type (Brutus's stealth is 3.0, Flint's 4.0) only in a deathmatch the test hooks start
    (`BF_DEATHMATCH=1`), as the runs below do: from the menus he has the type of the character he picked
    (`Rules::character_type`), so the fight from a point far off mostly starts 0.7 s after the scan sees him.
    While it doesn't see him, or has him identified and only its gun's line keeps the fight from starting, a count runs that
    ends the stand at `VIEW_STAND`, 3.5 s in all: a look-around's longest turn (1.3 s) and the longest wait between two tests
    of a pair (1.93 s, [pair-table.md](pair-table.md)). And after `VIEW_LONGEST`, 22 s there, it ends whatever the scan sees:
    a sight that comes and goes starts the identification's clock again each time (FUN_00054950) and could keep the bot
    there for good. 22 s are the table's longest (17.5 s), that turn and that wait (20.7 s), and a little. (That an identified
    target counts, and the 22 s, are Reloaded's own.)
  * **Off the wall** (`OFF_THE_WALL`): as it sets off, to the point or after leaving him alone, its feelers are off for
    1.5 s, the game's own time for them at a shut door (FUN_00026820, brain+0x924). The new way mostly starts behind it, and
    at a walk the feelers, which still meet the wall (FUN_00018c40), turned it one way and the plain way back the other, a
    frame each, with the turn's rate starting again at each change (FUN_00019af0): it stayed at the wall until the stuck
    rule. A dodge's side test asks the same feelers (FUN_0003fff0 by FUN_00018c40, play_vary.rs `blocked`), so a bot shot at
    in those 1.5 s takes either side as clear and may dodge into the wall, as the game's own does after a shut door (#951).
    #933's count of its hold there ([above](#held-at-a-wall-a-truss-or-a-shore-933)) is cut back as it sets off, to leave it those
    1.5 s too (`off_the_wall`, #951): the hunt's time at the wall and its look had used up most of the 2.5 s, and the bot was put on
    to the first point of its new way 0.3 to 0.7 s into the turn. With nothing in its way it is half a metre off within 0.8 s.
    Where it isn't, its way is looked at again half a second later ([above](#held-at-one-spot-by-anything-1057)): the last look's
    mark is cut back with the count.
  * **Its way to the point lost** (#951): the stuck rule can end it short of the point at a corner beside the bot's own world point,
    where a straight line at him brought it. It is planned again from there, once (`Unseen::lost`).
  * **Left alone** (the product owner's call, 2026-12-23, which softens decision 3): with no such point, no fight by the
    stand's end, or its way to the point lost a second time, he is left out of the pick for 15 s (`brain::FORGET`) or until he has moved
    2 m (`MOVED`), and the pick runs again: the next hostile, or the roam. It outlives a goal that sets the hunt aside
    (`Hunt::afresh`).
  * **He moves** over 2 m while the bot is on its way to the point, or stands at it and isn't waiting to identify him: the
    hunt is after him as before.
  * GOAL_REPOSITION_LOS_TO_TGT's own look (FUN_0002a110) isn't reused: it goes one link far, and its line runs from hips to
    hips (FUN_0004cbc0), which passes points that can't see him.
* **Whoever hurts it** (#951, Reloaded's own; the product owner's call, 2026-12-23: a bot that is hit recognises whoever hit it and
  fights back at once). A shot at a bot makes the shooter a contact (`attacked`,
  [sight-and-contacts.md](sight-and-contacts.md)), but the pick of a squad type, which every deathmatch type is, takes only
  one it has identified (0x49a70). From 15 m or more that took its scan 0.7 to 4.7 s of unbroken sight, so a bot hit from
  behind stood or walked on, and one waiting at a view point to identify the player died there. Now:
  * **What it knows** (play_brain.rs `hit_by`, `Sensor::hit_by`): in its next sense step whoever hurt it is a contact it has
    identified, seen or not. Any harm a character does it counts (play.rs `take_hit`): a shot, a blast, a blade, a cloud of gas,
    and one its stamina shield takes whole. A near miss doesn't: it makes the shooter a contact, as before. The world's pair
    table casts their pair before that step, out of turn, unless he is its target already ([pair-table.md](pair-table.md)).
  * **In its sight** (the ray and its gun's line clear, in reach), whatever way it faces: the pick can take him that frame, and
    the attack goal turns it to him and fires. In a fight already the game's own pick stays (the product owner's decision, 2026-12-24):
    its threat decides as ever (FUN_0004a3a0, #868), so he takes over from its target only as the greater threat.
  * **Out of its sight**, behind a wall or too far off: the pick can't take him, so nothing is fired at the wall. The hunt goes
    after him at once (play_bot_hunt.rs `hit_by`, `turn_on`): it doesn't wait for its 3 s of calm, it drops whoever it was after, and
    a stand at a point that saw him ends. That is the campaign brain's own answer to a hit when it knows no enemy:
    EVT_DAMAGED_NO_ENEMIES (30) spawns EVT_USER0 (68, "pursue contact") beside its stun, GOAL_PURSUE after whoever did it, at 17
    in `default` (`common/ai/personality.xml`; a near miss and a grenade's blast spawn it too), a chase Reloaded's brains don't run
    otherwise (`attacked` makes him a contact and the fight follows). The hunt ranks as that does meanwhile (`outrank`), over
    the noises and the friends' calls and under the fight. It goes on so till the fight has him, he is dead, no way leads to him
    or no point sees him, or 15 s have passed since his last hit (`brain::FORGET`). Of two who hurt it, it goes after the first.
  * **Till it has seen him** (play_brain.rs `Contact::must_see`, `sighted`): one who hurt it with a line to him cut is no target of a
    bot that has none at the first frame the ray and its gun's line are clear in. The bot has to have had him in its view, its gun's
    line clear, for 0.4 s in a row (`LINES_HOLD`), and the hunt goes on after him till then. The game's pick asks one frame of clear
    lines and no view (0x49a70). Beside a corner they come clear for a frame or two at a time, with the gun's sway or a step, and a bot
    that knew him by the hit alone stopped there to fight on such a frame, its line cut again: its few rounds hit the corner 1.5 to 3 m
    in front of it, 3.75 s later it gave him up (FUN_0002e330), and the next clear frame stopped it again. Or it was taken off its way as
    it ran by with its back to him. Without the hit the scan sees to that: he has to come into the bot's view, and from 15 m on to stay in
    it for up to 4.7 s. Meanwhile the pair table casts their pair every frame ([pair-table.md](pair-table.md)). A hit with both lines
    clear makes him its target at once, whatever way it faces; but where one of them is cut again before they have been clear for 0.4 s
    that was such a frame too, and `pick` lets him go to the hunt there and then, not after the 3.75 s. Once they have been clear so long
    he is as any other target: given up for a blocked line, he is taken back at the first clear frame. In a fight with another none of
    this counts. While a grenade throw, a dodge, a stun or a knock-down holds the pick, such a hit waits for it on his contact
    (`Contact::hit`): he is its target as the pick next runs, or, where one of the lines is found cut meanwhile, one it has to see
    first. (With no target their pair is tested every frame; with another, every 0.08 s where he is a bot after it, and every 0.53 s
    where he is the player.)
  * **A look-around ends** (play_alarm.rs `end_look`): the one a friend's death draws ranks 99, over the fight.
  * **The 15 s it leaves a target alone** (#939) end when he hurts it, once: with the look for a point that sees him made since
    (`After::looked`) and come to nothing, no such point or no fight from it, his next hits change nothing as long as he is within the 2 m
    of where he was then (`Struck::looked`). Each of them would send the bot back to the wall it has just come from. The stand at a
    point that look found goes on through them likewise.
  * **What stays the game's**: the stun or knock-down a hit gives a bot that knew no enemy (EVT_DAMAGED_NO_ENEMIES, then
    EVT_USER2 at 100), 0.3 s after the hit.
  * **Not** for a hit from its own side or itself, nor for a harm no character does (lava, a fall, a damage plate, a turret's
    shots). Nor for any other brain: the campaign's characters and the squad are as before (a squad
    deathmatch's other squads have a bot's brain since #936, so it is theirs too).
* **What it hears of whom it knows of** (#951, Reloaded's own): a noise of the one its hunt is after, or of one it leaves alone, and
  a friend's call about him, are passed over before its brain's step takes them (play_bot_hunt.rs `known`, play_alarm.rs `pass_over`):
  a shot (48), a footstep (52), EVT_ALARM_CLOSE_RANGE and EVT_ALARM_LONG_RANGE (37 and 38; a call names the one it is about or his own
  world point). A friend's shot is one too: it names whom he shoots at. The goals these draw go to his own world point or turn to him,
  where the hunt goes too, or has been and found nothing. Taken, they held a bot there for as long as they lasted: beside a player it
  couldn't see it turned to each of his steps at a walk, 2 to 9 m from him, for the 15 s it left him alone, and by a friend's shots at
  him it stood about, its own point his, from 13 s to its run's end at 91 s: 26 s of that in GOAL_INVESTIGATE and 44 s in the 3 s of
  calm that each one starts again, 9 s hunting, none fighting. The campaign's chase goes on through them likewise: its GOAL_PURSUE ranks
  17 (EVT_USER0's), over a shot's 13, a footstep's 9 and the calls' 14.1 to 14.3. What it hears of anyone else still takes it off its
  hunt, and so does a friend's death (EVT_USER9, 99), whoever did it. In its 3 s of calm it is after nobody and takes them all, but
  for those of one it was held on the straight way to, from where it stands (`held_before`, above): his own world point is its own,
  and they only turned it about at the wall.
* **A way that starts behind it** (#951, Reloaded's own: `come_about`), over acos 0.25 (75.5 degrees) off its heading, as a
  target's mostly does that is taken up again while the roam takes the bot off from him: it comes about to it at a walk if it
  runs, for 1.5 s, and on a leg to a world point with its feelers off for as long and #933's count of a hold it is in cut back, as
  off the wall (`off_the_wall`). The turn at a walk is the squad's follow's to a
  new route (FUN_00058740, play_follow.rs `turn_check`, whose test `starts_behind` is). At a run the turn is 5 m across, wider
  than mp1's gangways, and near a wall the feelers turned the bot the long way round: it could take longer than the stuck rule's 2
  s, which doesn't wait for a turn (as at a pad, [nav/graph.md](../nav/graph.md)) and sent the bot on a way of 30 to 41 entries
  for one of 3 to 20. On a leg straight at the target the feelers stay on: that line is no way of the graph's and can end at a
  wall, along which they take the bot to where it sees him. The hunt's picks and its turns on whoever hurt it and the roam's draws
  ask it; its re-plans at a route's end don't, where the feelers bring it round a corner.
* **The pace** (decision 5): a run (FUN_0004d970's mode 3, `Move::held`), not PURSUE's dash (mode 4), the gun raised.
* **Its end**: the target dead or out of the world (`follow::Lead::alive`: one waiting 6 s to respawn), and the pick
  again; its route refused; or a goal over it (above). It makes no contact of its own: the scan sights a hostile on
  the way and the fight runs, which is PURSUE's own end (a contact seen 0.1 s) done by the brain.
* **The roam** (decision 8): with no one to hunt (everyone else dead or waiting to respawn, or every route refused),
  a route to one of the map's start points (the graph's valid `<start-point>` nodes) drawn with the bot's draws, the
  one it stands on left out (within 2 m, or the point's own radius where it has one), a refused one struck out and
  another drawn; walked at a run with the gun down, another drawn at its end. The pick is tried again every
  `HUNT_RETRY` s (3 s, Reloaded's own: half the respawn's 6 s, so a character killed is hunted again within 3 s of
  its respawn), and a roam on its way goes on when the pick finds no one. With no start point to go to either, the
  base goal runs until the next try.
* **No 60 s crouch** (decision 6): GOAL_IDLE_VARY's lock (0x28660: at 60 s of run time, [0x3a2220], PAUSE_CROUCH
  for good) is off for a bot (`update`'s `locks`), so its draws go on: on mp4 before #851's walk grid, where every
  hunt was refused, the bots drew WALK_RANDOM, PAUSE_CAUTIOUS and RETURN_HOME at 60.1 s to 73.2 s of run time.
* **The log**: `BF_BRAIN_LOG=1` has the hunt taking over, each pick with its candidates nearest first, their distances
  and refusals, the re-plans, the ends and what set it aside (and whether its target is sighted, a contact now), a
  counted look-around and the hunt going on after it, the roam's draws, refusals and arrivals; and for #939 a target it
  gets no nearer to, the point it goes to or why there is none (each reason with how many points it refused), its way
  there planned again when the walk counted the point as reached behind it, its stand there and what ended it, the
  target left alone and taken up again; and for #951 whoever hurt the bot, the hunt turning on him, its way to a point
  planned again once it was lost, and each noise and call passed over. No line has a time of the wall clock's (the
  look's cost stood in it until #951), so two runs of one recipe give the same lines. `BF_GOAL_WATCH` names the goal
  `BOT_HUNT` or `BOT_ROAM` and puts the hunt's target in the target column. From the runs below:

  ```
  t=3.00 brain bot 3 (Seer Slave, No Allegiance): 3 s of calm: BOT_HUNT takes its base goal's place (#810, Reloaded's own)
  t=3.00 brain bot 3 (Seer Slave, No Allegiance): BOT_HUNT picks Npc(6, 456777377), 20.9 m off, its own point h_ffb5d22f (2.4, 26.8, 21.5) (of 7 hostile alive, nearest first: Npc(6, 456777377) 20.9 m, Npc(1, 4179037834) 22.9 m, ...): a route of 6 entries, 23.9 m to walk
  t=3.00 brain bot 4 (Shadoon, No Allegiance): BOT_HUNT picks Npc(3, 3777267056), 51.6 m off, its own point h_ed785dfa (30.2, 29.8, -42.3) (of 7 hostile alive, nearest first: Npc(2, 6869756) 30.3 m (refused: no route (the search ran dry)), Npc(3, 3777267056) 51.6 m, ...): a route of 10 entries, 79.5 m to walk
  t=7.13 brain bot 1 (Brutus, No Allegiance): BOT_HUNT re-plans at its route's end (PURSUE's start again, 0x2c630): Squad(3) now 24.0 m off, its own point h_0a07031c (-18.1, 19.1, -0.0): a route of 11 entries, 51.7 m to walk
  t=4.27 brain bot 5 (Molotov Mutant, No Allegiance): BOT_HUNT after Npc(4, 4057902447) set aside by INVESTIGATE: runs to the point
  t=32.27 brain bot 1 (Hunter Lord, No Allegiance): BOT_HUNT after Squad(3) set aside by attack: stands (its target sighted: a contact now)
  t=15.67 brain bot 1 (Feral Shaman, No Allegiance): BOT_HUNT after Npc(6, 456777377) ends: its target is dead or out of the world
  t=72.33 brain bot 1 (Hunter Lord, No Allegiance): BOT_HUNT's pick finds no one: no hostile alive
  t=72.33 brain bot 1 (Hunter Lord, No Allegiance): BOT_ROAM to start_point10 (-23.9, 26.8, -23.7) (drawn of 16 start points): a route of 7 entries, 47.9 m to walk
  t=12.87 brain bot 2 (Brutus, Red): BOT_ROAM reaches start_point12 (23.1, 29.8, -0.6): draws again
  t=90.40 brain bot 1 (Lesser Priest, No Allegiance): a look-around (INVESTIGATE_GUARD: turns) over the hunt: its calm count goes on from 5.6 s (#913)
  t=90.93 brain bot 1 (Lesser Priest, No Allegiance): the hunt goes on after its look-around (0.5 s): its route was reset by it
  t=5.60 brain bot 1 (Fire Hound, No Allegiance): BOT_HUNT gets no nearer to Squad(3), 4.2 m off, from (-26.7, 27.4, -4.3) for 1.5 s: it goes to h_05f02d07 (-21.6, 26.2, -8.0), which sees him, 10.4 m from him (3 of the 21 points within 30 m of its own point h_121599e3 (-24.5, 27.1, -3.5) tested in 1 frames; refused: 2 with the sight line blocked; its head 1.13 m and its hips 0.72 m over its feet, its gun reaching 90 m and its sight of him 50 m): a route of 1 entries, 6.3 m to walk (#939, Reloaded's own)
  t=13.40 brain bot 2 (Fire Hound, Red): BOT_HUNT stands at h_fe0e9b66 (2.8, 36.0, 46.9), turned to Squad(3) 22.1 m off, till it has identified him: 3.5 s at most of him out of its sight, or identified and its shot not clear, 22 s in all (#939, #951)
  t=18.27 brain bot 2 (Fire Hound, Red): identifies Squad(3) (FUN_00054f90: its stealth 2.60 - 0.5 x 4.73 s of unbroken sight <= its perception 0.25, 22.3 m off)
  t=18.33 brain bot 2 (Fire Hound, Red): BOT_HUNT after Squad(3) set aside by attack: stands (its target sighted: a contact now)
  t=21.73 brain bot 2 (Fire Hound, Red): BOT_HUNT leaves Squad(3) alone for 15 s, or until he has moved 2 m: 3.5 s at h_fe0e9b66 (2.8, 36.0, 46.9) and no fight: he is in its sight and identified, its shot not clear, 8.3 s after it came there (#939, Reloaded's own)
  t=22.87 brain bot 1 (Brutus, No Allegiance): BOT_HUNT leaves Squad(3) alone for 15 s, or until he has moved 2 m: no point round it sees him (#939, Reloaded's own)
  t=22.87 brain bot 1 (Brutus, No Allegiance): BOT_HUNT's pick finds no one: it leaves every hostile alive alone (Squad(3) for 15.0 s more) (#939)
  t=9.07 brain bot 1 (Fire Hound, No Allegiance): BOT_HUNT no longer leaves Squad(3) alone: he has moved 2.1 m (#939)
  t=9.53 brain bot 1 (Fire Hound, No Allegiance): hurt by Squad(3) 7.5 m off: a contact, identified at once (#951, Reloaded's own)
  t=9.53 brain bot 1 (Fire Hound, No Allegiance): BOT_HUNT no longer leaves Squad(3) alone: he has hurt it (#951)
  t=9.53 brain bot 1 (Fire Hound, No Allegiance): hurt by Squad(3), 7.5 m off and not its target: BOT_HUNT turns on him at once, his own point h_f8f7d613 (-3.6, 19.5, -9.8): a route of 1 entries, 4.0 m to walk (#951, Reloaded's own)
  t=7.73 brain bot 1 (Fire Hound, No Allegiance): BOT_HUNT's way to h_f3ea0e04 (44.4, 19.4, 44.2) is lost at (43.2, 35.6): planned again from there, once (#951)
  t=4.40 brain bot 4 (Lesser Priest, Red): EVT_SOUND_WEAPON_FIRE (48) from Npc(1, 3759099421) passed over: its hunt knows of Squad(3) (#951, Reloaded's own)
  ```

**Verified** (`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, a scratch `BF_SAVES_DIR`, 1280 x 720 at 15 fps):

```sh
# seven bots, 3 minutes, on mp1, mp2 and mp6 (and mp4, mp7): each bot's goal and place every 0.5 s, the hunt's lines
BF_MAP=mp1 BF_DEATHMATCH=1 BF_MATCH=3,-,7 BF_BRAIN_LOG=1 BF_IDLE_LOG=1 BF_GOAL_WATCH=0.5 \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=2700 BF_CAPTURE_EVERY=150 cargo run --bin bf_play
# a re-plan: Brutus deaf and seeing 2 m, after the player running from (2.4, 21.5) toward (-47.5, -10.1), 60 s
BF_MAP=mp1 BF_DEATHMATCH=1 BF_BOTS="brutus" BF_TEST_VISION="brutus,2" BF_TEST_HEARING="brutus,100000" \
  BF_TEST_HEALTH=5000 BF_TEST_GOTO=2.4,21.5,-47.5,-10.1 BF_BRAIN_LOG=1 BF_GOAL_WATCH=0.5 \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=900 BF_CAPTURE_EVERY=30 cargo run --bin bf_play
# the roam: two Red bots, the Blue player on mp7's raised floor out of their reach (before #858: since, they hunt him by the pads), 90 s
BF_MAP=mp7 BF_DEATHMATCH=1 BF_TEAM=blue BF_BOTS="hunter lord:red;brutus:red" \
  BF_TEST_VISION="hunter lord,2;brutus,2" BF_TEST_HEARING="hunter lord,100000;brutus,100000" \
  BF_TEST_GOTO=36.69,29.95,36.69,29.95,36.6 BF_TEST_HEALTH=5000 BF_BRAIN_LOG=1 BF_GOAL_WATCH=0.5 \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=1350 BF_CAPTURE_EVERY=150 cargo run --bin bf_play
# no one to hunt: the Hunter Lord kills the standing player, roams, and hunts him again once he respawns, 90 s
BF_MAP=mp1 BF_DEATHMATCH=1 BF_BOTS="hunter lord" BF_TEST_GOTO=-47.5,-10.1,-47.5,-10.1 BF_BRAIN_LOG=1 \
  BF_GOAL_WATCH=0.5 BF_CAPTURE=cap BF_CAPTURE_FRAMES=1350 BF_CAPTURE_EVERY=15 cargo run --bin bf_play
# the same Hunter Lord's start seen from a fixed place, 10 s (main's exe too)
BF_MAP=mp1 BF_DEATHMATCH=1 BF_BOTS="hunter lord" BF_TEST_GOTO=-47.5,-10.1,-47.5,-10.1 BF_VIEW_AT=7,30,36,0,-35 \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=151 BF_CAPTURE_EVERY=15 cargo run --bin bf_play
```

* **No bot stands in its calm.** The longest a bot stood within 0.5 m (the goal watch's rows, 0.5 s apart) with
  only its base goal, the hunt or the roam running and no target, seven bots for 3 minutes:

  | map | this build | main (e26521bf) |
  |---|---|---|
  | mp1 | 3.1 s (each bot: the delay) | 55.5 s (the Feral Shaman), 13.5 s (the Molotov Mutant), 8.0 s (Edward Kingman) |
  | mp2 | 3.1 s | 28.5 s (the Feral Shaman), 18.1 s (the Hunter Lord), 16.0 s (the Molotov Mutant), 12.1 s (Brutus) |
  | mp6 | 3.0 s | 111.5 s (the Feral Shaman, crouched for good from 130 s), 26.5 s (the Hunter Lord), 25.0 s (Brutus) |

  The hunt took over 15, 20 and 9 times, and every hunt was set aside: by the fight (3, 14 and 6), by INVESTIGATE
  or INVESTIGATE_GUARD for something heard (12, 5 and 3), once on mp2 by a goal the log has no name for; 3, 12 and 8
  of them with their target sighted by then. One ended with its target dead (mp2's Feral Shaman at 15.67 s, its next
  target picked the same frame). No pick was refused, no re-plan made and no roam drawn in these: the bots sight one
  another first. No `60 s are up` line. A bot stands longer only in the fight (below).
* **A heard shot sets the hunt aside.** mp1's Molotov Mutant, hunting Npc(4): `t=4.20 ... EVT_SOUND_WEAPON_FIRE (48)
  from Npc(4, 4057902447) about Npc(4, 4057902447): priority 13 (decay none: a one-shot) against 1`, then
  `EVT_SOUND_WEAPON_FIRE (48) draws GOAL_INVESTIGATE (priority 13): it runs to the point`, and at 4.27 s the line
  above.
* **The re-plan** (the second recipe): Brutus picks the player at 3.00 s, 15.2 m off (8 entries, 28.6 m), reaches
  the route's end at 7.13 s with the player gone on, and plans again to his new point (11 entries, 51.7 m). Near
  him, the player held against a wall, it plans again 23 times from 17.27 s to 61.00 s, about every 2 s (21 one-entry
  routes to his place, one of 2 entries and one of 6 round the wall), walking round him: with 2 m of sight it never
  sees him. (Since #939 it leaves him alone at 19.07 s, as none of the 61 points round it sees him, roams, and hunts him
  again 15 s later.)
* **The roam** (the third): Brutus, on the ground floor, has the player refused every 3 s (`no route (the search ran
  dry)`) and roams: start_point12 (70.7 m, one start point refused first), reached at 12.87 s, then start_point6,
  9, 6, 3, 13, 9 and 6 in 90 s, seven reached and none lost, never still over 3.1 s. The Hunter Lord on
  start_point1's raised floor has everyone and every start point refused and runs its base goal. Since #858 the
  recipe no longer stages the roam: the pads put the player in their reach, and both hunt him (the Hunter Lord by two
  warps at 5.13 and 24.33 s, Brutus by one at 5.73 s; [nav/graph.md](../nav/graph.md#the-teleporter-pads-858-reloadeds-own)).
* **No one to hunt** (the fourth): the Hunter Lord hunts the player from 63.0 m (28 entries), sights him at 32.27 s
  and kills him at 69.33 s; after its delay its pick finds no one and it roams to start_point10 (72.33 s); the
  player respawns at 75.40 s, 6.07 s after his death, and the pick that frame hunts him again (51.3 m, 24 entries).
* **The pictures** (the fifth, against main's exe): the Hunter Lord stands at its spawn to 3 s, turns, runs off at 4
  to 5 s and is gone at 6 s; main's stands there all 10 s, turning on the spot. The first three pictures (0 to 2 s)
  are main's to the pixel; from 3 s they differ round the Hunter Lord alone.
* **mp4** (#851's walk grid, [nav/graph.md](../nav/graph.md#mp4s-walk-grid-851-reloadeds-own); the first recipe on
  mp4, 3 minutes, with `BF_ROUTE_LOG=1`): the hunt took over 25 times, its 26 picks none refused (before the grid every
  pick was, `no route (the search ran dry)`, and every bot ran its base goal); 17 were set aside by the fight and 8 by
  INVESTIGATE (16 with their target sighted by then), one ended with its target dead. The bots planned 1,195 routes,
  none refused (685 for GOAL_ATTACK's approach, 398 MOVE_LATERAL, 55 GOAL_PURSUE, 26 BOT_HUNT, 17
  GOAL_INVESTIGATE's CLOSE, 6 MOVE_LATERAL idling, 6 ATTACK_FALLBACK, 2 GOAL_REPOSITION_LOS_TO_TGT), walked them over
  the grid's points, and killed 18 times; none stood in its calm longer than the hunt's delay, the longest stands
  being the fight's (the Feral Shaman crouched 17 s in its fight). Edward Kingman, who starts on start_point6,
  walks off it at 3.5 s, as the hunt starts (the player couldn't before #919:
  [maps/rocks-and-boulders.md](../maps/rocks-and-boulders.md) "Out of the wall it starts in").
* **mp7**: before #858 the three bots on raised floors were refused everyone, and the others hunted. Since #858 they
  leave by the pads (at 4.87, 6.93 and 16.87 s in a seven-bot match of 3 minutes, with main 3d9fd0d7 merged in), and
  the seven bots' time on a raised floor is 159 s where main's (3d9fd0d7) was 530 s
  ([nav/graph.md](../nav/graph.md#the-teleporter-pads-858-reloadeds-own)).
* **Against main** (e26521bf's exe; `capture_diff.py` on every 15th frame and every frame's `state` line): e01
  (`BF_AUTOPILOT=1`, 450 frames), e05 (`BF_TEST_FIRE=1`, 450), e34 (`BF_TEST_GOTO=-53.56,30.81,-50.69,36.29
  BF_TEST_FIRE=1`, 300), the tutorial (`BF_TEST_GOTO=-15.6,-87.4,-60,-75`, 300), e23 and m09_a (`BF_AUTOPILOT=1`,
  450 each), sdm_e34 with the autopilot (450), its squad deathmatch (`BF_MATCH=0.5,-,0,1,2`, 450), with a bot squad
  (`0.5,-,1,1,2`, 450), a bot squad at the first points (`2,-,1,1,2 BF_BOTS_START=1`, 450) and its test NPCs set to
  fight (`BF_TEST_GOTO=0,0,10,20 BF_TEST_NPC="0.5,shrike soldier,enemy,fight,5,25,,0;0.5,brutus,friend,fight,-3,2,,180"`,
  300): 0 pictures differ, and the `state` lines differ in entity ids alone. `BF_SCHEDULE_DUMP=1` (an mp1
  deathmatch): every schedule's 777 lines are main's, as the hunt is no system of its own (it runs in the brain's
  step, as IDLE_VARY does).
* **Unit tests**: play_bot_hunt.rs `the_pick_goes_nearest_first`, `a_tie_goes_by_the_seeded_draw` (two draws for a
  tie of three, one seed one order, all six orders over the seeds), `a_refused_candidate_is_struck_out`,
  `the_hunt_waits_out_its_delay` (the base goal's until 3 s, then a route to its target's point at a run; a frame
  set aside starts the count again), `with_no_one_to_hunt_it_roams` (a dead target: the roam to the other start
  point, the pick again 3 s later; a target off the graph; no world point: nothing), `a_dead_target_ends_the_hunt` and
  `the_hunt_plans_again_at_its_routes_end` (planned again to the target's new point; a re-plan refused, then the
  roam); play_idle_vary.rs `the_lock_comes_at_60_s_but_not_for_a_bot`; for #913, `a_look_around_counts_as_calm` and
  `an_interrupted_look_arounds_time_is_dropped`; for #937, `a_walk_to_a_noise_starts_the_count_again` and, by the
  brain's own step, play_brain.rs `a_bots_hunt_goes_on_through_a_footstep_and_not_a_shot` (a footstep leaves the hunt
  starting when it does with no noise; a shot's walk, heard alone or during a footstep's turn, starts the whole delay
  again; a level character has no hunt); for #939, `a_target_behind_a_wall_is_gone_round_to_a_point_that_sees_him`,
  `a_leg_to_a_point_starts_no_look`, `a_bot_that_gets_nearer_runs_on`,
  `a_bot_a_pad_takes_off_counts_from_its_next_way`, `a_point_that_sees_him_only_from_itself_is_passed_over`,
  `a_point_near_enough_to_identify_him_comes_first`, `a_target_no_point_sees_is_left_alone`,
  `at_the_point_it_stands_and_faces_him`, `a_target_that_moves_on_is_hunted_as_before`,
  `a_target_a_storey_under_it_is_gone_round_to`, `one_left_alone_stays_so_over_other_goals`,
  `the_way_to_the_point_goes_on_after_a_look_around_and_ends_when_lost`, `a_look_arounds_time_counts_as_held` (gone since
  #951) and `the_look_for_a_point_is_spread_over_frames` (twelve of the fourteen fail with the rule off); for #951,
  `it_stands_there_till_the_target_it_sees_is_identified`, `no_stand_lasts_for_good`,
  `a_look_that_has_begun_goes_on_over_a_new_route`, `a_point_behind_the_bot_isnt_reached`,
  `a_point_too_far_off_to_see_him_from_is_passed_over` and play_brain.rs
  `the_stealthiest_target_is_identified_within_a_bots_longest_stand`, `a_look_arounds_time_isnt_counted_as_held` in place of
  #939's, and new cases in `a_target_that_moves_on_is_hunted_as_before` (each part of the rule undone in turn fails one or two
  of the hunt's tests).
* **The look-around** (#913), against main 5148d9a9's exe: the Lesser Priest's longest stand within 0.5 m outside
  a fight (watch rows). On mp1 with the player running into a wall (`BF_MAP=mp1 BF_DEATHMATCH=1
  BF_BOTS="lesser priest" BF_TEST_GOTO=-47.5,-10.1,2.4,21.5 BF_TEST_HEALTH=5000`, 1050 frames): 48.8 s before (45
  turns), 3.3 s now (the opening delay; 5 turns, the hunt going on after each). On the mp3 match of seven bots
  (`BF_MAP=mp3 BF_DEATHMATCH=1 BF_BOTS="lesser priest;brutus;seer slave;shadoon;molotov mutant;edward
  kingman;hunter lord"`, 2700 frames): 4.0 s before, 3.3 s now, and a heard shot still turns him while he hunts
  (90.47 s), the hunt going on 0.5 s later. His fights stand longer in both builds (29.8 s before; 53.2 s now, in a
  match that goes its own way from the first counted look-around), in attack goals 14 and 38, firing. Main's to the
  picture and to every game line of the log: a Brutus on the first recipe, the mp3 match without the Priest, e34
  and the tutorial; the schedules (`BF_SCHEDULE_DUMP=1`, 781 lines) are main's.
* **Every bot type's look-around** (#937), against main 73d8b3f1's exe, stands counted from every watch row, one a frame
  (`BF_GOAL_WATCH=0.05`):
  * The first recipe of the check above for each of the 34 characters, 2700 frames. The longest stand within 0.5 m
    outside a fight, and the seconds spent in stands over 5 s:

    | bot | this build | main (73d8b3f1) |
    |---|---|---|
    | Brutus | 3.3 s (the delay) | 11.4 s (58.9 s on main 5148d9a9, before #858) |
    | the Hunter Lord | 3.4 s (the delay) | 100.5 s |
    | the Molotov Mutant | 3.5 s (the delay) | 155.1 s |
    | Shadoon | 3.3 s (the delay) | 9.5 s |
    | the Lesser Priest | 3.3 s (the delay) | 3.3 s |
    | all 34, at footsteps' turns | none | 33 bots, 1,145 s |
    | all 34, pushing at a wall (#939 ended it, below) | 6 bots, 551 s | the two hounds, 129 s |

    No turn sets a hunt aside now (34 hunts begun, one a bot, through 4,147 turns), where main's 3,739 turns set 458 of
    its 461 aside. The Lesser Priest's run is main's to the picture (every 15th frame) and to every line of the log.
  * Seven bots for 3 minutes on mp1, mp2 and mp3 (`BF_MATCH=3,-,7`, the default draw and `BF_BOTS_SEED=1` and 2). A
    footstep seldom reaches a calm bot in a full match: seven of the nine play as main's to the last row, and the two
    that don't are both mp1's. All nine together, main's in brackets: 246 kills (253), 4,181 hits (4,271), 13,094
    rounds (13,115), the longest calm stand 3.5 s (5.1 s). With the seeds 3 to 8 too, 27 matches of which 20 play as
    main's: 865 kills (861), 11,893 hits (11,961), 33,248 rounds (33,343), the longest calm stand 4.1 s (5.1 s).
    (A fight with no goal that starts stands longer, on both: the watch names no goal then, and the brain's log has
    EVT_DEBUG1 every frame.)
  * A walk to a noise still sets the hunt aside, 227 times in those 27 matches, and no hunt starts sooner than 3 s
    after one ends (the least 3.07 s).
  * A friend's death, staged (`BF_TEAM=blue BF_BOTS="brutus:red;hunter lord:red;seer slave:green"`, all three deaf and
    seeing 2 m, `BF_TEST_WARP="0.5,npc2,5.3,18.5,-90,21.35" BF_TEST_ALARM="3.6,hunter lord,death"`): Brutus turns from
    3.80 s and hunts on at 4.80 s, main's at 7.80 s. The Hunter Lord's call for help at 10.47 s sets the hunt aside.
  * Main's to the picture: e34, the tutorial and sdm_e34's squad deathmatch with and without a bot squad (300, 300, 450
    and 450 frames); the schedules (`BF_SCHEDULE_DUMP=1`, 781 lines) too.
* **A target behind a wall** (#939), against the build without the rule (main a6dc0005 with #915's 394934c0), stands counted
  as #937's; with main cd51187b merged in, the recipes play the same to the last line (but for the look's times, which its
  line had until #951). A walk in place is a stand with the legs going:
  * **mp1's corner**: the look-around check's first recipe (2700 frames), its deaf form
    (`BF_TEST_HEARING=<bot>,1000000`) and one with the player standing there (`BF_TEST_GOTO=-29.2,-2.1,-29.2,-2.1,27.0`,
    1350 frames), for 17 bot types. The longest walk in place, without the rule in brackets:

    | bot | he runs | he runs, the bot deaf | he stands |
    |---|---|---|---|
    | the Fire Hound | 1.1 s (155.9 s) | 1.7 s (162.8 s) | 1.3 s (69.7 s) |
    | the Seer Priest | 0.8 s (154.3 s) | 1.6 s (160.1 s) | 1.7 s (63.7 s) |
    | the Shrike Hound | 1.5 s (149.7 s) | 1.7 s (156.7 s) | 1.7 s (65.1 s) |
    | the Seer Slave | 2.2 s (67.8 s) | 2.0 s (160.0 s) | 1.6 s (61.0 s) |
    | Hawk | 1.0 s (17.8 s) | 1.4 s (162.5 s) | 1.7 s (66.9 s) |
    | the other 12, the longest of any | 2.7 s | 2.1 s | 1.9 s |

    None of the 21 points round that corner sees him in these: standing at that height he's in the mound, his head level
    with its surface, and running his head is probably in the pillar. So each bot leaves him alone 1.5 s after it stops
    getting nearer (a median 2.9 s after its first leg straight at him) and takes him up again 15 s later, 2 to 9 times a run.
    (Deaf, Brutus and the Feral Shaman sight him once on the way, from the parapet's slope, and fight.)
  * **A player there who can be fought**, on the mound behind the parapet, the bot put at the wall's other side at 2.7 s
    (`BF_TEST_GOTO=-30.3,-3.0,-30.3,-3.0,28.5 BF_TEST_WARP=2.7,npc1,-24.5,-3.5,-90,27.7`, 600 frames): the two hounds
    ran at the wall to the run's end and never sighted him. Now the Fire Hound sets off for h_05f02d07 at 5.60 s and
    fights at 5.93 s, the Shrike Hound at 5.00 and 5.27 s. Brutus (who looks too), Hawk, the Seer Priest and the Seer
    Slave start the fight on the frame they did.
  * **mp6**: on the deck (`BF_MAP=mp6`, `BF_TEST_GOTO=-33.4,9.4,-20.6,-43.3,31.9`) the Fire Hound walked in place for
    46.0 s, now 1.5 s at most; over a player on the floor under it (`0.5,-44.6,12.8,10.6,25.1`) it ran round and round over
    his head for 22.7 s, till he died, and now leaves him alone after 2.4 s (900 frames each).
  * **The next enemy, and one who moves**, staged (600, 600 and 450 frames). On the standing form with a Seer Slave in the
    match too, the Fire Hound put at the wall's other side as above (`BF_BOTS="fire hound;seer slave"`, both deaf and seeing
    2 m, by `BF_TEST_HEARING` and `BF_TEST_VISION`): it leaves the player alone at 4.93 s, is off after the Slave in the same
    frame, 121 m by the way, and fights it from 16.67 s. Alone with him it roams from 4.93 s, and once he has moved 2.1 m
    (`9,me,-30.3,-3.0,0,28.5` added to the warps) it's after him again, at 9.07 s. And Brutus on mp7, on his way to a point
    that sees the player, is after him again in the frame he's moved 3.5 m, 8.07 s (`BF_TEST_GOTO=22.5,35.5,22.5,35.5,39.6`,
    `BF_TEST_WARP="2.7,npc1,20.8,46.9,172,36.8;8,me,22.5,32.0,0,39.6"`).
  * **Other places**: Brutus, a Fire Hound and a Seer Slave put near a standing player at 22 places on mp1-4 and mp6-8, 66
    runs of 600 frames. 54 start the fight on the same frame (6 of them never do, with the rule or without). Four that never
    did now fight (all three at mp2's (-25.5, -10.5) and the Seer Slave at mp7's (22.5, 35.5), 7.47 to 11.47 s), four fight
    sooner (by 0.4 to 20.5 s) and four later (by 0.5 to 3.7 s: they'd have sighted him by running on).
  * **The arenas**: a Fire Hound after the player running from one start point toward another, four a map, and after one
    standing at 20 places (90 s each): a walk in place over 5 s came at two, mp6's deck and mp7's (22.5, 35.5) (49.2 s).
    With the rule there's none (the longest 3.4 s, the same without it).
  * **Seven bots** for 3 minutes on mp1, mp2 and mp3 (`BF_MATCH=3,-,7`, the default draw and `BF_BOTS_SEED=1` and 2): all
    nine play as they did, to the last line of the brains' log (243 kills, 4,139 hits, 13,105 rounds). In a full match no bot
    got so held.
  * **The wait** (`HELD`), on those 66 runs without the rule: what a shorter or longer one would do.

    | the wait | bots that look | of them, sighting him within 2 s anyway | bots over 5 s on the last leg that never look |
    |---|---|---|---|
    | 0.5 s | 44 | 25 | 1 |
    | 1.0 s | 27 | 11 | 2 |
    | **1.5 s** | 21 | 6 | 2 |
    | 2.0 s | 17 | 3 | 6 |

  * **The look's cost** (its log line had it until #951; this PC, one game running, twice): 0.12 ms, in one frame, where the third
    point does (mp1's corner); 0.4 ms in 2 frames for that corner's 21 points with none that sees him; 2.2 ms in 4 frames,
    0.7 ms the dearest, for the re-plan recipe's 61; 2.4 ms in 9 frames, 0.5 ms the dearest, for 78 points of mp4's walk grid.
  * **Main's to the picture** (cd51187b's exe): e34, the tutorial and sdm_e34's squad deathmatch with and without a bot squad
    (300, 300, 450 and 450 frames); the schedules too (`BF_SCHEDULE_DUMP=1`, 781 lines).
* **The stand while he's in sight** (#951), against main e563e976's exe. With `BF_DEATHMATCH=1` the player is the campaign's
  Tex, so these are the long stands (4.7 s of unbroken sight for a type of perception 0.5). Started from the menus
  (`BF_MENU_SCREEN=bots BF_MENU_PICK=1 BF_MENU_GO=1 BF_BOTS_SEED=1`: mp1, a Hunter Lord), he is identified 18.7 m off after
  0.72 s.
  * **mp7, a point 23 m from him**: seven bots on one team, the player standing (`BF_MAP=mp7 BF_DEATHMATCH=1 BF_MATCH=3,-,7
    BF_TEAM=blue BF_BOTS="brutus:red;fire hound:red;seer priest:red;hawk:red;molotov mutant:red;seer slave:red;shrike
    heavy:red" BF_BOTS_SEED=71 BF_TEST_HEALTH=100000 BF_TEST_GOTO=22.5,35.5,22.5,35.5,39.6`, 2700 frames). Main's Fire Hound
    comes to h_fe0e9b66 at 13.40 s, gives up after 3.5 s with him in plain view, and does so four times more by 151.20 s: it
    fights for 24 of the 180 s. Now it sees him at 13.47 s, identifies him at 18.27 s and fights from 18.33 s on, for the
    163 s left. Another seven (seed 61: `tex`, `shrike hound`, `hunter lord`, `lesser priest`, `flint`, `shadoon` and
    `edward kingman`): the Shrike Hound, who gave him up there on main, fights him 4.9 s after it came to the point.
  * **The 14 places only far points see** (of the 278 below), the Fire Hound and Brutus each put beside a standing player
    for 60 s, 28 runs. Main's bots stand at such a point 10 times and give up 9. Now all 9 stands end in the fight, after
    1.0 to 5.1 s. The first fight, where it isn't on the same frame:

    | where, and who | main | now |
    |---|---|---|
    | mp3 (40.5, 10.5), the Fire Hound | 24.13 s | 13.67 s |
    | mp3 (40.5, 10.5), Brutus | 11.00 s | 12.00 s |
    | mp8 (0.5, -10.5), Brutus | 54.67 s | 14.53 s |
    | mp8 (-10.5, 2.5), both | never | 20.93 s |

    (The Fire Hound finds no point that sees him at mp8's (0.5, -10.5) and never fights him, then or now: "Not done".)
  * **What else ends a stand**, staged on the first recipe. The gun's line cut (`BF_TEST_MUZZLE_CUT="fire hound,0"`):
    identified at 18.27 s, he is left alone at 21.73 s, 8.3 s after it came there. He moves 3.5 m in its sight at 15 s
    (`BF_TEST_WARP="15,me,22.5,32.0,0,39.6"`): it stays, and fights from 18.33 s all the same. He moves 2.5 m, out of its
    sight (`15,me,25.0,35.5,0,39.6`): it's after him again at 15.20 s. The campaign's Hawk in his place
    (`BF_CHARACTER=hawk`): identified after 15.73 s of sight, the longest stand of any run, 15.9 s.
  * **The look-around's time**. In eight 2-minute runs of #939's first recipe (he runs) on the build without its rule, 316
    counts came to 1.5 s with the look-arounds counted, 21 of them only for one: with its time left out the bot got nearer
    first. The look of a bot that is held then begins 1.0 s later on average, 2.5 s at most. The longest walk in place of
    the 17 types on that recipe is 3.6 s (the Hunter Lord's), 2.7 s before.
  * **#939's recipes**, for the Fire Hound, the Seer Slave, Hawk, Brutus and the Confed Marine: the standing, the deaf and
    the near form and mp6's two play the same to the last line; staged, a target is left alone for the 15 s, or taken up
    again once he has moved 2.4 m, on main's frame.
  * **Seven bots** for 3 minutes on mp1, mp2, mp3, mp6, mp7 and mp8 (`BF_MATCH=3,-,7`, the default draw; mp6 to mp8 with
    `BF_BOTS_SEED=1` and 2 too), 12 matches: main's to the last watch row (340 kills, 5,776 hits). No bot in them looks for
    a point.
  * **Two runs** of the first recipe log the same 26,828 lines of the game's own, in the same order (the engine's `INFO`
    lines have its clock's times).
  * **Main's to the picture**: e34 and sdm_e34's squad deathmatch with a bot squad (300 and 450 frames); the schedules
    (`BF_SCHEDULE_DUMP=1`, 781 lines) too.
* **A bot that is hit** (#951), against main 2b738fcf's exe, which has the stand above. `BF_TEST_HURT="npc1,5:by=tex,<s>"` is a
  hit of 5 by the player, `BF_TEST_AIM_HOSTILE=<s>` his gun; bot 1 is put in place by `BF_TEST_WARP`.
  * **Shot at from 21 m behind** (`BF_MAP=mp8 BF_DEATHMATCH=1 BF_BOTS_SEED=3 BF_TEST_HEALTH=100000 BF_TEST_GOTO=-20,-16,-20,-16,22
    BF_TEST_WARP="0.5,npc1,-19.7,5,180,22" BF_TEST_AIM_HOSTILE=1.2 BF_BOTS="<bot>"`, 120 frames), fifteen types. By the first hit
    the Lesser Priest and the Seer Slave are fighting him; eight are running to the noise of the shots that missed, the Feral
    Shaman hunts him and the Shrike Hound is in a dodge; the Fire Hound, the Molotov Mutant and Edward Kingman still have their back
    or side to him. Each knows him in the frame it is hit and is in its attack goal in the next, the Shrike Hound 1.9 s later, once
    its dodge is over and it has seen him for 0.4 s. On main ten of them took 1.1 to 4.4 s to come to it, the Molotov Mutant threw 2.3 s
    later, and the two hounds died first. In the pictures (`BF_VIEW_AT=-18.0,22.6,13.5,0,-12`) Brutus, hit at 3.33 s, crouches and
    fires from then on, where main's walks on toward him under his fire till 4.87 s.
  * **Waiting at a view point** (the stand's first recipe): hit at 14.53 s, the Fire Hound has him as its target there and then
    and its first fireball lands at 17.73 s, main's at 21.47 s. Under his fire from 14.5 s on, main's died at 16.47 s without a
    move; now its fireballs land at 16.80 and 17.07 s (it dies at the same time).
  * **Doing something else**, hit once:

    | the bot | he is | main | now |
    |---|---|---|---|
    | Brutus, idle (mp7) | in sight, behind it, 24 m | the hunt, at 3.0 s | its target from the hit, 1.53 s; a line is cut the frame after, so it goes after him, and fights from 2.53 s |
    | Brutus, idle (mp1) | behind the corner's wall | the hunt, at 3.0 s | after him from the hit, 1.53 s |
    | Brutus, in a friend's death's look-around (mp7) | in sight, 24 m | the hunt, at 3.0 s | the same: from the hit, 1.40 s, and from 2.00 s |
    | Brutus, in one (mp1) | behind the wall | the hunt, at 3.0 s | after him from the hit, 1.40 s |
    | the Fire Hound, roaming, having left him alone (mp8, seeing 20 m) | behind a wall, 7.5 m | roams on till 20.9 s | after him from the hit, 9.53 s; no point there sees him, and it leaves him alone again at 14.13 s |
    | the Fire Hound, roaming (mp8, seeing 26 m) | in sight, 5 m behind it, where he is put as he hits it | after him as he has moved; fights at 10.20 s, once it sights him | fights from the hit, 9.47 s |
    | the Shrike Heavy and the Hunter Lord, fighting another bot (mp8) | in sight, 7 m behind | on with its fight | the same: it knew him already, and he isn't the greater threat |

    (On mp7 the first hurts him at 4.67 s and the second at 4.13 s. Without the 0.4 s they stood where one of their lines was cut or
    came and went, and first hurt him at 7.40 and 8.80 s.)

  * **Past a corner or a wall**, hit once at 2.5 s (`BF_TEST_HURT="npc1,5:by=tex,2.5"`, 60 s), against main 9ecbe231's exe. On mp8 he
    stands at (-20, -16) and the bot is put at (-19.7, 5) or (-14, 5) (`BF_MAP=mp8 BF_DEATHMATCH=1 BF_TEST_HEALTH=100000
    BF_TEST_GOTO=-20,-16,-20,-16,22 BF_TEST_WARP="0.5,npc1,-19.7,5,180,22" BF_BOTS="<bot>"`); on mp1 he is at (-28.2, -25.5) behind the
    wall, the bot at (-21, -24) facing him or with its back to him (`BF_MAP=mp1 BF_TEAM=blue BF_TEST_GOTO=-28.2,-25.5,-28.2,-25.5,27
    BF_TEST_WARP="0.5,npc1,-21,-24,90,27.5" BF_BOTS="<bot>:red"`, or -90). How long after the hit it first hurts him; "the first clear
    frame" is the rule without the 0.4 s, as it was first built:

    | the bot | where | main | the first clear frame | now |
    |---|---|---|---|---|
    | Brutus | mp8, (-19.7, 5) | 6.2 s | 34.6 s | 3.3 s |
    | Edward Kingman | the same | 7.7 s | 19.6 s | 4.0 s |
    | the Seer Slave | the same | 7.0 s | never | 6.7 s |
    | Brutus | mp8, (-14, 5) | 5.8 s | 24.7 s | 3.3 s |
    | the Hunter Lord | the same | 6.4 s | 25.8 s | 2.4 s |
    | the Hunter Lord | mp1, facing him | 9.6 s | 25.3 s | 9.0 s |
    | the Hunter Lord | mp1, his back to him | 9.2 s | 22.1 s | 10.2 s |
    | the Molotov Mutant | mp1, facing him | 5.7 s | 5.4 s | 31.5 s |
    | twelve types at the four, on average | | 12.0 s | 11.2 s | 9.3 s |
    | ... over 20 s, of the 48 | | 6 | 8 | 3 |
    | eleven, all but the Molotov Mutant | | 12.5 s | 11.7 s | 8.5 s |
    | ... over 20 s, of the 44 | | 6 | 8 | 1 |
    | ... how often it hurts him in the 30 s after the hit | | 1,260 | 1,184 | 1,449 |
    | ... its rounds that stop short of 70% of the way to him | | 6.6% | 21.7% | 4.5% |

    (The Molotov Mutant's burst kills him at one blow, through a wall too: on mp8 4.2 and 7.4 s after the hit, main's 4.8 and 8.4 s; at
    mp1's wall it comes 25 s later than main's, "Not done".) With the bot put 0.6 m to one side of there, and the Seer
    Priest, the Fire Hound, Tex and Hawk to the other side too, 60 more runs of the eleven: 8.2 s on average, main's 12.5 s, two of them over
    20 s (9), and he is hurt 2,001 times in the 30 s (1,723). Of the 104, 70 come over 1 s sooner than main's, 22 within 1 s and twelve later:
    * five on mp1 by 5 to 7 s (Tex, Flint, Hawk and the two hounds, once each): main's took him at a glimpse past the wall's end, hurt him
      one to three times, fell back and lost him; now they go on round the wall to the point that sees him, and Tex and Flint hurt him 63
      and 47 times in the 30 s, main's 7 and 28;
    * the Seer Priest's three by 3 to 6 s: the hit's knock-down, main's too, throws him the other way, and he has farther to go;
    * three on mp1 by 23 to 28 s (the Fire Hound, Hawk and Tex): they came to the corner h_0b2d6ab0 (-22.6, -18.8) from its far side, facing
      back the way they had come, got no nearer to the next point for 2 s, and the stuck rule sent them round by 29 points. Main's does
      so too, once in its 54 runs there;
    * Hawk's once by 1.2 s.
  * **A fight in the open** (mp8, the bot at (-19.7, -2), 14 m from him in plain sight, under his fire from 3 s on:
    `BF_TEST_AIM_HOSTILE=3`): main's to the last line, all twelve types.
  * **Its own side, itself and nobody** (`BF_TEST_HURT="npc2,3:by=npc1,14.5;npc2,3:by=npc2,15.5;npc2,3,16.5"` on the stand's
    first recipe): main's to the last line, till the first noise passed over (18.53 s: below).
  * **Unit tests**: play_brain.rs `a_bot_remembers_whoever_hurt_it`, `a_hurt_bot_knows_whoever_hurt_it` (seen, unseen, its gun's
    line cut, its own side, no target at all, a level character's brain), `a_bot_hurt_in_a_fight_turns_on_the_greater_threat`,
    `a_hurt_bot_leaves_its_look_around_and_no_noise_takes_it_off`, `a_bot_hurt_past_a_corner_has_to_see_him_first`,
    `a_bot_lets_whoever_hurt_it_go_when_his_lines_are_cut_at_once`, `a_hit_while_the_pick_is_held_waits_for_it`, and in
    `the_ray_bit_and_its_clocks` PURSUE's end; play_bot_hunt.rs
    `whoever_hurts_it_is_gone_after_at_once`,
    `whoever_hurt_it_is_hunted_till_the_fight_has_him`, `a_hit_lifts_him_and_ends_a_stand`,
    `his_next_hit_after_the_look_failed_changes_nothing`; play_pair_table.rs `a_hurt_bots_pair_is_cast_out_of_turn`,
    `a_bot_has_its_targets_pair_wait_its_turn`.
* **Standing and walking in place less** (#951), against main 2b738fcf's exe, which has the stand and neither the hits nor what
  follows; "now" has main 8ac44ecd (#933's way out of a hold) merged in. A calm spell is 5 s or more within 1 m with no fight on (one
  none of whose goals starts, EVT_DEBUG1's, is a fight).
  * **What it hears of whom it knows of.** On mp7 the stand's two sevens round the player at (22.5, 36.1), the second also with a
    deaf Priest, and two bots, Brutus firing at him and the Feral Shaman behind the wall (`BF_BOTS="brutus:red;feral shaman:red"
    BF_BOTS_SEED=6 BF_TEST_GOTO=22.5,35.5,22.5,35.5,39.6 BF_TEST_WARP="1.0,npc1,6.0,45.0,0,37"`, 1350 frames). On mp6 and mp8 ten
    matches of seven, eight of them with the player standing where bots used to turn to shots for up to 57 s (mp6's (-38.5, 41.5)
    and (12.5, 4.5), mp8's (45.5, 34.5) and (-34.5, 30.5)):

    | runs | | calm spells | the longest | in a fight | in a noise's goal |
    |---|---|---|---|---|---|
    | mp7, four | main | 86, 609 s | 18.2 s | 24.5% | 34.5% |
    | | now | 12, 72 s | 8.9 s | 71.1% | 0.7% |
    | mp6 and mp8, ten | main | 67, 717 s | 44.6 s | 56.7% | 16.3% |
    | | now | none | | 59.7% | 5.6% |

    On the stand's first recipe five of the seven never fought him on main, at their friends' shots half the time; now all seven
    do, from 13 to 52 s on (the second seven likewise, from 20 to 49 s). mp7's 12 are the stand above, at h_fe0e9b66, till the
    campaign's Tex is identified, the longest three up to 3.5 s more with the shot not clear (Flint, Shadoon and Tex). (On mp6 with
    him at (12.5, 4.5) the share in a fight falls from 49.7% to 21.2%: they kill him now, and hunt him from start point to start
    point.)
  * **A noisy player**, running into mp1's corner (#939's first recipe), 17 types. In the 15 s a bot left him alone it stayed
    within 10 m of where it stood 84 times of 98 (the farthest it got, a median of 6 m), turning to his steps, and Edward Kingman
    went round within 1 m for 7.2 s. Now it gets 20 to 44 m away, a median of 33, all 94 times, and there is no calm spell; the
    longest walk in place is 1.8 s (the Shrike Hound's, at the wall).
  * **A way that starts behind it**, in eight runs of mp1's corner, of mp3 and of a target that moves, the rest of #951's rules
    left out: of 258 routes started the stuck rule re-routed 6 on their first leg to a long way round; with only the feelers off 3
    of 275, with only the walk 3 of 281; with both 0 of 279. In the runs above and below none of 2,567.
  * **A way lost at a corner**, on mp8, the bot put beside the wall at 2.7 s. In the north-east
    (`BF_TEST_GOTO=45.5,34.5,45.5,34.5,19.9 BF_TEST_WARP=2.7,npc1,43.1,33.1,60,20.2`) the Fire Hound's way is lost at 7.67 s,
    planned again, and it fights from 11.20 s; Brutus, whom a pad takes off first, is held at the corner on his until #933's count
    puts him on at 27.53 s, and fights from 28.40 s (since #944 the pad's plate stops him instead, and he fights from 18.67 s). Main's left the player alone at 7.73 and 27.67 s and never fought him. In the
    south-west (`-55.5,-36.5` and `-52.9,-35.3,-115,20.6`) Brutus's is lost at 11.07 s, planned again, and he fights from 15.67 s,
    where main's left him alone at 10.80 s.
  * **#914's close-in** pushes on at a target it can't get to for 3.5 s at most (within 1 m; 4.7 s within 2 m) before
    FUN_0002e330's 3.75 s of a blocked line end it, in 36 matches of seven on main and six staged fights: left as it is.
  * **Seven bots** for 3 minutes on all seven arenas (`BF_MATCH=3,-,7`, the default draw and `BF_BOTS_SEED=1`, 14 matches),
    against main 9ecbe231's exe: 391 kills and 6,245 hits (main 382 and 6,279), 72.4% of the bots' time in a fight (71.5%), no
    look for a point in either build, one calm spell, 6.0 s of an Ugly Mutant knocked down (none), the longest walk in place 0.9 s
    (0.8 s). A calm bot hit by someone still alive fights a median 0.07 s later, 49 of 55 times within 0.5 s; on main 0.40 s, 28 of
    53 times within 0.5 s. One that passes over a shot of whom it hunts fights a median 2.5 s after it; main's, taken off to the
    noise, 2.8 s. Whoever hurt a bot was let go for a line cut within the 0.4 s (`LINES_HOLD`) four times, and it had a target again
    0.1 to 2.3 s later. In one of the 14 (mp7's default draw) a hit waits for a held pick: the Hunter Lord hits the Seer Slave in a
    knock-down, its target dies, and his line is cut before it is up. It goes on after him and takes him 0.5 s later, as he hits it
    again; without the wait it took him at the first clear frame, 0.1 s sooner.
  * **Seven bots round a player at a wall** (mp1's, mp4's pocket, and mp6, mp7 and mp8; 13 matches of 3 minutes, 15 fps), against the
    same exe: he is hit 8,619 times (main 6,172), they are in a fight 41.4% of the time (28.8%), and there are 10 calm spells, 57 s
    (191, 1,708 s). In those fights they stall more than main's: 5 s or more within 2 m of one spot and no round 70% of the way to
    him, hounds left out, 16 times, 116 s in all (7, 49 s). Seven, 60 s, are in one match on mp7, five of them the Molotov Mutant's,
    standing in its throw's goal (ATTACK_MOLOTOV). No bot there is hurt by one it doesn't know, so what a hit does has no part in it:
    they come to these spots now, where main's stood turning to noises, and what they do there is the attack goal's own. Three of the
    matches at 60 fps:

    | the player at | | he is hit | in a fight | calm spells | stalls |
    |---|---|---|---|---|---|
    | mp1's wall | main | 356 times | 32.6% | 7, 55 s | 5, 29 s |
    | | now | 101 times | 16.0% | none | 1, 5 s |
    | mp8's north-east | main | 1,005 times | 40.9% | 32, 436 s | none |
    | | now | 1,565 times | 78.8% | none | 1, 5 s |
    | mp6's north-west | main | 280 times | 27.7% | 14, 161 s | none |
    | | now | 155 times | 14.1% | 1, 9 s | none |

    That he is hit less at mp1's wall is chance: in that match the Molotov Mutant's blast kills him at 24.9 s, on main at 92.9 s, and he
    comes back elsewhere, with the usual health. In the first 24.85 s he is hit 27 times, on main 20. In a second match there, its
    bots without the Molotov Mutant, he is hit 1,356 times (main 740), and the bots' idle stays (5 s or more within 1 m of a spot, within
    20 m of him and not hurting him) come to 38 s (69 s). With everyone free, a match each on mp1, mp6 and mp8, he is hit 193 times
    (228), and there are 3 stalls, 18 s (3, 17 s).
  * **The stand's and #939's recipes**: the stands end as they did (identified at 18.27 s and a fight at 18.33 s; the gun's line
    cut, he is left alone at 21.73 s; the campaign's Hawk identified after 15.9 s), and a target is left alone for the 15 s, or
    till he has moved 2.4 m. At the 14 places 27 of the 28 runs end in the fight, as before. #939's near form is main's to the last line
    for its five types. Of the 66 runs at its 22 places with a target behind a wall (the Fire Hound, the Seer Slave and Brutus,
    40 s each) 58 come to the fight on main's frame and the other eight sooner: three where main's never did (the lost ways on
    mp8), three at one place of mp4 by 0.3 to 7.1 s (two of them put on by #933's count) and two by 0.7 and 2.7 s. That is after 6.9 s on
    average, main's 8.0 s, a run without one counted as 40 s. With the feelers off on a leg straight at him too, 22 of the 66
    fought later, by up to 9 s: the bot pushed at the wall, then went the long way round to a point.
  * **With #933 merged in** (main 8ac44ecd, which takes a held bot off), against that main's exe: its five matches with the player
    hidden behind mp1's wall ([above](#held-at-a-wall-a-truss-or-a-shore-933)). A stay is its measure, a box of 1 m with a move asked
    or the legs going:

    | five matches | main, 15 fps | now | main, 60 fps | now |
    |---|---|---|---|---|
    | calm spells | 31, 345 s | none | 35, 314 s | none |
    | ... the longest | 37.8 s | | 26.0 s | |
    | stays of 3 s or more | 30, 138 s | 7, 24 s | 35, 141 s | 6, 21 s |
    | ... the longest | 14.0 s | 4.0 s | 7.6 s | 4.2 s |
    | turning to a noise | 404 s | 24 s | 362 s | 27 s |
    | in a fight | 71.0% | 75.2% | 69.5% | 69.2% |

    What was left there before the last two rules, the look at once (`held_before`) and the turn's end at the push, were calm spells of
    6.0 to 7.2 s: turns to noises held for 3.5 to 5 s by a friend beside the bot, and the hunt's own push at a wall its chase had just
    been held at. After each of #933's refusals the hunt that starts there now looks at once (24 of 24; main's 15 all pushed on for
    1.5 s). In its staged runs with one bot that is a fight 4.1 to 4.6 s after the refusal, main's 5.3 to 8.3 s, but for Edward
    Kingman, who goes round to a farther point (5.7 to 8.9 s; main's 5.1 to 7.2, his shot blocked and he back at the wall twice).
  * **The places at walls #951 names**, in those matches and 35 staged runs and matches of #933's at 15 fps, and 13 at 60: the longest
    stay within 2.5 m of each:

    | | main (8ac44ecd), 15 and 60 fps | now |
    |---|---|---|
    | mp1 (-24.9, -25.3) | 20.2 and 7.6 s | 6.8 and 4.2 s |
    | mp1 (-20.0, -9.3) | 4.8 and 5.8 s | 3.8 and 3.8 s |
    | mp4 (-4.9, 18.3, 5.7) | 3.8 and 5.2 s | the same, but the Shrike Heavy and the Seer Slave stay somewhat longer ("Not done") |
    | mp7 (-51.0, 40.8) | none of 2.5 s | none |

  * **Main's to the picture**: e34 and sdm_e34's squad deathmatch with a bot squad (300 and 450 frames, their state logs too); the
    schedules (`BF_SCHEDULE_DUMP=1`, 781 lines).
  * **Unit tests**: play_alarm.rs `what_a_bot_hears_of_whom_it_knows_of_is_passed_over` and
    `a_bots_turn_is_over_where_someone_pushes_it`; play_brain.rs `a_bot_goes_on_through_the_noises_of_whom_it_hunts`;
    play_bot_hunt.rs `it_knows_of_whom_it_is_after_and_whom_it_leaves_alone`, `held_on_the_way_to_him_before_it_looks_at_once`,
    `it_comes_about_to_a_way_that_starts_behind_it`,
    `the_way_to_the_point_goes_on_after_a_look_around_and_ends_when_lost`, `a_held_bots_new_way_has_time_to_start` and
    `a_walk_to_a_noise_starts_the_count_again`; play_routes.rs `setting_off_by_another_way_cuts_a_hold_back` (each of the 97
    changes made to #951's rules in turn fails at least one test).

**Not done, or found on the way:**

* **Standing in the fight** (#854's), since #914's close-in (below) for a target the bot can't fire at: the hunt is calm's,
  and a fight that stands outranks it. Before it, on mp2 the Hunter Lord stood 34.5 s on the plateau at (-8.6, -33.0) in
  ATTACK_VARY against a target 67.1 m off, beyond its gun's 60 m, its route (267 m) over the approach's budget (121 m):
  event 93 every frame and no hide point (#453's rule, above). Edward Kingman stood 20 s the same way. The Seer Slave
  stood 15 s in its personality's attack goal 38, which stands (Reloaded doesn't run its teleport), with a target 21 to 25 m
  off: it could fire there, so the close-in leaves it.
* **What the way round a wall leaves** (#939 and #951, above):
  * **A target no point sees.** Of 278 places (the middle of each stretch of floor on mp1-3 and mp6-8 whose own point doesn't
    see it: todo/939-hunt-wall/leads.md §4) the first point by links that sees him is within 15 m of him at 152, a nearer one
    is taken over a far first one at 48, at 14 there are only far ones (#951's stand is for those), and at 64 none within 30 m:
    4 of these have one within 40 m and 8 more within 60. On mp4's walk grid 44 of 45 places more have none. There he is left alone,
    and hunted again every 15 s. Among them is mp8's (0.5, -10.5) for the Fire Hound, whose head is too low for the point Brutus goes to:
    h_eb5b8af6 (4.7, 24.5), 35 m from him, would do. A look that went on past the 30 m, as far as the bot sees and shoots (36 to 95 m),
    had it fight him there from 27.93 s, but was dropped (#951): in the tester's whole matches, nearly all of it round a player running
    into mp1's corner, it was made 77 times and found nothing. At mp7's (22.5, 36.5), one of the 14, it had the Fire Hound and Brutus
    fight him from 17.1 and 18.9 s; without it they do from 39.1 and 44.1 s, about as on main (38.8 and 45.0 s).
  * **A leg to a point the bot can't walk** is the stuck rule's: at mp4's (-4.9, 18.3, 5.7) it walked in place for up to
    10.9 s, with the rule or without, at mp7's (-51.0, 40.8) for 8.3 s, and at mp1's (-24.9, -25.3) and (-20.0, -9.3) for 6.3 and
    5.5 s, seen once. Since #933 no stay at mp7's or at mp1's (-20.0, -9.3) is over 5 s (the table above); at mp1's (-24.9, -25.3) one
    of the runs at 15 fps has a stay of 6.8 s, the Hunter Lord in GOAL_PURSUE walking at the wall 3 m from him.
  * **Later than main's at mp1's wall**, of the staged hits ("Past a corner or a wall", above). Tex and some others first hurt him 3 to 8 s
    later: their way passes the wall's end, where the lines to him are clear for under 0.4 s, and main's take him at that glimpse. Two are
    over 10 s later: the Fire Hound with its back to him, 33.4 s after the hit against 9.1 s, which the stuck rule sends round at the
    corner below; and the Molotov Mutant, 31.0 s against 5.8 s. Main's takes him at a glimpse of one frame, 3.7 m off across the wall, and its
    burst kills him through it. Now it goes on to the point that sees him, sees him 10.4 s after the hit, and its goal's run at him
    (ATTACK_MOLOTOV) is 41.9 m by the way round: it gives him up after 10 s unseen, hunts him again and kills him on the second run.
  * **mp1's corner h_0b2d6ab0** (-22.6, -18.8), on the way from the wall to the point behind it: a bot that comes to it from its far side
    faces away from the next point, can get no nearer to that for 2 s, and the stuck rule sends it round by 29 points, 20 s and more. It
    did so in 4 of 108 staged runs ("Past a corner or a wall", above), one of them main's.
  * **mp4's pocket** at (-4.9, 18.3, 5.7) still holds a bot that is in it, for 4.8 to 18.5 s in all, and **the Shrike Heavy and the
    Seer Slave stay there somewhat longer than on main**: 2.2 s (7.4 s at 60 fps) and up to 1.4 s. The other four staged there do as on
    main, line for line. It goes to and fro, seldom 2.5 s at one spot, which #933's count wants, and its own world point is now
    the one on this side of the trunk, now the one beyond, so the stucks there (five of Brutus's) seldom come to the third in a row at
    one own point that puts it on; at 60 fps Hawk is within 1 m there for 5.2 s. The way those two start by lies behind them, so
    their feelers are off as they come in (#951's `come_about`), they are first stuck half a metre from where main's are, and there the
    own point is the one on the other side.
  * **Bots of one side at one place**: where a hidden player can be fought from one spot alone, as behind mp1's wall, all the bots after
    him come to it and stand within 1 to 3 m of each other, in each other's fire. In the five matches above, the player's health
    100,000, they killed 29 of their own (main 17; at 60 fps 40, main 18). With a player of the usual health, who dies there and
    comes back elsewhere, it is 1 in the same five (main 2). The bots' point isn't claimed as a cover point is (FUN_00022ba0), but
    most of them are in the fight by then, by the brain's own moves.
  * **A hound that stands by him and doesn't strike**: a Fire Hound or a Shrike Hound 3 to 5 m from the player, him its target, can stand
    in its attack goal without hurting him, for 21 s at most in the matches round him at a wall (mp6's north-west), on main for 93 s there.
    Its cause isn't traced.
  * **A pad on the straight line at him** (mp6, mp8), which took the bot off and had it run on by the old route for 2 s from the far side: done
    in #944, the line goes round the pad's plate.
  * **The 0.4 s at 60 fps** (`LINES_HOLD`): it is a fit to runs at 15 fps; of the staged hits only five were run at 60 (two first hurt him 3 to
    4 s sooner than main's, two within 0.5 s, and Tex at mp1's wall 5.8 s later).
  * **What the casts of every frame cost** ([pair-table.md](pair-table.md)) is counted there, not timed.
* **A re-plan from a stale own point** (#913). Before #858 the same recipe's bots ran laps instead: the Priest's own point
  stayed h_1d6a892f at (-20.6, 18.0), about 14 m behind him, and each look-around's re-plan from it was a route of 8
  entries and about 60 m (15 plans and 815 m in 3 minutes on main 3d9fd0d7). Since #858 the recipe no longer shows it.
* **The turn that never seemed to finish** (#913). GOAL_INVESTIGATE_GUARD's view comes round (within acos 0.98)
  in about a second; the "138 degrees off the way" it logs is the body. A wall ahead holds the goal's walk (the
  feelers: asked mode 1, the game's own, 0x33d9f) and Reloaded doesn't turn an enemy's standing body after its
  view (FUN_00119fa0, unmodelled), so the next footstep finds the body still off and draws the turn again.
* **mp7**: its bots on the raised floors stood in their base goal until #858, whose pads take them off. A bot in a
  fight on a raised floor with its targets off it still fights from there: its approach finds no route within its
  budget, the warps' lengths counted as walks (when a bot takes a pad is #810's;
  [nav/graph.md](../nav/graph.md#the-teleporter-pads-858-reloadeds-own), "Not done").
  (mp4's hunt since #851, above.)
* **Pickups, health and ammo** are #864, #865 and #866.

## The other team hunts in squad deathmatch (#936, temporary until #856)

**Temporary**: a stop-gap until #856 makes the other team a squad, a leader with three followers, which
replaces this hunt.

`src/bin/play_bots.rs` (`give_squad_brains`), play.rs (`begin_play`, `spawn_unit`), play_match.rs (`rounds`),
play_enemies.rs (`driven`), play_nav.rs (`refuse_unwalkable`, `pad_plate_names`), play_routes.rs (`search`),
play_triggers.rs (`Triggers::pads`, `detector_update`). The other team stood at its start points with a test map
NPC's fight, and no brain, until it saw someone. Every team in the game has a human, whom its AI members follow
(#856), so a team that moves on its own is Reloaded's own rule.

* **Whose**: every character that a match's squads add to a squad deathmatch (`squad_deathmatch_map`): the
  other team's four, and the bot squads a hook adds (`BF_MATCH`'s third number, `BF_BOTS_START`). Each gets a
  deathmatch bot's brain (#854), named `squad bot <n> (<type>)`, as its squad is made, and again when a round
  makes it again. Not the player's squad, a level's characters, the test map's NPCs or the squads of another
  multiplayer map.
* **What they do** is a bot's: 3 s after they're calm they hunt the nearest hostile alive (#810, below), they
  fight what they see and hear with the campaign brain's goals, and what else this page gives a bot (the
  close-in, hit-back, the held and edge rules, the recharging gun's hold).
* **How they move** (`enemies::driven`): the enemies' drive, which moves the other team's members already
  (types of their own, Brute Force's `sdm_bf` ones among them), now moves a bot of a campaign squad type too (the
  bot squads a hook adds), which no drive moved before. It walks and runs by its type's MOTION clips and speeds,
  as a bot does. `think` has the brain out of the Player while it runs, so what asks from there still treats
  such a bot as one with no drive: its view isn't turned by its walk, and it has no move-back fallback
  ([fallback.md](fallback.md)).
* **The walk graph** is the level's, which the player's squad walks too, but a bot's search keeps off its links
  that a character can't walk ([nav/graph.md](../nav/graph.md#a-squad-deathmatchs-bot-links-936-reloadeds-own-temporary-until-856)).
  Every squad deathmatch map's graph joins the two bases (first routes of 160 m on sdm_e34 to 520 m on sdm_e40),
  so no team stands.
* **Teleporter pads** don't count them (play_triggers.rs `Triggers::pads`, their plates found as the arenas'
  graphs find theirs, play_nav.rs `pad_plate_names`): sdm_e34's pair, the only pads on these maps, leads to a
  platform that the walk graph has no way off, where a bot warped by walking onto one stood for the rest of the
  round. A bot on a plate sets nothing off. Held back from the warp alone, it would still have turned the
  pair's other plate off, which comes on again only as an occupant of its own leaves, so a player on the
  platform would have found that pad dead. A player and the squad are counted and warped as ever.
  `BF_TRIGGER_LOG=1` lists the plates at the start.
* **Not**: no formation, leader or follow (#856), and no grenades (a brain's are its placement's).

**Verified** (`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, a scratch `BF_SAVES_DIR`, 1280 x 720 at 15 fps): the
seven squad deathmatch maps, 180 s each, Brute Force against the Feral Hunting Pack and the other way round
(`BF_MATCH=4,-,0,0,1` and `4,-,0,1,0`), the player standing at the start. The other team set off 3 s into each
round, sighted the squad 22 to 70 s into it and first hit one of it 24 to 77 s into it; rounds ended and started
anew with brains again. In 143 minutes of its characters alive: 32 stucks (0.22 a minute; 18 hunting, 13
strafing in a fight, 1 going after a noise), 2 put on by the held rule (both in a fight on sdm_m03), none held
at an edge, no fall that hurt and no death in a liquid. They walked off a ledge 16 times, 5 of them drops of 3 m
or more (all on one way down on sdm_e13). Without the refused links the same runs had 132 stucks, 13 put on, 8 falls
that hurt (28 hit points in all) and 192 holds at an edge. The deathmatch's bots, for comparison (the seven
arenas, 7 bots, 180 s, 126 minutes alive): 4 stucks, 1 put on, no fall that hurt, 15 walk-offs, 5 of them drops
of 3 m or more.

The pads, on sdm_e34 with `BF_TRIGGER_LOG=1`: a bot put on either plate sets nothing off, held there for a second
too, and the player put on the other plate at 12 s is warped at 12.2 s (before this rule that pad was off until
someone left it). A squad mate is warped from either plate with a bot standing on the other.

```sh
BF_MAP=sdm_e34 BF_MATCH=4,-,0,0,1 BF_BRAIN_LOG=1 BF_GOAL_WATCH=1 BF_ROUTE_LOG=1 BF_CAPTURE=cap \
  BF_CAPTURE_EVERY=450 BF_CAPTURE_FRAMES=2700 cargo run --bin bf_play
# the pads: a bot on one plate, then the player on the other
BF_MAP=sdm_e34 BF_MATCH=4,-,0,0,1 BF_TEST_HEALTH=100000 BF_TRIGGER_LOG=1 BF_CAPTURE=cap BF_CAPTURE_FRAMES=375 \
  BF_TEST_WARP="8,npc3,-79.5,-10.2,0,32;12,me,-27.9,91.9,0,43;16,me,-27.9,86,180,43;20,me,-27.9,91.9,0,43" cargo run --bin bf_play
```

## A fight with nothing to do (#914)

`src/bin/play_bot_close.rs` (`update`, `CloseIn`, `fight_over`, `dead`), play_brain.rs (`think`, `fight_ended`,
`Sensor::lines_clear`), play_goals.rs (`Goals::close`, `now_name`), play_bot_hunt.rs (`draw_start`).
The game's attack goals stand a character whose target is beyond its gun's reach and over the approach's budget (above),
and post EVT_DEBUG1 (93), which `default` answers with GOAL_HIDE; with no hide point the attack goal is drawn again every
frame ([hide.md](hide.md), "An attack goal that can't hide"). A goal that can't approach at all, such as the Seer Slave's
38 (Reloaded doesn't run its teleport), stands the same way. The arenas have no hide points, and only mp4 has cover
points, so bots stood in their fights for tens of seconds. The game's deathmatch has no AI, so what a bot does about it is Reloaded's own: an add-on
goal in the attack goal's place, on top of the brain it runs, which keeps everything else.

* **Whose**: a character with a bot's brain (`Brain::bot`): a deathmatch bot, and since #936 a squad deathmatch's
  other squads. The campaign, the squad and the test map's NPCs are as before.
* **When** (`CLOSE_AFTER`, 5 s): it has stood (within `STILL`, 3 m) that long in its fight with a target it can't fire at.
  That is the target pick's own test: the contact's sight ray and muzzle line, its entry's +0x80 bits 3 and 4, which the
  pick's choosers ask of every contact (0x49af0, 0x49a70) and which a bot reads from the world's pair table whatever way it
  faces (#928; `Sensor::lines_clear`), not both set; or the target beyond the gun's reach. 5 s is past the 3.75 s a blocked
  sight or muzzle line takes to be given up for REPOSITION or PURSUE, and within the ticket's 10 s. A frame it can fire, or
  a move of over 3 m, starts the count again; so does a break in the fight's frames of over 2 s (`GAP`). A change of target
  doesn't: the pick can go from one target the bot can't fire at to another every half second (Brutus's on mp1, eight
  times in 4.3 s). The attack goal each new target's post draws has its chance all the same, as the start waits while a route of the fight's own is walked
  (an approach within its budget, ATTACK_VARY's moves, the cover goal's dash, the Molotov Mutant's run, which the close-in
  never ends). The goals above the attack goal keep the frame meanwhile (a dodge, a hit reaction, a throw, GOAL_ALERT,
  GOAL_HIDE), and the stuck rule's ATTACK_GUARD counts towards the time and holds the start.
* **Its start**: the walk is found first and only tested (`Graph::plan`, as GOAL_ALERT's start tests its route before it
  ends the goal that runs, play_alert.rs `start`); then the attack goal is ended and erased (`Goals::attack_erased`), its
  cover point let go, and the route started. With no walk to be had (no route to the target and no start point to go to)
  the attack goal goes on untouched, and the start is tried again after 3 s (`HUNT_RETRY`).
* **What**: the bot walks to its target's own world point on a route with **no budget** (`routes::plan`), at a run, the gun
  raised and holding fire, planned again every 4 s (the approach's own timer, FUN_0002e800) and at the route's end. It
  makes no contact and posts nothing of its own, and the pick runs on.
* **A new target** (the pick's post about one, FUN_0004a860) is taken up at once: the route is planned to it there and then.
  The game's post ends and pops the goal on top whose event is EVT_ENEMY_SEEN (FUN_00022fc0 at 0x4ab28, FUN_00055b10 at
  0x4ab2d), and the close-in stands in the attack goal's place; ending it at each post would stand the bot a frame and draw
  the attack goal again each time the pick flaps, so the walk goes on to the new target instead. A new one it can fire at
  ends it (below). One with no walk to it ends it too, the count kept at 5 s for the next try 3 s later.
* **Its end**: a target it can fire at within 90% of the reach (`WITHIN`: both its bits set, whatever way the bot faces as
  it runs; the attack goal is drawn again that frame from the queued EVT_ENEMY_SEEN), its target given up (no
  EVT_ENEMY_SEEN queued, or the REPOSITION or PURSUE the give-up draws), the fight over with no contact left (`fight_over`,
  from play_brain.rs `fight_ended`: the walk, its route and the stand's count all go, so that the next fight stands its own
  5 s and nothing of this one ends the next one's goals), the bot's death (`dead`, play.rs `update_player`: its route
  stopped), or the route's end next to the target. A goal over it (a dodge) leaves it to go on.
* **No route** (mp7's raised floors, #858): a walk to a start point drawn as the roam draws one (play_bot_hunt.rs
  `draw_start`, which `roam` uses too), the target tried again every 3 s (`HUNT_RETRY`); with no start point to go to
  either, the attack goal goes on (above).
* **Since #931** a bot whose stowed gun reaches its target switches to it at the next poll and doesn't run: the Brutus of the log below
  has his LZR-23 from 4.07 s on mp1 and no longer closes in at 7.13 s. The start waits for a switch under way, and the end reads the
  reach of the gun in hand each frame ([Its guns](#its-guns-931)). The log, the recipes and the figures below are #914's own build's.
* **The log**: `BF_BRAIN_LOG=1` has the start (the distance and the gun's reach, or that it holds none) and its route, a
  refused start and why, each new route, each new target taken up, the walk to a start point, the end and why; the goal
  watch (`BF_GOAL_WATCH`) names the goal `BOT_CLOSE_IN` (`BOT_CLOSE_IN: to a start point` on that walk). From the runs
  below:

  ```
  t=7.13 brain bot 2 (Brutus, No Allegiance): stood 5 s with Npc(4, 4057902447) 55.9 m off, which it can't fire at (its gun reaches 36 m): BOT_CLOSE_IN (#914, Reloaded's own), its attack goal ended and erased
  t=7.13 brain bot 2 (Brutus, No Allegiance): BOT_CLOSE_IN to Npc(4, 4057902447): a route of 28 entries, 159.3 m to walk
  t=7.53 brain bot 2 (Brutus, No Allegiance): BOT_CLOSE_IN takes up Npc(7, 3835681353) 41.9 m off, the pick's new target (it walked to Some(Npc(4, 4057902447)); FUN_0004a860's post): a route of 24 entries, 125.5 m to walk
  t=11.47 brain bot 2 (Brutus, No Allegiance): BOT_CLOSE_IN ends: Npc(7, 3835681353) 32.4 m off, its sight ray and muzzle line clear: the fight's again
  t=176.73 brain bot 3 (Feral Colonist, No Allegiance): BOT_CLOSE_IN plans again: Npc(7, 3777267056) 62.0 m off: a route of 28 entries, 118.0 m to walk
  t=108.80 brain bot 5 (Seer Priest, No Allegiance): BOT_CLOSE_IN ends: the fight is over: no contact left
  t=87.80 brain bot 5 (Molotov Mutant, No Allegiance): stood 5 s with Npc(7, 3835681353) 41.0 m off, which it can't fire at (its gun reaches 80 m): BOT_CLOSE_IN finds no route to Npc(7, 3835681353) (Unreachable), and no start point to go to (15 away from it; refused: ...): its attack goal goes on, tried again in 3 s
  ```

**Verified** (`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, a scratch `BF_SAVES_DIR`, 1280 x 720 at 15 fps; #914's second
round, on main 7c1b18f5):

```sh
# seven bots, 3 minutes: each bot's goal and place every 0.5 s, the close-in's lines and every shot (BF_BOTS_SEED=3 and
# others for other bots)
BF_MAP=mp2 BF_DEATHMATCH=1 BF_MATCH=3,-,7 BF_BRAIN_LOG=1 BF_GOAL_WATCH=0.5 BF_SHOT_LOG=1 \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=2700 BF_CAPTURE_EVERY=150 cargo run --bin bf_play
# Brutus's close-in on mp1 from above, 7 to 12 s (the same hooks)
BF_MAP=mp1 BF_DEATHMATCH=1 BF_MATCH=3,-,7 BF_VIEW_AT=9,62,-15,0,-90 BF_CAPTURE=cap BF_CAPTURE_FRAMES=200 \
  BF_CAPTURE_EVERY=5 cargo run --bin bf_play
```

* **No bot stands with nothing to do.** Seven bots for 3 minutes: the longest a bot stood (every one of the goal watch's
  rows, 0.5 s apart, within 0.5 m of the first, or within 3 m) with a target and without firing a shot (`BF_SHOT_LOG`):

  | map | main (7c1b18f5), 0.5 m / 3 m | this build, 0.5 m / 3 m | kills (main / this build) | close-ins |
  |---|---|---|---|---|
  | mp1 | 33.5 s / 34.0 s (the Hunter Lord, 67 to 70 m off) | 6.0 s / 9.0 s | 26 / 25 | 3 |
  | mp2 | 16.0 s / 16.0 s (the Hunter Lord) | 5.5 s / 6.0 s | 31 / 29 | 1 |
  | mp2, `BF_BOTS_SEED=3` | 17.0 s / 17.0 s (the Subversive) | 6.0 s / 6.5 s | 30 / 33 | 3 |
  | mp7 | 21.5 s / 21.5 s (the Molotov Mutant) | 28.0 s / 28.0 s (the same) | 16 / 15 | 0 (8 refused) |

  This build's longest on mp1, mp2 and seed 3 are the brain's own: ATTACK_VARY's stand until the give-up's PURSUE
  (3.75 s), a crouch while a dodge comes and goes. mp7's are the Molotov Mutant's on his raised floor (below). On mp1 to
  mp8 with the default seed and on mp1 and mp2 with seeds 1, 2, 4 and 5 (12 more runs, 18 close-ins in all), the
  longest within 0.5 m was 9.0 s and within 3 m 16.0 s, both main's to the line (those two runs had no close-in, and their
  logs are main's): Sgt. Gonzales crouched 4 s in ATTACK_VARY with a target 19 m off whose lines were clear, firing
  nothing, then turned for footsteps (INVESTIGATE_GUARD), and the Molotov Mutant's ATTACK_MOLOTOV run held in place (below).
* **A new target is taken up** (#914's review). Brutus on mp1 (the log above) closes in at 7.13 s; his pick goes to a new
  target eight times in 4.3 s, each taken up that frame, and he runs on 22.8 m to give the fight back at 11.47 s, his
  first shot 0.40 s later. The pictures from above show him standing at his spawn to 7 s, running down the walkway from
  7.7 s to 11 s and stopped from 11.7 s. On mp2 with seed 3 the Supermutant, walking to a target 79 m off, has a new one
  picked 13.5 m off with its lines clear at 140.20 s, and gives the fight back that frame. Of the 7 close-ins on mp1, mp2
  and seed 3, one bolt hit a walker (Brutus, from the Shadoon), and every "the fight's again" end was followed by a shot
  within 0.26 to 2.13 s. Over all 16 runs: 25 close-ins, 17 new targets taken up and 7 routes planned again; 22 ended
  with the fight again, 2 with it over and 1 with no EVT_ENEMY_SEEN queued.
* **Nothing is left after the fight** (#914's review). Two walks ended `the fight is over: no contact left` (mp2 with seed 1's
  Seer Priest at 108.80 s, his target killed by another; mp1 with seed 5's Feral Colonist at 178.26 s); the Seer Priest's
  next rows are INVESTIGATE_GUARD's and his next fight, at 112.33 s, draws its attack goal and approaches. In the 16 runs
  no goal watch row named BOT_CLOSE_IN came without a walk by the log, and none with no contact.
* **A refused start keeps the attack goal** (#914's review). mp7's Molotov Mutant was refused 8 times (no route, no start
  point), each logged `its attack goal goes on, tried again in 3 s`, his watch rows `attack` through; no attack goal was
  erased.
* **Against main** (7c1b18f5's exe; `capture_diff.py` on every frame and every frame's `state` line): e34
  (`BF_TEST_GOTO=-53.56,30.81,-50.69,36.29 BF_TEST_FIRE=1`, 300), the tutorial (`BF_TEST_GOTO=-15.6,-87.4,-60,-75`,
  300), e34 switched to a squad member (`BF_TEST_SWITCH=4`, 300), sdm_e34 alone (300) and its squad deathmatch
  (`BF_DEATHMATCH=1 BF_MATCH=0.5,-,0,1,2`, 450) with and without a bot squad (`0.5,-,1,1,2`): 0 pictures differ, and
  the `state` lines differ in entity ids alone.
* **`BF_SCHEDULE_DUMP=1`** (an mp2 deathmatch): every schedule's 781 lines are main's once sorted (they print in another
  order of the schedules); the close-in is no system: it runs in the brain's step.
* **Unit tests** (play_bot_close.rs): `it_closes_in_after_standing`, `a_shot_or_a_move_starts_the_count_again` (and a route
  of the fight's own holds the start), `it_ends_with_the_fight_and_keeps_to_refusals` (a refused start keeps the attack
  goal), `with_no_route_it_walks_to_a_start_point` (the attack goal erased only once the walk is found),
  `a_new_target_is_taken_up_at_once` (planned to the new one that frame; one it can fire at ends the walk while the bot
  faces away), `the_fight_over_or_a_death_ends_it` (no name, walk, count or route left; the next fight stands its own
  5 s) and `a_give_up_ends_it_and_leaves_the_chase_its_route` (PURSUE's route kept). The hunt's tests (play_bot_hunt.rs) run on
  `draw_start`.

**Not done, or found on the way:**

* **GOAL_HIDE** is the brain's own answer where the map has cover points (mp4's five), and the close-in leaves it: a bot hides
  for as long as the goal lasts (none hid in the mp4 run above).
* **A standing goal with a clear line within reach** (the Seer Slave's 38) fires as it stands; the close-in leaves it.
* **mp7's raised floors** (#858): no route and no start point from there, so a bot on one stands in its attack goal, the
  close-in refused every 3 s.
* **The game's end at a new target's post** isn't run for the close-in (above): it walks on to the new target.
* **The Molotov Mutant's run held in place** (mp1 with seed 2, 73.5 to 89.5 s, main's too): ATTACK_MOLOTOV's route walked
  at about 2 m/s for 16 s within 3 m of one place, with no shot. The close-in leaves his run (`Goals::special`).
* **A crouch that doesn't fire** (mp1 with seed 4, 24.5 to 28.5 s, main's too): Sgt. Gonzales in ATTACK_VARY's crouch, his
  target 19 m off with its sight ray and muzzle line clear, fires no shot. Not traced; the close-in takes such a target as
  one it can fire at.

## Its guns (#931)

`src/bin/play_gun_poll.rs` (`frame`, `RECHARGED`), play_ammo.rs (`carried`, `reload_or_click`).
A bot switches between its two guns by the squad's weapon poll, every 2 s: for the longer gun when its target is beyond the one in
hand, and when that one runs dry ([squad/weapon-poll.md](../squad/weapon-poll.md): FUN_0001a910, and what it asks in its order). It is
the function the squad's AI members run, with nothing of the bots' own but the hold below. The game's deathmatch has no AI to
poll, so that a bot does it at all is Reloaded's own (the product owner's decision of 2026-12-23). Before #931 a bot fought the whole
match with the gun its type lists first.

* **Which bots**: the game's test, the squad's flag (brain+0x3c4 bit 8, `CharacterType::player_type`). The game's twenty deathmatch
  types all have it, and Reloaded's classes take it with the rest of the players' rule (character_class.rs `Class::apply_seated`). Three
  of Reloaded's own keep their campaign type's, which is clear: the Feral Meancast, the Lesser Priest and the Seer Slave. They carry one
  gun, so it changes nothing for them.
* **The bots with two guns** (the types' `<inventory>`; the reach is the poll's):

  | bot | first gun | second gun | what the poll does |
  |---|---|---|---|
  | Brutus | Bower 20, 28 m | LZR-23, 90 m | the LZR-23 for a target 28 to 90 m off; back to the Bower once it is dry |
  | Feral Colonist | Bower 20, 28 m | Minigun, 60 m | the Minigun for a target 28 to 60 m off, for good |
  | Tex | Minigun, 60 m | LZR-23, 90 m | the LZR-23 for a target 60 to 90 m off; back to the Minigun once it is dry |
  | Feral Shaman, Feral Outcast, Outcast Shaman | LZR-23, 90 m | Minigun, 60 m | the Minigun once the LZR-23 is dry; the LZR-23 again for a target 60 to 90 m off |
  | Hawk | Foley 356, 60 m | Bower 20, 28 m | nothing: the longer gun is in hand, and it never runs dry |
  | Flint | MK-ASLT, 93.75 m in her hands | Foley 356, 60 m | nothing, the same |
  | Edward Kingman | Kman Auto | Kman Auto | nothing: his pickup mode, 0, never switches (FUN_0011e130), and both reach the same |

  "For good" is for a life: a respawned bot has its first gun in hand again.
* **Its target** is the brain's own (the pick's), its sight ray the pair table's (#928): bit 3 alone, whichever way the bot faces. With
  no target, or with one behind a wall, the range switches nothing.
* **Only the LZR-23 runs dry for a bot today.** It recharges (a round every 1.25 s) and has nothing to load, so a bot that holds the
  trigger on it empties its 50 rounds. Every other gun reloads from a bottomless reserve (`ammo::carried`, until #866). The game's message
  handler leaves at once in a deathmatch of slots (0x3dcf9), so there no dry gun asks for a switch; a bot's does.
* **The hold** (`RECHARGED`), Reloaded's own: the range doesn't bring a bot's recharging gun back before it holds half its clip. By the game's
  rule any round will do, and a stowed gun recharges, so a bot that had fired its LZR-23 dry at a target beyond its other gun's reach had
  it back at the next poll for a round or two, and put it away again at the one after: mp1's Brutus switched at 174.00, 176.06, 180.20
  and 182.26 s. #931 asks that no bot flips between its guns. Half is a choice: the LZR-23's 25 rounds take 31 s to come back and last
  10 s of fire. The squad keeps the game's rule, flips and all
  ([squad/weapon-poll.md](../squad/weapon-poll.md#verified)); a squad deathmatch's other squads, with a bot's brain
  since #936, hold as the bots do.
* **With the close-in** ([#914](#a-fight-with-nothing-to-do-914)): a bot whose stowed gun reaches its target switches before the close-in's
  5 s of standing are up, as a poll comes every 2 s, and the close-in reads the reach of the gun in hand each frame, so the count starts
  again. Its start waits for a switch under way: the new gun decides. Where neither gun reaches it walks as before, and a switch on the
  walk, once the target is within the stowed gun's reach, ends it that frame and gives the fight back.
* **What the hold doesn't cover**: two pairs of guns that no bot can hold until it takes guns from the ground (#864), and that would flip
  by the game's rule.
  * **A launcher** beside a plain gun: put away at once for its bullet type, and back by the range for a target the other gun doesn't
    reach.
  * **Two guns that recharge** (the LZR-10, the LZR-23, the LZR-50): each runs dry and asks for the other, and a switch asked for needs one
    round in the stowed gun, not half its clip. With both fired out the bot would change guns at almost every poll for the few rounds
    that came back in the holster.
* **What is left for #866**: a reserve of its own for each bot (`ammo::carried` is the one place the reload and the poll read it from), its
  refill by pickups and a respawn, going for ammo or another gun, what a bot does with both guns dry, and GOAL_WEAPON_SWITCH as a goal.
  With a finite reserve the dry switch here takes every gun, with nothing more to do. Its line "an LZR-23 bot never runs dry" isn't so
  (above).
* **The log**: `BF_WEAPON_LOG=1` has each switch with its reason, and each gun run dry, under the bot's number:

  ```
  t=4.07 gun poll bot 2 (Brutus, No Allegiance): switches guns (range): Bower 20 in hand reaches 28.0 m, Confed LZR-23 stowed 90.0 m; Npc(7, 3835681353) 42.4 m off
  t=87.27 gun poll bot 1 (Feral Shaman, No Allegiance): its gun ran dry: a switch asked for
  t=88.73 gun poll bot 1 (Feral Shaman, No Allegiance): switches guns (dry): Confed LZR-23 in hand reaches 90.0 m, RVG50 Minigun stowed 60.0 m; Squad(3) 14.9 m off
  ```

**Verified** (`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, a scratch `BF_SAVES_DIR`, 1280 x 720 at 15 fps, against main 73d8b3f1's exe):

```sh
# seven bots, 3 minutes, on mp1, mp2 and mp3: the default draw (seed 852), BF_BOTS_SEED=1 and 2
BF_MAP=mp1 BF_DEATHMATCH=1 BF_MATCH=3,-,7 BF_BRAIN_LOG=1 BF_GOAL_WATCH=0.5 BF_SHOT_LOG=1 BF_COMBAT_LOG=1 BF_WEAPON_LOG=1 \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=2900 BF_CAPTURE_EVERY=2900 cargo run --bin bf_play
# the same with seven bots of two guns, roster A and roster B
BF_BOTS="tex;flint;brutus;hawk;feral colonist;feral shaman;feral outcast"
BF_BOTS="outcast shaman;brutus;feral colonist;tex;hawk;flint;feral shaman"
# the Feral Colonist's switch close up: mp2, roster A, 24.5 to 25.8 s
BF_VIEW_AT=-33.81,44.1,-32.07,16,-5 BF_CAPTURE_FRAMES=392 BF_CAPTURE_EVERY=3
```

* **The matches** (main / this build; the longest stand is #914's measure, with a target and no shot, within 0.5 m and within 3 m):

  | match | kills | hits | rounds | longest stand (s) | close-ins | switches |
  |---|---|---|---|---|---|---|
  | mp1, default | 27 / 30 | 474 / 519 | 1431 / 1471 | 8.0, 8.0 / 5.0, 8.0 | 2 / 0 | 4 range, 2 dry |
  | mp1, seed 2 | 25 / 29 | 476 / 535 | 1597 / 1602 | 5.0, 16.0 / 6.5, 7.5 | 1 / 2 | 2 dry |
  | mp2, default | 30 / 26 | 429 / 502 | 1543 / 1481 | 5.5, 11.0 / 5.0, 9.5 | 3 / 2 | 4 range, 1 dry |
  | mp3, default | 29 / 30 | 500 / 492 | 1731 / 1445 | 6.0, 6.5 / 5.0, 5.5 | 0 / 0 | 2 range, 1 dry |
  | mp3, seed 2 | 27 / 26 | 482 / 449 | 1390 / 1445 | 5.5, 7.5 / 5.0, 7.5 | 3 / 1 | 1 dry |
  | seed 1 on the three, mp2 with seed 2 | 115 / 115 | 1857 / 1857 | 6352 / 6352 | the same | 11 / 11 | none: main's figures |
  | mp1, roster A | 33 / 31 | 538 / 510 | 1833 / 1694 | 5.0, 6.0 / 6.0, 6.5 | 0 / 1 | 4 range, 1 dry |
  | mp1, roster B | 30 / 31 | 459 / 428 | 1625 / 1554 | 6.0, 9.5 / 5.5, 8.5 | 0 / 0 | 6 range, 2 dry |
  | mp2, roster A | 31 / 31 | 532 / 532 | 1904 / 1757 | 6.5, 7.0 / 5.0, 6.0 | 8 / 0 | 5 range |
  | mp2, roster B | 30 / 35 | 555 / 681 | 2084 / 2206 | 6.0, 6.5 / 5.5, 6.0 | 1 / 2 | 9 range, 2 dry |
  | mp3, roster A | 36 / 35 | 582 / 583 | 1864 / 1851 | 8.5, 9.0 / 6.0, 6.0 | 0 / 0 | 6 range, 1 dry |
  | mp3, roster B | 31 / 35 | 481 / 520 | 1980 / 1813 | 7.0, 7.0 / 7.0, 7.0 | 3 / 0 | 7 range |
  | all fifteen | 444 / 454 | 7365 / 7608 | 25334 / 24671 | 8.5, 16.0 / 7.0, 9.5 | 32 / 19 | 47 range, 13 dry |

  The bots fight as hard as before, on the whole. Brutus himself trades: with the LZR-23 in hand from the first far target on he kills less
  and dies less over the fifteen (kills 32 / 25, deaths 52 / 39, damage dealt 2965 / 2771); the Feral Colonist gains by his Minigun
  (kills 21 / 31, damage 2379 / 2503).

  These are the poll's first build. Since then a body keeps its heading through a switch
  ([squad/weapon-poll.md](../squad/weapon-poll.md#verified)), which changes a match from its first switch on. Three of them again
  (main / now):

  | match | kills | hits | rounds | longest stand (s) | close-ins | switches |
  |---|---|---|---|---|---|---|
  | mp1, default | 27 / 24 | 474 / 443 | 1431 / 1460 | 8.0, 8.0 / 7.0, 7.0 | 2 / 0 | 3 range |
  | mp2, roster B | 30 / 37 | 555 / 649 | 2084 / 2068 | 6.0, 6.5 / 11.0, 11.0 | 1 / 0 | 10 range, 1 dry |
  | mp3, roster B | 31 / 35 | 481 / 541 | 1980 / 1749 | 7.0, 7.0 / 4.0, 4.5 | 3 / 0 | 7 range |
  | the three | 88 / 96 | 1510 / 1633 | 5495 / 5277 | 8.0, 8.0 / 11.0, 11.0 | 6 / 0 | 20 range, 1 dry |

  The 21 switches fall in 21 lives. A bot that stood turned 293 and 300 degrees through its switch before (mp2's and mp3's roster B, one
  each) and turns 8 and 12 now; the ones on the run turn with their route. mp2's stand of 11.0 s isn't the poll's: Flint, who never
  switches, had the idle player's Tex 83.8 m off for a target, on a route over her budget.
* **No throw starts in a switch** ([throw.md](throw.md), `body_takes`): a Feral Colonist told of a group 0.2 s into his switch at 4.07 s
  uses his Frag at 4.47 s "but a weapon switch plays", and keeps it, where before the throw played over the switch
  (`BF_MAP=mp2 BF_DEATHMATCH=1 BF_MATCH=3,-,7 BF_BOTS_SEED=5 BF_BOTS="brutus;tex;feral colonist;feral shaman;outcast shaman;brutus;tex"
  BF_TEST_GRENADES="feral colonist,frag:9" BF_TEST_AI_THROW="4.2,feral colonist" BF_BRAIN_LOG=1 BF_WEAPON_LOG=1`, 150 frames). No bot
  threw in the matches above.
* **No bot flips.** The 60 switches fall in 58 lives, one in each but for two of Brutus's, which have the LZR-23 for a far target and the
  Bower again once it was dry, 57.9 s and 64.1 s apart. Without the hold the default draw's Brutus switched five times in one life on mp1
  and three times on mp3.
* **Within 2 s.** 46 of the 47 range switches came at the first poll that had the target between the two reaches with its sight ray clear,
  0.9 s on average after the pick gave the target (the first: mp1's Brutus, his target taken at 2.13 s, 42.5 m off, switches at 4.07 s).
  The three that came over 2.07 s after it had the ray cut at the polls before (`BF_PAIR_LOG`). The 47th was held up by a dodge, 2.9 s in
  all. In 8 polls a dodge or a crouch refused the switch.
* **Dry.** The LZR-23 ran dry 14 times; the bot switched 0 to 2.0 s later in 12, after a crouch refused it once in one (2.7 s), and was
  killed before its next poll in the last.
* **The new gun in its own stance** (#888): the Feral Colonist on mp2, standing: his Bower at the shoulder (class 1, stance w1), its drop to
  the hip at 24.7 s, the Minigun off his back at 25.1 s and held low in both hands (class 2, stance w2) from 25.4 s, and in the crouch after.
* **The close-in's wait** was added for mp3's roster B: the Feral Colonist's switch began at 98.27 s, after 4.8 s of standing (his target
  behind cover at the polls before), and the close-in started 0.2 s into it by the Bower's reach. Now he keeps his place, and the Minigun
  reaches. The other two matches run again with it (mp1's default, mp2's roster B) came out the same to the line.
* **Unit tests**: play_gun_poll.rs `a_bots_recharging_gun_waits_for_half_its_clip` and `only_the_squads_types_poll` (a bot among them), and
  play_bot_close.rs `a_switch_under_way_holds_the_start`. (`a_switch_to_a_longer_gun_gives_the_fight_back`, there too, came with #931 but
  pins what #914 already did.)

**Not done, or not seen:**

* **A switch on a close-in's walk** didn't come in the matches: the unit test alone shows it ending the walk. A switch on an approach did
  (mp1's Colonist at 24.73 s, roster A): he runs on at 8 m/s through it.
* **Tex never switched** in the matches: a target 60 to 90 m off is past his 50 m sight.

## A bot's name (#887)

`src/bin/play_bots.rs` (`SlotBot::display_name`, `number_bots`, `spawn_slots`), `src/bin/play_slots.rs`
(`Slot::display_name`). The game's deathmatch has no bots, and names its players by their profiles, so a
bot's name is Reloaded's own, the product owner's rule of 2026-12-20 in place of #808's PLAYER 2 to
PLAYER 8.

* **The name** is the character's, as Select Character and the BOTS page show it (`bot_characters`:
  game-options' string for the game's twenty, `DmCharacter::name` for Reloaded's fourteen). Where two or
  more of the match's bots play the same character each is numbered in slot order, "Feral Shaman (1)",
  "Feral Shaman (2)"; a character one bot plays has no number. The player keeps the profile's name and
  isn't counted, so a bot playing the player's own character has no number for it. Two characters never
  share a name (the 34 are all different), so no two bots go by one name.
* **When** it is decided: once the draw is done and the bots are made (`spawn_slots` numbers the bots it
  makes, so one left out, its type not loaded, takes no number), so a RANDOM row is named by the
  character drawn for it. It holds for the match: a respawned bot keeps it.
* **Where it shows**: the [score board](../play/score-board.md)'s rows, through
  play_slots.rs `Slot::display_name`, the one function for a slot's name (the
  [kill message](../play/kill-message.md), #886, calls it too). The log's `starts:`, `bots:`, `match:` and brain lines name a bot `bot <slot> (<name>,
  <team>)` with that name, `bot 3 (Feral Shaman (2), Red)`; `BF_TEST_PERSONALITY` matches it by
  substring, as before.
* **A squad deathmatch's** squads, the player's and the bot squads, have no slots: their members keep
  their own names, as before.
* **How it was verified** (#887): the unit tests play_bots.rs `bots_are_numbered_where_a_character_repeats`,
  `drawn_bots_are_numbered_after_the_draw`, `the_players_own_character_is_not_counted` and
  `a_left_out_bot_takes_no_number`, play_slots.rs `a_slots_name_is_the_profiles_or_its_characters` and
  play_score_board.rs `rows_name_slots_by_their_characters`; the captures are on the
  [score board](../play/score-board.md#verification) page.

## A bot's difficulty (#809)

Each deathmatch bot aims at a level of its own: STANDARD, HARD or BRUTAL, the BOTS page's third column
(menu.md, the BOTS page) or `BF_BOTS`' third field (`"tex:blue:brutal"`). The game's deathmatch has no
bots, so a bot's level is Reloaded's own idea (#809, the product owner's decisions of 2026-12-20); what
a level does is the game's difficulty, applied to the one bot.

* **The levels** are game-options' `<difficulty-settings>` (h_ffc1becb, game-options-en.xml lines 6-8:
  `easy` -4, `normal` 0, `hard` 4), in SELECT DIFFICULTY's order and with its words: STANDARD
  (h_f7567dbb) n -4, HARD (h_eafe233e) n 0, BRUTAL (h_efa9ae88) n 4 (play_match.rs `BotDifficulty`,
  `levels`; todo/809-bot-setup/leads.md §1.1, §1.8). Without the record, the [-4, 0, 4] the campaign
  menus fall back on too (`LEVELS_FALLBACK`, `CampaignMenus::difficulties`). STANDARD is the page's
  default (#874, the product owner's choice; HARD, n 0, what a match played at before, until then): n
  -4, so bots nobody set up aim worse than at the match's own n 0.
* **It changes the accuracy only.** The session's difficulty getter (0x7c720, vtable +0x234) has ten
  call sites, and the AI's one is FUN_00024ae0, the accuracy: the type's percent (h_12a04758, or the
  placement's) / 100, plus 0.05 n (halved when positive), held within half and one and a half of that
  base, at most 1 (code-map damage-and-combat.md, `FUN_00024ae0` and `0x7c720`; play_brain.rs
  `accuracy_at`). No sight, hearing, perception, reaction or fire timing reads the difficulty
  (leads.md §1.2, §1.5). So a bot's n stands in for the match's at FUN_00024ae0's two callers: each
  shot's miss (FUN_00024c00: play.rs `update_player` hands `think` `Player::bot_difficulty`, else the
  match's n) and the threat score the cover goals read (FUN_0004a3a0: `accuracy_of`). Every deathmatch
  type of mp_common has 50 %: 0.30, 0.50 and 0.60 at STANDARD, HARD and BRUTAL (a base of 60 % gives
  0.40 / 0.60 / 0.70, 70 % 0.50 / 0.70 / 0.80). A character of a squad a player controls skips the step
  (0x8d9f0); no bot is one.
* **Damage keeps the match's n.** The damage step (0x125600, its getter call at 0x12566d) steps every
  hit by x (1 - 0.1n) or x (1 + 0.1n) by the victim's row of the team table 0x3ffd80: No Allegiance
  (PC_NO_TEAM, row 7) takes 1 - 0.1n, the colours Blue..Yellow (rows 3-6) 1 + 0.1n (leads.md §1.6). A
  bot's own n there would make a STANDARD Blue bot harder to kill and a STANDARD No Allegiance one
  easier, so play_damage.rs keeps `damage::Difficulty` (the match's: n 0 on a multiplayer map) for
  every hit, a bot's too. The getter's other readers (a death's cash, the score trigger, the end screen
  and the objectives page, the level scripts' condition) have nothing to do with a bot.
* **Where it is kept**: `Rules::bot_list` (play_match.rs `Bot::difficulty`, None for no level);
  play_bots.rs `pick_bots` puts each bot's level and its n on its `SlotBot` from its own row, and
  `slot_bot` the n on the bot (`Player::bot_difficulty`), which its respawn (play_slots.rs
  `respawn` and `remake_bot`, #853) makes again from the same `SlotBot`; a round's restart
  (play_match.rs `next_round`) carries it from the old character to the new.
* **No level** (a `BF_MATCH` bot, a `BF_BOTS` entry with no third field): the match's n
  (`damage::Difficulty`, `BF_DIFFICULTY`'s where it is set). The front end's bots always have one:
  `Menu::rules` gives a row never changed the STANDARD its page shows (#874). So with `BF_DIFFICULTY`
  set, a front-end deathmatch's bots play their rows' levels (STANDARD, n -4, unless changed) where
  before #809 they played `BF_DIFFICULTY`'s n; a hook's bots without a level still play it.
* **The log**: as the match starts, one `bots:` line for each bot (play_bots.rs `give_brains`,
  `difficulty_line`): its level, its n and where they came from, and the accuracy that gives its type.
  `BF_MAP=mp1 BF_DEATHMATCH=1 BF_BOTS="tex:blue:standard;flint:red:brutal;-;hawk:green:0;edward
  kingman:none:hard"`:

  ```
  bots: bot 1 (Tex, Blue): STANDARD, n -4 (game-options difficulty-settings easy), accuracy 0.30 (its type's 50%, FUN_00024ae0)
  bots: bot 2 (Flint, Red): BRUTAL, n 4 (game-options difficulty-settings hard), accuracy 0.60 (its type's 50%, FUN_00024ae0)
  bots: bot 3 (Feral Outcast, No Allegiance): the match's difficulty, n 0 (none), accuracy 0.50 (its type's 50%, FUN_00024ae0)
  bots: bot 4 (Hawk, Green): HARD, n 0 (game-options difficulty-settings normal), accuracy 0.50 (its type's 50%, FUN_00024ae0)
  bots: bot 5 (Edward Kingman, No Allegiance): HARD, n 0 (game-options difficulty-settings normal), accuracy 0.50 (its type's 50%, FUN_00024ae0)
  ```

  With `BF_DIFFICULTY=brutal` and `BF_BOTS="tex:blue:standard;-;hawk:green"` bot 1 keeps its STANDARD
  (0.30) and bots 2 and 3 play the match's: `the match's difficulty, n 4 (BRUTAL), accuracy 0.60`.
  Without the record a level's line says `(the [-4, 0, 4] fallback: game-options has no
  difficulty-settings)`.
* **Not done**: the squad deathmatch's other team has no level (the ticket's out of scope); nothing
  shows a bot's level in the match.
* **How it was verified** (#809): the two hook runs above, their lines read; the front end's run
  through the BOTS page (menu.md's recipe for the page's keys as it was then, HARD the page's default,
  the match at `BF_DIFFICULTY=standard`): `bots: bot 1 (Seer Slave, Blue): BRUTAL, n 4 (...), accuracy
  0.60`, bot 2 BRUTAL and bots 3-7 HARD, n 0, accuracy 0.50, their rows' levels and not the match's;
  every front-end recipe's bots `HARD, n 0` with the page untouched (menu.md, the BOTS page's checks);
  the unit tests play_match.rs `bf_bots_third_field_is_a_bots_difficulty` (the words and numbers, the
  aliases refused), play_bots.rs `each_bot_keeps_its_rows_difficulty` (`pick_bots` by row, `slot_bot`'s
  n), `each_bots_difficulty_line_says_where_it_came_from` (the data's, the fallback, the match's, no
  type) and `a_deathmatch_bot_is_one_character_of_its_type`, and play_menu.rs
  `the_bots_pages_rows_are_the_matchs_bots` (`Menu::rules`' level for an unset row, STANDARD since
  #874). Whether a BRUTAL bot hits more often than a STANDARD one over a match wasn't measured: the
  accuracy is the game's rule, and the shots' draw against it is #854's. That untouched rows play
  STANDARD, and that rows set on the page win, was checked for #874 (menu.md, the BOTS page's checks).
