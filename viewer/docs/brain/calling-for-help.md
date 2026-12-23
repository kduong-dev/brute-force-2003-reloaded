*Part of [brain/](README.md).*

## Calling for help (#388)

`src/bin/play_alarm.rs` (the calls and the goals they draw), from `think`: part F of #26. Read from
the attack goals' starts (GOAL_ATTACK's FUN_0002e490, ATTACK_VARY's FUN_0002c9d0, ATTACK_GUARD's
0x318d0, ATTACK_SNIPE's 0x35c30, the cover pick FUN_0002f270), the friend filter (FUN_00023990 and its
test 0x5de30, FUN_0004d520), the message handler's delivery and death case (FUN_0004b8f0, 0x3dce0),
the goal machine's draw and stack (FUN_0003b580, FUN_0003a200, FUN_00055c00) and GOAL_INVESTIGATE
(0x32890, FUN_000329f0, 0x32aa0, 0x33ea0, 0x34320, FUN_000339c0, FUN_000337f0, 0x33c80): every one is in
[code-map/ai.md](../code-map/ai.md), "AI". `todo/26-enemy-behaviour/leads.md` §9 was the first reading; the
corrections are listed below. **The footage that shows a call and its answer:** `todo/385-vary-stand`
take03 (the tutorial's first patrol: `_2` goes DEBUG1 at game time 18.835 and `_18`, 4.1 m from it, goes
INVESTIGATE at 18.956; the goal stack of `_18` reads 2 under INVESTIGATE and 2 under the DEBUG1 after it,
never 3), `todo/389-alert` take01 (the breakpoint at 0x4d520, the friend filter's walk FUN_0004d520, hit with
each EVT_ALARM_CLOSE_RANGE post of GOAL_ALERT and with Ugly 83302960's attack start at gt 4.42) and take08
of todo/132-mutants ("Against the footage"). The shot list's K1 and K2 (two idle terrorists 10 m apart,
one shown Tex; a kill with a friend 10 m away) aren't filmed.

* **What a brain hears** (#387, [hearing.md](hearing.md)) joins the same queue and draws the same goals: a gun's round
  (EVT_SOUND_WEAPON_FIRE, 48 at 13: GOAL_INVESTIGATE) and a character's moves (EVT_SOUND_QUIET_UNIDENTIFIED, 52 at 9:
  INVESTIGATE_GUARD), delivered by the hearing rule instead of the friend filter.
* **GOAL_ALERT's calls** (#389, [alert.md](alert.md)) go through the same `post` and `deliver`: EVT_ALARM_LONG_RANGE at
  40 m with the enemy as the contact at its start (`alarm::long`), EVT_ALARM_CLOSE_RANGE at 15 m every 3 s with the
  entry's point (`call`), and EVT_ALARM_LONG_RANGE again at its alert point with **a bare position**
  (`Subject::Position`, FUN_00023a80), which GOAL_INVESTIGATE has no point for and refuses ("the event carries no
  point"). A brain in ALERT, or with EVT_FIRST_ENEMY_KNOWN queued, holds 26 (`outrank`): it hears no call. And the queue
  takes no event while a dodge plays (the class 0x30, `restart::dodging`), as while a hit reaction plays.
* **Who calls, and when.** A level character's brain, at **the start of an attack goal, first of
  all its acts**: GOAL_ATTACK (`goals::fight`'s approach start), ATTACK_VARY (the same, unless its start
  refuses at the home area's edge: FUN_00024080, before the post), ATTACK_GUARD and
  GUARD_CROUCH (`goals::fight`'s early return for the standing goals, once, `Goals::called`), and the cover
  pick (`cover::pick`; DEBUG1 starts one or the other). Each needs a target with a contact entry, and the
  cover pick a target seen with a clear ray (it posts before the reach test that can refuse the goal).
  **The goal's start is run again** each time the demo restarts it (a walk home or a throw over it, a dodge
  or a hit reaction over it that ends, [restarts.md](restarts.md) (#385: the take's 19 ATTACK_VARY starts in 30 s
  each call), PURSUE done, the approach's route ended, the stuck handling's ATTACK_GUARD over, the fallback
  done and the attack goal drawn again), and each run calls again, as the game's pop does: the approaching goals by their
  `Approach::Start`, the guards by `Goals::called`, which `fight_over`, `fight_paused`, `restart_attack`,
  `redraw_attack` and `stuck_guard` clear. The ATTACK_GUARD the stuck handling pushes (FUN_00042620, `goals::stuck_guard`) calls
  at its push too. A character's **death** calls too, when a character killed it (`take_hit`: the handler's death case 0x3e670, the killer as the event's
  contact): the squad's members, test map NPCs and anything without a brain post nothing.
* **What is posted.** EVT_ALARM_CLOSE_RANGE (37) at **15 m**; the death, EVT_FRIEND_DEATH_NOISE (86),
  at 15 m; GOAL_ALERT's EVT_ALARM_LONG_RANGE (38) at 40 m is #389's (`BF_TEST_ALARM=..,long` posts
  one). **A call about the target carries a world point, not the target**: the contact entry's +0x48,
  which FUN_00054810 writes with the target's own world point (char+0x24c) **when it makes the entry, seen
  or not**, and FUN_00054950 again each time the brain sees it (`alarm::note`: every contact gets its present
  own point as its entry is made, a seen one gets it renewed each frame, and the entry of a contact that is
  forgotten goes with it, so one made again starts with its present point and not a stale one). So a shot in
  the back from an unseen shooter makes a contact whose point is where the shooter stands, and the friends are
  told that place. The death noise names the killer.
* **Who is told** (the friend filter, `alarm::deliver`, run at the end of `update_player` once every brain has
  stepped): every other character that is alive and in the world, whose team the origin's sensor does not
  call hostile (`damage::hostile`: its own side and the neutrals) and whose **hips are within the radius
  of the origin's hips, 3D, inclusive** (FUN_0004beb0). The class test FUN_00162d00 passes every character
  (it refuses an object whose type has +0xa8 bit 11, the inventory items). The post reaches the
  friend's brain (FUN_0004b8f0): a character without one hears nothing, so in the demo the level's
  characters with brains hear and the squad's and the NPCs' don't (their personalities answer 37 and 38
  at -1 or have no entry for them). The friend takes it at its next step (the game's world may run
  the friend before or after the poster; the demo is always one step behind).
* **What a friend does with it** (`alarm::run`, the receiving half of the goal machine as far as these
  events go). The call joins its event queue with its personality entry's priority and decay
  (FUN_0003dbb0; an event with no entry is queued at 1e-7 with the decay 1.0 and answers 0: nothing comes of
  it): `default`'s 37 at **14.3** and 38 at 14.1 draw **GOAL_INVESTIGATE**, 86 at 12 draws NOOP
  and spawns EVT_USER9 (77: INVESTIGATE_GUARD at 99), EVT_USER1 (69: HIDE 1 : HIDE_SLOPPY 1 :
  INVESTIGATE_GUARD 0 at 15.1, with the quick goal ADD OBJ TO CONTACTS) and EVT_RETURN_HOME (31, 1.5);
  the guards' h_0bb586cf answers 37 and 38 at -1 (below EVT_BASE's 1: never) and 86 with
  INVESTIGATE_GUARD at 15, spawning USER1 and RETURN_HOME. **No call is taken while something outranks it**: the
  fight's EVT_ENEMY_SEEN (18) or PATH_TOWARD_HOME's (20.19), and these entries' decay is the one-shot 86.86,
  which FUN_0001b4b0's second pass removes when the event isn't the front of the queue at the end of the AI
  step: **a brain already fighting, or walking home, never hears a call** (nor does a deathmatch bot one about whom its hunt
  knows of: Reloaded's own, #951, [bots.md](bots.md), "What it hears of whom it knows of"), and a call that is taken
  stays queued as its goal's own event until the goal is done or fails (a plain goal's pop takes its own
  event off the queue first: FUN_000230d0 at 0x379ae).
  A friend that is idle or on its patrol or walk home takes the call: the quick goals and the spawn-events
  run first, whatever the draw comes to, then the draw, a goal whose start refuses struck out (FUN_00054bc0),
  and with every goal refused the event is dropped.
* **GOAL_INVESTIGATE** (11; `start`, `update`). Its point is the event's object (the goal record's +0x14,
  which FUN_0003b580 fills from it through FUN_00058b60, fixed for the goal's life), else the record's
  contact's own world point **as it is at the call** (FUN_000329f0; the contact path needs an event kind
  that isn't 0, a record that isn't EVT_BASE's and a contact that is a character). **A point outside the
  brain's home area refuses the goal** (FUN_00023630 at 0x328c4, in this goal's start alone: INVESTIGATE_GUARD's
  and CLOSE's have no leash test): the take08 Uglys with a 9 m area never answer a call about Tex 25 m off, and
  the Molotov Mutants, whose trigger gives a 100 m area, do. INVESTIGATE_GUARD's start (0x33ea0,
  `guard_turn`) is tried next; it returns 1 only when the brain has to turn (its facing farther than acos 0.98,
  11.5 degrees, from the first point of a route to the point, found within 80 m), and 0 for a point it filters
  (over 200 m, and, within 1.0 s of the last facing point, over 1.4 times as far as the last point it turned to,
  within 0.4 of that distance of it or on nearly its bearing, the cosine of the horizontal bearings over 0.8;
  the memory is brain+0x65c and its clock brain+0x658, 999999.0 from the brain's constructor, set to 0 when a
  facing point is found and **counting up from then** (#387's takes read it at 1.19 s at the turn's end and 8.14 s at a
  second shot: an earlier reading here had nothing count it, so that a second call about the same place never turned the
  brain again; todo/387-hearing take09's second shot, 8 s after the first, turned it again), the memory read while it is under 1.0 s; a
  start the draw refuses leaves it as it was, FUN_0003b750's restore). With a 0 INVESTIGATE_CLOSE's
  start (0x32aa0) is run: it asks for the point again (FUN_000329f0 at 0x32ad5) and plans a route to it,
  refused without one. **The turn** is set up once by FUN_000339c0 / FUN_000337f0: the goal's route is reset
  (FUN_0004e8f0: the patrol's or the walk home's route is stopped), the horizontal way to the route's first
  point stored (brain+0x664, cosine 0.98 at brain+0x67c) and a one-entry route made to the place 10 m along it
  from where the character stands. GOAL_TURN's update (0x33c80) steers toward that fixed place (mode 2) and is done
  once **the aim frame** is within acos 0.98 of the stored way (its facing is the +0x1b4 object's vtable +0x30, 0x10fbf0:
  char+0x5bc, not the body; or at once when the steering's character push acts, 0x33dad: a deathmatch bot's alone, #951). The AI update's
  FUN_00019ed0 turns that frame toward the steering at the view's rate (200 degrees a second for a squad type, 1.8 x the
  type's turn-rate for the rest: 162 for the mutants) and, the turn route being set, moves the character forward along it;
  the body follows the move at 400 degrees a second (#387, [hearing.md](hearing.md) "The turn": the takes' 1.2-1.3 s for
  160-175 degrees; before, the demo walked toward the place and tested the body, which its type's turn-rate turned at 90
  degrees a second: 1.9 s for 180). **It has no time limit**, the demo's `TURN_LIMIT` (5 s) is only a guard against a view
  that can't come round. Then CLOSE starts, **the point asked again**: the event's own point when it carried one (the alarms), else
  the contact's own point as it has moved to meanwhile (`update`: the long-range alarm and a friend's death carry a
  contact; with `BF_TEST_ALARM=..,long` and Tex warped during the turn the log reads "CLOSE's start asks for the
  point again (0x32ad5)"). Its update walks the route at 2 m at **mode 3, a run**, done at its end, never planned
  again. The goal ends there; nothing sends the character home (EVT_INVESTIGATION_COMPLETE has no entry) and its
  EVT_BASE goal is drawn again: the patrol starts over from the nearest point. INVESTIGATE_GUARD (13) alone,
  which USER9 and the guards' death noise draw, is the turn: it is refused when no turn is needed.
* **An ai-trigger's INVESTIGATE** (#655: a record with a `world-point` and no object, e05's six and m14_a's
  h_e17f409e) runs the same start and update (`alarm::scripted_start`, `scripted_update`) with the record's point.
  With no event copy INVESTIGATE_GUARD gives no turn 80 m off or more (FUN_000125b0 at 0x34205), so e05's Red Hands, 88 and
  104 m from their points, go straight to CLOSE's run; the record pops at its end and the IDLE under it starts
  ([scripted-points.md](scripted-points.md)).
* **A goal that another goal starts over is erased** (`alarm::erase`; it doesn't wait, and is not started again).
  After an event's goal has started, FUN_0003b580 calls FUN_00055c00 on the goal stack (0x3b71a-0x3b72d), which
  erases every record between the bottom of the stack and the new top (FUN_00055da0: destroyed, no end call, which
  FUN_0003b750 made before the push), except the records an EVT_BASE drew; it erases nothing when the new top's
  record has +0x88 bits 13-14 (a scripted goal) or its class (FUN_000560c0's table) has bit 0x20. The classes:
  INVESTIGATE (11), INVESTIGATE_GUARD (13), ALERT (16) and PATH_TOWARD_HOME (106) are 0, the attack goals 2,
  THROW_GRENADE 0x22 (pushed by the attack goal's own code, not drawn, so DEBUG1 stays under it), the dodges, stun
  and knockdown 0x30. So the fight's attack goal, or PATH_TOWARD_HOME, taking over a running INVESTIGATE ends it
  for good, as does a higher alarm event's goal (the demo's `take`). The goal's route is stopped and **its event
  stays queued without it** (`own` cleared, `disown`): a one-shot (the alarms' 86.86) is dropped by the decay
  pass at the step's end, an event without decay (USER9, the guards' 86 at 15) is taken and drawn again once it
  is the front and nothing outranks it, quick goals and spawn-events included (the guards' second turn then
  meets the memory of the point it already took). The footage agrees to the line: 385's take03 `_18` is
  INVESTIGATE with 2 goals on its stack and DEBUG1 with 2 after it, never 3, and 387's take04 reads INVESTIGATE
  (2), PATH_TOWARD_HOME (2), then **IDLE_VARY** (1) at the pop-restart, not INVESTIGATE: the record under
  PATH_TOWARD_HOME was gone. (An earlier reading here kept INVESTIGATE waiting under the fight and started it again
  after, so that "a friend that joined a fight and won it goes to the place its caller's target stood at": it
  doesn't.) The demo's fight begins the frame a contact is known (`known > 0`, `alarm::outrank` 18), and the
  alarm goal ends in that same frame, before the fight's own code runs.
* **A friend's death** (`default`): the 86 draws NOOP and its three spawn-events reach the brain's queue one
  step later (the world's message queue, FUN_000e4190). EVT_USER9 at 99 is the front: INVESTIGATE_GUARD turns
  the friend toward the way to the killer's point, and **EVT_USER1 (decay 86.86, 15.1) is not the front and is
  lost**, with its quick goal ADD OBJ TO CONTACTS and its HIDE: the killer does not become a contact through
  `default`'s line while USER9 is queued. When USER9 is refused (the friend already faces that way, or the point
  is filtered, or there is no route) it is dropped, USER1 is the front at the step's end and the next step takes
  it: **the killer becomes one of its contacts** (`Brain::learned`, registered by the next `sense` if it is a
  hostile alive: the contact is made at the killer's present place, so the friend turns to it and fights on
  its personality's terms) and its goal draw is HIDE (weight 1) or HIDE_SLOPPY (weight 1) with INVESTIGATE_GUARD (weight 0) after them
  (since #453 [hide.md](hide.md) runs the two; before, they were struck out and only the guard was left, refused unless it
  needed a turn the memory of its last point allows). A hide that starts is erased by the fight's 18 as soon as the learned
  contact makes it (the next step or two: its start's dash, claim and alert state 3 come and go), so a friend whose
  USER9 was refused hides for the length of a frame or so before its attack goal starts; one with no hide point or cover
  point in its flood's 40 m, or no route to one, arms the retry timer and fights as before. EVT_RETURN_HOME is the brain's `go_home` at once. The guards' line
  (decay 0 on USER1) keeps USER1 queued and learns the killer next.

**Against the footage.** 385's take03 and 389's take01 are above. take08 of todo/132-mutants (F1: Tex stands
18.9 m from the Ugly 83302960, four live mutants in sight) shows the answers in the watch's `a:` column (the
goal of every enemy within 80 m, 4 Hz):

* **1.093 s:** the Ugly f6110 (-62, 32) goes IDLE_VARY -> ATTACK_VARY and **in the same sample the idle
  Molotov Mutant 0a820 (-68, 37), 7.8 m from it, goes IDLE -> INVESTIGATE, walking**; 1.0 s later, 28.7 m
  from Tex, it goes ATTACK_MOLOTOV. The Ugly 02960 (-64, 47) is 15.1 m from f6110 (positions are the watch's,
  to the metre) and its 9 m home area doesn't hold Tex's place: it stays IDLE_VARY, as the leash refuses.
* **4.097 s:** the Ugly 08b90 (-45, 38) goes IDLE_VARY -> ATTACK_COVER (BACKSTEP) and the Ugly 21d30 (-40, 25),
  **13.9 m from it**, goes IDLE_VARY -> INVESTIGATE, running; it sees Tex 1.5 s later and goes ATTACK_COVER.
  The only other attack goal that started in that sample, 02960's DEBUG1, is 32.6 m from 21d30.
* **2.845 s** (not this ticket's: GOAL_ALERT's LONG_RANGE at 40 m, #389): fe760 goes ALERT, and the Molotov
  Mutant 902d0 (25.6 m from it) and 21d30 (35.2 m) go INVESTIGATE; 02960, 15.3 m from fe760, stays idle (its leash).

The demo, staged as take08's first pair (`BF_ALARM_LOG=1`; [test-hooks.md](test-hooks.md)): the ledge Ugly
h_e8008de4 sees Tex 33.1 m off at 24.93 s, its cover pick finds no point and ATTACK_VARY starts, and **both
start by calling**: "told h_e2d31cac 8.6 m; not: h_f5f8f2ca 25.9 m (too far), h_eef1a370 17.2 m (too far)"; the
Molotov Mutant (put 8.6 m from it, facing away) draws GOAL_INVESTIGATE, **turns 1.2 s** toward the first point of
its route to Tex's point (a 180 degree turn from a stand: 1.9 s before #387's aim-frame turn, [hearing.md](hearing.md)),
runs, sees Tex at 25.5 m at 27.33 s (23.5 m at 27.60 s before) and **its INVESTIGATE is erased** (the fight's 18) while its
attack goal, ATTACK_MOLOTOV, takes over. A friend 15.4 m off is told nothing ("too far"); the same Ugly's later
start at 18.9 m from the Mutant likewise. The Uglys' 7 m and 9 m home areas refuse the call: "draws goal 11:
refused, the point h_1808c7c4 (-58.6, 63.8) is outside its home area (7.0 m across round (-62.4, 32.5))".

**A shot in the back** (the contact's point at its making): the tutorial's first patrol with Tex warped behind
it (`BF_TEST_WARP=13,me,10,50,180`, `BF_TEST_PUT` standing the two patrolling terrorists 4 m apart, heading 180
degrees, so neither sees him, `BF_TEST_AIM_HOSTILE=14`) reads "TUTORIAL_terrorist_18: shot at by Squad(3) 9.5
m off: a contact", then **"calls for help ... (GOAL_ATTACK_VARY's start); it is about a world point"** and "told
TUTORIAL_terrorist_2 4.2 m", whose INVESTIGATE_GUARD turns toward the way to **Tex's point** (h_e86ea0dd, 14.13 s).
Before the fix a contact made by a shot carried no point until it had been seen, and the friend refused the call.

**What the tutorial's first patrol does now** (`BF_TEST_GOTO=44,91,34.4,94.3`): TUTORIAL_terrorist_2 (the leader) sees Tex
at 16.60 s, its cover pick finds nothing and it approaches; **the call reaches terrorist_18, 3.9 m from it, which was
still on its patrol (INVESTIGATE: it turns 0.4 s toward the first point of its route to Tex's point, then runs)**
and sees Tex at 19.00 s at 32.7 m (its INVESTIGATE is erased by the fight), where without the call it saw him at 17.60 s
at 41.0 m (inferred: its patrol's heading faced him in main; the call's turn and run changed what it looked at). The radar shows the second blip as
take07's does (the tester measured it 5.7 s after the first, at about 20.5 m); 385's take03 is the same pair 4.1 m apart.

**Corrections to the leads** (todo/26 leads §9): the alarm's subject is the target's own **world point**, not the
target (the entry's +0x48), so GOAL_INVESTIGATE finds its point as the goal record's object; the guards' answer to
37 and 38 is -1 and the event is dropped at the step's end, not "ignored"; `default`'s FRIEND_DEATH_NOISE
draws NOOP, and of its spawns USER1 (decay 86.86) survives only when USER9's GUARD is refused; GUARD's start
returns 1 only for a turn (the leads read its states as a walk then a look), its look-left and look-right
states are not reached from the start, and without a point the goal is refused; the death noise carries the
killer as its contact, and only a **character's** kill posts it; a goal outranked is erased and not resumed.

**Not done, or a guess:** the look left and right (GUARD's update states 0 and 1, unreachable as read: the game's
GUARD has no look-around either; #387's blind Ugly shows none), the line 0xe4e3a0db the
alarm's case plays (#36's chatter; the heard shot's e36f9a08 is #387's), the quick goal h_17b8a295's cautious idle for 20 s
(modelled since #620, [idle-vary.md](idle-vary.md); its 4 s bonus to the perception is #389's), FUN_000330b0's extra test on the turn's point (the demo turns toward the first
point of the route as `Graph::plan` returns it, which already drops a first point the corridor skips), brain+0x1d8 = 1.1,
the turn walk's speed factor by the facing (0x33dd8-0x33e2f: 0.6 under -0.6, 0.4 under
0, 0.2 under 0.7: not seen applied in 387's takes), a turn made standing (FUN_00033b00: an own point with at most
one link, or two opposed), the turn's end by the steering's character push, ATTACK_SNIPE's call (no personality
draws it), the goal that stays under a THROW or a dodge (class bit 0x20: nothing is erased under them, so an INVESTIGATE
shot at while it runs would start again after EVT_SHOT_AT's dodge; the demo's INVESTIGATE runs on through a shot), the
world's message-queue delay for the spawn-events (one step here) and a scripted goal over a running INVESTIGATE
(play_ai_triggers.rs): the demo ends it and empties its queue (`alarm::interrupted`), where the game's covering record
leaves its record under it (FUN_00055c00 erases nothing under a scripted top) and starts it again at the pop (GOAL_ALERT
keeps its event and starts again, #389). GOAL_ALERT's posts are #389's: the friends
already take EVT_ALARM_LONG_RANGE (38) as they take 37, with the target as the contact
(`BF_TEST_ALARM=..,long`). **Guesses:** a call that waits more than 0.5 s of its friend's own clock for the friend's
step is dropped (`STALE`: the friend was held or floored; the game's brain takes the event at its next step and the
decay removes a one-shot), and a turn is given up after 5 s (`TURN_LIMIT`, the demo's own: the game's GOAL_TURN has no
time limit). Footage still wanted: the shot list's K1 (two idle terrorists 10 m apart, one shown Tex) and K2 (a kill
with a friend 10 m away), both to be filmed with the friends' goals watched at 8 Hz.
