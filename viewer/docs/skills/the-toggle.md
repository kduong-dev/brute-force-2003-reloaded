*Part of [skills/](README.md), the former page `skills.md`.*

## The toggle

V asks the controlled character's skill to toggle (`Skill::request`, read after the hand-over so
a press in that frame goes to the new character), unless its controls are off (#256): the toggle
is the player controller's command (0x134cff), which a script's hold switches off
(FUN_00129530), and in a cutscene no control reaches the character (`read_input`, play_script.rs
`blocks_input`), so V or `BF_TEST_SKILL` then is lost, not kept for later. Before #256 V toggled
the skill under the letterbox. An AI member's skill is switched by the Squad Command menu's
Toggle Ability (#333): its goal, GOAL_TOGGLE_COMBAT_SKILL (squad.md, "Toggle Ability"), sends the
same command every frame until the skill has switched (`Skill::ordered`; its refusals unlogged,
as the command at 0's), Tex and Flint standing up first (their skill's +0x11c, `stands_to_toggle`).
The command handler (0x1224a5) calls the skill's own toggle, which switches the skill
itself or not, and whose return picks the motion (0x1224e4): 0 none, 1 the type's overlay, 2
MT_TOGGLE_SPECIAL. In the demo (`Toggle`):

* **Refused**: nothing at all happens. No motion, sound, text or HUD change (take03 2.0 s, take11
  52.0 s; the low-stamina blink already running isn't a reaction to it).
* **Now**: the skill switches at once; `overlay` would play the overlay too (a toggle that
  switches and returns 1; none of the four).
* **At the clip's event**: the toggle returns 1 without switching, the overlay plays and the skill
  switches at its event (the game's animation event handler, FUN_00117660).
* **Stays** (#200): the toggle did its own work and returns 0 without switching: the Orbital
  Beam's (FUN_0013e910), which starts its effect, pays its cost and holds its name, and is never on
  ([Other characters' skills](other-characters-skills.md)).
* **Now after its own work** (#203): the Air Strike's toggle (FUN_0013b660) makes its call and pays
  *before* it asks the shared switch to go on, so the 10% gate is tested on the stamina left: a press
  at 20-29.9 calls once and stays off ([The Air Strike](air-strike.md)); pressed while on it is the
  plain off.
* **Motion** (#208): the toggle did its own work, switched the skill on itself (its FUN_0010e470) and
  returns 2: the handler asks for motion type 45, MT_TOGGLE_SPECIAL (`mov [esp+0xc], 0x2d` at
  0x1224ee), a **whole-body motion** of the character's motion set rather than an overlay. The
  Outcast Shaman's Wrath of Garner (FUN_0013f240): the effect asked for, the skill on at the press,
  his `spirit` pose for 1.5 s (`Toggling::pose`: the clip over the whole body, root included, the
  character held where he stands, `holds_still`), and the skill's own update switches it off when its
  timer runs out ([The Wrath of Garner](wrath-of-garner.md)).
* **Pose** (#211): the return 2 **with the skill on already**: the MT_TOGGLE_SPECIAL whole-body motion
  plays and nothing else happens, no second activate, sound or line (`Motion` without its switch). The
  game's Molotov Mutant toggle (0x13b830, the boss base's) switches on and returns 2 in one call, and
  is refused while on; the demo's player design splits that call in two: the press that lights the
  bottle (`Now`: the skill on, no pose) and the lunge a hostile within 5 m brings on, which asks the
  toggle again with the skill on and gets the pose alone, after the same gates: the `molotov` clip
  (`Toggling::pose`, held where he stands, blended in over the MOTION's `transition` and not out:
  `SkillKind::pose_blend`) ([The Molotov Mutant](molotov-mutant.md)).
* **Now with a motion of its own** (#206): the Seers' Phase (FUN_0013ea00) returns 2 when it starts, but
  its start has asked for motion type 38 already (FUN_0012eab0(1): `teleport_start`), and with that
  request pending (char+0x748 bit 3) the motion system refuses the handler's MT_TOGGLE_SPECIAL: no take
  logged an MT 45. So it answers `Now` (on at the press, through FUN_0010e470), not `Motion`, and plays its
  own chain (`SkillKind::motion_chain`); its update switches it off at its 2 s timer ([The Seers'
  Phase](phase.md)).
* **A character nobody controls** (#374): a test map NPC or a level's character has its skill stepped like the squad's and
  toggled by the same command (`skills::send`, which carries the toggle out at once, as the game's handler is synchronous), sent
  by the personality's goals (GOAL_ATTACK_MOLOTOV at 5 m, GOAL_ATTACK_SM_GROUNDSHAKE for a target within 3 m) or by
  `BF_TEST_NPC_SKILL`. The pose clips' events (04592c53, the generic ead033a3) reach the skill through the character's event
  handler (`skills::deliver`), for every character and whatever the type's stamina flag ([NPC skills](npc-skills.md)). A pose cut short by
  a hit reaction never reaches its events: `step` drops them and asks the class whether the skill goes off (`SkillKind::cut`,
  yes by default: the demo's guess), for a character whose type has no stamina update too ([A pose cut short](npc-skills.md#a-pose-cut-short)).

For a 1 the handler looks the overlay up by the skill's state after the toggle, OMT_SPECIAL_OFF
(43) if it's on and OMT_SPECIAL_ON (44) if not (0x122500-0x122564), the only lookup of those two
overlay types in default.xbe, and queues it only into a free overlay slot (char+0x218, or +0x244
by the overlay record's +0x3d bit 2: 0x12253a-0x122587). The overlays are the motion sets'
`<overlay motion-type=44 / 43>` (`Game::skill_overlays`, read from `ms_<name>.xmb` and kept by
the motion set; `prefix-type` 1 puts `Sc_w1_` / `Sc_w2_` before the script for the held weapon's
stance). The handler walks the character's *type's* overlay list (type+0x2cc, a 0x4c-byte record
each, its first word the overlay type), so the demo looks them up through the type's motion set
(`Game::type_skill_overlays`), not through the squad name: every type with `ms_tex` plays
`bz_start` / `bz_stop`, the deathmatch and sdm_bf Texes, types of their own, as the squad's does
([Tex's Berserker](texs-berserker.md)), and Kingman's `ms_kingman` has none. They're played as the
reload is, the whole body standing and the upper body on the move (`Loaded::skill_clips`,
`step_player`).

| | Toggle | Returns | Overlay | Switches |
|---|---|---|---|---|
| Tex | 0x13d490 | 1 | `Sc_w1_bz_start` / `Sc_w1_bz_stop`, 1.0 s | at the clip's 0.50 s event (eaba3d48 on, 14ee2201 off). A 1.0 s timer from an accepted press refuses presses meanwhile; switching on also needs him free (FUN_00117210, 0x13d5c4), 10% (0x13d5d3) and the rest of [his refusals](texs-berserker.md); an accepted press also sets his face (ANGRY on, BASE off: 0x13d6b4, 0x13d566; #326) |
| Brutus | FUN_0013bfe0 | 0 (0x13c00e, both ways) | none: his motion set's `Sc_w1/w2_spirit` never plays from the button | at the press |
| Hawk | FUN_0013cf90 | 1; 0 at stamina 0 or dead | `Sc_w1/w2_activate_stealth`, 2.0 s, on and off | at the clip's 0.83 s event (ead033a3); refused unless she's free (FUN_00117210, 0x13cfd2; her clip under way counts), no request is pending and her fade isn't under way ([below](hawks-stealth.md)); at stamina 0 or dead: off at once, no clip |
| Flint | FUN_0013cad0 | 0, or 2 with a rifle (motion type 45: her sniper motions, whose motion state is still 19 or 47, so the takes' logs never showed 45) | none | at the press; refused unless her motion has a type 45 transition, and switching on without a gun with rounds in hand ([below](flints-advanced-targeting.md)) |
| McTavish | FUN_0013cad0 (Flint's) | as Flint's: 0, or 2 with a rifle, but his motion set has no sniper clips, so no pose | none | as Flint's ([his Tracking](mctavishs-tracking.md)) |
| Gunthar Ghent | 0x13c5f0 | 0 | none | at the press: off at once at any level while on; on only with 10% and a level of exactly 1.0 or 0.0, so refused in the second of the fade-out after an off ([his Cloak](ghents-cloak.md)); no FUN_00117210 |
| Outcast Shaman | FUN_0013f240 | 2 (0 while on, or refused) | none: the MT 45 MOTION `spirit` (`Sc_w1/w2_spirit`, 1.5 s), whole-body | at the press (its own FUN_0010e470); refused unless his motion has a type 45 transition, the overlay slots are free and the stamina is at least 33 x 3 = 99; off by its 3 s timer ([the Wrath](wrath-of-garner.md)) |
| Molotov Mutant | 0x13b830 (the boss base's) | 2 (0 while on, or refused): the game's, AI only. The demo's player design: `Now` for the press that lights the bottle, `Pose` for the lunge | none: the MT 45 MOTION `molotov` (`Sc_w1/w2_molotov`, 0.73 s), whole-body | the game's: at the call (its own FUN_0010e470), refused unless his motion has a type 45 transition, the overlay slots are free and the stamina is at least 3 x 3 = 9; the clip's 0.73 s event switches it off. The demo's: the press lights the bottle and holds it, a hostile within 5 m brings the pose, V again puts it away ([the Molotov Mutant](molotov-mutant.md)) |
| Boss Supermutant | 0x13b830 (the boss base's) | 2 (0 while on, or refused) | none: the MT 45 MOTION `ground_pound` (`Sc_w1_ground_pound`, 1.97 s), whole-body | the boss's: at the call (its own FUN_0010e470), refused unless his motion has a type 45 transition, the overlay slots are free and the stamina is at least 3 x 1 = 3; the clip's 0.97 s event (04592c53) is the burst and its 1.97 s end event (ead033a3) switches it off ([the pound](ground-pound.md), #212) |
| Seer Follower, Seer Priest, Shadoon (the Phase) | FUN_0013ea00 | 2 when it starts (0 refused or while on): answered `Now` | none: the MT 38 MOTION chain `teleport_start` -> `teleport_idle` -> `teleport_stop`, whole-body, asked for by the start | at the press: refused unless his motion has a type 38 transition, the overlay slots are free and the stamina is over 2 x the cost (strict), and with nothing done when no start point is free; a press while on does nothing; off by its 2 s timer ([the Phase](phase.md)) |
| Corpse eater (the mutants) | none: the game's class has no toggle at all (0x39d408's +4 is the base's) | the demo's: `Stays` at the press that kneels him, `Now` once the stand-up clip has played | none: the whole-body `eat_start` / `eat_idle` / `eat_stop` chain, with their roots, played by the skill's `feeding` | at the press: refused with no body within 2.2 m across and 1.8 m of his floor, busy, knocked down or under the 10%; while feeding, V stands him up through `eat_stop` and the skill switches off when it ends, and moving off the body, a knock-down, the death or the stamina's 0 does the same ([The Mutants' Corpse Eater](corpse-eater.md)) |

Brutus's, Flint's and Gunthar's toggles don't ask FUN_00117210 (Flint's makes checks of its own).

The demo switches 0.50 s (Tex) and 0.83 s (Hawk) after the press frame (a clip started this frame
starts moving the next); the takes measured 0.53 s for Tex, the event plus about one 30 Hz frame,
and 0.89-0.97 s for Hawk less the rig's 0.02-0.06 s input delay.

* **Switching on** (FUN_0010e470) needs stamina ≥ 10% of the maximum (equal is allowed). Tex's and
  Hawk's toggles check it before their clip; Brutus's and Flint's switch is refused by it the
  same silent way; Gunthar's checks it itself (0x13c61e), with a level of exactly 0 or 1.
* **Free to act** (`free_to_act`, the demo's FUN_00117210): alive, no grenade
  held (charging one: V then is refused instead of dropping the throw) and no reload, throw,
  medkit, weapon switch or toggle under way. FUN_00117210 itself tests the action slot +0x214,
  +0x225, the dead flag and the items held in +0x1fc / +0x200. The skill's own word ends it
  (+0x14, `lets_act`: false for Flint's targeting and the Wrath of Garner while on): those two also
  refuse the crouch command (#208: the key is lost) and, as the demo's simplification, the X hold,
  where the reload, switch and item use already asked (the game doesn't gate the hold: it defers or
  cancels the completed use, FUN_00120290 at 0x1207b9).
* **At 0** each skill ends as its toggle does: Tex plays his stop clip and goes off 0.5 s later,
  on at 0 meanwhile (the repeated commands refused by his timer; take02); Brutus, Hawk and Flint
  go off in that frame (take07, take11, take17), Gunthar Ghent too (his toggle's on branch,
  [his Cloak](ghents-cloak.md): off at stamina 0, its line at 0). The Wrath's toggle answers 0 while on, so the
  command at 0 does nothing: it goes off by its timer.
* **What ends a skill**: the key again; stamina at 0; death (the death handler calls the
  deactivate, 0x115df5: in the frame of death, with its end sound and line); and each skill's
  own ends, from its `update` and the player controller (Tex's other gun dry, Flint's gun in hand
  dry, and for both the switch and reload keys; Brutus's charge hit, whose 100 stamina leaves him
  at 0: below). Being hit doesn't (take27).
* **Handing control over doesn't end it** (take19): the skill stays on and drains on the
  character you left, under the AI; it's on when control comes back. A clip under way plays on.
* **The demo's choices** (not traced in the game):
  * a hit reaction's clip (an enemy's stun or knock-down) cuts a toggle's clip short, and the switch it
    carried with it (it replaces the MOTION; the demo's ragdoll knock-down did the same until #471);
  * one overlay at a time: no reload, throw, medkit or weapon switch starts during a toggle's
    overlay. The code shows only that a toggle overlay goes into a free overlay slot (above);
    whether a reload, throw or switch waits for one isn't traced.
  * The aim doesn't turn the gun over a toggle's overlay: every motion set's `<overlay>` entry
    says aim="false".
* The squad AI never switches a skill on by itself (take32: 60 s of fighting; no personality uses
  goal 127, #35 leads §5); only the menu's Toggle Ability does (#333). A skill so switched on stays
  on under the AI until its stamina runs out, its own end, death or the next Toggle Ability.

### A use in progress drops the toggle (#647)

While the character's use target char+0x640 is set (a weapon pickup from its start to the grab, or a
special use from its start to its countdown's end or cancel: `skills::use_in_progress`), a skill's
toggle is dropped, whatever its sender. Two places in the game do it, both read from the code:

* **The player controller** (the update 0x1332a0): right after it fetches the character it reads
  char+0x640 (0x134236) and, when it's set, runs only the use's X-hold counter and jumps to the
  update's tail (0x1350a7, which still reads VB 35). Everything between is skipped: the White button (CT 8 at 0x134d27), Y
  (0x134dd8), X let go (0x134c93) and the black button (0x13438b). Y, X and black then do nothing
  either (they were to send the toggle *instead of* their own command). In the demo `skill_input`
  (V and the Y, X keys) and play_itembox.rs's black button read it.
* **The command handler** (the case at 0x1224a5): with char+0x640 set it calls the skill's toggle only
  when the skill is on (FUN_00023c80) and the stamina char+0x490 is at 0 or under (the compare against
  0.0 at 0x3a4f88, `test ah, 0x41; jp`); every other CT_TOGGLE_SPECIAL is dropped there. All the
  senders reach it through the character vtable +0x15c, none tests char+0x640 itself: the AI goals'
  (GOAL_TOGGLE_COMBAT_SKILL's 0x36f8e and 0x36ff0, so the Squad Command menu's Toggle Ability too,
  GOAL_ATTACK_MOLOTOV's run 0x3726a, GOAL_ATTACK_SM_GROUNDSHAKE's start 0x37469), Tex's dry second gun
  (0x13d82f), Flint's dry gun in hand (0x13cc4c) and the stamina update's (0x11a914). Any of them gets
  through while the skill is on at stamina 0 or under; the stamina update's is the one that always does,
  since it sends after writing 0 to the stamina. In the demo `command` holds the
  gate (its drops are logged under `BF_SKILL_LOG` except for the every-frame ones: at 0, the order's, an
  own end). **Not gated:** a skill's own end that is no CT 8 in the game: the Air Strike's timer end
  (0x13b735) and the Wrath's (0x13f310) call FUN_0010e3e0 directly, so `command` lets their
  "its own end" through (`SkillKind::update_sends_command`, true only for Tex's and Flint's).

The demo's special-use window for the controller's keys is from the use's start to its end clip's end
(`Player::special`, #145), where the game's is shorter by the whole end clip (over 1 s: it clears
char+0x640 when the links clear); `command` uses the game's (`SpecialUse::linked`).

**A use in berserk or targeting is dropped at once.** The X hold completing (FUN_000a9710) asks the
skill's +0x78 (Tex's 0x2894f0, false) and goes on to the object's +0x140 and FUN_00121670, which sets
char+0x640 at its tail (FUN_000c4ec0), so the use starts even with Tex's berserk on and the controller is cut
off for that frame. But the character update calls the use update FUN_00120290 every frame (0x11d7e4), and
its first test (0x120294-0x1202bc) asks the skill's vtable +0x9c while char+0x640 is set. Tex's and Flint's
+0x9c slots (0x39d0f4, 0x39d364) hold 0x13b980, true only while the skill is OFF: with berserk or targeting on it takes
the reset branch (0x12035f-0x12039f), zeroing the phase char+0x604 and the countdown char+0x620 and emptying
the target links (FUN_000c4e70, FUN_000c4ec0), +0x640 included. The use is gone within a frame, so no
pickup waits in berserk and no toggle is dropped for it. The demo: `SkillKind::use_runs` (false for
`Berserker` and `Targeting` while on) and `GunUse`'s `step` drops the use before its clip
(play_weapon_pickups.rs). The give-up timer USE_TIMEOUT is the game's char+0x620 (5.0, 0x1202dc; counted
down only in phases 1-3 and given up at 0x12094c-0x120982); the demo only differs by counting until the
clip starts. A pickup whose clip can't start for another reason still waits that long.

**Not done:** R during a weapon pickup still latches the demo's reload request (`reload_wanted`); the
game's controller only zeroes its +0x4c in the use branch.

**Done in #145:** Tex's disarm (the special action 3) gives up at the top of `special_use::step` through
`skills::use_runs`: a disarm held with his berserk on is dropped in its first frame, the same reset branch
([special-actions.md](special-actions.md), "His berserk").

**Found, not modelled (possible game bug):** the reset branch leaves char+0x7e0 (the slot a pending pickup
goes to) set, and FUN_00121670 returns early at 0x1216a6 while it is set, so Tex may be unable to start a
second weapon pickup after trying one in berserk. Not traced further.

Verified (#647, `BF_SKILL_LOG=1 BF_WEAPON_LOG=1`): see the "Use in progress" section of
[how it was checked](how-it-was-checked.md).
