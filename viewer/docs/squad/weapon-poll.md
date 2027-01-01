*Part of [squad/](README.md).*

# AI members switch guns (#931)

`play_gun_poll.rs` (`frame`, `decide`, `ran_dry`), called from play.rs `update_player`; play_ammo.rs (`carried`,
`reload_or_click`), play_brain.rs (`Command::guns`, `Sensor::ray_clear`). An AI-run character of a squad type changes guns by
itself: for the longer gun when its target is beyond the one in hand, and when that one runs dry. It is the game's own weapon
poll, every 2 s. The campaign's squad, both teams of a squad deathmatch and the deathmatch bots run it; what is the bots' own is
in [brain/bots.md](../brain/bots.md#its-guns-931). There is no footage of it yet: everything here is read from the code. The
functions have rows in the code map ([ai.md](../code-map/ai.md)).

## What the game does

* **Whose**: FUN_0001a910, from the AI update (0x1b179), after the heal poll ([heal.md](heal.md)) and before the route steps. Only
  a brain with +0x3c4 bit 8 (0x1a91e), which a type with h_e78efbb2 has (`player_type`): the four, the marines, every
  deathmatch and squad deathmatch type. The character a player controls has no AI update, so it never switches by itself, and its
  timer stands still; only a script's walk (code 105) switches its brain on while it lasts (FUN_00129530, char+0x834 bit 1), and by
  the code the poll runs for it there. A level's enemies have the bit clear, the eight types that list two guns too (e06, e10, m01_a,
  m01_b, m05).
* **When**: brain+0x374 counts down by the AI's time; run out, it is set to 2.0 s again (0x1a986) before any other test. A new brain's
  is 0, so its first AI frame polls.
* **What it asks**, in this order:
  1. never under GOAL_WEAPON_SWITCH (45);
  2. the stowed gun has rounds (FUN_0004c3e0: its clip over 0 or endless, or a stack of its ammo);
  3. a switch asked for (brain+0x904 bit 0): switch, whatever the distance;
  4. a bullet-type 2 gun in hand and none stowed (0x1a9f1-0x1aa0c: a launcher, the iKhan-GPL, the Sweeper V, the Therm Sweeper):
     switch, whatever the distance;
  5. else the target decides: its contact's sight ray clear (+0x80 bit 3, whichever way the member faces), beyond the gun in hand's
     reach, within the stowed one's (FUN_0001a850: root node to root node, 3D). A gun reaches its range as in
     [FUN_00232520's rule](../play/crosshair-colours.md), but the Bower 20 (the one gun of falloff mode 2) only as far as
     its best damage there is 1 or more (FUN_0001a760): 28 m of its 36.
* **Nothing brings the shorter gun back** once the target is near again.
* **A dry gun asks for the switch.** With nothing to load, FUN_00120d40 posts CBT_OUT_OF_AMMO (0x52), or CBT_OUT_OF_CHARGE (0x53) for a
  gun that recharges, and the brain's handler 0x3dce0 sets the bit for both (0x3e510). An AI gets there on the empty trigger cycle alone
  (FUN_002327f0). The handler doesn't ask who drives the character, and neither the take (FUN_00018150) nor the release
  (FUN_00018230) clears the bit: a member whose gun the *player* ran dry switches at its first poll after the hand-over, if the
  other gun has rounds.
* **The switch** is CT_TOGGLE_WEAPON, as the player's key: FUN_0011e130 refuses it while the character isn't free (FUN_00117210: an
  overlay, a posture change, a MOTION with block-overlay such as a dodge), and a type whose pickup mode isn't 1, 2 or 3 never
  switches. The bit is cleared whatever the toggle answered (0x1ab7b): a refused dry switch is asked for again by the next pull on
  the empty clip.
* **With a skill on that is switched off first** (the skill's +0x114: Flint's and McTavish's targeting) the poll pushes two goals in the
  toggle's place, and by the code **no switch comes of it**: GOAL_WEAPON_SWITCH (45) is pushed in FUN_00024540's mode 0, which doesn't
  call its start (0x35820), where its toggle is; GOAL_TOGGLE_COMBAT_SKILL (127) is refused, as goal 45 on top is of class 0x20
  (0x24598); and goal 45's update (0x35880) holds the member still until its 1.5 s are up. Tex's berserk never gets that far: both guns
  are in his hands, so step 2 finds nothing stowed. (#931's ticket had the 1.5 and 1.3 of these pushes as priorities: they are seconds,
  the goal record's +0x8c.)

By its code the rule can flip a member's guns: an LZR-23 fired dry goes away, gains a round every 1.25 s in its holster, and comes back
at the next poll if the target is beyond the other gun's reach; a launcher taken for a far target goes away again at the next poll.
Whether the game shows either isn't filmed. Reloaded's squad does the first (Verified, below); its bots don't
([brain/bots.md](../brain/bots.md#its-guns-931), the hold).

## What Reloaded does

* `gun_poll::frame` runs for each AI-run character from `update_player`, after its orders and before its route steps, as the game's
  update has it. It doesn't run for one a script holds, but does through a script's walk (code 105), whose brain stays on. A test
  map's NPC set to fight polls if its type has the squad's flag (a `BF_TEST_NPC` Brutus puts his Bower away for a target over 28 m
  off); a dummy doesn't.
* `GunPoll` (the timer, the switch asked for) is on the character's `Command`, so a mode change and a hand-over leave it.
* The steps are the game's, `decide` with the figures of the two guns (`Gun`). The switch is play.rs `toggle_weapon`, with
  FUN_00117210's other refusals before it (`refused`). An AI's switch makes no sound, as before.
* **The body keeps its heading** through the switch, the player's own switch too (play.rs `yaw_from_stance`, `stand_aim_yaw`). Reloaded
  turns a standing, aimed body so that the gun and not the chest points at the target, by the gun's yaw in the pose. Read in the drawn
  pose, that yaw followed the switch's clip, which takes the gun to the back and brings the other one round, and the body went once
  round after it at every switch. It is read in the stance's pose now, before the overlays, as the first-person view has had it since
  #465 ([first-person.md](../play/first-person.md)), and the feet face the aim from the switch's first frame on. The game's body turns to
  the view alone (FUN_00119fa0), whatever its overlay does, and the takes of the player's switch show it still (Verified).
* The rounds to load are `ammo::carried`: the squad's reserve for a member, a bottomless one of its own for a squad deathmatch's other
  team, a bot and a test map's NPC, whose guns therefore run dry only where they recharge (the LZRs).
* **Reloaded's own**:
  * the target of a member with no brain, the campaign's four and a squad deathmatch's player's squad: the nearest contact whose sight ray is clear.
    The game's is the most threatening one it has identified (0x49a70);
  * with a skill on that is switched off first, nothing is toggled and the bit is cleared, as the code comes out; the 1.5 s stand in goal 45
    is left out;
  * a member in a hummer's seat doesn't poll (the game has no riding, [riding.md](riding.md)).
* **The log**: `BF_WEAPON_LOG=1` has each switch the poll makes with its reason (`dry`, `bullet type`, `range`), the two guns' reaches and
  the target; each switch refused and why; and each gun run dry. `BF_WEAPON_LOG=2` adds every poll that switches nothing. A gun's reach
  there is the one the poll goes by: the Bower 20's 28 m, not its 36.

  ```
  t=14.40 gun poll hawk: switches guns (range): Foley 356 Tact in hand reaches 60.0 m, Confed LZR-23 stowed 90.0 m; Npc(1, 4057634192) 66.4 m off
  t=42.20 gun poll hawk: its gun ran dry: a switch asked for
  t=43.33 gun poll hawk: switches guns (dry): Foley 356 Tact in hand reaches 60.0 m, Confed LZR-23 stowed 90.0 m; Npc(1, 4057634192) 30.0 m off
  t=37.13 gun poll brutus: a switch (dry) refused, a motion that blocks overlays (Feral Cutter in hand reaches 75.0 m, Bower 20 stowed 28.0 m; Npc(1, 4057634192) 19.3 m off)
  ```

## Verified

`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, a scratch `BF_SAVES_DIR`, 1280 x 720 at 15 fps, where a poll comes every 2.07 s; measured from
the logs, against main 73d8b3f1's exe. The bots' part is in [brain/bots.md](../brain/bots.md#its-guns-931).

```sh
# the range: the AI-run Hawk with her Foley in hand, a hostile 78 m off from 12.35 s and a second one 32 m off from 18 s
# (the first one's time and z for the other distances: 12 s, 14 for 57 m; 12.7 s, 21 for 64 m; 12.35 s, 23.5 for 66 m; 13.4 s, 27 for
# 70 m. 22 to 43 m, and the sound: BF_TEST_GOTO=50,35,50,35, the hostile from 1 s at 50,5 and at 50,-35, 240 frames)
BF_TEST_FULL_SQUAD=1 BF_TEST_GOTO=50,-75,50,-45 BF_TEST_HEALTH=9999 BF_WEAPON_LOG=2 BF_SIGHT_LOG=1 BF_SOUND_LOG=1 \
  BF_TEST_NPC="12.35,brutus,enemy,fight,50,35;18,brutus,enemy,fight,50,-12" BF_TEST_NPC_HP="12.7,1,99999;18.5,2,99999" \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=420 BF_CAPTURE_EVERY=420 cargo run --bin bf_play -- --test
# dry: Hawk with no reserve, a hostile 30 m off (BF_TEST_SQUAD=flint for Flint). Brutus: BF_TEST_FULL_SQUAD=1 with the hostile at 50,-2,
# 1200 frames; and for the refused switch and both guns dry BF_TEST_SQUAD=brutus with it at 44,-22, his health held up, 1800 frames
BF_TEST_SQUAD=hawk BF_TEST_RESERVE=0 BF_TEST_GOTO=50,-75,50,-45 BF_TEST_NPC="12.35,brutus,enemy,fight,44,-12" \
  BF_TEST_NPC_HP="12.7,1,99999" BF_TEST_HEALTH=9999 BF_TEST_SQUAD_HP="hawk,9999/9999,1.0" BF_WEAPON_LOG=2 BF_AMMO_LOG=1 \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=1500 BF_CAPTURE_EVERY=1500 cargo run --bin bf_play -- --test
# the flip: Hawk's LZR-23 fired dry at a hostile kept 69 m off, beyond her Foley's reach
BF_TEST_SQUAD=hawk BF_TEST_GOTO=50,-75,50,-45 BF_TEST_NPC="12.35,brutus,enemy,fight,50,27" BF_TEST_NPC_HP="12.7,1,99999" \
  BF_TEST_HEALTH=9999 BF_TEST_SQUAD_HP="hawk,9999/9999,1.0" BF_WEAPON_LOG=1 BF_AMMO_LOG=1 \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=1200 BF_CAPTURE_EVERY=1200 cargo run --bin bf_play -- --test
# a skill on: Flint's targeting from 12 s (without BF_TEST_COMMAND: off), her LZR-10 in hand, a hostile 94 m off
BF_TEST_SQUAD=flint BF_START_WEAPON=1 BF_TEST_GOTO=50,-75,50,-45 BF_TEST_NPC="12.35,brutus,enemy,fight,50,53" \
  BF_TEST_NPC_HP="12.7,1,99999" BF_TEST_HEALTH=9999 BF_TEST_COMMAND="11:flint:0.4;12:toggle" BF_WEAPON_LOG=2 \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=420 BF_CAPTURE_EVERY=420 cargo run --bin bf_play -- --test
# the hand-over: the player's Hawk runs her Foley dry, then hands her over at 20 s
BF_CHARACTER=hawk BF_TEST_SQUAD=tex BF_TEST_RESERVE=0 BF_TEST_CLIP=2,50 BF_TEST_GOTO=50,-75,50,-75 BF_TEST_TRIGGER=2.0-16.0 \
  BF_TEST_SELECT=3,20 BF_WEAPON_LOG=2 BF_CAPTURE=cap BF_CAPTURE_FRAMES=600 BF_CAPTURE_EVERY=600 cargo run --bin bf_play -- --test
# a squad deathmatch: the player's team, the other team (warped into the open) and, on sdm_e13, a bot squad
BF_MAP=sdm_e34 BF_MATCH=3,-,0,0,1 BF_TEST_GOTO=20,-14,12,-15 BF_TEST_HEALTH=9999 BF_WEAPON_LOG=2 BF_SIGHT_LOG=1 \
  BF_TEST_WARP="5,npc2,-52,-24,90;5,npc3,-52,-20,90;5,npc4,-53,-16,90;5,npc5,-53,-12,90" \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=450 BF_CAPTURE_EVERY=450 cargo run --bin bf_play
BF_MAP=sdm_e34 BF_MATCH=3,-,0,1,0 BF_TEST_GOTO=-52,-22,-46,-22 BF_TEST_HEALTH=9999 BF_WEAPON_LOG=2 \
  BF_TEST_WARP="5,npc3,18,-14,90;5,npc4,12,-15,90;5,npc2,20,-14,90;5,npc5,20,-10,90" \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=450 BF_CAPTURE_EVERY=450 cargo run --bin bf_play
BF_MAP=sdm_e13 BF_MATCH=3,-,3,1,0 BF_TEST_HEALTH=9999 BF_WEAPON_LOG=1 BF_CAPTURE=cap BF_CAPTURE_FRAMES=300 \
  BF_CAPTURE_EVERY=300 cargo run --bin bf_play
# the body's heading through a switch: the player's (BF_HEADING_LOG; Hawk's with BF_CHARACTER=hawk; BF_CAPTURE_FPS=60; the side step
# BF_TEST_GOTO=0,0,0,-60 BF_TEST_STRAFE=1,0; the first-person view BF_FIRST_PERSON=1), Hawk's by the poll (BF_GAIT_LOG) and a
# deathmatch type's, standing. Brutus's and the other Hawk's: the squad deathmatch recipe above; Flint's: the dry one, the hostile
# from 12 s at 44,-12; Tex's: the flip's, with BF_TEST_SQUAD=tex
BF_MAP=flat BF_TEST_GOTO=50,-75,50,-75 BF_TEST_AIM=1 BF_TEST_SWITCH=3,6 BF_HEADING_LOG=1 \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=130 cargo run --bin bf_play -- --test
BF_MAP=flat BF_TEST_FULL_SQUAD=1 BF_TEST_GOTO=50,-75,50,-45 BF_TEST_HEALTH=99999 BF_WEAPON_LOG=2 BF_GAIT_LOG=1 \
  BF_TEST_SQUAD_HP="hawk,9999/9999,1.0;brutus,9999/9999,1.0;flint,9999/9999,1.0;tex,9999/9999,1.0" \
  BF_TEST_NPC="13.1,brutus,enemy,fight,50,21" BF_TEST_NPC_HP="13.5,1,99999" BF_VIEW_AT=44.6,1.9,-45.9,136,-22 \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=245 cargo run --bin bf_play -- --test
BF_MAP=flat BF_TEST_GOTO=50,-75,50,-75 BF_TEST_HEALTH=99999 BF_WEAPON_LOG=2 BF_GAIT_LOG=1 BF_VIEW_AT=52.1,1.9,-32.9,45,-20 \
  BF_TEST_NPC="4,feral colonist@mp_common/dm,enemy,fight,50,-35" BF_TEST_NPC_HP="4.4,1,99999" \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=200 cargo run --bin bf_play -- --test
```

* **The range.** Hawk switches at the first poll after she sees the hostile: 0.87 s after the contact at 70 m, 1.60 s at 64 m, 1.93 s at
  66 m and at 78 m (the hostile put down just after a poll, so about the longest wait there is). She keeps the Foley with it 57 m off and
  22 to 43 m off, and once on the LZR-23 she keeps that with a hostile 32 m off.
* **Silently**: no sound line (`BF_SOUND_LOG`) between the switch at 8.20 s and the gun in her hand at 8.80 s.
* **A dry gun.** Reloaded's AI members do run dry, as they reload from the squad's reserve. Hawk's Foley is dry at 42.20 s and away at
  43.33 s, Flint's L-Shot at 29.67 and 30.93 s, Brutus's Cutter at 51.93 and 53.67 s. In another run it was dry at 35.20 s and a dodge
  refused the switch at 37.13 s; he pulled on the empty clip again at 37.87 s and switched at 39.20 s, 4 s after it ran dry. With both
  his guns dry he doesn't switch from 65.93 s to the run's end at 120 s.
* **The flip by the game's rule.** Hawk has the LZR-23 from 14.40 s for a hostile that stands 69 m off and doesn't die, and fires it dry at
  51.87 s. From then on she changes guns every 2 to 4 s, ten times from 53.67 s to 76.40 s, the LZR-23 back each time with a round or two.
  It takes 50 rounds at one far target to get there. The bots' hold would stop it for the squad too (`Gun::ready`, one test).
* **The body's heading** through a switch, in the 2 s from its start: the degrees turned in all and, for the player, the furthest off the
  heading it started with. "Before" is the poll without `yaw_from_stance`; the player's own switch turned so on main too.

  | whose switch | before | now |
  |---|---|---|
  | Hawk, crouched, by the poll | 372 | 1 |
  | Hawk, standing, then running (sdm_e34) | 422 | 47, all to her target |
  | Brutus (sdm_e34) | 316 | 24 |
  | Flint, dry | 285 | 18 |
  | Tex, crouched, dry and by the range | 319, 333 | 17, 4 |
  | a Feral Colonist of the deathmatch's | 301 | 15 |
  | the player's aimed Tex: to the Minigun, and back | 542 (176 off), 383 (162) | 17 (17), 9 (7) |
  | the same at 60 fps | 579 (176), 390 (160) | 17 (17), 9 (6) |
  | the player's aimed Hawk: to the LZR-23, and back | 387 (167), 355 (175) | 11 (10), 3 (1) |
  | the player's Tex on an aimed side step | 324 (129) | 21 (6) |

  What is left is the difference between the two guns' stances: the aim is by the gun, and the guns point some degrees apart. Picture by
  picture the player's Hawk and Tex go through the switch as in the takes, with their backs to the camera (#51 take02 at 21.87-22.80 s,
  her LZR-23 for the Foley; #68 take02 at 21.73-23.60 s, his Minigun for the LZR-23).
* **What the heading leaves alone.** Every shot before the switch is the same line in both logs, and the first line that differs is the
  switch's next frame. The first shot after it comes as soon or sooner: the Feral Colonist's 1.33 s after the switch in both, Hawk's
  1.27 and 1.20 s, Flint's 4.54 and 3.40, Tex's 4.13 in both. (Brutus's two rounds before went into the wall 7.7 m in front of him: his
  spin had leaned his sight ray past it for a moment.) In the first-person view, standing, running and stepping aside, aimed or not, and
  for a switch without the aim in the third person, 0 of 540 pictures differ from before and the `state` lines in entity ids alone.
  Kingman's switch, which has no clip, turns him 27 and 24 degrees to the other gun's side in both.
* **A skill on.** Flint's targeting off, she switches to the L-Shot at 14.40 s for a hostile 94 m off; on, all seven polls to 26.80 s say
  `no switch (range): its skill is on`. Tex switches to his LZR-23 at 14.40 s for one 71 m off; in his berserk every poll says
  `both its guns in hand: nothing stowed`.
* **The controlled character** never polls: the level 2 log of four runs has no line of the controlled Tex's. Run dry by the player at 7.80 s
  and handed over at 20 s, Hawk switches at her first poll, 20.47 s.
* **Level enemies** never poll: on e06 and e10, whose enemies include types with two guns, only the squad's members do, and an
  h_1c993909 (m01_a's, two guns) set to fight on m01_a has no line either.
* **A squad deathmatch.** The player's team on sdm_e34: Brutus takes his Saryl-99 0.47 s after a contact 67.5 m off, Hawk her MK-ASLT
  0.73 s after one 62.5 m off. The other team there: its Brutus at 12.33 s for the player's character 59.9 m off, and with the warps a few
  metres over its Hawk at 14.40 s, 60.6 m off. A bot squad on sdm_e13: its Hawk at her first poll, 70.4 m off.
* **Against main** (`tools/capture_diff.py`, every fifth picture and every frame's `state` line). No member's gun changes in e34
  (`BF_TEST_GOTO=-53.56,30.81,-50.69,36.29 BF_TEST_FIRE=1`, 300 frames), the tutorial (`BF_TEST_GOTO=-15.6,-87.4,-60,-75`, 300), e34
  switched to a squad member (`BF_TEST_SWITCH=4`, 300), sdm_e34 alone (300) and its squad deathmatch (`BF_DEATHMATCH=1
  BF_MATCH=0.5,-,0,1,2`, 450) with and without a bot squad (`0.5,-,1,1,2`): 0 pictures differ and the `state` lines differ in entity ids
  alone. With a switch in the run the first difference is that switch: Hawk on the test map switches at 14.40 s and the `state` lines part
  at 14.47 s, the next step; the other team's Brutus (the recipe above) at 12.33 s, the first picture to differ being that frame's (185)
  and the `state` lines parting at 12.40 s.
* **`BF_SCHEDULE_DUMP=1`** (an mp2 deathmatch): every schedule's lines are main's once sorted. The poll is no system: it runs in
  `update_player`.
* **Unit tests** (play_gun_poll.rs): the four's guns by the data's ranges (`a_target_between_the_reaches_switches_to_the_longer_gun`), a dry
  gun and a stowed one with no rounds, a launcher, the Bower 20's reach, the rounds test, the timer, the switch asked for and kept over a
  hand-over, whose brain polls, the refusals (each pickup mode from 0 to 5; a dodge, a stun, a knock-down, a posture change) and the target.
  play.rs `the_body_keeps_its_heading_through_a_switch`: `step_player` on a made-up body whose switch clip swings the gun once round, the
  controlled character and an AI member at 15 and 60 fps; the body goes 3.08 rad off without the stance's yaw and 0.43 without the feet's
  part. play_throw.rs `the_body_refuses_a_throw_in_a_one_shot_motion` has the switch too.

## Not done, or not seen

* **No take of it.** #931's last acceptance item is open: the time from sight to switch, and whether he switches back, in the real game.
* **The game's stand with a skill on**: the member stands 1.5 s in goal 45 and the poll comes again 0.5 s later, so by the code Flint in her
  targeting stands three quarters of the time while a target is between her guns' reaches. Reloaded's fights on. Read from the code
  alone; a take of it would settle it.
* **The most threatening target** of a member with no brain (0x49a70): Reloaded takes the nearest (above).
* **Pickup modes 0 and 4** are covered by the unit test alone: no character of the data with the squad's flag and one of them has two
  guns. Reloaded's Edward Kingman has (mode 0), but two of a kind, and no poll of his came to a switch in the bots' matches.
* **A launcher's flip** (above) wasn't staged.
* **An AI member's pickups**: which gun he takes from the ground, #931's out of scope.
* **The controlled character on a script's walk** (code 105): the game's poll runs for it while the walk lasts (above), Reloaded's doesn't.
  Read from the code alone.
* **The other overlays sway the aimed body as the switch did**, by the same path, outside the first-person view: a reload turns the
  player's Tex 126 degrees in all, up to 33 off his heading (his Minigun), and the standing bots of three matches 86 at the median and 260
  at the most (22 reloads), up to 70 off (a Minigun's again); taking a gun from the ground 79 in all, up to 30 off. They are left as they
  are on main: `yaw_from_stance` is the one test that would hold the body through them too.
