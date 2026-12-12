*Part of [skills/](README.md).*

## Hawk's special actions and Tex's disarm (#145)

Besides her Stealth, Hawk has two actions of her own: the **System Bypass**, a special use of a
console or panel (a placement with reticule-action 6, RACT_SPECIAL_USE) that she works through a
countdown, herself or on an order; and the **Power Blade**, a melee item she swings with LT from the
item box's last entry. Tex has one: the **disarm** (special action 3, SA_DISARM) of an armed Sentry
mine, the same special use with the mine as its object. `src/bin/play_special_use.rs` is the special
use; `src/bin/play_power_blade.rs` the blade; `src/bin/play_sentry.rs` makes each armed mine a use
object and the disarmed one a pickup. Around them: the
objects' special fields (`bf/level.rs` `SpecialAction`), the use tracker (`play_usables.rs`), the
prompts (`play_hints.rs` `Prompt::Special`), the order (`play_orders.rs`, `play_routes.rs`), the
events to the triggers (`bf/triggers.rs`: BEFORE_USE_OBJECT 18, ABORT_SPECIAL_USE 48), the item box
(`play_itembox.rs`, `play_inventory.rs`), the melee hit (`play_damage.rs` `ray_parts` and
`Hit::melee`, `arena.rs` `ray_melee`) and the stealth drain (`play_skills.rs` `Stealth`).
Everything comes from default.xbe (the addresses are in the code's comments and in
[code-map/](../code-map/README.md): characters-and-motion, damage-and-combat, ai, hud, levels-and-triggers,
skills-and-stamina, effects-ale, weapons-and-projectiles, other) and the data, checked against the 18
takes in `todo/145-hawk-actions/` (`spec.md`, `leads.md`, `notes.md`), and Tex's against the
tutorial's take20, take21 and take09 (`todo/28-tutorial/`) with `todo/145-tex-disarm/` (`spec.md`,
`answers.md`).

| Key | |
|---|---|
| X held 0.3 s | at a special-use object (a console, a panel, an armed mine): use it (the controlled character with its action), or order the first other living squad member who has it (never Tex to a mine); during the own countdown: cancel it |
| Tab (B) | steps the item box: PwrBld is its last entry, after the last stack (`B x5` from the Sonic grenade in the takes) |
| G (LT) | with PwrBld selected: one swing a press (a held key swings once) |

### The System Bypass

* **The objects** (`bf::level::SpecialAction`, the placement's h_0b8f1337 action, h_ed287bc6 time
  and h_0c3eae3f low variant; a type's default time is its h_ea199c91, 5 on every type; the property
  trigger 0x20b730 sets the same three from its h_06761f1c, h_ea199c91 and h_e8ce605a): e05's console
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
  hold: FUN_000a9910 writes "Cannot use this skill" and "Item in use" into the HUD entry's message
  (+0xe4), but none of FUN_000bcfe0's four callers shows them (todo/145 answers §3), and no take does.
  A line with no glyph ("console is in use.", #17's "cannot pick up") starts its text the glyph's gap
  in (FUN_000ca000 with the empty glyph DAT_004a5ba4: 4 units, `GLYPH_GAP`), as take02's (x 244 of
  1280 against a "Hold" line's 240).
* **The use** (FUN_00121860, then FUN_00120290 a frame): the walk to the object's use point at a
  run until within 0.25 m (FUN_00120b60; given up after 5 s, or 0.9 s without moving); at the
  arrival she's put on the point (0x1158f0 -> FUN_001154b0, her move zeroed, FUN_0011e570), and her
  run's own motion carries her on a little as it eases out (the demo's root motion: 0.49 m, take01's
  ~0.3 m past the point). From the use's start her **aim** turns to its point (FUN_0011caa0
  0x11d0e6-0x11d6fc: the walk's point, then the button, FUN_00120ad0): half the angle left a game
  frame, at most her type's turn-rate (h_1182c05d, Hawk 90 degrees a second), and nothing under
  0.05 rad/s; an AI's view turns char+0x7ec times that (200 / the turn-rate in degrees, 2.22 for
  Hawk). The view is the aim, so the camera swings round to the console by itself (take01 2.9-5.8 s).
  Standing, her body follows the aim (FUN_00119fa0: under a player once it's more than 35 degrees
  off, at twice the greater of the turn-rate and the aim's rate, four times with the aim behind her,
  until within 10 degrees; an AI past 10 degrees at its turn-rate; each step slowed in the last
  degrees, 0x11d7fb), and goes on turning to its last request through the start clip, as the takes'
  bodies do. The facing test (FUN_001209c0 on FUN_001209f0) is on the aim: within 0.025 rad of the
  button, BEFORE_USE_OBJECT (18) to the object's listeners (0x1207c4), and once the wait (+0x628,
  0.25 s from the use's start) is out, no overlay plays and she's free (FUN_00117210), the start clip
  (her skill's +0x8c, 0x13d230: MT 37 `bypass_start`, 1.667 s,
  the gun stowed at its drop_weapon), at its special_action_start event (0x118d51) the countdown in
  `bypass_idle_hi` for the object's time, at 0 USE_OBJECT (14) to the listeners (0x122800) and the end
  clip `bypass_stop` (the gun back at its grab). The object stays usable.
* **The cancel** (FUN_00122870): X held 0.3 s while the countdown runs (the player controller's use
  branch, 0x134236): ABORT_SPECIAL_USE (48) and the same end clip, the gun back. Not before the
  countdown (take05), not by the one who ordered it (take13).
* **The order** (FUN_000a9710 without the action): GOAL_SPECIAL (25) on the member's brain (start
  0x29e50: a route to the valid world point nearest the object; update FUN_00029f90: walked at the
  dash to within 2 m), then the same use; the goal ends with her countdown (a goal for another
  object, an order given meanwhile, stays). The orderer's line (ec753edd for a bypass) goes through
  the chatter gate. The end clip gives her gun back at the grab of the clip of her gun's stance:
  0.90 s for a w1 gun (her Confed LZR-10), 1.17 s for a w2 (the L-Shot-50 the takes' Hawk holds: e05's
  opening switches her to it at 9.86 s, below).
* **The ring** (the widget FUN_000c7660, drawn by FUN_000c7b30): for up to two living characters
  whose countdown runs, the base ring h_05626ad2 and the lit segments of h_079bdeb6 over it, 64 x 64
  at (52, 219), the action word above; in every view (take02: Tex's). It's up through the
  countdown's last frame (the end's), its fill as the frame before.
* **Hits and death** (take14, take15): a hit changes nothing; dead, the use freezes (no event, no
  end clip, the ring gone with the living test).
* **During the use** the character's input is the use's (the player controller's use branch takes
  the frame, 0x134236, to its tail 0x1350a7; the script owns the move, 0x11e620): the walk's move, and
  nothing else but X's cancel: no fire, aim, jump, crouch, weapon switch, reload (an R pressed is
  dropped; one asked for before waits for the end, play_ammo.rs) or item. A grenade being charged
  when the use starts isn't thrown (the branch skips the grenade section): the demo lets the charge
  go, its meter fading as for any charge that ends unthrown. The squad switch (the d-pad, 0xc7e20,
  FUN_000c8470; 1-4 in the demo) tests no use: control passes, and the use runs on to its end under
  the AI, the ring in the new view (the demo's; unfilmed, spec E11).
* **The events** are queued on the character (`Player::special_events`) where the use posts them and
  sent to the object's listeners after the characters' step (`send`): one posted on a frame the use
  is given up still goes out.
* **What the events do**: on e05 the USE_OBJECT reaches the turret-trigger h_fceb51ee, whose
  OPERATE gives the player the turret when the use's character is the one the player controls
  (take01: the view cuts to the turret's the frame after the countdown's end;
  [play/turrets.md](../play/turrets.md) "Turrets 2", #476). An ordered Hawk's gives nobody
  anything (take13): Tex's view stays.
* **The schedule.** The use's sender and ring and the blade's systems run in `SpecialUpdate`
  (play_special_use.rs), a schedule of their own right after `Update`: added to `Update`, any new
  system reorders the others there (bevy sorts the graph anew), which moved main's chatter hit
  reactions a tick in the tester's fight scene; in their own schedule `Update` keeps main's order,
  frame for frame (`BF_SCHEDULE_DUMP`, [testtools/captures.md](../testtools/captures.md)). Tex's
  disarm adds two there, chained after `send`: `play_sentry.rs` `take_disarmed` and `disarm` (below).
* **The clips' joins.** The start clip fades in from the stance over the MOTION's 0.2 s; the loop
  and the end clip start where the clip before ended, with no fade (`posed`), and take their whole
  weight from their first frame (`overlay_weight`). Before Tex's half a fade of 0 gave a clip none
  at exactly 0 s, so the body showed its stance for that one frame at the loop's and the end clip's
  start: hardly seen on Hawk at her console, Tex up off his kneel for a frame at both.

### Tex's disarm

* **The objects** (`play_sentry.rs` `object`, `special_use::Object::mine`): every armed Sentry. The
  Sentry set's per-frame 0x147620 writes an armed one's +0x79 = 6 (RACT_SPECIAL_USE), +0x110 = 3
  (SA_DISARM), +0x114 = 5.0 and the low bit (+0x71 bit 6) at its first armed frame, whatever its
  placement's h_0b8f1337, h_ed287bc6 and h_0c3eae3f say: the levels' 86, on 16 levels, are 5 s
  disarms, " (Moderate)" (the list is in [grenades/sentry.md](../grenades/sentry.md); answers §1.4
  has 36 of them). The on-placed FUN_00147570 writes the same with 2.0 s,
  " (Easy)", on one a character sets down (`PLACED_TIME`); the levels' never run it (their placement
  handler 0x14a0a0 calls the set's +0x10, a `ret 4`). Not one still flying, nor one set off. The
  Sentry's model h_075885e5 has no use point or button: everything is measured to its node.
* **Who** (FUN_00121f10 and Tex's skill, vtable 0x39d058): Tex alone has action 3 (his
  `<combat-skill>` "3"). His +0x94 (0x13d8f0) refuses a mine whose owner is in his squad, one the squad
  set down: a red ring and no prompt. His +0x80 (0x13d8d0) refuses any item's disarm on an order, so
  FUN_00121f40 never finds him for a mine: another member controlled sees a red ring and no prompt,
  never "order Tex to disarm" (todo/145-tex-disarm answers Q1.5).
* **The prompt** (the use tracker FUN_000bf2f0 and 0xbf110: `play_usables.rs` `target`,
  `mine_in_front`, `mine_seen`): the mines are candidates beside the panels and consoles. The node
  within 1.7 m up or down of the character's and 2.5 m across (x 0.7 for the current target, so it's
  kept to 3.57 m), the aim's flat heading against the flat way to it at least 0.5 (no looser dot for
  the current one), and a clear line from the mine to the character; the best dot wins, a usable on a
  tie. "Hold [X] to disarm  (Moderate)." with the blue ring on the mine (take20 73.2-83.4 s); nothing
  from the use's start to the countdown; "Hold [X] to cancel disarm." through it.
* **The use** is the bypass's (above), with the mine's node as its point and its button, the walk's
  radius 1.0 m (FUN_00120b60: no h_ee389721 on the model), at a run, and no snap at the arrival
  (FUN_0015a440: only an object with h_ee389721 puts its user on its point): he stops where his run
  eases out. The start is Tex's skill's +0x8c (0x13d930): MT 39 `disarm_lo_start` (1.167 s) on the
  low bit, which every armed mine has (MT 38's `disarm_hi_*` otherwise: no mine plays them). The gun
  is stowed at its drop_weapon (0.40 s: the two-gun weapon box), the countdown runs from its
  special_action_start (1.13 s) in `Sc_w_disarm_lo_idle` (1.367 s, looped), and the end clip
  `disarm_lo_stop` (1.2 s) gives the gun back at its e094eb7b (0.70 s: 0x1185c6 in FUN_00117660 draws
  the slot that was in hand again; the event's name isn't recovered). The cancel is the bypass's.
* **The end** (0x122800 -> the mine's +0x138, 0x14a3e0): FUN_0014a170 disarms it (the armed bit off,
  RACT 2: a pickup lying there), then FUN_00158140 plays its type's use sound at it (h_153f90c9,
  through FUN_00157fe0, played at once: h_e2bdaee8 on the Sentry types h_e5f1f063 and h_ecfe0d8c,
  none on h_f73de83d) and sends USE_OBJECT (14) to its listeners. No DESTROYED. The use's step
  queues the mine on `Player::disarmed`; `play_sentry.rs` `disarm` makes it a lying Sentry
  (`Disarmed`) and drops it from the level's placed mines.
* **The pickup** (FUN_0011c170's walk-over, `take_disarmed`): he stands within its 1.34 m, so it's
  taken the frame after: its pickup-amount (1) onto the squad's Sentry stack (stack-limit 10), the
  pickup sound h_e4097f62, "Sentry" in the pickup feed, PICKUP_OBJECT (15) to its listeners, and it's
  gone. The item box has it as "Sentry", NEW with no count at 1 (take20 111-123 s). A full stack takes
  none: "Sentry (full)" in red for the player, and it stays.
* **On the tutorial** (the three mines' listeners): the USE_OBJECT sets the two waypoints h_16ce3926
  and h_1fc909b0's world points valid; the PICKUP_OBJECT goes through router446 to "Use Sentry Bombs
  to mine an area." (h_ed9ec476), the input h_e0635994, trigger_timer436 (10 s, then the clear
  message h_f2ab339d) and plate84. calculator471 (router470) counts DESTROYED only: disarms don't
  count toward disabling plate158 and clearing "Move closer to a mine." (answers Q7).
* **While he's at it** the mine can't go off: the user of a mine is its friend (FUN_00146e00's
  slot 4, 0x1474f0; [grenades/sentry.md](../grenades/sentry.md)), from his use's start through the
  frame his countdown ends (`play_sentry.rs` `disarming`: in that frame the mine waits on
  `Player::disarmed` for `disarm`, where the game's is already unarmed). If it goes anyway (a shot,
  `special_use::lost`): in the countdown, the end clip and no event (FUN_0011a840's tail, 0x11aa06:
  no object for 0x122800 to call); in the start clip the same, inferred (below); before it, the use
  is given up.
* **His berserk**: his skill's +0x9c (0x13b980) says no while it's on, and the use update's first test
  then drops the use (0x1202b4 -> 0x12035f; #647's rule for a weapon pickup, [the-toggle.md](the-toggle.md)):
  a disarm held in berserk ends in its first frame. The berserk can't come on during one
  (`skills::use_in_progress`).
* **Nobody else** disarms: the AI has no goal that does, and nobody can order it.

### The Power Blade

* **The item** (`carried`): Hawk's skill's +0x134 (0x13cef0) names the PwrBld h_f6b07f87; her
  +0x5c (0x13d2b0) keeps one in her skill holder (FUN_0014cc90 at 0x13014f). The item box offers it after the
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
  the model's clip played back, FUN_000cdcb0 mode 3, the world's object-animation queue; the ribbons
  taken, FUN_00117620); 1.333 put away (0x118667): the item leaves the world and its attached effect,
  the glow and its light, stops (FUN_001586a0 -> FUN_0015a1d0).
* **The sweeps** (0x123740; the timer below): while the bit is on, a sweep each game frame its timer
  is out. At the console's pace there are five, at 0.233, 0.333, 0.567, 0.800 and 1.033 s of the
  clip: the game frames 7, 10, 17, 24 and 31, before the bit goes off at 1.100. The demo's frame takes
  each one its frame holds, the hand and the aim taken between the frame before and this one at the
  sweep's own time (`Swing::tick`, `sweep`). Each is FUN_00123850's
  five casts from the "L Hand" node (0x12fc5d) along the aim's flat forward (0x10fbf0: char+0x5bc's
  third column, the view, not her body's facing; todo/145 answers §1): 2.0 m forward from 0.4 m
  behind the hand, 0.6 m to each side, 1.2 m on the two forward diagonals. Each cast that
  meets a character deals FUN_00123430's hit: the weapon's 78 x 0.2 x the struck part's factor, x5
  from behind (the victim's facing against the way to her under -0.4), x0.3 on her own squad, x5 on
  a victim that hasn't identified her (FUN_0010fe20; a stealthed Hawk is always forgotten), then the
  difficulty (x1.4 STANDARD) and POWERBLADE (11). Behind and unaware: 546 on the torso, 273 on a
  limb; in front: 109.2.
* **The look** (`blade_look`): the blade's model on the left hand with its moving segments, its plane
  drawn as the self-lit shader draws it (h_f978ce72: texture h_173b5f89 x colour 1 1 1 at alpha 0.5,
  unlit, two-sided; `self_lit_material`, the blend from `level_scene::self_lit_blend`, FUN_0008fd20's
  reading), the glow (ALE h_ee0da9c0) and its light (light_silentkill) from the extend, the ribbons
  (`silentribbon`, `silentribbon#1`) at the blade's two tips, left in the world behind it, drawn at a
  quarter of their data's width (`RIBBON_WIDTH`, a fit). The glow makes particles to the put-away;
  its effect and its light go at the swing's end.
* **The light** (light_silentkill, the item's effect h_e7af0e22 with the glow, its light-object of
  type h_09020c30, a point light): its one particle (InitialParticles 1, a life of 2.229 s) is born
  1.21 m along the effect's -z ((0, -0.0015, -1.2117), the effect's frame the blade's) and stays
  there; the lamp is that particle's Color, (0.910, 0.255, 0.090) easing to 0 over its whole life,
  and its Size as the range, 0 to 5.40 m at 0.41 s and back to 0 (ale_fx.rs `EffectLamps`). The 0.4
  s of spec §3.3 is the emitter node's life, not the light's fade. Checked in the demo: born 1.21 m
  from the effect's place (0.9 m behind Hawk, 0.6 m over her hand), a life of 2.23 s, the lamp's red
  0.80 linear at the start (`BF_ALE_DUMP=light_silentkill`, `BF_LINK_LOG=1 BF_LINK_AT=-52.76,31.02`).
* **First person** (#465's view, the demo's own): the glow and the ribbons of the character seen from
  its eyes aren't drawn (`fx_hidden`; the demo's choice: the swing brings the blade past the eyes and
  they filled the picture); its light still lights.
* **Stealth** (`play_skills.rs`): her drain x5 while the blade is in the hand (FUN_0013d030's fmul at
  0x13d07e), no item cost for the use (0x13d340); she stays stealthed.
* **Silence**: the melee path posts no hearing event (leads §3.6). A kill makes the victim's death
  cry and tells its friends as any death; her kill lines go through the chatter gate.
* **One overlay at a time**: while a swing runs the reload, the weapon switch, a throw, the item uses
  (medkit, vision items, the Black button's), a weapon pickup, a skill's toggle and a special use
  wait (`free_to_act`, `overlay_free` and the gates beside them).

#### The sweep timer, and the takes' frame times

The timer, from 0x123740's disassembly:
* **The test comes before the count.** It runs `fcomp` against 0.0 ([0x3a4f88]) and `test ah,
  0x41`, and sweeps at 0 or under (0x12375d-0x12376e).
* **A sweep reloads exactly 0.2** ([0x3c0600]), with nothing of the frame carried
  (0x123783-0x12378b).
* **Otherwise the timer takes the character update's dt off** (0x123793-0x12379d; the dt is
  FUN_0011caa0's, pushed at 0x11cee8). A frame that sweeps doesn't count.
* **The events.** The extend (0.233) and the second set (0.333) set the bit and the timer to 0
  (0x118970 -> 0x1181f3 / 0x118200; 0x11810f / 0x11811d, with the handler's EBX 0 from 0x117670),
  so each sweeps in its own frame. The event at 1.100 clears the bit and the timer (0x11881c /
  0x11882a).

In single play the dt is the frame's measured time (FUN_00068d20), so the sweeps' place in the clip
follows the frame rate. The takes' sweeps, by the game's own clock (`clk`, ms after the swing-start
hook 0x123340; notes.md). The last column is the first sweep's time over its seven frames:

| Take | Sweep 1 | 2 | 3 | 4 | 5 | Mean frame to sweep 1 |
|---|---|---|---|---|---|---|
| take07, swing 1 (no target) | 234 | 334 | 558 | 774 | 999 | 33.4 ms |
| take07, swing 2 | 234 | 334 | 552 | 787 | 1017 | 33.4 ms |
| take08 (behind, 1.2 m) | 254 | 354 | 598 | 845 | (not hooked) | 36.3 ms |
| take10 (in front, 1.2 m) | 263 | 363 | 611 | 838 | (not hooked) | 37.6 ms |
| take12 (the kill) | 260 | 360 | 589 | 851 | (not hooked) | 37.1 ms |

take07 ran with breakpoints on (notes.md), and its third to fifth sweeps come 9-35 ms before the
console pace's.

The same timer with the demo's casts, at three frame times (a scratch build of fix round 1):

| Frame time | Sweeps (clip s) | Behind, 1.2 m | In front, 1.2 m |
|---|---|---|---|
| 1001/30000 s (the console's NTSC pace; the demo's count) | 0.234, 0.334, 0.567, 0.801, 1.034 | 273 / 546 / 273 | 54.6 / 109.2 / 54.6 |
| exactly 1/30 s in f32, no slack | 0.233, 0.333, 0.600, 0.867 (four) | 546 + 273 / 546 | 2 x 109.2 |
| 35 ms (the hit takes') | 0.245, 0.350, 0.595, 0.840, 1.085 | 546 + 273 / 546 | 2 x 109.2 |

The demo keeps the console's pace, the game's code at its steady rate. Its game frames are exactly
1/30 s, where six f32 steps leave +7.45e-9 of the 0.2: an artefact of that value, which with no slack
puts each sweep on the eighth frame and leaves four sweeps. So its test takes a slack of 1e-4
(`TIMER_SLACK`) to count seven frames as the console does, at 0.233, 0.333, 0.567, 0.800 and 1.033
(take07's within about a frame, 34 ms at most). The 35 ms row has the hit takes' times (take08's
within ~10 ms) and their hits exactly, which confirms the timer: take08 and take10 ran slow in xemu
(~28 fps).

### Test hooks

* `BF_SPECIAL_LOG=1`: each special use's phases (the walk, the arrival, the turn, the start clip, the
  gun stowed and back, the countdown, the end), its events to the object's listeners, the cancel,
  and the order's goal. `=2` also prints each frame of the walk and the turn: the aim, how far it is
  off its point, its rate, the body's yaw and the body's request.
* `BF_TEST_USE=<s>,<hold s>[;...]` (play_usables.rs) holds X: the use, the order and the cancel.
* `BF_DOOR_LOG=1` (play_usables.rs) prints the use tracker's target as it changes, a mine's too
  ("use target mine <entity> h_<name> ("Sentry") at ..., dot ..."), and what each hold did.
* `BF_SENTRY_LOG=1` (play_sentry.rs): the level's mines as they're set down, each disarm (with its
  use sound) and each disarmed mine taken (who, how many, the stack after), beside the mines'
  checks ([grenades/sentry.md](../grenades/sentry.md)).
* `BF_TEST_SKILL=<s>` toggles the controlled character's skill: Tex's berserk on, his disarm is
  dropped in its first frame.
* `BF_TEST_ITEM=PwrBld` selects the blade in the item box (as for any item).
* `BF_TEST_ITEM_USE=<s>[,<s>...]` presses LT for a frame at each time;
  `BF_TEST_ITEM_INPUT="<s>:lt:<hold s>"` holds it ([play/item-box-and-item-list.md](../play/item-box-and-item-list.md)).
* `BF_BLADE_LOG=1`: each swing's start, its clip events, its sweeps (the clip time, the hand and the
  aim) and each cast (what it met, at what distance, behind / own squad / unaware and the factor);
  `BF_COMBAT_LOG=1` each hit's factors.
* `BF_SCHEDULE_DUMP=1` (play_determinism.rs) prints the order each schedule runs its systems in;
  [testtools/captures.md](../testtools/captures.md).
* `BF_TEST_WARP`'s sixth value, a height ([nav/test-hooks.md](../nav/test-hooks.md)): puts the
  character on the first floor under it (e05's console platform).

### Checked

`BF_MUTE=1 BF_BACKGROUND=1`, fixed-step captures; scratchpad t145dev (round 1: `r1/`, `reg/`).

* **Her own bypass** (take01; `BF_MAP=e05 BF_CHARACTER=hawk BF_TEST_NO_HOSTILES=1 BF_TEST_SWITCH=0.2
  BF_TEST_GOTO=-43.40,-63.30,-41.748,-61.391,30.5 BF_TEST_GO_AT=99 BF_TEST_USE=2.0,0.6
  BF_SPECIAL_LOG=1 BF_TRIGGER_LOG=1`). The take's times are in brackets:
  * the use at 2.27 s (2.36);
  * at the point 2.67 (2.86), put on it 0.02 m off, the aim 1.20 rad off the button;
  * the aim on the button and the start clip at 4.00 (4.06), her body still 0.58 rad round;
  * the gun stowed 4.47 (4.46) and the countdown 5.67 (5.77);
  * its end and USE_OBJECT 10.73 (10.78), the gun back 11.93 (11.99) and free 12.40 (12.49).

  From the clip on the demo is within 0.1 s; the round before was 0.25-0.3 s early with the fitted
  turn. BEFORE_USE_OBJECT reaches trigger_router415 and 506 at the clip's start, as take13's hook
  found. The prompts and the ring match take01 at 5.80 s, and the ring is up through the end's frame.
* **Cancel and retry** (take04; the same with `BF_TEST_USE="2.0,0.6;7.4,0.6;12.5,0.6"`):
  * the cancel at 7.80 (take 7.85) with ABORT_SPECIAL_USE;
  * the gun back 8.93 (8.95) and free 9.40 (9.55);
  * the retry's countdown 15.60 (15.67) and its end 20.67 (20.69), a full 5 s.
* **The order** (take02 / take13; `BF_CHARACTER=tex`, the same goto, `BF_TEST_WARP="2,hawk,-44.4,-55.3,,30.5"
  BF_TEST_USE="3.0,0.6;11.4,0.6"`):
  * GOAL_SPECIAL at 3.33 and the route's end 5.60;
  * at the point 6.00 (2.67 s after the order; take13 2.7);
  * the clip 6.27 and the countdown 7.93;
  * its end 13.00, with the goal back to the mode's.

  From the order to the clip is 2.9 s (take13 3.3). From the arrival to the clip is 0.27 s, against
  0.59-0.61 s in take02 and take13: her AI aim turns 2.22 times as fast and had tracked the walk to
  within 0.19 rad. Tex's prompt reads "Hold [X] to order Hawk to bypass  (Moderate).", then "console is
  in use." at x 245 (take02 244). His view shows her ring, and the second X changes nothing. Her gun
  comes back 1.20 s into the end clip, as in take02 and take13, because her gun is the L-Shot-50, a w2
  gun (#470). Her inventory is the level's placement (Confed LZR-10, L-Shot-50, slot 1 in hand at the
  start), and e05's opening script (`e05_start`) sends hawk_1 a code 100, CT_TOGGLE_WEAPON, at 9.86 s
  (`BF_SCRIPT_LOG=1`): a switch to her other gun, which the takes' snapshots (taken after it) hold.
  `BF_TEST_GOTO` skips that start script, so a run with it leaves her slot 1, the LZR-10, and the gun
  comes back 0.93 s in. Two ways to the take's gun:
  * the recipe above with `BF_START_WEAPON=1` (every character starts with its second gun; Tex's
    doesn't enter the order), which gives 1.200 s (`the gun back in hand (1.200 s into the end clip,
    Sc_w2_)`), with the order at 3.33 s, her route's end 5.80, the clip 6.47, the gun stowed 0.433 s into
    it (the take's w2 0.43; the LZR-10's is 0.533), the countdown 8.13 and the end 13.20;
  * a real start, past the opening (it frees the squad at 16.6 s):
    `BF_MAP=e05 BF_CHARACTER=tex BF_TEST_NO_HOSTILES=1 BF_TEST_WARP="18,me,-43.4,-63.3,220.8,30.5;18,hawk,-44.4,-55.3,,30.5"
    BF_TEST_USE="21.0,0.6" BF_SPECIAL_LOG=1`: the order at 21.27 s, her route's end 25.07, the clip 25.67, the
    countdown 27.33, the end 32.40 and the gun back at 33.60, 1.200 s in, `Sc_w2_`.

  Two more runs checked the L-Shot-50's time:
  * Tex ordering a Hawk who started under the player's control, with the player's L-Shot-50
    (`BF_TEST_SELECT=3,1.4`, the order at 3.4 s);
  * Hawk handing control to Tex mid-countdown (`BF_TEST_SELECT=3,7.0`). Her use ran on to its end
    under the AI, on her own run's times.
* **During the use** (the own recipe):
  * with `BF_TEST_THROW=1.6,2.0`, the charge started before the use is let go: no throw, and the
    count stays (without the use the Frag leaves at 4.27);
  * with `BF_TEST_TRIGGER=1.3-1.4 BF_TEST_RELOAD=6.5`, the R in the countdown is dropped (without the
    use she reloads at 3.13).
* **A hit and a death** (take14, take15; `BF_TEST_HURT="hawk,30,7.6"` / `"hawk,9999,7.6"`): the hit
  changes nothing (the end at 10.73, as without it). Dead, no event after the countdown's start and
  the ring gone (`r1/use_hit_death.png`).
* **The blade at the air** (take06; e34, Hawk at (-52.76, 31.02) facing 163.2 with the squad sent
  away: `BF_MAP=e34 BF_CHARACTER=hawk BF_TEST_NO_HOSTILES=1 BF_TEST_GOTO=-52.76,31.02,-52.76,31.02
  BF_TEST_WARP="0.2,me,-52.76,31.02,163.2;0.2,tex,-91.4,-86.8;0.2,brutus,-93.4,-86.8;0.2,flint,-89.4,-86.8"
  BF_TEST_ORDER=all,guard@0.3 BF_TEST_SWEEP=163.2 BF_CAMERA_PITCH=-0.0165
  BF_TRIGGER_FIRE=trigger_letterbox204,USER2,0.1 BF_TEST_ITEM=PwrBld BF_TEST_ITEM_USE=4.0
  BF_BLADE_LOG=1`, `--test`; the USER2 ends e34's opening letterbox, which the goto's skip of the start
  script leaves up):
  * the events at 0.100 / 0.233 / 0.333 / 1.100 / 1.233 / 1.333, and the two sounds at the extend and
    the retract;
  * the five sweeps at clip 0.233, 0.333, 0.567, 0.800 and 1.033, along the aim;
  * side by side with take06, the blade, its translucent bluish plane, the glow and the ribbons'
    streaks match once the take's ~0.1 s video lag is allowed for, but for the light on her (below);
  * the glow made to the put-away leaves a trail of puffs from the retract's place up to her hip,
    which take06 shows at 7.43-7.63 s (`r1/glow_putaway_take06.png`). The round before stopped it at
    the retract.
* **Hits** (a frozen Soldier h_e96829a0 1.2 m ahead: `BF_TEST_NPC="0.5,h_e96829a0,enemy,frozen,-53.11,32.17,31,107"
  BF_TEST_NPC_HP=1.0,1,50000 BF_TEST_ITEM_USE=2.0 BF_COMBAT_LOG=1`):
  * behind: 273 (his L forearm) at sweep 3, 546 (the torso, Spine2) at sweep 4 and 273 (the L
    forearm) at sweep 5, 1092 in all. take08 and take09 have 546 + 273 at sweep 3 and 546 at sweep 4,
    1365 in all;
  * in front (bearing -73): 54.6 (the R forearm), 109.2 (the torso) and 54.6, where take10 has
    2 x 109.2;
  * the takes' hits differ because those takes ran slower in xemu (the sweep timer, above): the same
    timer at their ~35 ms frames gives their hits exactly (its 35 ms row);
  * a real Soldier (no `BF_TEST_NPC_HP`) dies at sweep 3, 0.567 s into the clip (take11 0.575 s after
    the flag). Round 0 also checked his death cry, Hawk's kill line refused by the gate (as both kills
    in the takes were) and his gun dropped with its prompt.
* **Stealthed** (take16; `BF_TEST_SKILL=0.8 BF_TEST_ITEM_USE=4.0 BF_SKILL_LOG=1`; round 0): on at
  1.73 s (take 1.737), 2.5 a second, 15.0 for the swing (take 15.4), and the stealth held. The blade,
  the glow and the streaks are drawn over her invisible body, as in take16.
* **LT held and on the run** (take18; round 0; `BF_TEST_ITEM_INPUT="4.0:lt:2.0"`; and the goto toward
  (-58.54, 50.16) with `BF_TEST_GO_AT=3.2` and no sweep, LT at 4.0): one swing for the held key (4.13
  to 5.60, none after). On the run the timeline is the same, with her legs running on into e34's door,
  as in take18 12.9-14.3.
* **First person** (`BF_TEST_FIRST_PERSON=1.0` with the blade recipe): no glow or ribbon in the view.
  Her forearm still crosses it mid-swing (below).
* **Regressions** (`tools/capture_diff.py frames` against main c7a0d58,
  `bf_main/bf_play_c7a0d58.exe`, the tester's scenes): 0 frames differ in each of these:
  * Tex, Flint and Brutus stepping their item boxes on e34 (150 each);
  * a death and its hand-over (200), a squad select (180) and e05's opening cutscene (300);
  * the tester's e34 fight, two Shrike Soldiers with Hawk firing 1-6 s (150), the same chatter log as
    main's; the same fight in first person (150);
  * a throw (120), Hawk stealthed (120), a reload and a weapon switch (150), a medkit (150), a hurt (60);
  * a weapon swap at a gun on the ground (150) and the tutorial's first panel (150).

  The fight and the item boxes were run again on the final build (the sweep timer's slack), 0 frames
  differ and the same 35 chatter lines; the timer runs only in a swing, which no other scene has.

  The round before, the fight's every chatter hit reaction came a game frame late (the schedule,
  above).
* **Tex's disarm** (take20, take21, take09; scratchpad t145dev). The spec's run D: `BF_MAP=tutorial
  BF_TEST_GOTO=92.61,-68.8,92.61,-71.52 BF_TEST_WALK=1 BF_TEST_GO_AT=1.0 BF_TEST_USE=5.0,8.0
  BF_SENTRY_LOG=1 BF_SPECIAL_LOG=1 BF_TRIGGER_LOG=1 BF_DOOR_LOG=1 BF_SOUND_LOG=1`, 375 frames (a
  capture's frame n is the log's (n + 1) / 15 s):
  * mine h_0f4c4c41 the use target at 1.40 s (dot 1.00), "Hold [X] to disarm  (Moderate)." and the
    blue ring on it, as take20 82.9 s;
  * the use at 5.33; Tex stood 0.88 m off its node, inside the 1.0 m: no run, at the point at once
    ("no use point: stays"), BEFORE_USE_OBJECT to its four listeners;
  * the start clip (MT 39) at 5.60, the gun stowed at 6.00 with both guns in the weapon box, the
    countdown at 6.73 with the ring, its `disarm` label and "Hold [X] to cancel disarm.";
  * the end at 11.87: USE_OBJECT (the two waypoints' points set valid) and h_e2bdaee8 at the mine;
    taken at 11.93: 1 Sentry (the stack 1), PICKUP_OBJECT through router446 ("Use Sentry Bombs to
    mine an area." drawn from 12.27, timer436 started; its pulse at 21.93 runs h_f2ab339d and the
    line is gone from 22.00), "Sentry" under him, h_e4097f62; the gun back
    at 12.60 (0.733 s into the end clip) and free at 13.07. No DESTROYED;
  * side by side with take20 82.9-92.0 s (aligned on the start clip): the poses through the kneel,
    the countdown and the stand-up, the weapon box at the stow and the gun's return, the ring and
    the lines, the target ring's zoom-out at the end. The take's stand-up starts about 0.1 s later,
    within its video's lag;
  * from the press: the clip 0.60 s (the takes 0.62-0.83), the ring 1.73 s (1.91-2.15), the end
    6.87 s (7.16-7.31): the takes' Tex ran first (below, "Where a mine lies").
* From 1.48 m (`BF_TEST_GOTO=92.61,-68.8,92.61,-70.9 BF_TEST_GOTO_LOOK_UNTIL=4.0`): the run, 0.20
  s, to 0.90 m off; the clip at 5.60 and the end at 11.87 as from 0.88 m (the use's 0.25 s wait
  covers the run). Keep `BF_TEST_GOTO_LOOK_UNTIL`: the run leaves him a few centimetres from the
  goto's goal, and without it the goto turns the camera to the goal again once the use lets go, by
  then behind him: the view turns 180° at 12.00 s (round 2, t145dev lookE.png; the timings are the
  same either way).
* The cancel and a retry (`BF_TEST_USE="5.0,0.6;9.0,0.6;14.0,0.6"`): the cancel at 9.40 with
  ABORT_SPECIAL_USE to the listeners, the gun back 10.07 and free 10.53, the mine left armed; the
  retry's countdown at 15.73 and its end at 20.87, a full 5 s, and the pickup. A carried hold
  (`BF_TEST_USE=5.0,12.0`): no cancel, the end at 11.87.
* The item box after the disarm (`BF_TEST_NEXT_GRENADE=14.0,16.0,18.0`): Frag 3, Gas NEW 2,
  Sentry NEW with no count, Frag 3, as take20 111-123 s. With one carried (`BF_TEST_INV=Sentry:1`)
  the disarm makes the stack 2 and the box shows "2"; with ten (`BF_TEST_INV=Sentry:10`) "Sentry
  (full)" in red under him from 12.07, no PICKUP_OBJECT, and the disarmed mine stays (unfilmed).
* His berserk (`BF_TEST_SKILL=3.0`, on at 3.67 s): the hold at 5.33 starts the use and it's dropped
  at 5.40, "the skill's +0x9c says no".
* e34 and e40, the Sentry h_f73de83d (`BF_CHARACTER=tex BF_TEST_NO_HOSTILES=1
  BF_TEST_WALK=1 BF_TEST_GO_AT=1.0 BF_TEST_USE=4.0,8.0`; e34 `BF_TEST_GOTO=-21.45,73.9,-21.45,71.9`
  with `BF_TRIGGER_FIRE=trigger_letterbox204,USER2,0.1`, e40 `BF_TEST_GOTO=19.42,28.6,19.42,26.6`):
  the prompt, the countdown from 5.73, the end at 10.87 with no use sound, the Sentry taken at 10.93
  (the stack 1) with h_e4097f62.
* A follower within the 3 m at the countdown's end (the review's case, round 2): e40 as above with
  `BF_TEST_USE=3.8,8.0 BF_TEST_WARP=6.0,brutus,21.42,26.12 BF_TEST_ORDER=brutus,move,21.42,26.12@6.2
  BF_SENTRY_LOG=1 BF_SPECIAL_LOG=1 BF_ORDER_LOG=1`, 180 frames: Brutus stands 2 m east of the mine
  from 6.27 s, and the countdown ends at 10.67, a frame the mine checks on. The round-1 build (145a)
  let the mine go off there ("goes off" at 10.67, the blast drawn at 10.73 and Tex's damage tint at
  10.93, no Sentry taken); this one says "stays", disarms it at 10.67 and takes it at 10.73 (`disarming`
  keeps its user a friend through the end frame; unit test `sentry::tests`). Without the warp
  Brutus starts 140 m off and never comes near: on the round-1 build the presses 3.8-4.13 (the end
  at 10.67-10.93) set nothing off.
* The squad's own (spec D18): on m03_a (`BF_NO_SQUAD=1 BF_TEST_GOTO=-185.7,-39.1,-185.7,-30
  BF_TEST_STRAFE=0,-1 BF_TEST_GO_AT=1.8 BF_TEST_WALK=1 BF_TEST_GRENADE_TYPE=Sentry
  BF_TEST_THROW=1.0,0.1 BF_TEST_USE=3.0,0.6`) the mine Tex set down is his target with a red ring
  and no prompt, and the hold does nothing ("held: Nobody"); Brutus on e34 with the squad at the
  one he set down (`BF_CHARACTER=brutus`, the same hooks at (-52.76, 31.02)): the same, no order.
* **Regressions** (`tools/capture_diff.py frames` against main 829b89d, `bf_main/bf_play_829b89d.exe`;
  the logs compared line by line):
  * Hawk's bypass on e05 (the recipe above, 200 frames) and Tex ordering her (210): 3 frames differ in
    each, the loop's first, a loop wrap that fell on 0 s and the end clip's first, where main drew
    her stance for a frame (hands on her hips) and this branch her clip (the clips' joins, above).
    The logs are the same;
  * the blade at the air on e34 (120), the Sentry's trigger distance on the test map (120, the
    `BF_TEST_HOSTILE=flint,4,0,0.5` run of grenades/sentry.md; its log the same but for the mine's
    entity id, 125v6 here, 123v6 on main) and the tutorial's panels (150): 0;
  * the spec's runs A and B on the tutorial (240 each, walking onto mine 1 and past it): 26 and 23
    frames differ, all the disarm's prompt and blue ring from 2.5 m across (take20 143.8 s has it), the
    set-off the same (12.73 s at 0.04 m across) and the same logs;
  * round 2 (main 2909fad merged in, the end-frame fix), against main 2909fad
    (`bf_main/bf_play_2909fad.exe`): the bypass and the order the same 3 frames each (the first 84 and
    118), the blade 0, the logs the same; run D 0 of 375 against round 1's build with the same log
    (the fix touches only the end frame's check), and 354 of 375 against main from frame 21, the
    disarm's prompt at 1.40 s on (main has no disarm).

### Fits and guesses

* The ring's label place (`LABEL_AT`) is a fit to take01's pixels. Its second slot 70 units down is
  a guess: no take has two countdowns.
* The ribbons' width (`RIBBON_WIDTH`, a quarter of the data's) is a fit to take06: 3-4 px where the
  data's width drew 10-20. How the game's beam takes its width isn't traced.
* The glow's effect and its light go at the swing's end. That is a fit to take06, where the red on the
  ground is back to its level between 1.50 and 1.60 s into the clip. The code stops the item's attached
  effect at the put-away (1.333, FUN_001586a0 -> FUN_0015a1d0). That the light goes with it is
  inferred (#308's rule).
* The light's start at the extend (0.233) is a guess. The code starts the item's attached effect as
  the item enters the world (FUN_0015b000), inferred to be the hand-holder event at 0.100.
* The squad switch during a use is open (above): nothing in the switch tests a use. The demo lets
  control pass and the use run on under the AI. This is unfilmed (spec E11).
* Hiding the glow and the ribbons in the first-person view is the demo's choice.
* The sweep timer's slack (`TIMER_SLACK`, 1e-4 s) is the demo's: it counts the demo's exact 1/30 s
  frames seven to a sweep, as the console's frames count, where f32 1/30 alone would count eight (the
  sweep timer, above). The console's pace, 1001/30000 s a frame, is inferred, not measured: the takes
  ran at xemu's pace.
* The disarmed mine is taken the frame after its disarm: the demo's walk-overs look every frame, the
  game's squad scan every 0.133 s (FUN_0011c540), so 0 to 0.133 s after. take20 has the pickup sound
  0.05 s after the end clip's row and the "Sentry" line in the ring's next video frame; the demo has
  a frame between the ring's last and the line's first, and plays the use sound a frame after the end
  and the pickup sound a frame after that (each queued for the next frame's sounds).
* A mine gone before the start clip (`special_use::lost`) gives the use up, as the walk's timeout
  does: what FUN_00120290 does there with its object gone isn't read. In the countdown it's the
  code's (FUN_0011a840's tail, the countdown's own). In the start clip the demo does the same as in
  the countdown (the end clip, no event), **inferred**: that the tail runs before special_action_start
  sets +0x590 isn't established.

### Not in, and what differs

* **The hits at 1.2 m differ from take08 and take10's.** Those takes ran at ~35 ms frames, which put
  the third and fourth sweeps about a frame later in the clip than the console's pace does. The demo
  keeps the console's pace, so it lands 273 / 546 / 273 behind and 54.6 / 109.2 / 54.6 in front (the
  sweep timer, above).
* **The reach beyond 1.5 m isn't confirmed.** The casts are the code's (FUN_00123850; FUN_000ddd10
  keeps the 2.0 m) and run along the aim. The dry runs (spec §3.4, behind and unaware) hit out to
  1.5 m and none at 1.6 or 2.0, where the demo hits out to 2.0 m. The analyst reads that as the dry
  runs' Soldier standing ~0.7 m farther than logged (todo/145 answers §1.4), to be checked in xemu.
* **The light on her.** light_silentkill is placed and timed as its data says (above), and she still
  floods. Measured on e34 (the air recipe; the red's gain over the frame before the swing, 0.2-1.0 s
  after the extend):

  | | demo | take06 |
  |---|---|---|
  | her boots | +21 to +44 | +9 to +22 |
  | her thighs | +17 to +38 | -1 to +4 |
  | her lower back | +29 to +54 | -1 to +11 |
  | the ground under her | +6 to +14 | +7 to +13 |
  | the ground to her left | 0 (the terrain takes no effect light, #181) | +7 to +16 |

  The round before gave about the same (within 10), measured at the same clip times. The demo lights
  every bevy-lit surface with every effect lamp per pixel, unclamped (levels/effect-lights.md). The
  game gives a vertex its three heaviest lamps, saturating (todo/145 answers §2.4, §2.7). That rule
  covers the 116 effect types with a light, so it is its own ticket.
* **First person**: her left forearm passes through the camera at the swing's top (#465's view; the
  game has none).
* The ribbons fade sooner than take06's, which keeps the retract's ribbon ~0.15 s longer. The
  high-pose flare is smaller than take06's (50 x 33 units).
* Her run to the use point eases out ~0.5 m past it (her own run's root motion), where take01's
  stops ~0.3 m past. The aim's turn from there is the code's.
* The glare on the blade's plane (its wrapper's h_e59d69a0) and the bloom of the flare specks.
* Later sweeps on a body already dead (take12, take17: the game's casts hit the corpse).
* (The "+300" score popup after a kill is the cash display's, done in #176:
  [../play/cash-display.md](../play/cash-display.md). A kill's popup is green when the hit that
  killed names the controlled character as its attacker, as take17's blade kill does; the blade's
  own kills haven't been checked for it.)
* The AI swinging the blade (no goal uses it), and a breakable object struck by a cast.
* **Where a mine lies** (a follow-up, with the set-off distance, spec D11): the demo's lies at its
  placement's x, z (dropped straight down, grenades/sentry.md). The takes fit each tutorial mine's node
  ~0.3 m downhill of its placement (answers Q3, Q6), as if the game's settled on the slope. So in
  run D (above) Tex stands 0.88 m from the node, inside its 1.0 m, and doesn't run, where take20's
  Tex ran from 1.05 m of the placement; and the press-to-end is 6.87 s against the takes' 7.16-7.31 s.
* **The time from the arrival to the start clip**: 0.07-0.20 s in the demo, 0.13-0.30 s in the takes,
  whose Tex arrived with his aim still turning to the mine (the demo's goto brings it there head on).
  The clip then runs as the takes'.
* Blocked: the mine's damage when it goes off (spec D13, #112); the direction markers (#153) and the
  health bar's flash (#142) on that hit (D14).
* Unfilmed, built from the code: Tex's cancel (shot list S1), the squad's own mine (S3), and another
  member at a level mine (red ring, no prompt). A level mine goes off for the others within its 3 m,
  so they never have it inside the prompt's 2.5 m: Brutus put 2.28 m from e40's h_038b8697
  (`BF_CHARACTER=brutus BF_TEST_NO_HOSTILES=1 BF_TEST_GOTO=19.42,32.0,19.42,32.0
  BF_TEST_WARP=3.0,me,19.42,28.4,0`) set it off in the next frame, before the tracker had it. So the
  order's refusal (Tex's +0x80) is the unit test's (`tex_is_never_ordered_to_a_mine`); the red ring
  with no prompt for another member was seen at the squad's own mine (above).
