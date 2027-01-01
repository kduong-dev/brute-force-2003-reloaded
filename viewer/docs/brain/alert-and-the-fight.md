*Part of [brain/](README.md), the former page `brain.md`.*

## Alert and the fight

With a target the brain fights: the target pick ("The target" in
[sight-and-contacts.md](sight-and-contacts.md), #547) takes the nearest contact seen once whose ray and muzzle line
are both clear and posts EVT_ENEMY_SEEN about it, which draws the attack goal; its approach and pursuit walk routes
("Its goals on routes" below); where those stand, it fights where it is:

* its walk stops (the patrol is started again from the nearest point once it's over);
* it faces the target and fires at it while the target is seen, within its gun's reach (the
  shot's own: the MK-ASLT's 75 m) and **its muzzle corridor to the target is clear** ("The muzzle
  corridor" above), when the attack check's burst gate lets it (#569, [burst-gate.md](burst-gate.md): GOAL_ATTACK,
  ATTACK_GUARD and GUARD_CROUCH fire always within 60 m, the timer branch beyond; play.rs `ai_fire` fires at the gun's own
  cadence); with the corridor blocked it faces the
  target, gun up, and holds fire; unseen, it faces the target's last place, the gun raised (the
  demo's turn toward a known contact: FUN_0002f960, once cited here, is ATTACK_COVER's flank
  test, [the code map's row](../code-map/ai.md));
* **a friend in the line of fire** holds it, since #244. The head-to-head sight ray leaves
  characters out (the pair table's query, FUN_00057730, skips the object types in its mask
  0x415a1018, characters (type 3) among them), but the muzzle corridor the attack check reads
  next does not (mask 0x415a1010): a third character in the line, the player's among them, clears its
  bit and the attack check refuses with reason 4 (its hit parts as posed are what the line meets, #923:
  [sight-and-contacts.md](sight-and-contacts.md)). A terrorist stopped behind its buddy holds fire until one of them
  moves, and after 3.75 s of it gives the target up (EVT_SHOT_BLOCKAGE). Before #244 the demo fired
  into the friend, who took the shot at the own side's 0.7 of the damage (play_damage.rs,
  FUN_0004b9c0) without taking it as an attack (no EVT_DAMAGED_NO_ENEMIES from a friend, 0x3e8fc);
  a friend can still take a round the corridor didn't see (a shot that strays, the gun's spread,
  a friend who steps in, or one the round to the hips meets while the line to the head is clear, #923). The game
  also posts EVT_SHOT_BLOCKED_BY_FRIEND (34, FUN_0022c4d0 at 0x22c8ac-0x22c91a) **to the shooter** when a round of
  its own, a bolt as well as an instant ray, strikes one of its squad. The squad's personalities ("Someone standing in front of you")
  answer it with GOAL_REPOSITION_LOS_TO_TGT, a step to a point with a clear line, in Cover Me (FOLLOW, 20.1) and
  Fire At Will (WINGMAN, 20.3), and not at all in Stand Ground (GUARD, -20.1); that move
  and h_0bb586cf's GOAL_ATTACK_REPOS are #26's (`default`'s EVT_SHOT_BLOCKAGE and
  EVT_TGT_LOST_SIGHT goal, GOAL_REPOSITION_LOS_TO_TGT, is #385's: [vary.md](vary.md). Its point is picked
  for its sight ray alone, no muzzle line is tested, and the attack goal drawn after it takes the approach
  whatever the distance and walks it to its stop (26.25 m), so a fighter whose stop spot has its lines cut
  goes round it: e34's Shrike Heavies, #452, "REPOSITION can loop" in [vary.md](vary.md). The attack goal
  comes again only through the EVT_ENEMY_SEEN of the target pick, which needs the lines to clear, so it loops
  where the point's line clears now and then; where it never clears the fighter stands without a target, in
  the demo too since #547);
* **with no target** (none seen with both lines clear yet, or the last one given up) it runs what the heap's
  front draws, as with no contact (`think`'s `calm`, #547): its base goal, a walk home, a friend's call
  (EVT_ALARM_CLOSE_RANGE's INVESTIGATE, no longer outranked by a fight's 18) or the sound of a shot, while
  REPOSITION or PURSUE from a give-up runs first; before #547 a contact known was always a target, and the
  brain fought from the first frame it saw one, whatever its lines;
* **REPOSITION and PURSUE last as long as their event** (#547's review; `Goals::chase`): the give-up's
  EVT_TGT_LOST_SIGHT or EVT_SHOT_BLOCKAGE stays queued while the goal it drew runs, and goes with the goal's own
  end (REPOSITION at its point, PURSUE done or its start again refused: the event popped, FUN_000230d0 at
  0x379ae), with the pick's next EVT_ENEMY_SEEN (its post deletes both, FUN_0004a860 at 0x4ab36-0x4ab3f) or
  with its contact (forgotten: the fight is over, `fight_ended`, so its 17.4 or 17.5 no longer holds a friend's
  call off). A goal pushed over it (a dodge, a hit reaction, the throw, a scripted goal) or drawn over it (the
  walk home, GOAL_ALERT, GOAL_HIDE, the fallback, a turret's ATTACK_GUARD) only sets it aside with its event queued, and the event's
  entry is drawn again once that goal is over: the game starts the goal under a popped one again
  (FUN_000377b0 at 0x37d85) and erases the record under a goal drawn over it (FUN_00055c00), which the queued
  event then draws afresh. The demo draws the entry again either way (a fresh draw where the game resumes the
  record under a pop). A call's goal that outranks it (USER9's INVESTIGATE_GUARD at 99) leaves it in place instead:
  once that is over REPOSITION ends at its next step, its route gone, and PURSUE plans its route afresh, where the game's
  would be erased and drawn again (not changed here);
* once it knows no contact it takes up its base goal again, home first if a shot sent it there.

**Calling for help** (#388, [calling-for-help.md](calling-for-help.md)): every attack goal's start (and each time the demo
starts it again) posts EVT_ALARM_CLOSE_RANGE to the characters within 15 m whose side it isn't hostile to, which a friend
that is idle or walking its patrol answers with GOAL_INVESTIGATE (a run to the point its target stood at, inside its
home area), and a character's death names its killer to them; a friend already fighting never hears it, and a friend's
INVESTIGATE that the fight outranks is erased, not resumed (the goal machine erases the record under a goal that
took over: FUN_00055c00).

**GOAL_ALERT** (#389, [alert.md](alert.md)): a brain of the alert personality h_e399930f (e23's Ugly Mutants, e16's
militia) answers its first identified enemy with GOAL_ALERT at 26, over the fight: within 15 m before any attack goal,
beyond it after the seconds of sight its identification takes, the attack goal it ran ended and drawn afresh when ALERT
is over. It aims a second, runs to an alert point within 80 m with a stand for its `alert` overlay every 2 s of the run,
and calls: 40 m at its start and at the point, 15 m every 3 s.

Its personality's EVT_ENEMY_SEEN draws the attack goal (GOAL_DEBUG1 for `default`'s line,
ATTACK_GUARD / ATTACK_GUARD_CROUCH for h_0bb586cf, ATTACK_COVER for h_eed3a76a) and posts
EVT_USER0 (GOAL_PURSUE) and EVT_USER1 (GOAL_HIDE). The approach and the pursuit are #336's
(below), the cover #384's ("Cover" below), the fallback from a target within 3 m #383's ("The
fallback", below), and ATTACK_VARY's strafes, crouches and dodges past its approach #385's, whose fire
comes in the windows of its fire behaviours ("ATTACK_VARY's behaviours", [vary.md](vary.md)); hiding
is #453's ([hide.md](hide.md): GOAL_HIDE for EVT_USER1's draw, and for the event 93 an attack goal posts about a
target out of its gun's reach that it can't approach).

**Shot, or shot at, while it knows no enemy**: a hit (EVT_DAMAGED_NO_ENEMIES, 0x3e756) or a
shot passing within 1.5 m (EVT_SHOT_AT_NO_ENEMIES; the radius is the squad's dodge's, a guess)
posts, by `default`'s spawn-events, EVT_USER2 (100: the stun or knock-down) or EVT_USER9 (99:
INVESTIGATE_GUARD), EVT_USER1 and EVT_RETURN_HOME among others. EVT_USER1's quick goal
h_f765fc45 would add the shooter to its contacts ("QUICK GOAL!!! QG ADD OBJ TO CONTACTS being
set here", the data's note on every Red Hand personality), but USER2 or USER9 is the front of
the queue, so USER1 (15.1, a one-shot) goes at the AI step's end and its quick goal never runs
(FUN_0001b4b0; #389's review, [alert.md](alert.md)). The demo's stand-in: its next sense step
makes the shooter a contact, seen or not (`Brain::attacked`, `sense`); it is identified, and posts
EVT_FIRST_ENEMY_KNOWN, once the scan sees it. So a terrorist shot from behind turns on its shooter, fires once it sees it, and goes home after the fight (EVT_RETURN_HOME
waits in the queue). A brain that knows an enemy registers the one who hits it itself (0x3ea02),
but a near miss tells it nothing then. A hostile turret it holds as a contact, its ray clear, makes it
know an enemy too (brain+0x3c4 bit 7, `brain::knows_enemy`: #540, [play/turrets.md](../play/turrets.md)
"Turrets 8"). The player's shots and the
AI's count alike; a hit from its own side posts nothing of this (0x3e8fc, FUN_0004b9c0). The
hit's reaction (the involuntary KNOCKDOWN / STUN draw) is play_enemies.rs's, which now counts a
contact as an enemy known. A contact knocked down stays a contact (the scan drops one only when
it's dead, unseen 15 s or stealthed).
