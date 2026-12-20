*Part of [brain/](README.md).*

## A deathmatch bot's brain (#854)

`src/bin/play_brain.rs` (`bot`, `personality_of`), `src/bin/play_bots.rs` (`give_brains`, `give_brain`).
The game's deathmatch runs no AI at all (todo/dm-bots/leads.md §1.1): its players are people.
Reloaded's bots (#852, [menu.md](../menu.md#dm-slots)) fight with the brain a level's character runs
(`think`: the rest of this folder), Reloaded's own use of it. Before #854 a bot ran a test map NPC's
fight (play_goals.rs `npc_fight`: the attack goal's approach and its stand-and-fire alone; with no
contact it stood where it started).

* **Made where the bot is made.** play.rs `begin_play` gives each bot its brain once `start_slots` has
  stood it on its point (`give_brains`). A respawn that makes a bot again (#853) calls `give_brain` for
  it once it stands on its point, and the bot gets a fresh brain, its home there.
* **The set-up** is the game's for a character of a squad type (FUN_00017b60, which a squad member's
  creation FUN_0008ada0 calls too; all twenty deathmatch types are squad types, type+0x1a8 bit 0),
  but for its mode:
  * **Its home** is its own world point where it stands (0x17bf0: brain+0x1ec = char+0x24c; the point
    is found in the walk graph at its first step, as for a spawn's copy).
  * **Its leash** is on (0x17c0b: brain+0x21c bit 1) with no bound (a squad brain's home radii,
    brain+0x214 and +0x218, are FLT_MAX: 0x17d2d-0x17d3a; the leads' reading of #659's -1). It never
    walks home for being far from it. After a shot from an enemy it didn't know, `default`'s
    GOAL_RETURN_HOME walks it back there, at a walk (no spawn-trigger gives it a `locomotion`).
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
  names a bot by its label (`bot 1 (Feral Shaman`, contains, any case) as it names a level character.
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
  goal is drawn again the next frame (mp1's Brutus from 0.73 s to 2.7 s): #453's rule, standing.

**Two fixes the bots needed, shared with the other characters the AI steers:**

* **A brainless NPC's route lasts** (play_follow.rs `let_go_followed`). play.rs's NPC branch called
  `follow::let_go` every frame, which dropped any route, so `npc_fight`'s approach and pursuit planned
  theirs again every frame, and a fresh route forgets the corner it was held at (FUN_00026d80's corner
  rule takes two steps: the corner point found with its next leg blocked, then closed to 0.6 m,
  `nav::Walker::step`). On main, mp2's seven bots (`BF_MATCH=2,-,7`, 22 s) planned the Molotov Mutant's
  GOAL_PURSUE 419 times, held at a corner 328 of them, Edward Kingman's approach 96 times. Now the
  let-go runs once, when an NPC that followed stops following, and a route lasts until its goal plans
  again (the bots' own brains: the Molotov Mutant's 13 plans in 22 s, 3 s apart). The bots have brains
  now, so this is for the NPCs without one: a bot squad's members, the other team's squad, the test
  map's NPCs set to fight.
* **The ledge grace for a character the AI steers** (play.rs, the ground loop). The game's fall start
  gives every character its capsule's grace (FUN_0012b950 with FUN_00153780: a floor within 0.8 x its
  radius of its middle and no more than 0.1 m under its feet, `LEDGE_GRACE`, `GRACE_DROP`). Reloaded
  gave it to the controlled character only, and held one the AI steers wherever `floor_at` found no
  floor under its middle ("no floor under it"): over the arenas' seams on links the walk test passes
  (#850's `grace`). Now `here` and `floor` take the grace for everyone. On mp2 the seven bots were held
  148 times in 60 s at four places (the Molotov Mutant at (-14.24, 23.35) and (-25.33, 27.38), the
  Hunter Lord at (12.78, 50.39), Edward Kingman at (-9.64, 36.61)), two of them stuck for 2 s; with the
  grace none is, and no bot falls on any arena. A drop ahead (`ledge_ahead`) and a liquid that burns
  still stop them. The grace doesn't let a character fall: where it holds, the floor it finds is the one
  the character stands at.

**Verified** (`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, a scratch `BF_SAVES_DIR`, 1280 x 720 at 15
fps; the recipes below):

```sh
# seven bots on each arena (mp1-mp4, mp6-mp8: the game has no mp5), 60 s: their brains, goals, routes, stops and fights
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
```

* **Each bot runs the brain.** Every bot logs its set-up (`t=0.00 brain bot 2 (Brutus, No Allegiance): a
  deathmatch bot's (#854): home its own point at (10.2, 26.2, -28.0), leash unbounded ..., sight 50 m,
  field of view 90 deg, accuracy 50%, gun bonus -1, personality h_ee0bb6d4 (FREEWILL)`), its base goal
  (GOAL_IDLE_VARY, the Molotov Mutant's GOAL_IDLE), its contacts identified and its target. Over the
  seven arenas the goal watch's rows show `-` (the base goal), `attack: approach`, `attack: stands`,
  `attack: crouches`, `attack: MOVE_LATERAL`, `attack: DODGE_SHORT`, `PURSUE`, `REPOSITION_LOS_TO_TGT`,
  `ATTACK_MOLOTOV`, `RETURN_HOME`, `INVESTIGATE: runs to the point`, `INVESTIGATE: turns`, `GOAL_DODGE
  (EVT_SHOT_AT)`, `a hit reaction`, and with the hook `THROW_GRENADE` (the Hunter Lord from 6.07 to
  7.33 s at Edward Kingman 28.8 m off: `GOAL_THROW_GRENADE starts: its last place (7.4, 27.2, 11.3),
  28.8 m off, power 0.72`).
* **They fight each other.** Bots killed bots on five arenas in 60 s: mp1 3 (the Seer Slave by the
  Molotov Mutant's flames at 11.8 s, Brutus by the Feral Shaman at 13.1 s, the Feral Shaman by Edward
  Kingman at 41.6 s), mp2 3, mp3 4, mp6 4, mp8 2. mp4 has no walk graph (#851) and mp7's raised floors
  are reached only by teleporter pads (#858): their bots fire at what they see from where they stand,
  idle, and turn to what they hear.
* **They fight the player.** The Feral Shaman takes the player (`Squad(3)`) as its target at 0.00 s,
  `the approach stops 5.1 m from its target (under 42.50 m): stands and fires`, and hits him 9 times in
  10 s from 2.67 s (`Feral Shaman (NPC 1) -> tex: roll 4.94 x damage-multiplier 0.62 ...`); the frames
  show its laser on him.
* **The six types** each log their `bots:` line and run `default` (the third recipe); the fourteen of
  Reloaded's own (`BF_BOTS="20;...;26"` and `"27;...;33"`) log none.
* **Against main** (7e4660be, built in the same slot with `CARGO_INCREMENTAL=0`; `capture_diff.py`,
  every 15th frame and every frame's `state` line): e01 (`BF_AUTOPILOT=1`, 450 frames), e05
  (`BF_TEST_FIRE=1`, 450), e34 (`BF_TEST_GOTO=-53.56,30.81,-50.69,36.29 BF_TEST_FIRE=1`, 300), the
  tutorial (`BF_TEST_GOTO=-15.6,-87.4,-60,-75`, 300), e23 and m09_a (`BF_AUTOPILOT=1`, 450 each), sdm_e34
  with the autopilot (450), its squad deathmatch (`BF_MATCH=0.5,-,0,1,2`, 450) and the same with a bot
  squad (`0.5,-,1,1,2`, 450): 0 pictures differ, and the `state` lines differ in entity ids alone
  ([captures.md](../testtools/captures.md)). sdm_e34 with `BF_TEST_GOTO=0,0,10,10 BF_TEST_FIRE=1`
  (150 frames) differs from 4.67 s, 13 of its 30 pictures: Hawk, following the player up a steep slope,
  is held at the slope's edge ("no floor under it") in both builds, on main at (12.04, 3.90) and here
  0.43 m on at (11.61, 3.88), the grace's 0.8 x her radius. A bot squad beside the player's squad on
  sdm_e34 (`BF_MATCH=2,-,1,1,2 BF_BOTS_START=1`, 450 frames) gives main's pictures; its log adds two
  stuck lines (Brutus at 3.73 s, Hawk at 5.40 s: their routes now last long enough for the stuck rule).
* **Unit tests**: play_brain.rs `a_missing_personality_falls_back_to_the_types_own_then_default` and
  `a_deathmatch_bots_brain_is_a_squad_types_set_up_in_freewill` (the set-up, and `think` drawing the
  attack goal for a contact), play_bots.rs `each_deathmatch_bot_gets_a_brain_in_freewill`,
  play_follow.rs `an_npc_that_never_followed_keeps_the_route_its_fight_planned`.

**Not done, or found on the way** (none is new nav machinery for this ticket):

* **The corner width.** #850's patch tests a corridor's sides at 0.4 m, the walk's corner rule at 0.8 m
  (FUN_00026a50, `nav::corner_blocked`), so a patched link can end at a corner where the rule fires. With
  the route kept from frame to frame a corner holds a bot briefly and it goes on: 0 to 7 holds a bot in
  60 s on the seven arenas, each over within 0.94 s (the point reached, or the goal's next route).
* **mp2's ramp-foot crack** (-19.75, 20.56) wasn't met: the Molotov Mutant walked h_07656217 and
  h_ee91855a at the ramp's foot from 9.2 s to 26.9 s and climbed the ramp. The grace doesn't cover a crack (`floor_at`
  finds its bottom).
* **mp1's look-ahead skip over the walkway's ledge** wasn't met as a fall: no bot fell on any arena (the
  goal watch's heights), and the drop-ahead stops were 1 to 27 a bot in 60 s, standing at an edge with
  moves of millimetres while it fires (mp1's Brutus at (8.2, -13.0), Edward Kingman at (2.8, 20.7)).
* **A target that changes every frame.** mp8's Hunter Lord planned 112 routes in 60 s, and mp6's
  Shadoon at 16.7-17.7 s one a frame: the muzzle corridor to one of two contacts is clear one frame and
  blocked the next, so the target pick (FUN_0004ab70) swaps them and each swap posts EVT_ENEMY_SEEN and
  starts the attack goal again. The game reads the ray and the muzzle bit on its pair table's schedule
  ([not-done.md](not-done.md), #244: every 0.083 s x 1-1.7 with a target), not every frame; the
  bots mostly stand and fire through it.
* **Held at a bridge's edge after a dodge.** mp6's Shadoon dodged (DODGE_LEFT) at 29.0 s to the east
  edge of the bridge at (-25.4, 35.0), its points down the middle at x -28.5, and its approach's moves
  from there went on pointing off the edge ("no floor under it", (0.2, -0.4) a frame) for 10 s: stuck
  three times, the third stuck put it on its next point h_1c0ca10a at 39.47 s. The steering that turns
  it east there isn't traced.
* **A bot still has no respawn** (#853) and no difficulty (H, #809); it doesn't roam or hunt when it
  sees no one (E, #810): it stands in its base goal.
