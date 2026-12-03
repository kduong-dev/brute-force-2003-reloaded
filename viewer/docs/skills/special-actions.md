*Part of [skills/](README.md).*

## Hawk's special actions: the System Bypass and the Power Blade (#145)

Besides her Stealth, Hawk has two actions of her own: the **System Bypass**, a special use of a
console or panel (a placement with reticule-action 6, RACT_SPECIAL_USE) that she works through a
countdown, herself or on an order; and the **Power Blade**, a melee item she swings with LT from the
item box's last entry. `src/bin/play_special_use.rs` is the special use, built once so Tex's disarm
(SA_DISARM) can take the same path; `src/bin/play_power_blade.rs` the blade. Around them: the
objects' special fields (`bf/level.rs` `SpecialAction`), the use tracker (`play_usables.rs`), the
prompts (`play_hints.rs` `Prompt::Special`), the order (`play_orders.rs`, `play_routes.rs`), the
events to the triggers (`bf/triggers.rs`: BEFORE_USE_OBJECT 18, ABORT_SPECIAL_USE 48), the item box
(`play_itembox.rs`, `play_inventory.rs`), the melee hit (`play_damage.rs` `ray_parts` and
`Hit::melee`, `arena.rs` `ray_melee`) and the stealth drain (`play_skills.rs` `Stealth`).
Everything comes from default.xbe (the addresses are in the code's comments and in
[code-map/](../code-map/README.md): characters-and-motion, damage-and-combat, ai, hud, levels-and-triggers,
skills-and-stamina, effects-ale) and the data, checked against the 18 takes in
`todo/145-hawk-actions/` (`spec.md`, `leads.md`, `notes.md`).

| Key | |
|---|---|
| X held 0.3 s | at a special-use object: use it (the controlled character with its action), or order the first other living squad member who has it; during her own countdown: cancel it |
| Tab (B) | steps the item box: PwrBld is its last entry, after the last stack (`B x5` from the Sonic grenade in the takes) |
| G (LT) | with PwrBld selected: one swing a press (a held key swings once) |

### The System Bypass

* **The objects** (`bf::level::SpecialAction`, the placement's h_0b8f1337 action, h_ea199c91 time
  and h_e8ce605a variant; the property trigger 0x20b730 sets the same three): e05's console
  h_e2b59f15 and radar target h_0a86839d, e13's panel h_14908485 (120 s) and m08_b's panel
  h_1ccbf2eb, all action 1 (SA_SYSTEM_BYPASS), the high variant, 5 s but e13's. Who has the action
  (FUN_00121f10): the type's `<combat-skill>` list (Hawk "1 4", Tex "3").
* **The prompt** (FUN_000aa600's RACT 6 cases, FUN_000aa3b0's text): the controlled character with
  the action reads "Hold [X] to bypass  (Moderate)." (h_19b09427 with the action word and the
  difficulty word, FUN_000aa340: up to 2.5 s Easy, 7.5 Moderate, 15 Hard, above Very Hard; the word
  has its own leading space, so two spaces); another member with it, "Hold [X] to order Hawk to
  bypass  (Moderate)." (h_16899b66), then "console is in use." (h_08b11720, no glyph) once her use
  target is the object; nobody, no prompt and a red ring. During her own countdown "Hold [X] to
  cancel bypass." (h_f0a8fc00); none from her use's start to the countdown. No line for a refused
  hold ("Cannot use this skill", "Item in use": the code writes them, no take shows one).
* **The use** (FUN_00121860, then FUN_00120290 a frame): the walk to the object's use point at a
  run until within 0.25 m (FUN_00120b60; given up after 5 s, or 0.9 s without moving), the turn to
  the button (FUN_001209c0 on FUN_001209f0: within 0.025 rad), BEFORE_USE_OBJECT (18) to the object's
  listeners (0x1207c4), the start clip (her skill's +0x8c, 0x13d230: MT 37 `bypass_start`, 1.667 s,
  the gun stowed at its drop_weapon), at its special_action_start event (0x118d51) the countdown in
  `bypass_idle_hi` for the object's time, at 0 USE_OBJECT (14) to the listeners (0x122800) and the end
  clip `bypass_stop` (the gun back at its grab). The object stays usable.
* **The cancel** (FUN_00122870): X held 0.3 s while the countdown runs (the player controller's use
  branch, 0x134236): ABORT_SPECIAL_USE (48) and the same end clip, the gun back. Not before the
  countdown (take05), not by the one who ordered it (take13).
* **The order** (FUN_000a9710 without the action): GOAL_SPECIAL (25) on the member's brain (start
  0x29e50: a route to the valid world point nearest the object; update FUN_00029f90: walked at the
  dash to within 2 m), then the same use; the goal ends with her countdown. The orderer's line
  (ec753edd for a bypass) goes through the chatter gate.
* **The ring** (the widget FUN_000c7660, drawn by FUN_000c7b30): for up to two living characters
  whose countdown runs, the base ring h_05626ad2 and the lit segments of h_079bdeb6 over it, 64 x 64
  at (52, 219), the action word above; in every view (take02: Tex's).
* **Hits and death** (take14, take15): a hit changes nothing; dead, the use freezes (no event, no
  end clip, the ring gone with the living test).
* **What the events do**: e05's turret trigger only logs them (#233): the view doesn't cut to the
  turret (take01's player Hawk gets it; an ordered one doesn't, take13).

### The Power Blade

* **The item** (`carried`): Hawk's skill's +0x134 (0x13d2b0) names the PwrBld h_f6b07f87; her
  +0x5c keeps one in her skill holder (FUN_0014cc90 at 0x13014f). The item box offers it after the
  last stack as the pair (10, -2) (FUN_0014d960): its icon h_f00a60c5, "PwrBld", the blinking NEW, no
  count. The reticle and the ammo counter keep the gun's (take06).
* **The use** (`use_blade`): LT on it is IOU_SKILL_MELEE_ATTACK (8): FUN_00121170 -> FUN_00123340,
  which plays the type's OMT_MELEE_ATTACK_A (28) overlay, Hawk's `silent_kill` (1.467 s), and takes
  the overlay's weapon h_e8f3c573 for the hits. No target, facing or distance test: she swings at the
  air. One swing a press; over the upper body on the move (her legs run on, take18), the whole body
  standing.
* **The swing's events** (FUN_00117660's handlers, at the clip's times): 0.100 the blade into the
  hand holder (0x117895); 0.233 out (place state 2, 0x1188c2: the item's event 4, the extend sound
  h_fefd4d04, the glow and its light, the effect h_e7af0e22; the ribbons, the effect object
  h_1531db8a, FUN_00117580; the left hand's melee bit on); 0.333 the bit on again (0x11810c); 1.100
  the bit off (0x118819); 1.233 in (place state 1, 0x11812c: event 5, the retract sound h_f36998bc,
  the glow stopped, FUN_000cdcb0 mode 3, the ribbons taken, FUN_00117620); 1.333 put away
  (0x118667).
* **The sweeps** (0x123740): while the bit is on, a sweep each game frame (30 Hz) its timer is out,
  then 0.2 s ([0x3c0600]); the five land at 0.233, 0.333, 0.567, 0.800 and 1.033 s. Each is
  FUN_00123850's five casts from the "L Hand" node (0x12fc5d) along her flat facing: 2.0 m forward
  from 0.4 m behind the hand, 0.6 m to each side, 1.2 m on the two forward diagonals. Each cast that
  meets a character deals FUN_00123430's hit: the weapon's 78 x 0.2 x the struck part's factor, x5
  from behind (the victim's facing against the way to her under -0.4), x0.3 on her own squad, x5 on
  a victim that hasn't identified her (FUN_0010fe20; a stealthed Hawk is always forgotten), then the
  difficulty (x1.4 STANDARD) and POWERBLADE (11). Behind and unaware: 546 on the torso, 273 on a
  limb; in front: 109.2.
* **The look** (`blade_look`): the blade's model on the left hand with its moving segments, its plane
  drawn as the self-lit shader draws it (h_f978ce72: texture h_173b5f89 x colour 1 1 1 at alpha 0.5,
  unlit, two-sided; `self_lit_material`, the blend from `level_scene::self_lit_blend`, FUN_0008fd20's
  reading), the glow (ALE h_ee0da9c0) and its light (light_silentkill) from the extend, the ribbons
  (`silentribbon`, `silentribbon#1`) at the blade's two tips, left in the world behind it. The glow
  and its light go at the swing's end.
* **Stealth** (`play_skills.rs`): her drain x5 while the blade is in the hand (FUN_0013d030's fmul at
  0x13d07e), no item cost for the use (0x13d340); she stays stealthed.
* **Silence**: the melee path posts no hearing event (leads §3.6). A kill makes the victim's death
  cry and tells its friends as any death; her kill lines go through the chatter gate.
* **One overlay at a time**: while a swing runs the reload, the weapon switch, a throw, the item uses
  (medkit, vision items, the Black button's), a weapon pickup, a skill's toggle and a special use
  wait (`free_to_act`, `overlay_free` and the gates beside them).

### Test hooks

* `BF_SPECIAL_LOG=1`: each special use's phases (the walk, the arrival, the turn, the start clip, the
  gun stowed and back, the countdown, the end), its events to the object's listeners, the cancel,
  and the order's goal (`=2` also each frame of the turn to the button: the heading, how far off the
  button, the body's yaw).
* `BF_TEST_USE=<s>,<hold s>[;...]` (play_usables.rs) holds X: the use, the order and the cancel.
* `BF_TEST_ITEM=PwrBld` selects the blade in the item box (as for any item).
* `BF_TEST_ITEM_USE=<s>[,<s>...]` presses LT for a frame at each time;
  `BF_TEST_ITEM_INPUT="<s>:lt:<hold s>"` holds it ([play/item-box-and-item-list.md](../play/item-box-and-item-list.md)).
* `BF_BLADE_LOG=1`: each swing's start, its clip events, its sweeps and each cast (what it met, at
  what distance, behind / own squad / unaware and the factor); `BF_COMBAT_LOG=1` each hit's factors.
* `BF_TEST_WARP`'s sixth value, a height ([nav/test-hooks.md](../nav/test-hooks.md)): puts the
  character on the first floor under it (e05's console platform).

### Checked

`BF_MUTE=1 BF_BACKGROUND=1`, fixed-step captures; scratchpad t145dev.

* **Her own bypass** (take01; `BF_MAP=e05 BF_CHARACTER=hawk BF_TEST_NO_HOSTILES=1 BF_TEST_SWITCH=0.2
  BF_TEST_GOTO=-43.40,-63.30,-41.748,-61.391,30.5 BF_TEST_GO_AT=99 BF_TEST_USE=2.0,0.6
  BF_SPECIAL_LOG=1 BF_TRIGGER_LOG=1`): the use at 2.27 s (take 2.36), at the point 2.67 (2.86), the
  start clip 3.80 (4.06), the gun stowed 4.27 (4.46), the countdown 5.47 (5.77), its end and
  USE_OBJECT 10.53 (10.78), the gun back 11.73 (11.99), free 12.20 (12.49): the demo 0.25-0.3 s
  early from the clip on (the turn's fit). BEFORE_USE_OBJECT reaches trigger_router415 and 506 at the
  clip's start, as take13's hook found. Prompts and ring as take01 at 5.80 s.
* **Cancel and retry** (take04; the same with `BF_TEST_USE="2.0,0.6;7.4,0.6;12.5,0.6"`): the cancel
  at 7.80 (take 7.85) with ABORT_SPECIAL_USE, the gun back 8.93 (8.95), free 9.40 (9.55); the retry's
  countdown 15.80 (15.67) and end 20.87 (20.69), a full 5 s.
* **The order** (take02 / take13; `BF_CHARACTER=tex`, the same goto, `BF_TEST_WARP="2,hawk,-44.4,-55.3,,30.5"
  BF_TEST_USE="3.0,0.6;11.4,0.6"`): GOAL_SPECIAL at 3.33, the route's end 5.60, the clip 6.67, the
  countdown 8.33, its end 13.40 with the goal back to the mode's: 3.3 s from the order to the clip
  (take13 3.4). Tex's prompt "Hold [X] to order Hawk to bypass  (Moderate).", then "console is in
  use."; his view shows her ring; the second X changes nothing.
* **A hit and a death** (take14, take15; `BF_TEST_HURT="hawk,30,7.6"` / `"hawk,9999,7.6"`): the hit
  changes nothing (the end at 10.53 as without it); dead, no event after the countdown's start and
  the ring gone.
* **The blade at the air** (take06; e34, Hawk at (-52.76, 31.02) facing 163.2 with the squad sent
  away: `BF_MAP=e34 BF_CHARACTER=hawk BF_TEST_NO_HOSTILES=1 BF_TEST_GOTO=-52.76,31.02,-52.76,31.02
  BF_TEST_WARP="0.2,me,-52.76,31.02,163.2;0.2,tex,-91.4,-86.8;0.2,brutus,-93.4,-86.8;0.2,flint,-89.4,-86.8"
  BF_TEST_ORDER=all,guard@0.3 BF_TEST_SWEEP=163.2 BF_CAMERA_PITCH=-0.0165
  BF_TRIGGER_FIRE=trigger_letterbox204,USER2,0.1 BF_TEST_ITEM=PwrBld BF_TEST_ITEM_USE=4.0
  BF_BLADE_LOG=1`, `--test`; the USER2 ends e34's opening letterbox, which the goto's skip of the start
  script leaves up): the events at 0.100 / 0.233 / 0.333 / 1.100 / 1.233 / 1.333, five sweeps, the two
  sounds at the extend and the retract; side by side with take06 the blade, its translucent bluish
  plane, the glow and the ribbons' streaks match once the take's ~0.1 s video lag is allowed for, but
  for the light on her (below).
* **Hits** (a frozen Soldier h_e96829a0 1.2 m ahead: `BF_TEST_NPC="0.5,h_e96829a0,enemy,frozen,-53.11,32.17,31,107"
  BF_TEST_NPC_HP=1.0,1,50000 BF_TEST_ITEM_USE=2.0 BF_COMBAT_LOG=1`): behind, 546 + 273 at sweep 3 and
  546 at sweep 4, 1365 in all (take08, take09: the same three, the same bones); in front (bearing -73),
  2 x 109.2 (take10). A real Soldier (no `BF_TEST_NPC_HP`) dies at sweep 3, 0.567 s into the clip
  (take11 0.575 s after the flag), with his death cry; Hawk's kill line refused by the gate (as both
  kills in the takes), his gun dropped with its prompt.
* **Stealthed** (take16; `BF_TEST_SKILL=0.8 BF_TEST_ITEM_USE=4.0 BF_SKILL_LOG=1`): on at 1.73 s (take
  1.737), 2.5 a second, 15.0 for the swing (take 15.4), stealth held; the blade, glow and streaks
  drawn over her invisible body as in take16.
* **LT held and on the run** (take18; `BF_TEST_ITEM_INPUT="4.0:lt:2.0"`; and the goto toward
  (-58.54, 50.16) with `BF_TEST_GO_AT=3.2` and no sweep, LT at 4.0): one swing for the held key (4.13
  to 5.60, none after); on the run the same timeline with her legs running on into e34's door, as
  take18 12.9-14.3.
* **Regressions** (the build before, main c7a0d58, against this one: `tools/capture_diff.py frames`):
  identical frames on the tutorial (150), e05's start (150), sdm_e34 running (120), Hawk stealthed on
  e34 (90), the test map firing (90), e01's opening (90) and Tex stepping his item box on the test
  map (150). Hawk's item box differs from the eighth step on, only in the box (x 962-1043, y 568-660):
  PwrBld where main wrapped to Frag.

### Fits and guesses

* The turn to the button (`TURN_PC` 1.33, `TURN_AI` 3.4 rad/s, `BODY_FOLLOW` 2.5; `MAX_TURN` 1.2 s is
  the spec's bound): fits to the takes' turns; who turns her isn't traced (spec §2.5, Q2).
* The ring's label place (`LABEL_AT`): a fit to take01's pixels. Its second slot 70 units down: a
  guess (no take has two countdowns).
* The glow and its light go at the swing's end: a fit to take06 (the red on the ground back to its
  level between 1.50 and 1.60 s into the clip); the code that takes the attached effect away wasn't
  traced.

### Not in, and what differs

* **The reach is longer than the game's.** The dry runs (spec §3.4, behind and unaware) hit out to
  1.5 m (1 x 546 at 1.4 and 1.5 m) and none at 1.6 or 2.0; the demo hits 2 x 546 out to 2.0 m (none
  at 2.4), and at 0.8 and 1.0 m four and three hits where the game had two. At 1.2 and 1.3 m it
  matches (3 and 2). The casts are the code's reading (FUN_00123850, FUN_000ddd10's length 2.0); a
  forward cast of about 1.3 m would fit every far distance, so the hand node's place, the facing
  vector or what the cast meets differ: a code question.
* **The light on her.** light_silentkill lights her and the objects round her strongly red; in the
  takes the ground and the walls take it and she barely does (take18 13.4-13.7 s: the door stays
  blue). The demo lights every bevy-lit surface with every effect lamp (levels/effect-lights.md); the
  game's spawned light-object (the effect type h_e7af0e22 lists h_09020c30) is gathered for a
  character only with its pair's bit (0x9ed80), which a light-object made by an effect may not have.
  The terrain takes no effect light at all here (#181).
* The glare on the blade's plane (its wrapper's h_e59d69a0) and the bloom of the flare specks.
* Later sweeps on a body already dead (take12, take17: the game's casts hit the corpse).
* The "+300" score popup after a kill (no score system).
* The AI swinging the blade (no goal uses it); a breakable object struck by a cast.
* Her run to the use point stops ~0.5 m past it where take01's stops 0.2 m past, so she has more to
  turn (`MAX_TURN` starts the clip on time).
