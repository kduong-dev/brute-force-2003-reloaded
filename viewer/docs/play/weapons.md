*Part of [play/](README.md), the former page `play.md`.*

Weapons (`src/bf/weapon.rs`): every character carries their real starting inventory
(objecttypes: Brutus Feral Cutter + Bower 20, Flint L-Shot-50 + Confed LZR-10, Hawk Foley 356
Tact + Confed LZR-23, Tex Confed LZR-23 + RVG50 Minigun; on a campaign zone each member's
placement's two instead, slot 1 in hand: see **Items: the squad's starting inventory**), with names from the English string
table, models from the level's weapon archetypes (24-byte static vertices; the minigun is a
compound whose barrel spins), and the definition's fire rate, fire sounds and range. A held gun
hangs from the trigger hand: the character's hand hardpoint lined up with the weapon's trigger
grip hardpoint (both point + w-x-y-z quaternion). That pairing makes every squad weapon point
straight ahead and level in the game's ready-pose clips, and puts the support hand on the
foregrip in the carry clips. Locomotion follows the weapon's stance. Each character has two motion
sets, `Sc_w1_*` and `Sc_w2_*` (idle, walk, run, dash, backpedal, reload, throw), and the game
picks one every frame from the gun in hand (char+0x5b0, FUN_0011aa20) by the character type's
pickup mode (`<limit-weapon h_fb08d4c6>`, the one that also chooses a picked-up gun's slot):

| Character | pickup mode | the set |
|---|---|---|
| Flint, Hawk (and their deathmatch and squad deathmatch types) | 1 | the slot's: slot 1 `Sc_w1_*`, slot 2 `Sc_w2_*` |
| Brutus, Tex (and theirs), the ferals | 2, 3 | the gun's class (its `weapon-type`, WTYPE 0 pistol, 1 rifle, 2 cannon): `Sc_w2_*` for a cannon, `Sc_w1_*` for any other |
| any other type | 0, 4 | `Sc_w1_*` |

**Every type by its own mode (#888).** The squad's four find their clips by name (play.rs
`pick_clips`). Every other type, the deathmatch and squad deathmatch types, the campaign's
ferals and Reloaded's own, finds them in its motion set's MOTION table, and since #888 at both
stances (play_enemies.rs `motions`): FUN_00130c50 builds each MOTION's clips per stance, and
FUN_00150420 and FUN_00150670 play the one char+0x5b0 names (the clip slot suffix + 6 x
(char+0x5b0 - 1), 0x150510 and 0x15075b). So the gait's two stance sets (`table_clips`), the
idle pick's idles (`Clips::idle`, play_idle_pick.rs), the AI's drive and its knockdowns,
stuns, dodges and dives (`steer`, `start_once`) and the editor's standing pose (play_npc_ghost.rs
`idles`) all follow the gun in hand. Only five motion sets have `Sc_w2_*` clips: ms_brutus,
ms_feral_colonist, ms_flint, ms_hawk and ms_tex. On the other 17, a MOTION's stance 2 is its
stance 1: the game's own where its script names its clip in full (prefix-type 0, as the jumps
and the slides do), Reloaded's own fallback for the rest, whose slots the game would find empty,
though no type of the data reaches stance 2 on them (their types are of pickup modes 0 and 4).
So those types are as before. Before #888 every type of its own took stance 1's clips into both
sets: the deathmatch Hawk held her Bower 20 in her pistol's pose and Flint her Foley in her
rifle's, and mp_tex, the squad deathmatch Tex and the campaign's ferals that hold a cannon
carried their cannons as rifles: Ship Graveyard's Meancasts, Feral Outcasts and Outcast Shamans
(e06, e10), Rescue Brutus's Meancasts and Outcast Shaman (m01_a, m01_b) and the Outcast Shamans
of Seers on the Bayou (every m05 zone). With no gun the gait reads stance set 0 (play.rs
`step_player`), stance 1's, as the game's draw gives stance 1 with no gun (FUN_00123fa0,
0x12419e). `clips.loco`, the base set that the rest pose and the feet come from, stays stance
1's, as before (the dodge took it too until #934).

So Brutus holds his rifle-class Bower 20 in his rifle stance, like the Feral Cutter, though it's
his second weapon, and a rifle Tex picks up into his cannon's slot is held as a rifle (#297: the
demo had keyed Tex's by the slot, from his `limit-weapon` slots, both "2 1"). Arms then carry each gun
the way the game animates it (Tex's minigun low in both hands, Flint's LZR-10 one-handed), and
aiming or firing switches to that set's `rp_*` ready-pose clips. The barrel is then turned onto the crosshair (yaw and pitch, two
passes, over the spine bones that carry the arm), so shots leave along the barrel (within 1
degree). The other weapon is stowed: the weapon's holster hardpoint (`h_10ab40ac`, on every gun) on
one of the character's three stow hardpoints (`weapon::STOW`), the one its slot's holder is on
(its place, `StowPlaces`, #297: the holders' +0x40 through their hardpoint getter 0x14ba70). Slot 1
starts on 0xff4c691b and slot 2 on 0xf4ccf78c, which hang Brutus's first gun from his pelvis
and his second diagonally across his back (on Bip01 Spine2), Flint's and Hawk's rifles across
their backs and their sidearms barrel-down on the hip (Bip01 R Thigh); only Tex's places move. His draw swaps them (FUN_00123fa0) and his switch clips' events move
them, so his stowed gun hangs vertical on his left ramp (0xff4c691b) whichever slot it's from, as
the takes have it (#61 take04: the LZR-50 of his slot 2; #68 take02: the LZR-23, then the
Minigun after Y), where the demo had hung slot 2's on his right ramp. Switching plays the character's own weapon-change overlay from its motion script (Flint and
Hawk `Sc_w1_2_w2` / `Sc_w2_2_w1`, Brutus `Sc_w1_2_w2rifle` / `Sc_w2rifle_2_w1`, Tex
`Sc_wc_rifle2cannon` / `Sc_wc_cannon2rifle`, whose ramps swing the gun over his shoulder) on the
upper body over whatever the legs are doing. The clips carry timed events (an event channel of
f32 time + name hash per event): at `drop_weapon` the held gun goes to its stow point, at the
grab event the other one comes to the hand, each with the weapon's handling (`pickup-sound`)
sound; no firing or aiming until the clip ends. **The body keeps its heading meanwhile (#931)**, as in the game's takes (Hawk's in #51
take02 at 22.0-27.5 s, Brutus's in #49 take02 at 24.1-28.4 s, Tex's in #68 take02 at 21.7-23.6 s): a standing body turns so that the
gun points at the crosshair, by the gun's yaw in the pose, and that is read from the stance's pose while a switch plays, not from the
clip, which has the gun on its way to the back (`yaw_from_stance`, `stand_aim_yaw`; the figures:
[squad/weapon-poll.md](../squad/weapon-poll.md#verified)). Tex's clips swing his two ramps across his back
(the left one up to his right shoulder with the gun to draw, 0.50-0.83 s; the right one out and
over to his left side, 0.75-1.08 s; both back to rest between 1.25 and 1.33 s) and carry two more
events: the gun let go goes on his right ramp at `drop_weapon` and rides it over, ed585109
(1.20 s) hands it to Spine2's 0xe3307376, which sits where the left ramp rests, for the ramps'
snap back, and f18780b8 (1.37-1.40 s) onto the left ramp (FUN_0014d500, FUN_0014d570). Shots: muzzle flash and light,
recoil, tracers that fly to what the crosshair is on (ground or pillars) and a spark there.

**The dodge roll plays the gun's stance (#934).** The dodge (`Action::Dodge`: the C key,
`BF_TEST_DODGE` and an AI member's hit and near-miss reactions) plays the `dodge_l` or
`dodge_r` clip of the stance the gun in hand is held in, `Sc_w1_dodge_*` or `Sc_w2_dodge_*`:
the MOTION's clip in that stance (MT_DODGE_LEFT / _RIGHT, "dodge_l " for both ready states,
the hounds' "side_walk_l "; prefix-type 1, so the stance is char+0x5b0's, read at the start by
FUN_00150670, 0x15075b). One under way as the roll starts gives the stance of the gun still in
hand. The squad's four find their clips by name (`pick_clips`: `dodge_l` / `dodge_r` per
stance); a player or member of a type of its own (a deathmatch character, a Feral in the squad)
takes them from its MOTION table (`table_clips`).

Reloaded keeps the clip a roll began with through a switch of guns (`Player::dodge_stance`);
that is its own for now. The game picks it again: a change of char+0x5b0 sets char+0x260 bit
1, and FUN_0011a440 (0x11a742-0x11a79d) takes the current MOTION's slot anew (FUN_00150420),
one-shots too, carrying on in the new stance's clip from the same time, blended over 0.11 s.
So there a switch begun before a roll that reaches its grab inside it changes the clip. One
begun during a roll the game refuses (the dodge MOTIONs are block-overlay: FUN_00117210,
FUN_0011e130), which Reloaded allows.

Before, both stances played the data pick's one clip (`locomotion::pick`). Hawk rolled left on
her second gun's `Sc_w2_dodge_l` with either gun, Tex and Flint kept their first gun's clips
with their second, and several types played a short dodge (`dodge_short_l` / `_r`) where the
full one is meant: Brutus and the five Feral types both ways, the ten types on the Confed
marine's animations to the left, the two priests to the right, the Shrike Heavy both ways. The
C key's dodge is Reloaded's own: the game's player has none (its controller, 0x1332a0, sends no
CT_DODGE command). The game's dodge is the AI's GOAL_DODGE (0x40420, FUN_00040280), whose
CT_DODGE_LEFT / _RIGHT the command handler 0x122040 plays as MT 15 and 16, the full dodge;
Brutus's own set has no short one. How far the roll carries (the length of the clip's root
motion) and how long it lasts, left / right:

| | stance 1 | stance 2 |
|---|---|---|
| Brutus and the Feral types | 3.35 / 3.35 m, 1.23 / 1.23 s (was 1.36 / 1.30 m, 1.43 / 1.53 s, with either gun) | as stance 1 |
| Flint | 4.47 / 4.33 m, 2.20 / 1.70 s | 4.53 / 4.33 m, 1.90 / 1.70 s |
| Hawk | 3.60 / 3.52 m, 1.90 / 1.70 s | as stance 1 |
| Tex | 1.96 / 1.92 m, 1.13 / 1.17 s | 2.16 / 1.92 m, 1.03 / 1.17 s |
| the Confed marine's ten | 4.19 / 4.19 m, 1.90 / 1.83 s (the left was 2.12 m, 1.13 s) | as stance 1 (one set) |
| the Seer and Lesser Priests | 2.31 / 2.08 m, 0.80 / 0.83 s (the right was 1.83 m, 1.33 s) | as stance 1 (one set) |
| the Shrike Heavy | 3.83 / 3.82 m, 1.37 / 1.40 s (was 2.24 / 2.21 m, 1.10 s) | as stance 1 (one set) |

From a standing start a right roll ends within 0.03 m of where the clip's root does for Flint,
Hawk, Brutus, the Ferals and the Confed Marine, but off it for Tex (1.78 m of 1.92), the Shrike
Heavy (3.56 of 3.82) and the Seer Priest (2.22 of 2.08): the dodge ends 0.2 s (`FADE`) before
its clip and blends out, as before.

A roll has no ledge stop. On mp6, from (21.6, -23.4), Flint's rolls off a ledge (on main too),
and Brutus's and the Confed Marine's longer rolls now do, where main's short ones stayed on
(Brutus: `BF_MAP=mp6 BF_CHARACTER=brutus BF_TEST_GOTO=21.6,-23.4,31.6,-23.4 BF_TEST_GO_AT=100
BF_TEST_DODGE=2 BF_MOVE_LOG=frame`).

The first person view's roll (not moved across the view, `raise`) and the footsteps' foot
heights take both stances' clips. An enemy's own dodge was already by stance (#888).

A take shows a dodge with a stance-2 gun, todo/reference/Friendly Fire.mp4 (campaign e34):
the AI Hawk cartwheels under the controlled Tex's fire with her Rail RVR, her second gun, in
hand. As her right roll at 11.95 s ends the rifle hangs steeply down in front of her, as
`Sc_w2_dodge_r` holds it; `Sc_w1_dodge_r`, main's, holds it out to her side.

Checked (#934) against main's e563e976, with `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`:

* `a_dodge_plays_its_stances_clip_and_keeps_it` (play.rs): each gun and side plays its
  stance's clip for its length, a switch before it gives the old gun's stance until the new one
  is grabbed, and one begun during it (a state of Reloaded's own) keeps the clip. It fails with
  `Clips::loco`'s clip.
* Both sides with each gun on the flat test map (`-- --test`), before and after
  (`BF_MAP=flat BF_NO_SQUAD=1 BF_TEST_GOTO=0,0,0,-60 BF_TEST_GO_AT=100 BF_CHARACTER=<name>
  BF_MOVE_LOG=1`; right `BF_TEST_DODGE=2`, left `BF_TEST_STRAFE=-1,0 BF_TEST_DODGE=1.01`;
  `BF_START_WEAPON=1` the second gun; a Feral Colonist by `BF_TEST_SQUAD_SLOT=0.3,me,feral
  colonist`; Brutus with a cannon by `BF_TEST_WEAPON="Confed LZR-50"`): frame-identical to main
  for Tex's and Flint's first gun, Hawk's first gun to the right and her second to the left,
  and the Shrike Hound (its side walk, as main's). The others play the new clips with the gun
  held as the stance holds it (Tex's Minigun with the left hand on its side handle, where the
  rifle's clip had the hand behind the gun), with no pop into or out of the roll.
* A Confed Marine, the Shrike Heavy and a Seer Priest (the same recipe, by
  `BF_TEST_SQUAD_SLOT=0.3,me,<type>`): the full dodge plays, the gun held. The marine's right
  roll, which main's pick already had, is frame-identical to main's. The priests' full dodge is
  a glide, standing, where main's short one spun them round.
* Hawk's first gun to the left is not main's: main played `Sc_w2_dodge_l` for it, her left
  hand off the pistol, which `Sc_w1_dodge_l` holds. The two clips are of one length and root
  motion.
* A switch pressed 0.8 s before the dodge (Tex, `BF_TEST_SWITCH=1.2`) brings the Minigun to
  hand mid-roll and the rifle's roll goes on; one pressed during the roll (2.3) leaves it too.
  Both are Reloaded's own: the game would change the first's clip and refuse the second.
* The first person view's roll with a stance-2 gun (`BF_FIRST_PERSON=1`: Tex's Minigun,
  Hawk's LZR-23, Brutus's cannon) is as before but for the clip, and the footsteps
  (`BF_SOUND_LOG=1`) follow the clip playing.
* An enemy's own dodge (`BF_TEST_NPC` two Feral Colonists, one with a Minigun, and a Shrike
  Soldier, `frozen`; `BF_TEST_NPC_MOTION="2,all,dodge_left;4,all,dodge_right"`): frames
  identical, the clips `BF_ENEMY_LOG` names the same (90 and 91 with the Minigun, #888).
* e34 (the campaign) and a squad deathmatch (`BF_MAP=sdm_e34 BF_MATCH=0.5,-,0,0,1`), 450
  frames each with no dodge in them (`BF_CAPTURE_EVERY=3`): the frames are identical, and the
  state log (`BF_STATE_LOG=1`) but for entity ids. `BF_SCHEDULE_DUMP`, sorted, is main's.

A switch cut short (by an enemy's hit reaction) between its `drop_weapon` and its grab gives the gun let go back to the hand (`Player::cancel_switch`, #409); before, both guns stayed stowed until the next switch. That is the demo's choice: what the game does after a cut switch isn't traced, as for a cut throw ([throwing-and-placing.md](../grenades/throwing-and-placing.md)).

A switch never draws an empty slot (#930, `start_switch`): with no gun in the other one, the switch key, a script's CT_TOGGLE_WEAPON and a pickup's own switch do nothing, no sound, no weapon list, no clip (the game's slot change FUN_0011e130 asks the slots' holders first: FUN_00122da0, FUN_00122940, FUN_00122b20). So a character with one gun never switches; what one does at a lying gun is in [weapon-pickups.md](../pickups/weapon-pickups.md) "The use". A new body draws the first slot that has a gun (`first_drawn`, FUN_00123fa0).

**Kingman's two hips and two hands (demo-own, the product owner's design: #409, `src/bin/play_holster.rs`; #410,
`src/bin/play_reach.rs`).** The demo's Edward Kingman class carries Tex's Berserker and a second Kman Auto (#407), and his
model has none of the stow hardpoints (nor Tex's SECOND_HAND), so a gun that wasn't in his hand was hidden. The type that has the
Berserker on such a model gets **a holster on the side of each hip** and **each gun belongs to a side and its hand**: the first
slot's on the right hip and in the right hand, the second slot's on the left hip and in the left hand (the places the guns' slots
start on, 0 and 1). The right holster is Flint's pistol holster (h_f4ccf78c on `Bip01 R Thigh`), scaled to his thigh, set 0.10 m
back (#409) and 0.12 m up the side of his hip onto his pelvis (#410); the left is its mirror across his pelvis. With the left gun in
hand he aims and fires left-handed: his arms are exchanged, the left carrying and aiming as the clips have the right do it, and the
muzzle, the flash and the shots are the left gun's. His switch (Q) has no clip, so the demo gives it a timed one with the same
machinery, done **side to side**: the hand in use takes its gun to its own hip and lets it go (0.25 s), then the other hand goes to its
own hip, takes the other gun and brings it up (0.5 s more), nothing aiming or firing for the 0.75 s. The berserk draw and stow are
the second gun's own hand's reach to its own hip and back, the second gun firing only once it is up. A two-bone IK poses each arm
over the clips (the legs walk or run on), the wrist turning to the holstered gun's grip, so at the hip the gun in the hand is exactly
where the holster has it and nothing pops; a gun moves only with the hand that holds it. The full account, with the mirrored arms, is
in [skills/other-characters-skills.md](../skills/other-characters-skills.md) ("Demo-own skills", "Kingman's two holsters, his two
hands and the swap").
Tex's ramps, Brutus's, Flint's and Hawk's places are the game's as above, their guns placed at once.

`BF_WEAPON_LOG=1` (pickups.md; also each switch an AI member's or bot's weapon poll makes, #931:
[squad/weapon-poll.md](../squad/weapon-poll.md)) prints, whenever it changes, where each gun hangs (in the hand, the
second hand, or stowed at which hardpoint and bone) with its class and stance (Kingman's: in which hand, #410), and (#410) when one
of Kingman's hands takes a gun at its hip or lets it go there. `BF_REACH_LOG=1` (#410) prints his reaching hands each frame (the
skills page).
Checked (#297) on
the test map (`--test`), with it:

* #61 take04's recreation (pickups.md, with `BF_TEST_SWITCH=10.0,13.0`): Tex's LZR-50 (slot 2)
  hangs on his left ramp before the swap and after it, as at take04's 1.0 s and 9.0 s (it had hung
  on his right one); after each Q the stowed gun is there again (the L-Shot-50 at 11.47 s, the
  LZR-50 at 14.47 s), having gone right ramp, Spine2, left ramp at the clip's drop, 1.20 and
  1.40 s;
* #68 take02's switch (`BF_TEST_WEAPON="Confed LZR-23;RVG50 Minigun" BF_START_WEAPON=1
  BF_TEST_GOTO=0,0,0,-1.5 BF_TEST_SWITCH=2.0,5.0`, every frame): the Minigun put on the right
  ramp at the drop (2.53 s) and carried over to the left as the take's (from 22.15 s on the right,
  22.55 s on the left; the demo's clip runs at its data's rate, slower than the take's: see
  **The crosshair** below);
* Tex swapping his Minigun for an MK-ASLT (`BF_TEST_GUN="MK-ASLT,3.6,0.3"`, the same weapons; the
  swap alone runs with `--test BF_TEST_WEAPON="Confed LZR-23;RVG50 Minigun" BF_START_WEAPON=1
  BF_TEST_GOTO=0,0,0,-1.8 BF_TEST_WALK=1 BF_TEST_GUN="MK-ASLT,3.0,0.0" BF_TEST_SWAP=5`: the gun
  is his target from 1.53 s and the pickup starts at 5.33 s; at a run, without `BF_TEST_WALK`,
  he loses the gun and never swaps): the
  rifle goes to slot 2 (`Sc_w_drop_cannon_pickup_rifle`) and is held in `Sc_w1_*` (it had been
  `Sc_w2_*`: lower in the hands, as the Minigun; side view with `BF_VIEW_YAW=1.4
  BF_TEST_TRIGGER=4.0-5.0`, the carry and the ready pose against the old build's);
* Brutus (#52's recreation: the LZR-50 to slot 2 after the switch), Flint (an LZR-10 to slot 2)
  and Hawk (a Saryl-23 to slot 1), each with two Qs after: their guns' hardpoints and stances as
  before (each slot on its own, Flint's and Hawk's by the slot, Brutus's by the class).

Checked (#888, **Every type by its own mode** above) against main's 6cf0e02e, with `BF_MUTE=1
BF_BACKGROUND=1 BF_SETTINGS=none`:

* the stance sets' clips, by the "slot 1 clips" and "slot 2 clips" lines of the spawn log:
  * a deathmatch (`BF_MAP=mp1 BF_DEATHMATCH=1 BF_BOTS="flint;hawk;tex;brutus;feral colonist"`, 3
    frames): main gave each of these bots stance 1's clips in both sets. Now slot 2's set is the
    `Sc_w2_*` one, the clip indices of #888's leads (carry idle, walk, run, dash, back walk, back
    run / ready idle, walk, run): Hawk 93, 116, 111, 81, 65, 64 / 108, 110, 109; Flint 93, 115, 111,
    81, 67, 66 / 108, 110, 109; Tex 108, 130, 126, 94, 80, 79 / 123, 125, 124; Brutus and the Feral
    Colonist 108, 136, 128, 88, 74, 73 / 125, 127, 126. Slot 1's lines are unchanged;
  * a squad deathmatch (`BF_MAP=sdm_e34 BF_MATCH=0.5,-,0,0,1`, 3 frames): the same for Brute
    Force's four and the Feral Hunting Pack's four;
  * e06's Meancast (`--test BF_MAP=e06 BF_TEST_NPC="1,h_f2dc336e,neutral,frozen,-112.4,93.6,,168"
    BF_ENEMY_LOG=1`): its LZR-50 in stance set 2, which is now Brutus's 108, 136, 128, 88, 74, 73 /
    125, 127, 126, and its MOTION table logged with the `w2` lines;
* the data, by the ignored test `stance_two_resolves_as_stance_one_in_the_data` (play_enemies.rs;
  `cargo test --bin bf_play -- --ignored stance_two_resolves --nocapture` with `BF_DATA_DIR`): of
  the 22 motion sets' 838 MOTIONs, every slot on the five two-stance sets resolves at both stances
  or at neither (so `Motions::has`, stance 1's, answers for both), on the other 17 a slot found at
  stance 2 is stance 1's clip, and their 90 loaded types are of pickup mode 0 (57) or 4 (33);
* the pose, in captures:
  * a line-up of frozen NPCs on the test map (`--test BF_TEST_GOTO=0,8,0,8 BF_TEST_FREECAM=0.5,0,1.3,5.2,0,-4
    BF_NO_HUD=1`, four `BF_TEST_NPC` at x -3, -1, 1, 3, z 0, 30 frames; `BF_START_WEAPON=1` for the
    second guns). With their second guns, the deathmatch Hawk holds her Bower 20 two-handed across
    her body and Flint her Foley one-handed at her side, as the campaign Hawk holds her LZR-23 and
    Flint her LZR-10 (main: the other way round). mp_tex's Minigun and the Feral Colonist's are low
    in both hands (main: chest high, in the rifle set). Hawk's Foley, Flint's MK-ASLT, the feral's
    Bower 20 and Tex's LZR-23 are unchanged;
  * each bot standing at its start in a deathmatch (`BF_MAP=mp1 BF_DEATHMATCH=1 BF_TEAM=blue
    BF_BOTS="<name>:red" BF_TEST_HEALTH=9999 BF_NO_HUD=1 BF_VIEW_AT=8.6,21.7,24.46,90,-10`, 60
    frames): the same changes;
  * mp_tex controlled, seen from behind (`--test BF_MAP=mp1 BF_TEST_SQUAD_SLOT="0.3,me,mp_tex"
    BF_NO_HUD=1`, 60 frames): both arms out to the Minigun at his hips, as the deathmatch Tex on
    his Minigun in todo/dm-bots/D2a-respawn-p1-kills-p2-x3.mp4 (P2's half, 5.0 s); main's hung his
    left arm down at his side. The deathmatch player that `BF_CHARACTER` picks plays the squad's
    Tex (`pick_clips`) and is unchanged;
  * e06's Meancast (the recipe above with `BF_NO_HUD=1 BF_VIEW_AT=-115.82,30.1,94.33,-78,-10`, 330
    frames, every third saved): its LZR-50 low in both hands, in place of chest high;
  * the campaign's maps, by #888's tester: the change shows on e06, e10, m01_a, m01_b and every
    m05 zone (m05_a, m05_b, m05_c, m05_d, m05_x, m05_y), wherever a feral holds a cannon;
  * the editor's pictures (`--edit BF_EDITOR_TOOL=0.3,npcs BF_EDITOR_SEARCH=0.5,<text>
    BF_EDITOR_THUMBS=1.2,<folder>`): the five Meancasts, mp_tex and the squad deathmatch Tex now
    stand in their cannon carry; the campaign Tex and the 25 Shrike rows are the same pictures as
    main's;
* nothing else, frame for frame (`tools/capture_diff.py frames`, and `state` on `BF_STATE_LOG=1
  BF_STATE_ALL=1` logs, which cover the characters off the screen): e34 with its fight
  (`BF_MAP=e34 BF_TEST_WARP="11,me,-6,-61,0" BF_TEST_HEALTH=5000`, 450 frames, every third saved:
  0 of 150 differ; 600 frames, 623 state lines the same), the tutorial (450 frames, every third: 0 of
  150), a deathmatch with seven bots on single-stance sets (`BF_BOTS="confed marine;militia;gunthar
  ghent;mctavish;shadoon;hunter lord;shrike heavy"`: 0 of 200 pictures, 623 state lines the same),
  e06's 13 s opening (the frames before the Meancast's) and the controlled campaign Tex in a
  deathmatch; `BF_SCHEDULE_DUMP=1`, sorted, the same lines as main's.

**Which mesh a gun is drawn with (#994, `bf/weapon.rs` `close_up_mesh`).** An archetype lists its
meshes (h_ea783362), each with a `lod-switch`. Up close the game draws the first in the list whose
switch is at or below 1, on every node of a model: FUN_00157e10 picks it for the LOD value, which
FUN_00156050 makes from the distance and which is 1 up to the level's `level-of-detail` start, so
the detailed mesh is the one the player sees from the character's own hand. Reloaded draws that mesh
at any distance (it doesn't switch by distance). Before #994 it took the least switch, cut to a
whole number, which for a list of 1 then 0 is the far-away mesh: 56 archetypes, 26 of the 27 hand
guns among them (all but the Saryl-23), eight grenade models (not the Sonic, Light or Molotov's),
four magazines, two OrgSen and two "Alien Technology Acquired!" pickups and fourteen level objects,
mostly with about half the triangles of the mesh the game draws. Everything that reads a model's
geometry gets the same mesh: guns in the hand and lying on the ground (a lying one rests on its
mesh's own shape, so it can come to rest a little differently: on the test map six of the dropped
pickups settle a few centimetres away, one 23 cm), grenades, level pickups (set with the mesh's
bottom on the floor), level objects and their remains, a breakable's hit box (`play_scenery.rs`, at
most 15 cm apart, on the m07 breakable h_ef4757b6) and a grenade's bounds where it has no sphere,
and the editor's pictures (their cache version is 3). The levels' collision comes from the
archetypes' physics blocks, which this doesn't touch (every level has collision data; a level
without it would hit a model's drawn triangles). The muzzle and hand points are the archetype's
hardpoints, which don't come from the mesh.

Verified (#994): the unit test `close_up_mesh_is_the_first_at_or_below_1` (its cases include the
three lists with two switches at 0); over every objects archive, 446 archetypes list more than one
mesh, the pick is the first listed in all of them and it changes for exactly those 56; before and
after pictures, with a temporary switch back to the old pick that was never committed (the 27 hand
guns, the eight grenades and the eight pickups and props laid on the test map, the fourteen level
objects from a free camera on their own levels, ten of the guns in the hand in third and first
person, and the editor's pictures: 37 rows of the object tool and 6 of the scenery tool change, and
a cache left from before, `v2-<stamp>`, isn't read); and `BF_STATE_LOG` of guns switched and fired
on the test map, where only the dropped pickups differ.
