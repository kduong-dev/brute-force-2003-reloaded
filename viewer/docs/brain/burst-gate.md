*Part of [brain/](README.md).*

## The attack check's burst gate: when an AI fires (#569)

`src/bin/play_vary.rs` (`burst_gate`, `fires`, `gated`, `stand_in`, `rider_fires`, `Vary::ai_step`), from default.xbe's
FUN_00024950, the attack check FUN_00024f80's reason 6 ([code-map](../code-map/ai.md), "AI": FUN_00024950, FUN_00024f80,
FUN_000126f0, FUN_00054c40, FUN_0003a920, FUN_0002cd20); todo/569-ai-burst-gate's leads, spec and takes 01-08. Every AI
character's fire goes through it: the level's brains, the test map's NPCs, the squad's four, the joined members, the
following brains, the hummer's riders and EVT_TURRET's goal on a turret. **Before #569** every goal but ATTACK_VARY fired
in `ai_fire`'s random bursts of Reloaded's own (a 0.2-0.8 s opening delay on a new target, then 0.4-1.3 s on and 0.25-0.95
s off), and ATTACK_VARY had those bursts inside its windows. The game has none of it: the gate's windows and pauses are
its only rhythm, and inside a window the gun fires at its own cadence (the fire command each frame, the weapon's cooldown
between rounds).

* **When it is asked.** Once the attack check gets past its earlier refusals: 1 no target, 2 no contact, 0 the skill's hold
  (Hawk's stealth: `skills::holds_fire`), 4 the muzzle corridor (`brain::fire_gate`) and 5 allow_combat
  (`orders::gate`). Those settle in `update_player` and play_orders.rs as before; a frame they refuse doesn't reach the
  gate, so **the fire timer stands still** (take03's grant wait, take08's blocked line). The goal that runs asks with its
  own id (brain+0x44) and, for GOAL_DEBUG1, its half (brain+0x798).
* **Its branches, in order** (`burst_gate`, `Branch`):
  1. **A squad brain in GUARD** (brain+0x3c4 bit 8, set for a type with h_e78efbb2, `CharacterType::player_type`, whichever
     side it is on; command mode 3): fires, the timers as they are. Stand Ground fires always (take02: no refusal in three
     members over 21-23 s, the fire timer at 3.00 throughout).
  2. **The goals 5, 7, 14, 15 and 43** (GOAL_HIDE, GOAL_ATTACK, ATTACK_GUARD, ATTACK_GUARD_AND_COVER, ATTACK_GUARD_CROUCH:
     the byte table 0x24aac) **with the target strictly within 60 m** (3600.0 at [0x3a5294] on the squared 3D distance
     between the two root nodes, the hips; `NEAR_SQUARED`): fires, the timers as they are (take04 t 4.15-8.06: a Shrike
     Heavy in goal 43 at 4.7 m, a round every 0.33-0.37 s, gaps only at its reload; takes 06/07: the squad's ATTACK_GUARD
     on a turret).
  3. **ATTACK_COVER (19), and DEBUG1's cover half**: the fire timer at the type's h_03a79b6a, the pause stopped; fires.
  4. **Every other goal, and those five beyond 60 m** (the timer branch): the fire timer counted down by the frame's time,
     and when it runs out stopped and the pause started at the type's h_11300061; fires while the fire timer runs, and a
     refusal lowers the gun (char+0x7dc = 0, `FireState::lower`: the next window's first round waits the raise's in-time).
     ATTACK_VARY and DEBUG1's vary half overwrite the timers with their behaviour draws (the windows of
     [vary.md](vary.md)); ALERT, ATTACK_FALLBACK (whose update holds the fire timer at 1 s, so it fires), ATTACK_MOVE_OUT
     and the others run on the type's raw values: 3 s / 2 s on the squad's four, the marines and the SDM squads, 2 s / 2 s
     on 156 types, 1 s / 1 s on e23's two Super Mutants.
* **The timers** (`Vary::fire`, `Vary::pause`, brain+0x398 and +0x3a8): the window counts only frames that reach the
  gate; **the pause counts every AI frame**, whatever the goal (FUN_000126f0 at 0x1b258, `ai_step`, now run for every AI
  character: the brains and the NPCs as before, and in `update_player` the squad's four, a test map NPC that follows and a
  rider), and its end starts the fire timer at h_03a79b6a by itself. The brain's init starts the pause at h_03a79b6a, so
  3 s after the squad's spawn its fire timer runs. A script's 105 walk keeps the brain on, in mode 7 (FUN_001294a0), so
  the update runs and the pause counts through the walk, for anyone; a 119's hold with no walk switches the brain off
  (FUN_00129470, FUN_00129530), no update runs and the pause waits (#569's review: the four had counted it through
  both, a brain or an NPC through neither).
* **No opening delay** (the product owner's decision of 2026-12-20, from the takes: a clean window's first round comes
  0.0-0.45 gt after the gate opens, median 0.18 s, n = 49, which is the type's npc in-time). `ai_fire` raises the gun (but
  see the next point), turns it and fires on any target it is given; a lowered gun's first round waits the in-time (0.2 s for the squad, 0.3 s for
  Brutus, 0.4 s for the Shrike Heavy).
* **No raise in a motion that lowers the gun** (#924). `ai_fire` and `hold_up` raise only while `can_aim` holds: a
  reload, a crouch's or stand-up's transition, a switch, a dash, a dodge and the rest write char+0x7dc = 0 every frame,
  and the game's raise writes 0 there too instead of starting the timer (FUN_00123ea0 at 0x123ec7-0x123ee0). The
  brains' loop runs before the characters' ticks (FUN_000d9770 at 0xd9b4f, FUN_000d9840 at 0xd9d0b), so a raise starts
  on the first step after the motion ends and counts up once. Before, it was started on every frame and lowered again by
  the step (the log's "raises the gun" on each frame of a reload, 8 to 31 frames in a row). No round left in those
  frames before, and none can in the game. The one motion the game raises out of is the dash: its MOTIONs' h_03e7a725
  is MT_DASH, and FUN_00123ea0 asks that motion of them (the dash's way back to the run), so the dash ends. Not
  modelled: an AI's raise waits for its dash to end.
* **Move To runs while it sees** (#924, play_orders.rs `move_out`). It asks for the run (FUN_0004d970 mode 3) while a
  contact's sight ray is clear, and for the dash (4) otherwise, as the game does for one enemy: ATTACK_MOVE_OUT
  (FUN_00045990) for the one its goal was drawn for (the goal record's +0x58, 0x459e1-0x459fb), MOVE_OUT (FUN_00045fa0)
  for the brain's target (brain+0xa0, 0x45fbe-0x45fe2). Before, it dashed all the way, a dash lowers the gun, and a
  member barely fired until it arrived (take08's Hawk ran with the gun up and fired 7 rounds). Not as the game has it:
  MOVE_OUT also asks that its target has been seen for over 0.5 s in a row since the goal started (the entry's +0x14:
  FUN_00054950 adds dt to it while seen and zeroes it while not, 0x23f20 zeroes it at each goal start), which isn't
  modelled (with an enemy taken as its target the goal that runs is ATTACK_MOVE_OUT, as take08's Hawk's was); and the
  squad keeps no brain target, so any contact's ray counts (`Sensor::any_ray_clear`). The game's pick takes an identified
  enemy with clear ray and muzzle bits over the one it kept (FUN_0004ab70, at 0x4a844), and that change draws
  ATTACK_MOVE_OUT again for the new one (0x4aadd-0x4ab2d), so the two differ where the game's enemy has no clear ray
  and every other clear ray is to one the pick can't take (muzzle line blocked, or not identified yet): Reloaded runs
  there, the game dashes.
* **An AI's trigger is the frame's answer** (#569's review). A brain posts the fire command only on the frames its check
  passes, and a command fires nothing while the gun rises (0x1225d7); the press kept through the raise is the player
  controller's alone (its +0xa1 bit 3, `FireState::pull` with `Player::controlled`). So `ai_fire` pulls no trigger while
  the raise runs, when the muzzle corridor reads clear untested (FUN_00057360 at 0x57395-0x573b8), and an AI's round
  leaves only on a frame whose check tested the corridor and passed the gate. Before, a press seen in the raise rode it
  out and fired after the next frame's refusal: Hawk's bolts into Brutus, in the line between him and the Shrike.
* **The squad's stand-in** (`stand_in`, Reloaded's own). Reloaded's squad runs no attack goals (play_orders.rs runs its
  follow, hold and walk by mode), so it asks the gate by the goal its mode's EVT_ENEMY_SEEN entry would draw, while its
  sensor knows a contact; the goal is started afresh at a fight's start and at a mode change (`Command::joined`'s stamp:
  FUN_00018040 empties the goal stack), and at the hand-over for both characters (`Vary::fight_over`, where `ai_fire`'s
  burst was reset before):

  | Mode | The goal asked | What it gives | The takes |
  |---|---|---|---|
  | Stand Ground (GUARD) | 15 ATTACK_GUARD_AND_COVER | a squad brain in GUARD: fires always | take02 |
  | Move To (MOVE_OUT) | 54 ATTACK_MOVE_OUT | the timer branch on the type's own 3 s / 2 s; at its point it is GUARD, firing always | take08 |
  | Cover Me (FOLLOW) | 8 ATTACK_VARY | windows drawn from FOLLOW's EVT_ATTACK_DATA_FIRE_TRUE (STAND_STILL 3 s weight 3, CROUCH 5 s weight 1), 2 s pauses | take03 |
  | Fire At Will (WINGMAN, and FREEWILL) | 120 DEBUG1, its vary half | windows drawn from the member's WINGMAN personality (STAND_STILL 2 s, RUN_LATERAL 4 s, even odds), 2 s pauses | take01, take05 |
  | Formation | 0 | Reloaded's own: the timer branch on the type's own values (the game's h_16334a37 has no EVT_ENEMY_SEEN entry, so its member would never fire) | none |

  FOLLOW clears allow_cover (FUN_00018000), so the game's Cover Me draws ATTACK_COVER, whose start refuses, and falls back
  to ATTACK_VARY; the squad's ATTACK_COVER (a fresh squad with a cover point) is #384's. **No behaviour is played**: the
  windows' lengths are drawn (FUN_00054c40, FUN_0003a920) but the squad keeps its follow, its hold or its walk through
  them, and no pause behaviour is drawn: every pause is the type's 2 s (the product owner's decision of 2026-12-20; the
  game's FOLLOW and WINGMAN pauses are 2 s but for DODGE's 3 s, which the dodge's end cut to 1.3-1.8 s in the takes). A
  refused target is turned to (`toward`), not fired at; the gun shows up meanwhile, where the game's is down ("Not
  done" below). The joined members and the following brains (#643) take the same stand-in in their follower branch and
  in `order_goal`.
* **The hummer's riders** (`rider_fires`, Reloaded's own: the game has no riders): the timer branch on the type's own
  values (3 s on, 2 s off for the four) whatever the mode, with no draws and no GUARD rule (the product owner's decision
  of 2026-12-20). A refused rider keeps its gun on the target with its fire held (play_vehicle_gunners.rs `pause_on`).
* **Who asks with what** (the brains and the NPCs, `gated` and `fires`): the attack goal that stands by its id (GOAL_ATTACK
  past its approach, ATTACK_GUARD, GUARD_CROUCH; the stuck handling's ATTACK_GUARD), ATTACK_VARY's frames and moves
  (`vary::update`), the cover goals (their cover branch, run where the cover's state fires), ATTACK_FALLBACK and MOVE_BACK
  by the walk's goal, HIDE's guard by the hide goal that runs (HIDE fires always within 60 m, HIDE_SLOPPY takes the timer
  branch), GOAL_ALERT's state 0, a scripted GOAL_ATTACK, and EVT_TURRET's ATTACK_GUARD on a turret between its reasons 5
  and 9 (play_turret_contacts.rs `reaches_gate`, `past_gate`: within 60 m it fires always). A deathmatch bot is a squad
  type in mode 0 with DEBUG1 from its freewill personality: no GUARD rule, its vary half pauses as an enemy's does. The
  aim's miss (FUN_00024c00) is drawn for a shot the gate let through alone.
* **The AI's reload** (play_ammo.rs, [play/ammo-reload-and-the-crosshair.md](../play/ammo-reload-and-the-crosshair.md)): an
  AI reloads only on its fire command's empty cycle (FUN_002327f0 -> FUN_00120d40 at 0x232883), so a clip emptied as a
  window closes stays empty through the pause and is reloaded at the next window's first fire frame, after the raise
  (take01, take03 and take05 Hawk: the window's first round 1.8 s late). The controlled character keeps the player
  controller's reload at the trigger's release (0x134a73-0x134a9e).
* **The top-up of an enemy's recharging gun** (#871, done here: play_ammo.rs `top_up`, from `answer`): on each check
  the gate lets through, a character not of a squad type has its recharging gun's clip set to the clip size
  (FUN_00024f80 at 0x25219-0x25243, past reasons 7 and 9), so an enemy's LZR never runs dry while it fires; a squad
  type's, the four's or a squad-type bot's, recharges by the regen timer alone. With the near branch's unbroken fire and the timer alone, e34's LZR-23
  Shrike Soldiers ran dry and clicked (below, "The level's guards"). Reloaded tops up at the gate's pass, before reasons
  7 and 9: the brains' and the NPCs' asks come with a target they see, but EVT_TURRET's goal asks before its line test
  (`past_gate`), so a character of another type at a turret is topped up on a frame its line is blocked too.
* **The draws' fixes** (bf/personality.rs): `EventEntry::draw` follows FUN_00054c40 whole, its fallback with every weight 0
  (or every weighted goal struck) the first weight-0 goal **in the entry's order**, not the lowest id (h_f082a809's
  EVT_ENEMY_SEEN, h_0bb586cf's EVT_USER1); `EventEntry::quick_value` follows FUN_0003a920, the first quick-goal record for
  the goal, any record for goal 0, so ATTACK_VARY's draw with every behaviour struck runs its STAND_STILL for the entry's
  first record's seconds (`default`'s fire-false 1 s, #385 take01 47.1 s), where the last struck goal's seconds stayed.

**Test hooks.** `BF_AI_LOG=1`: the gate's answer and branch each time either changes, with the goal asked, the distance
and the timers; each pause's end; the stand-in's draws. `=2` also a row for every frame the gate is asked
(`t=... <name>: gate goal <g> <Branch> fires|holds fire <s> pause <s>`), which the checks below were measured from with
`BF_SHOT_LOG=1`'s rounds and `BF_AMMO_LOG=1`'s reloads.

**Verified** (`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, `--test`, captures at 15 fps; e34 staged as the takes:
`BF_MAP=e34 BF_TEST_GOTO=-83.39,-82.79,-61.1,-71.4,27 BF_TEST_GO_AT=999 BF_CAMERA_PITCH=-0.05 BF_TEST_NO_HOSTILES=1
"BF_TEST_NPC=3.0,shrike heavy@e34,enemy,fight,-61.1,-71.4" BF_TEST_NPC_HP=3.5,1,99999
"BF_TEST_SQUAD_HP=hawk,9999/9999,1.0;brutus,9999/9999,1.0;flint,9999/9999,1.0;tex,9999/9999,1.0" BF_AI_LOG=2
BF_SHOT_LOG=1 BF_AMMO_LOG=1 BF_TEST_INSTANT_KILL=0`, 480 frames; the Shrike fights, where the takes' was frozen; for the
three modes that need the grant Tex fires `BF_TEST_TRIGGER=4.0-5.5`, which gives it at 4.20 s). Windows are measured
in the frames the gate was asked (fight time), as the spec's are:

* **Fire At Will** (`BF_TEST_ORDER=all,fire@1`): the stand-in drew WINGMAN's windows 16 times over the three, 10
  RUN_LATERAL 4 s and 6 STAND_STILL 2 s; every window 1.93 or 4.00 s of fight time (one frame's rounding), every pause
  2.00 s with no round in it (Flint's at 11.00 s ran out at 13.00 s, his first frame asked after it at 13.27 s). Time
  on by the frames asked: Brutus 66%, Flint 62%, Hawk 68% (take01 and take05: 60-65%). A window's first
  round +0.26/0.27 s for Flint and Hawk and +0.33/0.40 s for Brutus (the npc in-time), but for one of Brutus's at
  +1.26 s, while the follow's dash had his gun down. The Shrike, an NPC in DEBUG1's vary half, took the timer branch
  (2 s windows, 2 s pauses). Again after the trigger's fix (below): 16 draws (8 of each), the windows 1.93 or 4.00 s
  asked, every pause 2.00 s with no round, time on 64, 64 and 67%, the first rounds +0.26/0.27 s (Flint, Hawk) and
  +0.40 s (Brutus); one of Hawk's windows (19.00 s) had its first round +4.33 s in, his line to the Shrike blocked by
  Brutus until then.
* **Stand Ground** (`all,guard@1`): no round before the grant; from it the GUARD branch for goal 15 on every frame
  asked (436-439 rows each, no pause); the first rounds 0.27 s (Flint, Hawk) and 0.40 s (Brutus) after it (take02 t
  4.24: 0.35 s and 0.45 s at most). The rounds came at the guns' periods, Brutus 0.87 s (take02 0.86-0.88), Hawk 0.46 s
  (0.43-0.44), Flint 1.00 s (take02 0.68-0.71: Reloaded's L-Shot-75 rate, not the gate), no gap over the period +
  0.15 s but at a reload; per 20 s Brutus 22.6 (take02 23), Hawk 38.4 (38), Flint 17.1 (27, the same gun rate).
* **Cover Me** (`all,fire@1;all,cover@2`): no window time before the grant (the draw at 3.07 s, the window from
  4.20 s); windows of 3.00 s (STAND_STILL, 11 of 17: 65%) and 5.00 s (CROUCH), pauses of 2.00 s with no round; time on
  Brutus 72%, Flint 66%, Hawk 66% (take03: 63-70%).
* **Move To** (`hawk,move,-67.78,-76.53@11.7`): Hawk's ATTACK_MOVE_OUT window on the walk, line clear, was 3.00 s on
  the type's raw value; at the point (16.87 s) GUARD fired from the next frame (17.13 s) with 0.93 s of the pause still
  to run. That window's first round came 2.40 s on: his clip was empty, and the reload waited for the fire command
  (18.00 s, after the kneel), as the game's does.
* **The turret** (take24's staging, [play/turrets.md](../play/turrets.md) "The burst gate"): Brutus and Hawk on the
  near branch for goal 14 at 40.4 and 38.1 m; from the first hit to the break 5.73 s (take24 about 5.8 s), no stretch
  over 1.07 s without a hit; main's exe (e26521bf) 6.40 s, with stretches of 1.40 and 1.67 s.
* **The level's guards** (e34 after its opening cutscene, no `--test`: `BF_MAP=e34 BF_NO_SQUAD=1
  BF_TEST_WARP=25,me,-6,-61,42 BF_TEST_HEALTH=5000 BF_AI_LOG=2 BF_SHOT_LOG=1 BF_BRAIN_LOG=1 BF_AMMO_LOG=1`, 750 frames):
  h_1e37961a draws ATTACK_GUARD (14) at 25.1 m, h_1730a68c and h_f40b4328 GUARD_CROUCH (43) at 24.2 and 30.8 m, all
  three on the near branch on every frame asked (397, 331 and 358 rows), h_f40b4328 coming to 43 with its pause running
  and firing at once (take04 t 4.15). h_1e37961a's LZR-23 fired 63 rounds from 25.33 to 51.27 s and h_f40b4328's 57
  from 27.93 to 51.33 s, one every 0.40-0.47 s with no gap, their clips topped up to 50 at each check (217 top-ups,
  no dry click); h_1730a68c's only gaps (1.7 and 3.0 s) were its muzzle corridor's refusals (reason 4), which don't
  reach the gate. h_ef021292, in DEBUG1's vary half, took the timer branch (2 s windows, 2 s pauses). Without the
  top-up the first two ran dry after 50 rounds (45.67 and 48.33 s) and clicked dry every 0.4 s, 21 clicks to the
  run's end. Main's exe on the same run: `ai_fire`'s bursts, gaps of 0.9-1.3 s every two to four rounds, no click.
* **ATTACK_VARY** (#385's ledge Ugly on e23, [test-hooks.md](test-hooks.md)'s recipe): its windows at the draws'
  seconds (STAND_STILL 2 s: 1.93-2.00 s; RUN_LATERAL 4 s: 4.00 s; a CROUCH 5 s drawn at the run's end), its bolts at
  the gun's 0.53-0.54 s through each window (3 in a 2 s one, 8 in the 4 s one: no bursts inside), its pauses at the
  pause draws (DODGE_SHORT and STAND_STILL's fire-false 1 s: 1.13 s; RUN_LATERAL's fire-false 2 s: 2.07 s). With the
  top-up the same run's rounds came at the same times, and the four Ugly Mutants' LZR-10s went back to 30 after each
  of their 53 rounds (#385 take01 / take02's watch: 30 -> 29 -> 30), where the regen timer had given back 8.
* **The cover branch**: on the tutorial (take04's staging of #385: `BF_MAP=tutorial BF_TEST_PANEL=a,1` and four
  `TUTORIAL_terrorist_2`), two Red Hands in DEBUG1's cover half, and on e23 two in ATTACK_COVER, were on the cover
  branch on every row asked (469, 352, 123 and 35 rows), no pause; the MK-ASLTs fired every 0.13 s and emptied their 48
  rounds to reloads (22.27, 30.00, 32.47, 40.93, 42.33 s); their other gaps (1.4-2.1 s) were the cover goal's own.
* **The hummer's riders** (play/vehicles.md's base for #679 on sdm_e10, `--test`: `BF_MAP=sdm_e10 BF_START=10
  BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6 BF_TEST_VEHICLE_ENTER=1.5 BF_TEST_ORDER=all,fire@1.0`, three fighting
  Shrike Soldiers 18 m up at 2.5 s with 99999 HP, 300 frames): Hawk in the cab, Brutus and Flint in the bed, each on the
  timer branch with goal 0: windows of 3.00 s, pauses of 2.00 s with no round in them (time on 63-65%), the first round
  +0.27 s (Hawk, Flint) and +0.33/0.40 s (Brutus) into a window, but Flint's last at +2.33 s, after his reload at
  18.27 s. Their timers began together at the spawn, so the three windows run in step.
* **A deathmatch** (`BF_MAP=mp1 BF_DEATHMATCH=1 BF_MATCH=2,-,7`, 900 frames): the bots in DEBUG1's vary half took the
  timer branch (2 s windows, 2 s pauses), one bot in ATTACK_GUARD within 60 m the near branch; no GUARD rule in mode 0.
* **No round without a pass** (#569's review): an AI's trigger is its check's answer each frame, none while the raise
  runs (`FireState::pull`'s latch the player's). Across the Fire At Will, Stand Ground, Cover Me and Move To runs above
  and the riders', 0 of the squad's 404 rounds and the Shrikes' 380 came without a gate pass that frame or the one
  before (before the fix 3 of Hawk's, at 19.27, 21.60 and 25.40 s, each into Brutus in his line); the members' bolts
  hit no member but Tex, who stands in their line at the recipe's start (Fire At Will: 8, main's exe 1d5d8795 8 and
  1 on Brutus). **Since #923** the corridor meets his head and his arms and a refused gun stays on its target: over 600 frames of the
  four recipes the members hit him 0 times in Fire At Will (the build before it, 6671b585: 0), 17 in Stand Ground (4), 1 in Cover Me (7)
  and 0 in Move To (0), each of them a round let go with the line to the Shrike's head clear, as the game lets it go. One run's count
  turns on where the Shrike stands, so they were taken over eighteen: 85 before, 51 now ([verified.md](verified.md), its last entry). e34's four guards (213 rounds) and the tutorial's Red Hand in cover (the cover branch's run, 175
  rounds) fired none from a frame whose muzzle corridor read blocked: the Red Hand's two raises cut by a corridor
  refusal (28.67-28.87 s and 34.40-34.60 s) left no round, nor did h_1730a68c's refusals with its gun up (28.20,
  32.87 and 44.47 s). One round did go into cover: the Red Hand's at 17.87 s, which passed the gate with the corridor
  clear since 15.87 s and hit 0.8 m out as he moved behind the cover, the next frame reading blocked. Main does the same
  at that moment; the reviewer reads it as the corridor tested from a pose a frame older than the round's (not traced).
* **The raise in motions, and Move To** (#924): the e34 staging above, the build before and after, `BF_SHOT_LOG=1`.
  "raises the gun" lines: 130 -> 33 in Fire At Will, 210 -> 36 in Move To (`hawk,move,-67.78,-76.53@11.7`,
  `BF_TEST_TRIGGER=4.0-5.5`), no run of them left; Fire At Will's rounds are the same (Shrike Heavy 41, Brutus 24, Flint
  17, Hawk 27). On Move To, Hawk runs at 6.33 m/s where the dash was 6.81, and fires on the way: rounds at 13.80, 15.80
  and 16.27 s, a reload 14.20-15.53 s between (before, one at 13.73 s and no more until she was at the point, 17.40 s in
  both). Ordered at 3.5 s, with a clip still full: 5 rounds on the way against 3. A free camera
  (`BF_TEST_FREECAM=12.5,-73.4,31,-92.2,149,-16`) shows her running and shooting where she sprinted without a shot. The
  e34 guards' rounds are the same (63, 39, 57, 54) with 14 -> 10 raise lines; mp1 (`BF_MATCH=2,-,7`) has 139 -> 48, and
  runs as before up to a bot's first shot after a crouch, a frame later (5.80 -> 5.87 s), then differs, as a
  deathmatch does.
* **The player's reload is main's**: Tex with the Bower 20, its clip at 3 and the trigger held 2.0-4.0 and 6.0-6.08 s
  (`BF_NO_SQUAD=1 "BF_TEST_WEAPON=Bower 20" BF_TEST_CLIP=3 BF_AMMO_LOG=1`): the last round at 6.13 s, the reload at the
  release, 6.20 s; the HUD's and the ammo log's lines the same as main's exe.
* **The 60 m rule**: by unit tests (59.9 m fires always; exactly 60.0 m, and 59 m across with 11 m of height, take the
  timer branch). A live staging beyond 60 m (Tex warped 66 m from e34's guards) lost their line, so there was no fight
  there to measure.
* `cargo test`: the gate's branches and their order, the 60 m rule, the stand-in's goal by mode, the hand-over's reset,
  the draw's fallback in the file's order and the quick value's first record (bf/personality.rs), the turret goal's
  hold on a refused frame, the top-up's rule (play_ammo.rs: an enemy's LZR-23 full again, a squad type's not).

**Not done** (todo/569 spec §6 "Blocked"): the squad's ATTACK_COVER and Fire At Will's cover half (no squad cover point
in Reloaded, and neither filmed); the squad's strafes, dodges and crouches inside windows and pauses (it runs none of the
attack goals); REPOSITION_LOS_TO_TGT and WINGMAN_PURSUE, which freeze the game's fire timer; a scripted ATTACK, ALERT or
HIDE asks the gate only on frames its angle test passes (the game asks before the angle, which matters wherever the
timer branch runs: ALERT and HIDE_SLOPPY always, GOAL_ATTACK beyond 60 m); Move To's switch to Stand Ground on arrival
fires from the frame after (one frame); the CROUCH window's first 0.9 s with the gun down (spec code question 2) isn't
modelled for the brains either. **The gun's pose in a pause:** the gate's refusal lowers the gun (char+0x7dc = 0,
`FireState::lower`), and the game's is down through its pauses (todo/569 spec §3.6, beyond 60 m: take04_sheet t 11.0,
11.8, 15.6 and 16.4), but Reloaded shows it up wherever the character turns to its refused target: the follow's
`turned` (play.rs), the hold's and the walk's (play_orders.rs) and a brain's `m.aim` (play_brain.rs). It points at a follow
camera's ray there, 5 degrees over the target, where the game's aim stays on the target (FUN_0004dd70), so it nods as each window
opens and shuts (a gun refused by its muzzle corridor stays on the target since #923). Only the pose: no round leaves in a pause.
