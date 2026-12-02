*Part of [brain/](README.md).*

## Calling for help (#388)

`src/bin/play_alarm.rs` (the calls and the goals they draw), from `think`: part F of #26. Read from
the attack goals' starts (GOAL_ATTACK's FUN_0002e490, ATTACK_VARY's FUN_0002c9d0, ATTACK_GUARD's
0x318d0, ATTACK_SNIPE's 0x35c30, the cover pick FUN_0002f270), the friend filter (FUN_00023990 and its
test 0x5de30, FUN_0004d520), the message handler's delivery and death case (FUN_0004b8f0, 0x3dce0),
the goal machine's draw (FUN_0003b580, FUN_0003a200) and GOAL_INVESTIGATE (0x32890, FUN_000329f0,
0x32aa0, 0x33ea0, 0x34320, FUN_000339c0): every one is in [code-map/ai.md](../code-map/ai.md), "AI".
`todo/26-enemy-behaviour/leads.md` §9 was the first reading; the corrections are listed below. **No
take shows a call being made** (the shot list's K1 and K2 aren't filmed); take08 of todo/132-mutants
shows its answers, "Against the footage".

* **Who calls, and when.** A level character's brain, at **the start of an attack goal, first of
  all its acts**: GOAL_ATTACK (`goals::fight`'s approach start), ATTACK_VARY (the same, unless its start
  refuses at the home area's edge: FUN_00024080, before the post), ATTACK_GUARD and
  GUARD_CROUCH (`think`, at the draw), and the cover pick (`cover::pick`; DEBUG1 starts one or the
  other). Each needs a target with a contact entry, and the cover pick a target seen with a clear ray
  (it posts before the reach test that can refuse the goal). **The goal's start is run again** each
  time the demo restarts it (a walk home or a throw over it, PURSUE done, the approach's route
  ended), and each run calls again, as the game's pop does. A DEBUG1 in ATTACK_VARY that tries the
  cover every frame (the demo's own reading of a branch the game never takes, [cover.md](cover.md))
  calls for no help. A character's **death** calls too, when a character killed it
  (`take_hit`: the handler's death case 0x3e670, the killer as the event's contact): the squad's
  members, test map NPCs and anything without a brain post nothing.
* **What is posted.** EVT_ALARM_CLOSE_RANGE (37) at **15 m**; the death, EVT_FRIEND_DEATH_NOISE (86),
  at 15 m; GOAL_ALERT's EVT_ALARM_LONG_RANGE (38) at 40 m is #389's (`BF_TEST_ALARM=..,long` posts
  one). **A call about the target carries a world point, not the target**: the contact entry's +0x48,
  which FUN_00054950 sets to the target's own world point (char+0x24c) each time the brain sees it, and
  FUN_00054810 when it makes the entry (`alarm::note`: the demo keeps each seen contact's own point).
  So it names where the target stood when it was last seen. The death noise names the killer.
* **Who is told** (the friend filter, `alarm::deliver`, after the characters' step): every other
  character that is alive and in the world, whose team the origin's sensor does not call hostile
  (`damage::hostile`: its own side and the neutrals) and whose **hips are within the radius of the
  origin's hips, 3D, inclusive** (FUN_0004beb0). The class test FUN_00162d00 passes every character
  (it refuses an object whose type has +0xa8 bit 11, the inventory items). The post reaches the
  friend's brain (FUN_0004b8f0): a character without one hears nothing, so in the demo the level's
  characters with brains hear and the squad's and the NPCs' don't (their personalities answer 37 and 38
  at -1 or have no entry for them). The friend takes it at its next step (the game's world may run
  the friend before or after the poster; the demo is always one step behind).
* **What a friend does with it** (`alarm::run`, the receiving half of the goal machine as far as these
  events go). The call joins its event queue with its personality entry's priority and decay
  (FUN_0003dbb0): `default`'s 37 at **14.3** and 38 at 14.1 draw **GOAL_INVESTIGATE**, 86 at 12 draws NOOP
  and spawns EVT_USER9 (77: INVESTIGATE_GUARD at 99), EVT_USER1 (69: HIDE 1 : HIDE_SLOPPY 1 :
  INVESTIGATE_GUARD 0 at 15.1, with the quick goal ADD OBJ TO CONTACTS) and EVT_RETURN_HOME (31, 1.5);
  the guards' h_0bb586cf answers 37 and 38 at -1 (below EVT_BASE's 1: never) and 86 with
  INVESTIGATE_GUARD at 15, spawning USER1 and RETURN_HOME. **No call is taken while something outranks it**: the
  fight's EVT_ENEMY_SEEN (18) or PATH_TOWARD_HOME's (20.19), and these entries' decay is the one-shot 86.86,
  which FUN_0001b4b0's second pass removes when the event isn't the front of the queue at the end of the AI
  step: **a brain already fighting, or walking home, never hears a call**, and a call that is taken
  stays queued as its goal's own event until the goal is done.
  A friend that is idle or on its patrol or walk home takes the call: the quick goals and the spawn-events
  run first, whatever the draw comes to, then the draw, a goal whose start refuses struck out (FUN_00054bc0),
  and with every goal refused the event is dropped.
* **GOAL_INVESTIGATE** (11; `start`, `update`). Its point is the event's object (the goal record's +0x14,
  which FUN_0003b580 fills from it through FUN_00058b60), else the record's contact's own world point
  (FUN_000329f0). **A point outside the brain's home area refuses the goal** (FUN_00023630 at 0x328c4): the
  take08 Uglys with a 9 m area never answer a call about Tex 25 m off, and the Molotov Mutants, whose trigger
  gives a 100 m area, do. INVESTIGATE_GUARD's start (0x33ea0, `guard_turn`) is tried next; it returns 1 only
  when the brain has to turn (its facing farther than acos 0.98, 11.5 degrees, from the first point of a
  route to the point, found within 80 m), and 0 for a point it filters (over 200 m, over 1.4 times as far as
  the last point it turned to, within 0.4 of that distance of it or on nearly its bearing, cosine over 0.8: the
  memory is brain+0x65c, which nothing clears, so a second call about the same place never turns it again).
  With a 0 INVESTIGATE_CLOSE's start (0x32aa0) is run: a route to the point, refused without one. **The turn** is
  GOAL_TURN's update (0x33c80): a walk toward a place 10 m along the way (mode 2), done once the facing is
  within acos 0.98; then CLOSE's update: the route walked at 2 m at **mode 3, a run**, done at its end. The
  goal ends there; nothing sends the character home (EVT_INVESTIGATION_COMPLETE has no entry) and its EVT_BASE
  goal is drawn again: the patrol starts over from the nearest point. INVESTIGATE_GUARD (13) alone, which
  USER9 and the guards' death noise draw, is the turn: it is refused when no turn is needed.
* **A goal that waits** (`pause_or_resume`): INVESTIGATE under a fight or PATH_TOWARD_HOME is ended by it and
  its record stays on the goal stack; when that is done the goal's start is run again (FUN_000377b0's restart),
  so the point is taken afresh and a refusal ends it. So a friend that joined a fight and won it goes to the
  place its caller's target stood at.
* **A friend's death** (`default`): the 86 draws NOOP and its three spawn-events reach the brain's queue one
  step later (the world's message queue, FUN_000e4190). EVT_USER9 at 99 is the front: INVESTIGATE_GUARD turns
  the friend toward the way to the killer's point, and **EVT_USER1 (decay 86.86, 15.1) is not the front and is
  lost**, with its quick goal ADD OBJ TO CONTACTS and its HIDE: the killer does not become a contact through
  `default`'s line while USER9 is queued. When USER9 is refused (the friend already faces that way, or the point
  is filtered, or there is no route) it is dropped, USER1 is the front at the step's end and the next step takes
  it: **the killer becomes one of its contacts** (`Brain::learned`, registered by the next `sense` if it is a
  hostile alive: the contact is made at the killer's present place, so the friend turns to it and fights on
  its personality's terms) and HIDE and HIDE_SLOPPY are struck out (#26 part H), which leaves INVESTIGATE_GUARD (weight 0), refused unless it
  needs a turn the memory of its last point allows. EVT_RETURN_HOME is the brain's `go_home` at once. The guards' line
  (decay 0 on USER1) keeps USER1 queued and learns the killer next.

**Against the footage.** None shows a call made. take08 of todo/132-mutants (F1: Tex stands 18.9 m from the
Ugly 83302960, four live mutants in sight) shows its answers in the watch's `a:` column (the goal of every
enemy within 80 m, 4 Hz):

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
Molotov Mutant (put 8.6 m from it, facing away) draws GOAL_INVESTIGATE, **turns 1.9 s** toward the first point of
its route to Tex's point (a 180 degree turn from a stand, at the demo's pace ramp and turn rate: not compared with
footage), runs, sees Tex at 23.5 m at 27.60 s and **waits** (the fight's 18) while its
attack goal, ATTACK_MOLOTOV, takes over. A friend 15.4 m off is told nothing ("too far"); the same Ugly's later
start at 18.9 m from the Mutant likewise. The Uglys' 7 m and 9 m home areas refuse the call: "draws goal 11:
refused, the point h_1808c7c4 (-58.6, 63.8) is outside its home area (7.0 m across round (-62.4, 32.5))".

**What the tutorial's first patrol does now** (`BF_TEST_GOTO=44,91,34.4,94.3`): TUTORIAL_terrorist_2 (the leader) sees Tex
at 16.60 s, its cover pick finds nothing and it approaches; **the call reaches terrorist_18, 3.9 m from it, which was
still on its patrol (INVESTIGATE: it turns 0.5 s toward the first point of its route to Tex's point, then runs)**
and sees Tex at 19.00 s at 32.8 m, where without the call it saw him at 17.60 s at 41.0 m (inferred: its patrol's
heading faced him in main; the call's turn and run changed what it looked at). That is the code's answer, not footage's: take07's
video shows the patrol too far away to tell whether the follower sets off before it sees Tex.

**Corrections to the leads** (todo/26 leads §9): the alarm's subject is the target's own **world point**, not the
target (the entry's +0x48), so GOAL_INVESTIGATE finds its point as the goal record's object; the guards' answer to
37 and 38 is -1 and the event is dropped at the step's end, not "ignored"; `default`'s FRIEND_DEATH_NOISE
draws NOOP, and of its spawns USER1 (decay 86.86) survives only when USER9's GUARD is refused; GUARD's start
returns 1 only for a turn (the leads read its states as a walk then a look), its look-left and look-right
states are not reached from the start, and without a point the goal is refused; the death noise carries the
killer as its contact, and only a **character's** kill posts it.

**Not done, or a guess:** the look left and right (GUARD's update states 0 and 1, unreachable as read), HIDE
and HIDE_SLOPPY (part H: struck out, so a `default` friend whose USER9 is refused goes to its fight without
the hide the game's USER1 draws first), the line 0xe4e3a0db the alarm's case plays (#36's chatter), the quick
goal h_17b8a295, FUN_000330b0's extra test on the turn's point (the demo turns toward the first point of the
route as `Graph::plan` returns it, which already drops a first point the corridor skips), brain+0x1d8 = 1.1,
a goal pushed over another (one alarm goal at a time: a USER9 over a running INVESTIGATE replaces it, where the
game restarts it after), the call ATTACK_GUARD makes when the stuck handling pushes it (`goals::stuck_guard`: only its draw
calls), ATTACK_SNIPE's (no personality draws it) and the world's message-queue delay for the spawn-events (one step here).
GOAL_ALERT's posts are #389's: the friends already take EVT_ALARM_LONG_RANGE (38) as they take 37, with the target as the
contact (`BF_TEST_ALARM=..,long`). **Guesses:**
a call that waits more than 0.5 s for its friend's step is dropped (`STALE`: the friend was held or floored),
and a turn gives up after 3 s (`TURN_LIMIT`: the game's has only the stuck handling). Footage still wanted: the
shot list's K1 (two idle terrorists 10 m apart, one shown Tex) and K2 (a kill with a friend 10 m away),
both to be filmed with the friends' goals watched at 8 Hz.
