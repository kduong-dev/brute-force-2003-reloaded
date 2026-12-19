*Part of [squad/](README.md).*

# AI squad members heal themselves (#329)

`play_heal.rs`, with the heal itself in `play_pickups.rs` (`medkit_used`, the player's own medkit's code:
[pickups/health-pickups.md](../pickups/health-pickups.md)). An AI squad member under half its health uses one of the
squad's medkits by itself, and the Squad Command menu's **Medkit** orders one to
([squad-command-menu.md](squad-command-menu.md)). Every function cited has a row in the code map
([ai.md](../code-map/ai.md), [other.md](../code-map/other.md), [characters-and-motion.md](../code-map/characters-and-motion.md),
[hud.md](../code-map/hud.md)); the takes (take01-take15), what they measured and the leads are in `todo/329-ai-heal`
(`spec.md`, `leads.md` and its two follow-ups).

## What the game does

* **The poll** (FUN_0001ab90, from the AI update FUN_0001afe0 at 0x1b173, every AI frame in every command mode;
  squad brains only, brain+0x3c4 bit 8). A brain timer (brain+0x378) holds it back. Once it has run out it restarts at
  0.5 s and the test runs: `trunc(hp x 100 / max) < <ai h_1a6e5c6e>`, the type's `ai-data` threshold (50 on the four;
  FUN_00188470 reads it, FUN_0001ff70 copies it into the type's AI settings). Under it, EVT_HEALTH_LOW (5) is posted
  unless one is queued already. So 32 of Hawk's 65 (49%) posts and 33 (50%) doesn't (take11), and a member still
  under half after a heal posts again at the next check. The controlled character's brain runs no AI update, so the player is never
  healed this way. Its timer still runs down under the player (the off update 0x1a220), so a member let go checks at
  its first AI frame. The level's characters post theirs from the damage handler (0x3e756-0x3e834), which skips squad
  brains.
* **The draw** (the goal machine through FUN_0003b750), from the mode's personality
  (`common/ai/personality.xml`):

  | Mode | Personality | EVT_HEALTH_LOW's entry | What shows |
  |---|---|---|---|
  | FOLLOW (Cover Me) | h_169b2725 | GOAL_HEAL_SAFE (39) at 23 | the follow is ended and started again: a kneeling member stands up (~0.65 s, take06) before the use |
  | WINGMAN (Fire At Will) | the member's own (Hawk h_034f123e, Tex h_ebe6044c ...), h_ea20a17d's entry | GOAL_HEAL (20) at 23 | the same end of the follow: a running member slides to a stop (~0.4 m, ~0.3 s, take08), uses, and runs on ~0.35 s into the clip |
  | GUARD (Stand Ground) | h_155e52d6 | GOAL_HEAL_SAFE at 21, with QG allow_combat and allow_cover | GOAL_IDLE_VARY's end asks no stand: a kneeling guard heals kneeling (take07); the allow flags go a0 -> a3 at the draw |
  | MOVE_OUT (Move To) | h_0f69b8b2 | GOAL_NOOP with QG_HEAL at 23 | nothing is ended: QG_HEAL (0x3a524 / 0x3a534) starts the heal itself and the member uses while walking or running on its route (take12) |

  A drawn heal goal is pushed over the running one, which is ended first (a snapshot of the heal record is made
  before, FUN_00048360). Its start refused, the snapshot is put back (FUN_00048da0) and the event dropped: nothing
  shows (take02: 11 refused draws, no clip, no posture change). Taken, the goal pops at once with the use armed and
  the goal under it starts again. The event waits only behind a running goal whose own event ranks as high, as the
  heap's front is taken (code, not filmed): GUARD's 21 behind the grenade throw's EVT_TGT_IN_GROUP 21.75 and
  EVT_TGT_ENTRENCHED 21.5, and every mode's behind EVT_GRENADE_NEAR's 28 (the dive) and event 93's 27 (GOAL_HIDE;
  none in MOVE_OUT). The fight's EVT_ENEMY_SEEN (18) and the damage events (20-20.3) rank under every heal entry, so
  a hurt member heals in a fight, a guard too.
* **The start** (0x348d0): the member's motion set needs a use_item overlay. It walks the squad store's healing
  category (5) from index 0 for the first stack with **2 or more**: the 80-point Medkit (5, 0), else the 60-point one
  (5, 2). **The AI never spends a stack's last medkit**, and each stack is tested alone, so one of each heals nothing.
  It records the stack and its heal (brain+0x890 / +0x892) and makes it the member's selection
  (0x349ef-0x34a02). Then the skill's +0x114 (0x13d3f0: Tex's berserk, Flint's targeting, McTavish's): with the skill
  on, GOAL_TOGGLE_COMBAT_SKILL is pushed over the heal goal (FUN_00024540, mode 1) and the heal goal stays on top
  until its own use is done, the member holding still. FUN_00024540 refuses any push while the record on top is of a
  class with bit 0x20 (FUN_000560c0's table), and GOAL_HEAL (20) is one. So the toggle path works from GOAL_HEAL_SAFE
  (FOLLOW, GUARD: take13) and never from GOAL_HEAL (WINGMAN, the menu's Medkit: take15). Else the use is armed: the
  record's pending bit (bit 15).
* **The use** (the hook FUN_000481a0 at 0x1b32e, every AI frame while armed, every mode; the use step FUN_000480f0).
  It waits for the selection to show the stack, then tries the player's own item use (FUN_00121170), again each frame
  for as long as it's refused: a use under way, a gun in the second hand, the stack empty (its test is `> 0`), then
  FUN_00117210's tests: an overlay playing, the lock char+0x225 (two frames after an overlay ends, FUN_00117480),
  dead, a current or queued MOTION with block-overlay (MOTION+0x252 bit 1, the `<MOTION>`'s h_0972789f: the four's
  dodges, dive and grenade throw, Hawk's bypass, Tex's disarm and berserk motions, Flint's sniper motions) or of type
  MT_TRANSITION (a posture change), the skill not free; then not hurt (0x147070). So a use armed during a dodge waits
  for the dodge's end. A record with no stack (a start that emptied it and refused over an armed use, the menu's
  Medkit with no stack of 2 or more) waits for a selection that never shows, its pending bit set, until a start writes
  it again (FUN_000480f0). Taken (FUN_00121170 -> FUN_0014abc0), the stack's count drops at once in the squad's one
  store (take01: Medkit 3 -> 2 in the use's frame) and the use_item clip plays: the medkit in the hand at its
  1a6b4920, the heal (health + the type's h_0a811e94, held to the maximum; 0x146f40), the medkit sound h_1538baad and
  the "healed" line at its 0a6e8f79 (0.17 s), the medkit let go at its 19f8311b (0.77 s; it falls and stays on the
  ground), the overlay over at 1.03 s, when the pending bit clears. A start during a use (a second post) re-arms it:
  the second use waits for the first overlay's end and the lock (take14: 10 -> 90 -> 170 of 200, Medkit 4 -> 2). If
  the first heal filled the member, the re-armed use waits, refused as not hurt, for its next damage, as the menu's
  armed one does (the use step has no limit: code; seen in the demo when a dodge held the draw back, "How it was
  checked").
* **The menu's Medkit** (FUN_000c1280 at 0xc156f: `FUN_00024540(brain, 20, 2, ...)`). Refused before it ends
  anything while a goal of class 0x20 runs (a dodge, a dive). Else the running goal is ended and GOAL_HEAL started at
  once, with no health threshold and no order line. Taken, the use is armed, and at full health it **stays armed**,
  refused as not hurt, until the member's first damage of any size, which it heals at once (take03: 3.3 s armed,
  then 57/65 written, used the next frame). Refused (no stack of 2 or more, take10; a skill on, take15), the record
  is popped. Either way the follow starts again: a kneeling member stands up (take10).
* **The hand-over and death** (leads follow-up 2). Nothing on the hand-over's path writes the heal record: a use
  under way plays on and heals the character it plays on, under the player or not. A member let go clears its
  pending bit at its first AI frame once the overlay is over; one armed but not started waits for a selection the
  hand-over replaced (FUN_000c8fa0), so it lies dormant until a start writes both again. The set dead
  (FUN_00112830) cuts both overlay slots (0x1128be-0x1128d9): no heal if the use event hadn't come, and the medkit
  stays spent.

## What the demo does

* `heal::frame` runs for each AI squad member (not the controlled character, not a level character) from play.rs
  `update_player`, before its command's other events and its goal: the lock's bookkeeping, `poll`, `hook`, then
  `machine` (the heal goal's update or a queued EVT_HEALTH_LOW's draw, skipped while a script holds the member, whose
  brain runs no goal machine). Nothing runs while the game's clock stands (the menus). The controlled character's
  poll timer runs down in `off_update`; the dead's use is cut in `dead`.
* The state is `Heal` on the member's `Command` (play_brain.rs): the poll's timer, the queued event, the record (the
  stack, its heal, the started and pending bits) and the heal goal while its toggle path keeps it on top. A mode
  change (`Command::set_mode`, FUN_00018040) drops the goal and the queued event and leaves the record.
* The store is the controlled character's (play_inventory.rs): `find_stack` reads its `medkits` (5, 0) and its
  healing `others` (5, 2). The use is the player's own: `Player::using` plays the stance's use_item clip
  (`step_player`), and play_pickups.rs heals at its use event, plays the sound from the member's own queue (heard at
  its place) and asks for the healed line, holds the medkit in the hand and lets it go.
* **In a hummer's seat** (#561, the product owner's decision, 2026-12-11; [riding.md](riding.md)): a member riding in the player's
  hummer heals as on foot. Its `heal::frame` runs before the seat holds its body still (play.rs `update_player`), the use plays
  on its body (drawn sat in its seat since #668, [riding.md](riding.md#sitting-in-the-seats-668): the use clip's arms over the
  seated legs; hidden before, and still for the hunter lord, the hounds and the Shadoon), and the heal, the sound and the healed
  line come at the clip's same events. The used medkit isn't let go
  for anyone aboard (play_pickups.rs `let_go`, `vehicle_riders::aboard`): the drop would land inside the hull and stay where the
  hummer was. `BF_HEAL_LOG` says "the clip's 19f8311b: in a hummer's seat, the used medkit isn't dropped".
* The draw's rank uses play_squad_hit.rs's `floor` (a queued event that doesn't rank above it waits, logged once).
  Its floors are the fight's 18 and a turret's 18.5, under every heal entry: the throw and GOAL_HIDE, whose events
  outrank the heal, aren't the demo squad's goals, and the dive holds the event as a class-0x20 goal does.
* The block-overlay MOTIONs the demo plays are the dodge and the dive (`Action::Dodge`, `Action::Dive`, and asked:
  `Player::dodge_request`, `Player::dive_from`): `refusal` gives `BlocksOverlays` for them, in FUN_00117210's
  order (the current motion's bit and type, then the queued one's). The demo's throws, Hawk's bypass and Tex's
  disarm are overlays or special uses, refused as `Overlay`; Tex's berserk set is its overlay filter (`Overlay`),
  Flint's sniper set her skill's +0x14 (`Skill`).
* GOAL_TOGGLE_COMBAT_SKILL is play_orders.rs's (`toggle_ability`, #333); `skills::heal_toggles` is the skill's
  +0x114 (Tex and Flint true).
* The poll's first check is at the member's first AI frame, the four's in the same frame: the brain's constructor
  leaves the timer stopped (FUN_000163f0, 0x1674c-0x1676a) and the poll starts a stopped one (code).
* **The demo's own, each a guess where it's made:** the two-frame lock is kept as `LOCK_TIME` (2/30 s) and set only as
  the use_item overlay ends; a restarted follow starts the demo's idle over (`still_time`), where the game draws the
  idle pause again at once; MOVE_OUT's restart (the menu's Medkit to a moving member) plans its route again; the list
  of overlays that refuse a use (`refusal`'s `busy`); a class-0x20 goal is a dodge or a dive (THROW_GRENADE, STUN and
  KNOCKDOWN aren't a squad member's in the demo); the SDM squads' GOAL_ATTACK_SM_GUTTERBALL (h_f1f9fd24's 1 in 5) is
  struck out, as its start would refuse without a Roller stack.

## Test hooks

* `BF_TEST_SQUAD_HP=<who>,<hp>[/<max>],<s>[;...]`: at `<s>` s of the controlled character's clock, squad character
  `<who>` (brutus / flint / hawk / tex, or 0-3; the controlled one too) gets `<hp>` hit points (and `<max>` as its
  maximum) with no hit: no damage event, no hurt line, no reaction (the takes' `!hp`). Each entry once a map, on that
  map's clock (`heal::new_map` from play.rs `begin_play`). On the test map it starts the four
  (testtools/test-hooks.md).
* `BF_HEAL_LOG=1`: each member's post, draw (the goal, the personality, the allow flags before and after), start (the
  stack and its heal, or refused and why), toggle push, use (taken with the count, or refused and why, each reason
  as it changes), heal, let-go, overlay end, death cut, the menu's Medkit, with the sim time. `=2` adds each of the
  poll's checks that doesn't post; `=3` adds a row a frame for each AI member (hp, action, gait, place, speed, the
  use's time, the medkit in the hand, the record's bits, the goal, the lock, the selection, the store's two stacks).
* With them: `BF_TEST_INV=Medkit:<n>,Medkit60:<n>`, `BF_TEST_COMMAND` (`"2:hawk:0.4;3:medkit"`, `stand`, `fire`,
  `move` with `BF_TEST_CURSOR_AT` and `accept`), `BF_TEST_SQUAD_SKILL=tex,<s>`, `BF_TEST_HURT`, `BF_TEST_HEALED=1`,
  `BF_SOUND_LOG`, `BF_ORDER_LOG`, `BF_SKILL_LOG`, `BF_CHATTER_LOG`.

## How it was checked

The base: `BF_MAP=e34 BF_CHARACTER=tex BF_SCRIPT=off BF_TEST_NO_HOSTILES=1
BF_TEST_GOTO=-83.39,-82.79,-83.39,-82.79,27 BF_TEST_GO_AT=999 BF_MUTE=1 BF_BACKGROUND=1 BF_CAPTURE=<dir>`, a fixed
view on the squad's spot with `BF_VIEW_AT=-92.0,28.3,-83.9,-16,-14`, `BF_HEAL_LOG`, and the takes' store,
`BF_TEST_INV=Medkit:3,Medkit60:0`, where a row gives no `BF_TEST_INV` of its own (e34's own start carries 6
Medkits and no 60-point stack, play_inventory.rs). Times are the sim clock in 1/15 s
steps: the AI's lines carry the step's start, the heal's and the let-go's (play_pickups.rs, after the clip has
stepped) its end, so a heal logged 0.2 s after its use lands in the use's third step, the clip's 0.17 within it.

| Item (take) | Recipe (with the base) | The demo |
|---|---|---|
| A1 threshold (take11) | `BF_TEST_SQUAD_HP="hawk,33,5;hawk,32,12" BF_HEAL_LOG=2`, 210 frames | 13 checks of 33/65 (50%) from 5.33 to 11.73, no post; 32 (49%) written at 12.07, posted at 12.27. Tex's 57/58, Brutus's 52/53 and Flint's 44/45 are the unit test `the_poll_posts_under_half` |
| A2 the last medkit kept, the rhythm (take02) | `BF_TEST_INV=Medkit:1,Medkit60:0 BF_TEST_SQUAD_HP="hawk,20,2"`, 180 frames | 22 posts 0.533 s apart (8 steps; the game 494-514 ms) from 2.13 to 13.33, each start refused (no stack of 2 or more). Against main's build with the same recipe, only the radar's health segment differs: nothing on Hawk |
| A3 standing FOLLOW (take01) | `BF_TEST_INV=Medkit:3,Medkit60:2 BF_TEST_SQUAD_HP="hawk,20,2"` | written 2.00, post and draw 2.13, use 2.20 (the next step), Medkit 3 -> 2 there, heal 2.40 (20 -> 65), let go 3.00, overlay over 3.27 (the game: heal 0.17-0.19 s, let go 0.75-0.76 s, end 1.03 s after the use). She stays where she stands |
| A4 which stack | (b) `Medkit:1,Medkit60:2`, `"hawk,20/100,2"`; (c) `Medkit:1,Medkit60:1` | (b) (5, 2) 2 -> 1, 20 -> 80/100 (h_f5123ace's 60), the Medkit stays 1 (take05); (c) every start refused, no use |
| A5 two heals (take14) | `BF_TEST_INV=Medkit:4,Medkit60:0 BF_TEST_SQUAD_HP="hawk,10/200,2"` | use 2.20, heal 2.40 (10 -> 90); the post at 2.67 re-arms (refused: a use under way), the one at 3.20 too, refused by the lock at 3.27 as the overlay ends, use 3.33, heal 3.53 (90 -> 170); Medkit 4 -> 2 |
| B1 kneeling FOLLOW (take06) | `BF_TEST_INV=Medkit:3,Medkit60:0 BF_TEST_SQUAD_HP="hawk,20,6"` (she has knelt by then) | draw 6.40, the use refused through the stand-up 6.47-6.93 (0.53 s; the game ~0.65), use 7.00, heal 7.20: 0.8 s after the draw (the game 0.98), 1.13 s after the write (1.2-1.3) |
| B2 GUARD (take07) | `BF_TEST_COMMAND="2:hawk:0.4;3:stand" BF_TEST_SQUAD_HP="hawk,20,8"` | draw 8.53 with allow 0 -> 3, use 8.60 crouched with no stand-up, heal 8.80, she stays down |
| C1 WINGMAN (take08) | `BF_TEST_GOTO=-83.39,-82.79,-43,-80,27 BF_TEST_GO_AT=5 BF_TEST_COMMAND="2:hawk:0.4;3:fire" BF_TEST_SQUAD_HP="hawk,20,6.3" BF_HEAL_LOG=3` | goal 20 drawn at 6.40 as she sprints (8.5 m/s); stopped by 6.60 (0.46 m in 0.2 s), use 6.47, heal 6.67, walking again at 6.80 (0.33 s into the clip; the game ~0.35) and running with the clip playing |
| C2 MOVE_OUT (take12) | `BF_VIEW_AT=-96.5,28.9,-87.0,-90,-8 BF_TEST_COMMAND="2:hawk:0.4;3:move;5:accept" BF_TEST_CURSOR_AT=-76.5,-86.0 BF_TEST_SQUAD_HP="hawk,20,4.6"` | GOAL_NOOP with QG_HEAL at 4.80, use 4.87 walking, heal 5.07, into a run mid-clip; her place every 0.6 s and her arrival (7.47) the same as a run without the write |
| D1 Tex's toggle path (take13) | `BF_CHARACTER=brutus BF_TEST_SQUAD_SKILL=tex,3 BF_TEST_SQUAD_HP="tex,30,6" BF_SKILL_LOG=1 BF_ORDER_LOG=1` | draw 6.40 pushes GOAL_TOGGLE_COMBAT_SKILL, berserk off at 7.00 (0.6 s; the game ~0.45-0.6), use 7.47 (1.07 s after the draw, as the game), heal 7.67 (30 -> 110), goal 39 popped at 8.53 (2.1 s still; the game ~2.2), one post |
| E1 armed at full health (take03, take04) | `BF_TEST_COMMAND="2:hawk:0.4;3:medkit" BF_TEST_SQUAD_HP="hawk,57,7" BF_ORDER_LOG=1` | the order (sim 2.20, under the menu) arms the use, refused as not hurt; 57 written at 7.07, used that AI frame (no post: 87%), heal 7.27 (57 -> 65), Medkit 3 -> 2. Without the order (E1b, `"hawk,57,5"`, 240 frames): nothing |
| E2 the menu while hurt (take09) | `BF_TEST_COMMAND="1.5:hawk:0.4;2.4:medkit" BF_TEST_SQUAD_HP="hawk,45,1"` | the use at the first AI frame after the menu (sim 1.73), heal 1.93; no order line; Hawk's healed line refused (no variant out of a fight, as the game's) |
| E3 one medkit (take10) | `BF_TEST_INV=Medkit:1,Medkit60:0 BF_TEST_COMMAND="5:hawk:0.4;6:medkit" BF_TEST_SQUAD_HP="hawk,45,1"` | refused (no stack of 2 or more), counts unchanged; the kneeling Hawk stands up (5.27-5.80, 0.53 s; the game ~0.64) |
| E4 berserk Tex (take15) | `BF_CHARACTER=brutus BF_TEST_SQUAD_SKILL=tex,3 BF_TEST_COMMAND="6:tex:0.4;7:medkit" BF_TEST_SQUAD_HP="tex,92,9"` | refused (GOAL_HEAL's class refuses the toggle's push), berserk on, the selection Medkit, nothing armed: 92/115 later heals nothing. In WINGMAN at hp 30 (`"6:tex:0.4;7:fire"`, `"tex,30,8"`): a post every 0.53 s, each goal 20 refused, berserk on, no heal (the spec's E4b) |
| F sound and line | `BF_CHARACTER=tex BF_TEST_SQUAD_HP="brutus,20,2" BF_TEST_HEALED=1 BF_SOUND_LOG=1 BF_CHATTER_LOG=1` | h_1538baad once at the heal (2.33, at Brutus: gain 0.57 at his distance), his healed line at 2.40 |
| G the medkit | the A3 and B2 captures | in the hand from the reach event, let go at 0.8 s, falls and stays on the ground |
| I none where none should come | `BF_TEST_SQUAD_HP="tex,23,2;hawk,39,2" BF_TEST_HURT="flint,200,2"` | the controlled Tex at 20% and Hawk at 60%: no post; Flint dead: nothing |
| A hit under half: the reaction first | `BF_TEST_INV=Medkit:3,Medkit60:0 BF_TEST_HURT="hawk,40:by=tex,2" BF_HEAL_LOG=3` | 65 -> 25 at 2.00: EVT_DAMAGED_BY_PC's dodge (2.07-3.53) first; EVT_HEALTH_LOW, posted at 2.13, waits through it (class 0x20), drawn at 3.60, use 3.67, heal 3.87. The poll's next post (3.73, before the heal) re-armed the record: refused as not hurt from 4.80, it waits for her next damage |
| A use armed through a dodge (the review's case) | `BF_HEAL_LOG=3 BF_TEST_INV=Medkit:4,Medkit60:0 BF_TEST_SQUAD_HP="hawk,10/200,2" BF_TEST_HURT="hawk,5:by=tex,2.9"`, 80 frames | as A5 to 2.73 (10 -> 90 at 2.40, the post at 2.67 re-arms, refused: a use under way); Tex's hit at 2.93 (85/200) asks the dodge, which plays 3.00-4.67; the use is refused by the lock at 3.27, then as a dodge (block-overlay) from 3.33 to its end, and taken at 4.73, the first frame after it (Medkit 3 -> 2), heal 4.93 (85 -> 165). The post of 3.20 waits through the dodge (class 0x20) and is drawn at 4.73 after the use, which re-arms the record: a third use at 5.87 (165 -> 200, Medkit 2 -> 1). Before the fix the second use was taken at 3.33, inside the dodge. The frames: the dodge with nothing in her hand, the use clip from 4.80 standing |
| A pending use whose record lost its stack | `BF_TEST_INV=Medkit:2,Medkit60:0 BF_TEST_HEALTH=60 BF_TEST_MEDKIT=4.5 BF_TEST_ITEM=Medkit BF_TEST_COMMAND="2:hawk:0.4;3:medkit;6:hawk:0.4;7:medkit" BF_TEST_SQUAD_HP="hawk,57,9"`, 165 frames | the first order arms Hawk's use (refused: not hurt); Tex's own medkit at 4.53 leaves 1; the second order's start is refused at 5.13 (no stack of 2 or more), the record emptied: the use refused as "no stack in the record", its pending bit kept; 57/65 at 9.07 heals nothing |
| Death during a use | `BF_TEST_SQUAD_HP="hawk,20,2" BF_TEST_HURT="hawk,30,2.25"` | use 2.20 (Medkit 3 -> 2), killed at 2.27: the use cut, no heal |
| Hand-overs | `"hawk,20,2"` with `BF_TEST_COMMAND="2.2:hawk:0.1"` (after the heal), `"1.65:hawk:0.1"` (between the use and the heal); the player's own medkit (`BF_TEST_HEALTH=60 BF_TEST_MEDKIT=1.5 BF_TEST_ITEM=Medkit`) with `"0.95:hawk:0.1"` | the use plays on under its new owner: Hawk's heal at 2.40 under the player, let go under the player; Tex's own heal at 1.73 under the AI; a member let go clears its pending bit at its first AI frame |

The pictures, set beside the takes' (take01 A3, take06 B1, take07 B2, take12 C2, take03 E1): the use clip in the
stance the member is in (standing, kneeling, on the move), the medkit in her hand and dropped at her feet, the
radar's segment refilling at the heal (A3: empty from the write's frame, full again at the heal's, not at the use's,
#303's channel). Where they differ: the game's Hawk kneels 0.1-0.3 s after a heal in FOLLOW (4
times in 9) and the demo's idle doesn't redraw at the restart; in E1 the demo's Hawk had knelt by its idle before the
write and healed kneeling, where take03's stood; the demo's medkit is held at her side (#361's hold) where the game's
swings up to her chest; the stand-up is 0.53 s against the game's ~0.65 (play.rs's crouch2stand with its 0.2 s
fade).

**No change where nobody heals.** Against main's build before #329 (6c1cf45, the same hooks): 0 differing frames and
the same `BF_STATE_LOG` lines (but entity ids, testtools/captures.md) in the squad at rest on e34 (240 frames), the
#319 menu's orders (Stand Ground, Fire At Will, Cover Me, Move To; 330), Toggle Ability to AI Tex (150), the
player's own medkit (#361's recipe, 75) and the e34 walk with the squad following (300). The schedule
(`BF_SCHEDULE_DUMP`) is the same: the heal runs inside systems that were there. Two runs of A5 and of E1 gave the
same frames, the same state lines (but entity ids) and the same heal logs. After the review's changes (the dodge and
the dive refusing the use, the record with no stack, the hook's per-map reset): the squad at rest (240) and the
menu's orders (330) again 0 differing frames against 6c1cf45 and the same state lines (but entity ids), and A3, A5,
E1 and the hit under half give the same heal logs as before them.

**In a hummer's seat** (#561, on sdm_e10 with `--test BF_START=10 BF_TEST_MOVE_OBJECT=fv_hummer_0,0,20.2,-23,99.6 BF_VEHICLE_LOG=1
BF_HEAL_LOG=1 BF_PICKUP_LOG=1 BF_TEST_INV=Medkit:3,Medkit60:0 BF_TEST_VEHICLE_ENTER=1.5 BF_TEST_SQUAD_HP=hawk,20,3.0`, 150 frames): Hawk,
in the front passenger's seat since 1.53, is set to 20 of 65 at 3.07; EVT_HEALTH_LOW is posted at 3.20 and goal 39 drawn, the use taken
at 3.27 (the stack 3 to 2), "the clip's 0a6e8f79: hp 20 -> 65/65" at 3.47, "the clip's 19f8311b: in a hummer's seat, the used medkit
isn't dropped" at 4.07 and the use done at 4.33: the times of a heal on foot. Frames 45 to 66: nothing shows in or by the hummer. On
foot (the same without the ride, `BF_TEST_SQUAD_HP=hawk,20,1.0`) the medkit is dropped as before, and the frames are main's. Since
#852 turned the start points to face down their -z, the squad starts on Tex's other side from the hummer and Hawk boards its back
right seat, 10.6 m off; the heal's lines and times are the same (3.20, 3.27, 3.47, 4.07, 4.33: #852's build against main 0417746c).

## Not done

* The idle pause drawn again at a restart (spec H: the game's FOLLOW member kneels 0.1-0.3 s after a heal, 4 times
  in 9; the demo's idle kneels 1.2-2.7 s after it stops, as before): a follow-up with the squad idle's pauses.
* The heal against a fight (C3, C4: not filmed). From the code, a hurt member heals in a fight in every mode (the
  heal entries outrank EVT_ENEMY_SEEN and the damage events); GUARD's waits only behind the grenade throw's events,
  and the throw isn't a squad member's goal in the demo.
* The level's characters healing (their EVT_HEALTH_LOW comes from the damage handler).
* Not filmed, from the code only: Flint's toggle path, the skill-on cases in WINGMAN and MOVE_OUT, Hawk's 5 stamina
  for a use while stealthed (`skills::used_item`).
