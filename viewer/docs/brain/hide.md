*Part of [brain/](README.md).*

## GOAL_HIDE and GOAL_HIDE_SLOPPY, and event 93 (#453, part H of #26)

`src/bin/play_hide.rs` (the goal), the six posts in `src/bin/play_goals.rs` and `src/bin/play_vary.rs`, the calls' queue
`src/bin/play_alarm.rs` (which takes the event and starts the goal), the cover filter's hide variant `src/bin/play_cover.rs`
(`accepts_hide`) and the level reader's hide points (`src/bf/level.rs`, `src/bf/nav.rs`), from `think`. Read from the asm
of FUN_0002b5b0 (the start), 0x2b850 (the end), FUN_0002b8b0 (the update) and the six `push 0x5d` sites, on the analyst's
leads (`todo/453-hide/leads.md`); every function is in [code-map/ai.md](../code-map/ai.md). **No footage of it exists**: the
shot list that checks it (an e13 take, `todo/453-hide/shotlist.md`) is for afterwards, so what the dash and the wait look
like is the code's reading, not measured.

**What the ticket's repro shows, and doesn't.** The ticket's e13 sweep (three of five Fire Hounds "attack: stands" at 12.1, 24.9 and
33.5 m, one with its route over budget) assumed the game would post 93 there. By the code it doesn't: the posts need the target
**beyond the held gun's reach** as well as unapproachable, and the Fire Hound's Breath Attack (weapon h_0edc1617: bullet-type 2, range
90, no second timer, MIRV mode 0, falloff 0: FUN_00232520 = **90 m**) reaches 90 m, so a hound 12-34 m off with no route is within
it and "stands and breathes" (leads §7). The ticket's repro is therefore unchanged by this work (0 of 60 pictures differ from main's,
1036 log lines the same); what changes is any target **beyond** the gun (a hound 90 m or more off, a short gun against a far
target) and the staged cases below. Whether the game's hounds really stand there is what the shot list's E1 films.

### What the game does

An attack goal whose target is **out of the held gun's reach and can't be approached** posts **EVT_DEBUG1 (93, 0x5d)**
about it, `default`'s "place holder for EVT_CANT_ATTACK". The two tests are FUN_00023d00 (the target within the gun's
reach: `vary::beyond_reach`, per weapon `reach(weapon, distance)` against the two node positions apart) and FUN_00023ee0
(an approach may go: the contact's unreachable mark, the 2 s one FUN_0002e800 sets when its budgeted route fails:
`Goals::unreachable`). FUN_00023d00 asks FUN_0001a850 about each of the character's two hand slots: **both empty is "not within"**
(0x23d16-0x23d36); a slot is within when its reach is **at least** the distance (0x1a8f0-0x1a8ff, so beyond is a strict `>`); for a
type with +0x1a8 bit 0 (the squad's, `player_type`, h_e78efbb2) the first slot counts, or the second when FUN_00023cd0 says it has
ammo; any other type, either slot. The demo reads the gun in hand only (and a character with no gun reaches everywhere: the demo's
choice, see the guesses). The reach is FUN_0001a760's: FUN_00232520's (a bullet of type 2, a mesh projectile, adds the second
timer x the speed and the MIRV share to the range), 0.0 for a gun of damage falloff mode 2 whose damage at that distance is under
1.0 (only the squad's Bower 20: not modelled here; the weapon poll has it, #931) and 50 m for a flagged call FUN_00023d00 never makes.
Six sites:

| site | goal | when | then |
|---|---|---|---|
| 0x2e755 | GOAL_ATTACK's start (FUN_0002e490) | after its route attempt: not in reach and not approachable | the goal goes on |
| 0x2edc0 | GOAL_ATTACK's update | any state but the approach and an event point's route: not in reach, not approachable | **fails**, the goal is drawn again |
| 0x2ccf2 | ATTACK_VARY's start (FUN_0002c9d0) | as GOAL_ATTACK's | the goal goes on |
| 0x2d94f | ATTACK_VARY's update (FUN_0002d710) | not in reach and not approachable (0x2d807-0x2d81b; approachable starts the approach again) | **fails** |
| 0x319cc | ATTACK_GUARD's start (0x318d0; GUARD_CROUCH's calls it) | brain+0x3c4 bit 8 clear (0x319b3; FUN_00016ff0 sets it for the squad's types), not in reach; **no approachable test** | the goal goes on |
| 0x31c17 | ATTACK_GUARD's update (FUN_00031b40) | a target, brain+0x3c4 bit 8 clear (0x31c05), not in reach | **fails** |

Only the two ATTACK_GUARD sites test the squad bit: GOAL_ATTACK's and ATTACK_VARY's start posts call FUN_00023d00 then FUN_00023ee0 with
no such test. A character of a squad type (`CharacterType::player_type`) that is on another team therefore posts from the first four
sites and never from the last two (`vary::Ctx::squad`).

`default` answers 93 with **GOAL_HIDE (5)**, priority **27**, the one-shot decay 86.86, weight 1: over the fight's 18, GOAL_ALERT's 26,
PATH_TOWARD_HOME's 20.19 and everything the demo's brains hold but a scripted goal, a dodge, a stun or knock-down and
USER9's 99 or the involuntary USER2's 100. The Fire Hound's personality h_060e2458 and its parents have no entry for 93, so
the hound takes `default`'s. EVT_USER1 (the friend-death entry's spawn, 15.1) draws HIDE and HIDE_SLOPPY at weight 1 each:
this is what makes #388's struck-out draws live.

**GOAL_HIDE_SLOPPY (123)** is the same goal with **30 degrees more** on the filter's cone (the start 0x377a0 calls
FUN_0002b5b0 with 30.0; HIDE's 0x2b840 with 0); its end and update are HIDE's through thunks.

* **The start** (FUN_0002b5b0): refused while the retry timer (brain+0x194, on the brain's timer list: ticked every AI update)
  runs. The goal being drawn for event 93 sets the flag brain+0x5a8 (hides because it can't attack). The point is the first a
  flood from the own world point (FUN_000594a0, **40 m**; 7 m in brain mode 3, the squad's) meets that the cover filter takes
  (FUN_00020170 with **1.0** to 40 m, its +0x244 bit 0 cleared, +0x248 the extra degrees, +0x24c the event's contact for 93,
  else 0 = every contact): a `<hide-point>` (kind 2) first, else a `<cover-point>` (kind 10). **No point, or no route
  (FUN_000416a0), fails: the retry timer is armed at 10 s, nothing else happens** (the goal that ran goes on, the event is
  dropped). Else the running goal's end is called, the route started, **the alert state brain+0x770 set to 3** (the pace
  ramp's fast settings read it), the point claimed (brain+0x590) and the line e7eae392 asked.
* **The update** (FUN_0002b8b0). **State 0, the dash**: the route walked at **0.4 m** (FUN_00026d80; the demo keeps the 0.4 for the
  hiding place and walks the entries before it at 2 m: see the guesses), at **mode 4, the dash**
  (FUN_0004d970 with 4, 1, 1); at its end the route is reset, the quick goal QG_RESET_CAUTIOUS_IDLE_TIMER run, GOAL_IDLE
  started, the hidden timer armed at a random **20-38 s** and state 1. **State 1, hidden**: the timer ticked; hiding for 93, the
  event's contact dead or gone is done at once; else, once the target has been seen with a clear ray for over **0.7 s** of this goal
  (the entry's +0x14 clock, zeroed at the goal's start), **ATTACK_GUARD's update** is the goal's own: for a target beyond the
  gun's reach it posts 93 again and fails (the hide ends and the new 93 draws HIDE a moment later, from a new point: **under
  fire out of reach it hops from point to point**), in reach it looks at the target, fires through the attack check at **34
  degrees** and stands. The timer out is **done**; with no guard update running GOAL_IDLE's update stands it.
* **The end** (0x2b850): the route reset, the retry timer cleared (a goal that ran lets the next one start at once), the alert
  state 0, the claim let go. The goal machine pops the goal's own event first (the 93 is consumed).

### The demo

* **The posts**: `hide::post` (EVT_DEBUG1 about the target, from the brain to itself: `alarm::hear`). The game's post is synchronous
  (FUN_0004dff0 calls the brain's message handler 0x3dce0, brain vtable +0x1c, which queues the event at once); the demo's `hear`
  delivers it at the brain's next step, a frame (1/15 s in a capture) later: see the guesses. `play_goals.rs` `fight` posts at
  GOAL_ATTACK's and ATTACK_VARY's start, GOAL_ATTACK's update (which fails: `Act::Failed`, the attack goal drawn again),
  ATTACK_GUARD's and GUARD_CROUCH's start and update (the standing goal's `Stands` frame, with the post and `Failed`);
  `play_vary.rs` `update` at ATTACK_VARY's update (`Out::Failed`); `play_brain.rs` `think` at the stuck handling's guard
  (ATTACK_GUARD pushed over a walk, `Goals::guard`). Each post needs `vary::beyond_reach` (the held weapon's `reticle::reach`
  against the two hips, strictly beyond) and, but for the guard goals, the approach's mark; the guard goals' also need the brain
  to be out of the squad's types (`!Ctx::squad`: `play_goals.rs`, the stuck handling in `play_brain.rs`, `hide::guard_update`).
* **The queue**: 93 joins play_alarm.rs's queue with `default`'s priority and the one-shot decay (`arrive`), and `take` starts the goal
  (`hide::start`) as it starts INVESTIGATE. A refusal drops the event; the retry timer then holds the next starts off for 10 s,
  while the attack goal's posts go on every frame and each is dropped at once (one draw each).
* **The goal** (`play_hide.rs`): `start` (the retry test, the two floods through `cover::accepts_hide`, the route test, the running
  goals' end through `alert::end_running`, the route, the claim, the alert state 3, the line), `run` (a hit reaction erases it; the
  update), `dash`, `hidden`, `guard_update`, `end`. The enemies the filter hides from are the event's contact for a 93 and, for a draw
  of EVT_USER1, every contact the brain has **and the one the event's quick goal ADD OBJ TO CONTACTS has just added** (the killer: the
  game runs the quick goal before the draw, the demo's sensor takes the contact in a step later, so `start` is handed it, `learned`).
  `alert::end_running` is GOAL_ALERT's and holds the fight for its end; a hide that starts with no attack goal, no contact and none
  learned holds none (`fight_held` put back), or the next step's `fight_ended` would drop the route just planned. It runs in `think` between the calls' goals and GOAL_ALERT, with the same
  `Busy` / `Ended` convention as ALERT's: the attack goal erased under it is drawn afresh when it is over.
* **The filter**: `cover::accepts_hide` is the cover pick's `accepts` for HIDE's flags: the claim flag on (a claimed point is
  refused: the cover goal's own point counts as free, the game having ended that goal first), no recent-points or centroid test,
  no 5-50 m band on the enemy, the cone widened by the extra degrees; a hide point skips the set-valid and blacklist tests (they are
  the kind-10 block's, 0x262d9). Hide points are kept by the level reader (`WorldPoint::cover` for kind `h_1038c10e`, the same
  oriented-point record as a cover point's, with no floor on its fov-angle and none of the cover bits): 100 over 16 levels (e34 15,
  e16 11, e23 7, e40 5; **e13 has none**, so its hounds go to cover points).
* **What holds the machine**: `goals::held` is the priority the brain's ALERT or HIDE holds (the higher when both run): **the
  priority of the event the goal was drawn for**, 27 for a 93 and 15.1 for EVT_USER1's draw (a hide for a 93 holds the machine as
  ALERT's 26 does; one for the friend's death holds only 15.1). The damage events (`enemies::step`) and the grenade throw's events
  (`throw::take`) are compared event by event: **an event at or under `held` goes, one over it is taken**. So under a hide for a
  93 (27) both go; under one for USER1 (15.1) EVT_TGT_IN_GROUP (21.5) and EVT_TGT_ENTRENCHED (21.75) outrank it and are taken, and
  `throw::begin` ends the hide as FUN_0003b750 ends any running goal before the new one's start (0x3b7ad): `hide::erase`, no resume
  (its event stays queued and draws it again from its start unless the decay pass drops it). The stuck handling's guard is not pushed
  while ALERT or HIDE runs at all (`stuck_guard`: `alert::running`, `hide::running`). Above 27 the demo has USER9's INVESTIGATE_GUARD (99) and the involuntary USER2 (100): either
  erases it the same way. A scripted goal (play_ai_triggers.rs) ends it, a death lets its point go.

### An attack goal that can't hide: the loop

A target beyond the gun's reach with **no hide to be had** (the search finds no point, or the 10 s retry timer runs) leaves the character
in a loop, and the game's code runs it too. The tester's e34 staging (#453's second round: the guard h_f40b4328, `BF_TEST_REACH`
giving it and its three friends a 40 m gun, Tex warped to 52.4 m off at 25 s) shows the demo standing for the 15 s from 25.0 to 40.0 s with
**449 posts of 93 (30 a second), 225 refused draws, 224 calls for help (EVT_ALARM_CLOSE_RANGE: 15 a second) and no shot fired**. By the
asm the game does the same once per AI step (the demo's frame; 15 a second in a capture), in this order:

1. **The standing goal's start.** The step's queue take draws EVT_ENEMY_SEEN (FUN_0003abe0 at the step's start, FUN_0003b580). The guards of
   h_0bb586cf draw ATTACK_GUARD (14, weight 7) or GUARD_CROUCH (43, weight 3); the tester's guard h_f40b4328 has h_e176c6ce, which inherits
   `default`'s entry: DEBUG1 (120) first, refused (no cover point to be had, and ATTACK_VARY refuses at the home area's edge, FUN_00024080,
   with the target outward), then GUARD_CROUCH, `default`'s weight-0 goal that the strike-outs reach ([restarts.md](restarts.md)).
   GUARD_CROUCH is ATTACK_GUARD under a crouch request: its start 0x31f90 jumps to ATTACK_GUARD's 0x318d0, its update 0x31fc0 asks the
   crouch and calls ATTACK_GUARD's update 0x31b40. **ATTACK_GUARD's start broadcasts EVT_ALARM_CLOSE_RANGE every time it starts**, while the
   target has a contact entry (the call at 0x31943: FUN_00023b20 with 0x25, the friends within 15 m), then posts 93 (0x319cc: brain+0x3c4
   bit 8 clear, the target not within the gun's reach) and returns: the goal is running.
2. The same step runs **its update** at once (FUN_000377b0 at 0x378b7): 0x31bff-0x31c3c repeat the test, post 93 again (0x31c17; the queue
   merges it with the first, FUN_000161b0) and return 0, the goal failed (`xor eax, eax` at 0x31c3c), **before any fire code**.
3. **The pop** (FUN_000377b0, 0x3790c-0x37e98). FUN_000230d0 (0x379ae) pops the queue's **front** event only when its id is the failed goal's
   own, EVT_ENEMY_SEEN; the front is the **93** (27 over 18), so EVT_ENEMY_SEEN stays queued (and the target pick, FUN_0004a860 called at
   0x37e3d, posts one only when none is queued). The queue's take (FUN_0003abe0 with 0, 0x37e73) takes **one** event, the front: the 93.
   It draws GOAL_HIDE (weight 1), whose start is refused (the retry timer, or the flood's search finds no point and arms the timer, 10 s)
   and FUN_0003b750 drops the event, the brain's snapshot restored (0x3ba61). A failed goal's pop takes at most four events a step (the
   counter at 0x37e7f-0x37e8b). **With no 93 queued** the front is the goal's own EVT_ENEMY_SEEN: it is popped, the target pick posts it
   again (FUN_0004dff0 at 0x4aafa: the brain's handler 0x3dce0 queues it at once) and the same take draws the goal again within the step.
4. **The next step's** queue take (FUN_0003abe0 at the step's start) takes the EVT_ENEMY_SEEN that stayed queued, now the front: ATTACK_GUARD
   starts again, back to 1.

So a cycle is **one broadcast, two posts (one queued event), one refused draw**, and the guard stands where it was: 224 broadcasts, 449
posts and 225 draws in the 225 steps. Of the 225 draws two ran the search (25.07 and 35.07 s: `no hide point and no cover point within 40 m of
h_09b3e901 ... the filter takes against 1 enemy`; each armed the 10 s timer) and 223 were refused by the timer. It ends when the target comes within the gun's
reach, the contact is forgotten (15 s unseen) or the search finds a point (every 10 s). The friends who hear the broadcast already fight,
so their queues drop it (`dropped: a one-shot that isn't the front of its queue`). **The demo matches the game's counts per step and
leaves it so**: the tester's three questions answered, (1) the draw again is not in the same step while a 93 is queued (the demo
takes the post a frame later, `alarm::hear`, so its take is the next step's, the same cycle), (2) yes, the start broadcasts every
time, (3) beyond reach with the hide refused the guard stands, fires nothing and restarts each step. What the body does in the
gap between the pop and the next start (the base goal's one update) is unfilmed and not modelled: the demo keeps it standing.

A deathmatch bot is the exception: since #914, one that has stood so for 5 s is walked to its target instead (Reloaded's
own, [bots.md](bots.md#a-fight-with-nothing-to-do-914)). The campaign's characters stand as the game does.

### Test hooks

* `BF_BRAIN_LOG=1` or `BF_ALARM_LOG=1`: each post (with its site), the queue's take, the start (the point, its distance, the route, the
  enemies it hides from) or why it was refused, the state changes (at the point, the hidden time), the end and its reason.
  `BF_COVER_LOG=2` lists the candidates of the search (`hide candidate h_... kind K: why`). `BF_GOAL_WATCH` names the state
  (`HIDE: dashes to its hiding place`, `HIDE: hidden`, the SLOPPY ones). A post reads `posts EVT_DEBUG1 (93, CANT_ATTACK) about
  Squad(3) 33.3 m off, its gun's reach 20.0 m (GOAL_ATTACK's start (0x2e755))`: the target's distance, the reach the test used and
  the site.
* `BF_TEST_ALARM=<s>,<name>,cant`: at s seconds the level character named `name` posts EVT_DEBUG1 about the controlled character to its
  own brain, as an unreachable target would (a map and a moment of the test's choosing, no fight needed); `...,death` draws EVT_USER1's
  HIDE or HIDE_SLOPPY after the friend's death noise ([calling-for-help.md](calling-for-help.md)).
* `BF_TEST_REACH=<name>,<m>[;...]`: from then on the level character whose brain is named `name` (contains, any case) takes m metres
  for its held gun's reach in FUN_00023d00's test (`vary::gun_reach`, the cover goal's `Ctx::reach` too). The hounds' breath reaches
  90 m, so the ticket's targets are within it; this puts one beyond, and the attack goals' own posts follow, with the route budget's
  refusal as the game has it. The ticket's repro with `BF_TEST_REACH=h_0a5fd36d,20` (the hound 33.3 m off whose route is 73.0 m
  against 58.3) is the natural path.

The stagings the verification below runs (all with `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_NO_FADE=1 BF_BRAIN_LOG=1 BF_ALARM_LOG=1`
and, for the candidates, `BF_COVER_LOG=2`; a capture adds `BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=<n> BF_CAPTURE_EVERY=15`):

```sh
# the ticket's e13 repro: the hounds are within the breath's 90 m, so nothing posts (the same as main's)
BF_MAP=e13 BF_TEST_WARP="11.87,me,20.80,-140.51,147" BF_TRIGGER_FIRE="h_1f96d6f8,8,3.0;h_049f8742,8,3.0;h_f0f12472,8,3.0;h_0d98b7d4,8,3.0;h_e9fc2277,8,3.0" BF_TEST_HEALTH=5000 BF_NO_SQUAD=1 BF_TEST_TURN="12.37,40" BF_TEST_AIM_HOSTILE=15.87 BF_GOAL_WATCH=1 cargo run --bin bf_play
# the same with the hound 33.3 m off given a 20 m gun: the attack goal's own posts, the cover point, the dash, the wait (the line above
# and BF_TEST_REACH=h_0a5fd36d,20)
# e23 take06's staging (the Ugly at its cover point, Tex 9.9 m off) with a staged EVT_DEBUG1 at 30 s: a cover point 3.5 m off
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="24,me,-63.59,51.01,26" BF_TEST_PUT="24.5,h_eef1a370,-64.12,46.83,0,500;24.5,h_f5f8f2ca,-51.5,55.5,,1" BF_TEST_TURN=25.5,10 BF_TEST_AIM_HOSTILE=33 BF_TEST_HEALTH=5000 BF_TEST_ALARM="30,h_eef1a370,cant" BF_GOAL_WATCH=1 cargo run --bin bf_play
# ATTACK_VARY's posts: e23's vary staging with the ledge Ugly given a 10 m gun (every point refused by its 7 m leash)
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="24,me,-61.0,47.5,0" BF_TEST_TURN=25.5,40 BF_TEST_HEALTH=5000 BF_TEST_REACH=h_e8008de4,10 BF_VARY_LOG=1 BF_GOAL_WATCH=0.5 cargo run --bin bf_play
# ATTACK_GUARD's posts, the hide and the hop: e34's guard h_1e37961a given a 10 m gun, Tex 25 m off at 11 s, then in front of the hidden guard
# at 18 s (for its shots from the hiding place: BF_TEST_REACH=h_1e37961a,100 BF_TEST_ALARM="12,h_1e37961a,cant" and the second warp at 31 s to -65,-78.5,270)
BF_MAP=e34 BF_NO_SQUAD=1 BF_TEST_WARP="11,me,-6,-61,0;18,me,-67.5,-88.5,270" BF_TEST_HEALTH=5000 BF_TEST_REACH=h_1e37961a,10 BF_GOAL_WATCH=1 cargo run --bin bf_play
# the loop (an attack goal beyond its gun's reach with no hide to be had): e34's four guards given a 40 m gun, Tex warped at 25 s to 52 m from the
# guard h_f40b4328 (no hide or cover point within its 40 m flood): 15 s of posts, refused draws and calls for help, no shot (the log's counts
# are in "An attack goal that can't hide")
BF_MAP=e34 BF_NO_SQUAD=1 BF_TEST_WARP="11,me,-6,-61,0;25,me,10,-45,0" BF_TEST_REACH="h_1e37961a,40;h_1730a68c,40;h_ef021292,40;h_f40b4328,40" BF_TEST_AIM_HOSTILE=12 BF_TEST_HEALTH=5000 BF_GOAL_WATCH=1 cargo run --bin bf_play
# the grenade throw's events under a hide for a 93 (held 27): the guard h_1e37961a with a 10 m gun hides from Tex at 11.13 s; the EVT_TGT_IN_GROUP
# BF_TEST_AI_THROW posts to it at 14 s is dropped (`the throw's events dropped: GOAL_HIDE outranks them`)
BF_MAP=e34 BF_NO_SQUAD=1 BF_TEST_WARP="11,me,-6,-61,0" BF_TEST_HEALTH=5000 BF_TEST_REACH=h_1e37961a,10 BF_TEST_GRENADES="h_1e37961a,frag:3" BF_TEST_AI_THROW="14,h_1e37961a" BF_THROW_LOG=1 BF_GOAL_WATCH=1 cargo run --bin bf_play
# a hide point (kind 2) taken: the Molotov Mutant h_e2d31cac (a 100 m home area) put 9.9 m from the hide point h_09958924 (-60.5, 33.1),
# Tex 22 m off, every e23 character blind (add BF_VIEW_AT="-65,34,38,0,-90" to see it from above)
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_WARP="25,me,-62,55,0" BF_TEST_PUT="24.5,h_e2d31cac,-70,36,0" BF_TEST_VISION="h_eef1a370,0.01;h_f5f8f2ca,0.01;h_e2d31cac,0.01;h_e8008de4,0.01;h_e187e355,0.01;h_14b9e823,0.01;h_e880d3c3,0.01" BF_TEST_HEALTH=5000 BF_TEST_ALARM="30,h_e2d31cac,cant" BF_GOAL_WATCH=1 cargo run --bin bf_play
# the retry timer: the ledge Ugly h_e8008de4 (a 7 m home area, so no point passes the filter) put 60 m from home, blind, posts at 30, 33 and 45 s
BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TEST_PUT="24.5,h_e8008de4,-30,90,0" BF_TEST_VISION="(the same seven)" BF_TEST_HEALTH=5000 BF_TEST_ALARM="30,h_e8008de4,cant;33,h_e8008de4,cant;45,h_e8008de4,cant" cargo run --bin bf_play
# e34 (15 hide points): every hashed-name brain posts EVT_DEBUG1 at 12 s, or hears a friend's death noise at 12 s (EVT_USER1's draws)
BF_MAP=e34 BF_NO_SQUAD=1 BF_TEST_ALARM="12,h_,cant" BF_GOAL_WATCH=2 cargo run --bin bf_play
BF_MAP=e34 BF_NO_SQUAD=1 BF_TEST_ALARM="12,h_,death" BF_GOAL_WATCH=2 cargo run --bin bf_play
# EVT_USER1's draws on the tutorial: the terrorist TUTORIAL_terrorist_3 dies at 10 s (at 9 s or 11 s, TUTORIAL_terrorist_1's draw is
# HIDE_SLOPPY, which starts; at 10 and 12 s it draws HIDE first and is refused)
BF_MAP=tutorial BF_TEST_GOTO=89,-55,89,-55 BF_TEST_PANEL=a,1 BF_TRIGGER_FIRE="trigger_router103,ENTER_DETECTOR,1;trigger_router38,ENTER_DETECTOR,1;trigger_router50,ENTER_DETECTOR,1;trigger_router22,ENTER_DETECTOR,1;trigger_router473,ENTER_DETECTOR,1;trigger_router_spawn_first_patrol,USER1,1;h_020415dc,ENTER_DETECTOR,1" BF_TEST_ALARM="8,TUTORIAL_terrorist_3;10,TUTORIAL_terrorist_3,death" cargo run --bin bf_play
```

### Verified

The branch against main's exe, the same hooks, 15 fps captures (`python tools/capture_diff.py frames`) and the demo's own log lines (the ones
that start `t=`, `t `, `watch t=`) compared: the first round against d08147d, the second (the review's and the tester's findings, with main's
c9bcf2a and its turrets merged in) against c9bcf2a: the same figures. **No footage of the game's own hide exists**, so this is the demo
against the code's reading and against main, **not against takes**: what the dash and the wait look like is still to be checked by the shot
list's E1 and E2.

* **The ticket's repro** (the first line above, 900 frames): **0 of 60 pictures differ from main's and the 1036 log lines are the same**.
  No EVT_DEBUG1 is posted: every hound is within its breath's 90 m. (What the game's hounds do at 12-34 m with no route is E1.)
* **The natural post path** (`BF_TEST_REACH=h_0a5fd36d,20`; the hound 33.3 m off whose route, 73.0 m, is over its 58.3 m budget). **12.33 s**:
  GOAL_ATTACK's start posts 93 (`about Squad(3) 33.3 m off, its gun's reach 20.0 m (GOAL_ATTACK's start (0x2e755))`) and its update posts
  it again in the same frame (0x2edc0: the goal fails). **12.40 s**: the queue takes it (27 against the fight's 18) and **GOAL_HIDE starts**:
  the cover point h_eccbcbea (-15.1, -130.9) 23.0 m off, a route of 7 entries, 1 enemy to hide from; the watch reads `HIDE: dashes to its
  hiding place`, alert 3, RUN and DASH on the straights. **34.33 s: at the point, 0.27 m across (22.0 s in)**: `hidden for 24.4 s`, and
  **58.80 s: done** (46.5 s in), the base behaviour goes on (the next weapon-fire noise draws INVESTIGATE at 60.47 s). The route log
  (`BF_ROUTE_LOG=1`) says where the 22 s go: the first 14.5 s the hound circles the route's first entries (the demo's body turns at the
  type's 90 degrees a second where the game's is about 400, so it can't turn into an entry 5 m off: `stuck 2 s short of h_06073d1c`,
  then h_e8018b49 and h_f308daf3, each a detour that re-plans the route, 10, 11 and 11 entries, at 16.0, 19.5 and 23.2 s), and the
  last 7.4 s it runs the rest of the route, the entries reached within 0.4 to 2 m (see the guesses). Run twice: **60 of 60 pictures
  identical and the 841 log lines identical**; with the overhead camera (`BF_VIEW_AT`, which e13's cutscene delays to about frame 525)
  twice again: 80 of 80 and 1140 lines.
* **The other post sites**, each posted by its own goal with `BF_TEST_REACH` (the natural path, no staged post). **ATTACK_VARY's start and
  update** (0x2ccf2, 0x2d94f; e23's vary staging, the ledge Ugly h_e8008de4 given a 10 m gun, Tex 15.9 m off with a route of 40.3 m over its
  32.0 m budget): both post in the same frame at 23.93 s (`ATTACK_VARY's start (0x2ccf2)`, `ATTACK_VARY's update (0x2d94f)`), the queue takes
  the event at 24.00 s, and every point is refused (`outside its home area`: the 7 m leash, one cover point 0.53 m off, under the 1 m
  minimum): `refused, no hide point and no cover point within 40 m`, the retry timer armed, and from then on the goal fails and is drawn
  again each step, posting twice and being refused by the timer (824 posts in 50 s; each is one draw). **ATTACK_GUARD's start and update**
  (0x319cc, 0x31c17; e34's guard h_1e37961a, 10 m gun, Tex warped at 11 s to 25 m off): both post at 11.07 s (`ATTACK_GUARD's start
  (0x319cc)`, `ATTACK_GUARD's update (0x31c17)`), GOAL_HIDE starts at 11.13 s for the cover point h_ed6e3fec (-53.6, -86.8) 32.8 m off over 9
  entries, arrives **0.28 m across after 5.6 s** (the aligned dash: 6.7-7.1 m/s, DASH) and hides for 37.9 s. **The hidden state's seen
  branch**: Tex warped at 18 s to 14.1 m in front of the hidden guard: at **18.67 s** `GOAL_HIDE: seen over 0.7 s by its target 14.1 m off,
  beyond its gun's reach 10.0 m: ATTACK_GUARD's update fails`, the post `(ATTACK_GUARD's update (0x31c17), run by GOAL_HIDE's)`, the hide ends,
  the attack goal is drawn again (its start and update post), and at **18.73 s a new GOAL_HIDE starts for another point**, h_148eebb2 12.6 m
  off, **0.28 m across at 23.2 s**: the hop. With the gun's reach 100 m instead (a staged EVT_DEBUG1 at 12 s, Tex warped in front of the
  hidden guard at 31 s) the hidden guard looks at him and **shoots from its hiding place**: 11 damage rolls against Tex in the combat log between 33.3 and 59.2 s, then
  `its hidden time is out`, done. Not run in round 1: GUARD_CROUCH's two posts (the loop staging of round 2 runs them: its guard h_f40b4328
  is drawn GUARD_CROUCH, goal 43) and the stuck handling's guard post (no staging reaches it); a squad brain's guard sites are gated off
  (`Ctx::squad`, a unit test; the one squad type on the enemy side in the data is the deathmatch's Confed Marine, mp_common/dm team 1, and the
  demo's sdm_e34 run has no brain lines: it runs none, so no staging reaches the gate).
* **e23, the staged post at 30 s** (take06's Ugly h_eef1a370 at its cover point, Tex 9.9 m off): the candidates are logged: the hide points
  h_09958924 and h_13a842d5 `outside its home area`, the cover point h_e4690f7a `an enemy 73.98 deg off its facing (cone 50)`,
  **h_157fd721 (-66.6, 37.7) taken**, 3.5 m off over the attack goal (its end called), one entry; **0.38 m across at 1.2 s**, hidden for
  37.1 s.
* **A hide point (kind 2)** (the Molotov Mutant put 9.9 m from h_09958924): `hide candidate h_09958924 (-60.5, 33.1) kind 2: taken`, a route of
  3 entries, **0.39 m across at 3.7 s**, hidden 26.8 s, done at 60.33 s (30.5 s in). From above (frames 420-540 of the capture, one a
  second) the mutant stands on the left of the picture, runs right and up toward the hide point, which is at the picture's top edge,
  and is gone from the open ground by frame 510.
* **The retry timer** (the ledge Ugly put 60 m from home): **29.93 s** `refused, no hide point and no cover point within 40 m of h_061ca855
  (-26.3, 67.7) the filter takes against 1 enemy` (the timer armed, the event dropped), **32.93 s** `refused, its retry timer still runs
  (7.0 s left)`, **44.93 s** the timer is out and the search runs again (no point again).
* **e34, every brain posts at 12 s** (`BF_TEST_ALARM=12,h_,cant`): six GOAL_HIDE starts at 12.00-12.07 s, all at cover points (the map's only
  hide point the floods meet, h_13a842d5, is `outside its home area` for one brain and `142.68 deg off its facing (cone 50)` for two), 1.5 to
  18.3 m off over 1 to 5 entries. **Four arrive within 0.31, 0.33, 0.35 and 0.39 m** (2.1 to 7.1 s in); **two end 3.58 and 5.94 m short** at
  2.1 s: the route log shows `stuck 2 s short of h_148eebb2 ... the detour: stuck on its route's last entry: the route is done`: the body,
  turning at the demo's rate at the dash's speed, overshoots a point 1.5 m away (a turning circle of several metres at 6-7 m/s) and the stuck
  handling gives the route up; the hide then goes on from where it stands. Two hounds' hides are ended at 21.9 s by a level script's goal
  (`GOAL_HIDE ends: a scripted goal takes over`), the others done at 37.6, 40.6, 47.0 and 49.4 s (hidden 23.4-33.7 s). No panic.
* **EVT_USER1's draws** (#388's struck-out lines, live now). The tutorial's death (`TUTORIAL_terrorist_3` at 10 s; its friends 16 and 1 hear
  it): main's four `draws GOAL_HIDE (5): not run by the demo (#26 part H), struck out` lines (HIDE and HIDE_SLOPPY for each) are now 11
  lines: the candidates (`kind 10: an enemy 49.05 deg off its facing (cone 45)`), `draws goal 5: refused, no hide point and no cover point
  within 40 m of h_04fa0d28 (32.0, -68.7) the filter takes against 1 enemy` (the one enemy is the killer, which the event's quick goal ADD
  OBJ TO CONTACTS has just added), and `draws goal 123: refused, its retry timer still runs (10.0 s left)` (HIDE's failed start armed it):
  the only lines that differ, and **30 of 30 pictures identical**. On e34 (`BF_TEST_ALARM=12,h_,death`) the guards (personality h_0bb586cf)
  draw it for real: **GOAL_HIDE starts at 12.13 s and 12.20 s** (`EVT 69 about Squad(3), priority 15.1`: the cover points h_08bce664 11.4 m
  off over 5 entries and h_0a8ae7f0 7.9 m off over 2), over GOAL_INVESTIGATE_GUARD (`erased: GOAL_HIDE's event outranks it`); 0.07 s later
  the killer (70 m off, a contact by the quick goal) starts the fight, whose 18 erases the hide (`its event 69 stays queued; it is not
  resumed`); USER1's decay is 0 for that personality, so it draws again each time the contact is forgotten (15 s unseen: 27.2 s, 42.3 s)
  and at 43.0 s, the contact gone, the dash goes through: **0.27 and 0.25 m across at 45.2 and 46.1 s**, hidden 33.2 and 37.1 s. (The
  Uglies' personality draws INVESTIGATE_GUARD for the same noise: its USER9 at 99 outranks USER1, which isn't the queue's front and is
  dropped, the existing rule.)
* **GOAL_HIDE_SLOPPY (123) starts**, but only when USER1 draws it before HIDE. The same tutorial staging with the death at 9 s or at 11 s
  (`TUTORIAL_terrorist_3,death` at 9 or 11 in the last line above, instead of 10): **TUTORIAL_terrorist_1 draws it at 9.20 s (11.20 s)**,
  `GOAL_HIDE_SLOPPY starts (EVT 69 about Squad(3), priority 15.1) over its base goal, whose end is called: the cover point h_f3164234 (35.7,
  -69.3) 8.7 m off (3D), a route of 2 entries, 1 enemy to hide from, the cone's extra 30 degrees`. The point is the one plain HIDE's cone
  refuses (`an enemy 49.05 deg off its facing (cone 45)`, at 12 s); with the 30 degrees more (a cone of 75) it is taken, while h_e457fbb6
  (61.66 degrees off against 30 + 30) is still refused. 0.07 s later the killer, a contact by the event's quick goal, starts the fight, whose
  18 erases it (`GOAL_HIDE erased (something outranks it (18))`). At the death at 12 s the same brain draws HIDE first (refused: no point
  passes), and the SLOPPY it draws next is refused by the 10 s retry timer the failed HIDE armed (`its retry timer still runs (10.0 s
  left)`). The personalities are the data's reason the goal is rare: TUTORIAL_terrorist_1's h_f0330ad7 inherits `default`'s USER1 (HIDE 1 :
  HIDE_SLOPPY 1 : INVESTIGATE_GUARD 0, decay 86.86), the guards' h_0bb586cf gives HIDE_SLOPPY the weight 0 (HIDE 1, goal 13 at 0, decay 0), so
  e34's guards never draw it, and a SLOPPY drawn after a refused HIDE is always refused for the timer. Only a SLOPPY drawn first runs.
* **Unchanged against main's exe** (pictures, then log lines the same; the second round's re-run against c9bcf2a has the same figures): the tutorial's first patrol (900 frames: 60 pictures, 0 differ; 274
  lines), the tutorial's start (600: 40, 0; 32), e23 take06 (900: 60, 0; 822), e23's ATTACK_VARY run (750: 50, 0; 1104), e23's alarm staging
  with five Uglies and the guard goals (750: 50, 0; 855), sdm_e34 with `BF_AUTOPILOT=1` (450: 30, 0) and e34 with it (450: 30, 0; 302), and
  the e13 repro above (60, 0; 1036). No EVT_DEBUG1 was posted in any. A 160 s autopilot run on e34 posts none either, with no panic.
* **The second round** (the review's and the tester's findings), the final exe:
  * **The loop** (the e34 recipe above, 600 frames): the guard h_f40b4328 posts 93 **449 times** in the 15 s from 25.0 to 40.0 s, is refused
    **225 times** (223 by the retry timer, 2 by the search, at 25.07 and 35.07 s) and calls for help 224 times; **no shot**, no hide. The log
    of the build before this round's last refactors has the same 4320 game lines.
  * **The throw's events under a hide for a 93** (held 27): e34, the guard h_1e37961a with a 10 m gun hides from Tex at 11.13 s (the cover
    point h_ed6e3fec, 32.8 m off); `BF_TEST_GRENADES="h_1e37961a,frag:3" BF_TEST_AI_THROW="14,h_1e37961a"` posts EVT_TGT_IN_GROUP to it at
    14.07 s: `the throw's events dropped: GOAL_HIDE outranks them`. **The USER1 side (held 15.1) is a unit test only**
    (`a_held_goal_drops_only_the_events_at_or_under_its_priority`: with 15.1 both events stay, with 21.5 and 21.6 one, with 21.75, 26 and 27
    none): a hide for USER1 lasts one step when the killer is a contact (the fight's 18 erases it, 0.07 s on e34 and the tutorial) and
    `BF_TEST_AI_THROW` posts only for a brain that has a target, which the brain gets in that same step, so no staging posts a throw event
    inside the hide. `begin`'s erase of the hide (`hide::erase`, the one USER9 and ALERT already use) is read, not staged.
  * **The squad gate** (`vary::guard_posts`, `Ctx::squad`): the unit test `the_guard_goals_post_only_beyond_the_reach_and_out_of_the_squad`;
    no run reaches it.
  * **Round 1's stagings re-run** (the e13 repro with the 20 m gun and its top view, e23's cant, death and retry stagings, e34's cant
    staging at 750 and 450 frames, the hide point on e23, all in the recipes above): pictures and game lines the same as round 1's. The
    differences are the route search's microsecond timing in 14 and 3 log lines, and one pixel, one level of blue, in one of the hide-point
    run's 60 pictures (the point lights' summing order, [captures.md](../testtools/captures.md) "What still differs").
* **Tests and build**: `cargo build --bins` with no warnings; `cargo test --lib` 135 passed, 1 ignored (the library's `#[test]` count);
  `cargo test --bin bf_play` 834 passed, 6 of them the branch's (the hidden timer's draw and the retry timer's 10 s in play_hide.rs; the hide
  filter's missing band and wider cone, and the hide search's kinds and skipped set-valid in play_cover.rs; round 2's two above).

### Not done, or a guess

* **The dash's radius** (a guess): the game walks every entry of the route at 0.4 m (FUN_00026d80's argument at 0x2bad9). The demo walks
  the last entry, the hiding place, at 0.4 and the ones before it at 2 m (`WALK_RADIUS`), because its steering holds a body 1-2 m off
  a wall line and `nav::passed` (a radius under 1) needs the entry within 0.4 m of the line moved along: staged on e13 (the hound at
  (19.3, -128.6) to the cover point at (24.5, -109.0), `BF_TEST_ALARM=20,h_0358e3fb,cant`) with 0.4 on every entry the hound passed the
  first entry 1.9 m off and circled it for 18 s until the stuck handling put it on the route; with 2 m it still brushes 2.1 m off
  there. The slow-turning bodies are the demo's gap (the hound's type turn rate is 90 degrees a second, the game's about 400), not this
  goal's: the dash from a standing start behind the route takes a U-turn in an arc, and the stuck handling's detours add to it (the
  natural-path run above: 22 s for 23 m; e34's two dashes that ended 3.6 and 5.9 m short; e34's guard: 5.6 s for 32.8 m when it starts
  facing along the route, 16.5 s when it starts turned toward Tex with the other soldiers fighting round it, three "stuck" stops on the way). A fix belongs to the AI bodies' turning
  (`enemies::step` turned a body at the type's AI rate where the game's character update follows the move at 400 degrees a second,
  [hearing.md](hearing.md) "The turn"), which changes every character's walk: **#444 did it** (`avoid::body_turn`: 288 degrees a
  second under 65 degrees to go, 720 beyond 90, for every enemy's body). The runs in this paragraph were taken before it. #444
  re-ran the e13 staged hide of h_0358e3fb as it is (the 2 m radius): the same path as main's, to the same stall at (20.86, -122.55)
  and back, the same re-plans; only the dash's first step differs (a BACKSTEP for 0.2 s, the view being behind the first leg).
  So the body's turn alone does not cure the circling, which this paragraph blames on the feelers' wall offset too; the 0.4
  radius was not tried again. **The natural post path above after #444** (its third round traced it with `BF_TURN_LOG=1
  BF_ROUTE_LOG=1 BF_AVOID_LOG=1`): the hound reaches its point at **44.87 s** (32.5 s in, 0.33 m across, hidden for 34.0 s) where
  main's f631730 reaches it at 34.33 s, after six stucks of its own on the way where main's has four. In both builds the first leg
  runs toward the route's first entry h_06073d1c (-1.5, -109.1) beyond a blocker the feelers meet 3 m ahead (the pace held at the
  walk for 2 s), and the hound works east along it by the stuck handling's detours. What #444 adds is the game's pick: the hide
  starts with the view where `BF_TEST_TURN` left it, on Tex, 162 degrees off the first leg, so the hound backs off 0.6 s (BACKSTEP;
  the dash can't start from a back step, FUN_00117500) while the view comes round at 162 degrees a second; and at 15.2 s, where
  the feelers at the dash's level drop the pace without steering and the move swings to the plain direction to h_06073d1c behind
  it, main's hound stood (no drive) until the stuck handling re-planned it from h_e8018b49 at 16.00 s, but this one backs off
  toward the entry at once, runs back west and is stuck there (16.33 s, its own point h_06073d1c). The same happens once more at
  18.6 s: the demo's liquid net (`routes::shore`, not the game's) stands it a frame, the move takes the plain direction behind it
  at once (FUN_00019af0 after a stand), and the feelers' way and the plain one then take turns each frame at the blocker's edge,
  so the view turned toward each makes no headway and the back step runs 1.4 s. From its second stuck (20.07 s, its own point
  h_e8018b49, main's first) its detours reach one entry further east than main's: its own points are h_f308daf3 once and then
  h_fa0fea65 three times in a row (it got stuck farther east, at (14.7, -114.6)), where main's were h_f308daf3 three times; after
  the third in a row it runs the rest of the route (7.9 s; main's 7.4). The pick and the view's turn are the game's
  code; the liquid net and the feelers taking turns at the edge are the demo's; whether the game's hound circles there at all is
  for E1 to show (no footage of the hide exists). The round's dash and view changes leave this run as round 2 had it (its 4531
  log lines the same but for the route search's microsecond timings).
* **The reach clause for falloff mode 2** (FUN_0001a760's 0.0) is not modelled: only the squad's Bower 20 has that mode in the data and
  no level character holds it.
* **A character with no gun reaches everywhere** (the demo's choice, `vary::gun_reach`: `f32::MAX`, so nothing posts 93 for it). The
  game's FUN_00023d00 answers "not within" when both hand slots are empty (0x23d16-0x23d36), so every target of an empty-handed
  character would be beyond its reach. The data has no fighter like that: of its 542 placements five have no weapon of their own, Brutus's at
  m01_a (a NEUTRAL, with no enemy to attack) and four Shadoon heads (h_115268fc, hp 2, speed 0, scenery), so the gap shows nowhere the
  demo plays. It is also the state of a character whose model is not loaded yet.
* **One gun or both hand slots**: FUN_00023d00 asks both slots (within when either reaches; a player type counts the second only while it
  has ammo, FUN_00023cd0); the demo reads the one gun in hand. Since #931 a deathmatch bot switches to a second gun that reaches at its
  next weapon poll (every 2 s, [bots.md](bots.md#its-guns-931)), so for it the difference is short; a level's two-gun types never switch.
* **A refused throw start under a USER1 hide** is not modelled. FUN_0003b750 calls the running goal's end (the hide's, 0x2b850: the
  claim let go) before the new goal's start, and a draw whose every goal refuses drops the event and restores the brain's snapshot
  (0x3ba61): the hide goes on and only what lives outside the brain (the point's claim bit) stays undone. The demo leaves the hide as it
  was (`throw::begin` runs only for a start that accepted). A start that accepts ends the hide and erases it (`hide::erase`).
* **The post's latency**: the game's post of 93 is synchronous (FUN_0004dff0 calls the brain's handler 0x3dce0), the demo's reaches the
  queue at the next step (`alarm::hear`, a frame: 1/15 s in a capture). A failed attack goal's pop therefore takes the 93 in the same step
  in the game, in the next one in the demo; the cycle of the loop above has the same counts either way. The up-to-four pops a step
  (0x37e7f-0x37e8b) and the redraw in the same step when no 93 is queued are not modelled either: the demo draws a failed attack goal
  again at the next frame.
* **No footage**, so the look is the code's: the gun held up through the dash and down while hidden (the update touches no gun
  state; the demo keeps the cover goal's dash pose, then a stand), the body turned along the dash only, no facing of the hide
  point's own (the update never reads its orientation but through the filter), no crouch.
* The attack check's angle in ATTACK_GUARD's update, 34 degrees, is the code's (0x31cfc); the demo fires through the brain's usual
  `fire` gate and doesn't test the angle again.
* The seen test reads the **brain's target** (the nearest seen) where the game's chooser (FUN_000239d0 with FUN_0004ad00) picks the
  nearest contact with a clear muzzle line; with several contacts the two can differ.
* The contact refresh at the dash's end (FUN_00057280 and FUN_00054950 with dt 0), brain mode 3's 7 m (a squad brain), a squad brain's
  3.5-times-the-leader test, a point given with the goal (a script's, state 2) and the scripted record's post-flood refusal are not run.
* The erase by a hit reaction, USER9's goal or a script, and the resume of the event, are inferred from ALERT's.
* **EVT_USER1's redraw loop** (a guess, from the queue's rule): the guard personality h_0bb586cf gives USER1 the decay 0, so after the
  fight (18) erased its HIDE the event stays queued and draws HIDE again each time the fight is over, and each draw runs the quick goal
  ADD OBJ TO CONTACTS again (the killer is a contact again, the fight starts a step later, the hide lasts 0.07 s): e34's guards do this
  every 15 s, the time a contact unseen is forgotten, until the killer is gone. That the game's guards loop so is inferred from FUN_00055c00
  leaving the erased goal's event queued and the decay pass (FUN_0001b4b0) keeping a decay-0 event; nobody has filmed a guard whose
  friend died (the calls' shot list, K1 and K2, never was).
* The contacts a USER1 draw hides from are the brain's own and the one its quick goal has just added: the demo's sensor takes that one in
  a step later, so `hide::start` is handed it (`learned`); and a hide drawn with no fight under way holds none of ALERT's fight state
  (`fight_held`), or the next step's `fight_ended` would drop the route. Neither is read from the game's code: the game has one contact
  map and one goal machine.
* The retry timer's tick is the demo's `Timer` (a hair under the f32 sum: `TIMER_SLACK`).
