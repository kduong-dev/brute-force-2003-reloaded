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
    itself (its own grenade, 0x3e844) or there is none (a fall, a liquid, the trainer's `hit`);
    EVT_DAMAGED_BY_PC (35) when the attacker is a character of a squad-flag type (type+0x1a8 bit 0: the
    four, a deathmatch class, a marine; the player's or the AI's); EVT_DAMAGED (13) when the brain knows an
    enemy and the attacker is a hostile it can see (with no enemy known, EVT_DAMAGED_NO_ENEMIES, 30, whose
    goal is no dodge).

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
  is still the demo's own draw, the wingman table's 1:7 in every mode ([ai-table.md](ai-table.md)).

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
  `foe` (the first living test map NPC) or `npc<n>` ([chatter.md](../chatter.md)). `BF_TEST_KNOCK` and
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
