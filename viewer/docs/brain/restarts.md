*Part of [brain/](README.md), the former page `brain.md`.*

## The goals run over the attack goal and its start again (#385, #405)

`src/bin/play_restart.rs` (`Goals::pushed`), from play_brain.rs `think` and play_goals.rs `npc_fight`,
before the attack goal's frame. ATTACK_VARY's pause timer is never counted down ([vary.md](vary.md)),
so after a pause behaviour that isn't a dodge the enemy stands holding fire until its goal starts
again. In the game that start comes from the goal machine, not from a timer (todo/26
answers-385.md §2; the rows on [code-map/ai.md](../code-map/ai.md), "AI"):

* **An event over the attack goal.** The brain's event heap keeps the attack goal's own
  EVT_ENEMY_SEEN (18, no decay) at its front while the goal runs, and the queue loop (FUN_0003abe0,
  0x3b294-0x3b446) takes the front event without comparing it with the running goal, so only an
  event that ranks above 18 is taken: EVT_SHOT_AT 20.15, EVT_TGT_TOO_CLOSE 20.17, EVT_PAST_HOME_AREA
  20.19, EVT_DAMAGE_HEAVY 21, TGT_ENTRENCHED 21.5, TGT_IN_GROUP 21.75, event 93 (27), GRENADE_NEAR 28.
* **The push and the pop.** Its goal is drawn from the personality (FUN_0003b580); FUN_0003b750
  first calls the running goal's end (0x3b7ad: ATTACK_VARY's resets the route, DEBUG1's and
  ATTACK_COVER's let the cover point go too), then pushes the drawn goal and calls its start (one that
  refuses is struck out and the draw made again; all refused, the event is dropped and the old goal
  goes on without its start; NOOP consumes the event and pushes nothing). When the pushed goal is
  over, FUN_000377b0 **starts the goal now on top again** (0x37d85): every goal record's +0x88 bits
  17-19 are set at its creation (FUN_000556e0), so the attack goal's start runs, not a resume. For
  DEBUG1 that's its cover test again (FUN_00036970, then a pick); for ATTACK_VARY its start
  (FUN_0002c9d0): the approach decided again, both behaviours dropped, the fire and pause timers
  kept, so the next draw is fire-true when the fire timer runs, else fire-false.
* **What the demo pushes** (`restart::run`):
  * EVT_SHOT_AT (24): a shot passing within 1.5 m of the character's chest (play.rs's near miss: the
    player's shots, and the AI's on a level character) when it knows an enemy (play_brain.rs
    `attacked`), and the cover goal's hook doesn't keep it (FUN_000313e0: while the cover holds) nor a
    goal of a higher event run (the fallback, PATH_TOWARD_HOME, a reaction: they run first in the
    frame). `default`'s entry, which every enemy personality inherits but h_0bb586cf: GOAL_DODGE 1 :
    NOOP 9. GOAL_DODGE (59) starts with GOAL_DODGE's start 0x40420 (play_vary.rs `dodge_start`: the
    type's MT_DODGE_LEFT / _RIGHT, the DODGE cooldown off, a coin for the side, the 5 m feelers, no
    clear-line test: that's ATTACK_VARY's set-up's) and waits for its motion (0x37790). A test map
    NPC set to fight takes it too.
  * The hit reactions: GOAL_STUN and GOAL_KNOCKDOWN drawn from EVT_DAMAGE_HEAVY (21; `default`'s
    KNOCKDOWN 1 : STUN 1 : NOOP 3, play_enemies.rs), while their clip plays.
  * Under either the attack goal stands aside: no attack check (no fire, the fire timer not counted),
    the cover goal ended as it was pushed (its point let go, the route reset); at the end its start
    runs (`cover::fight` starts the cover goals afresh; `Goals::restart_attack` has the approach
    decided again).
  * ATTACK_FALLBACK ends the cover goal as it starts and draws the attack goal again at its end
    (play_fallback.rs, #383), and PATH_TOWARD_HOME ends it and starts it again after (`think`'s
    `fight_paused`), as before.
* **The attack goal failing: drawn again** (`goals::Act::Failed`). The pop path of a goal whose
  own update fails pops its own event (FUN_000230d0 at 0x379ae), runs the target pick and takes the
  queue at once (0x37e3d-0x37e73), so EVT_ENEMY_SEEN draws it again in the same step; the demo draws
  it the next frame (`m.goals.redraw_attack()`, DEBUG1's end letting its point go):
  * ATTACK_VARY at its home area's edge with the target outward (FUN_00024080 with 1.0: its update
    fails at 0x2d866 and its start refuses at 0x2cac2). The draw again strikes ATTACK_VARY out there,
    and DEBUG1 when it doesn't take cover (play_cover.rs `vary_refused`), so `default` and
    h_eed3a76a come to their weight-0 ATTACK_GUARD_CROUCH (43), which the demo runs as a stand that
    fires (its crouch isn't done). Before, the demo stood and fired as ATTACK_VARY.
  * GOAL_PURSUE over, the target found again: the target entry had gone, so the attack goal had
    failed; it's drawn again (DEBUG1's cover test with it), where before only its approach started
    again.
  * Not done: the target beyond the held gun's reach and unreachable, where ATTACK_VARY's update
    fails and posts event 93 (HIDE, 27; 0x2d94f-0x2d958). HIDE isn't in the demo, and without it the
    draw again would come every frame (the start decides the approach anew and the update fails
    again), so the demo stands there as before.
* **What doesn't start it again** (answers-385 §3): a lone enemy whose target stands idle in the
  open, not shooting at it, not at a cover point and with no two others near it, inside its home
  area: no event ranks above 18, so after its first strafe drawn as a pause it stands holding fire,
  as the code reads. No take shows one left that long (todo/26's shot V1); take05's terrorists
  firing for 83 s at an idle Tex are, by the code, in DEBUG1's cover half (whose gate restarts the
  fire timer at every attack check), which the demo's pick doesn't give the second one: see
  verified.md, "#385's second round".

Test hooks: `BF_BRAIN_LOG=1` says each EVT_SHOT_AT draw ("EVT_SHOT_AT (...'s [(59, 1.0), (86, 9.0)]):
GOAL_DODGE (DODGE_LEFT) over its attack goal", "NOOP", "dropped (GOAL_DODGE refused: ...)"), each hit
reaction run over the attack goal, each start again ("GOAL_DODGE over: its attack goal starts
again"), and each failure drawn again ("ATTACK_VARY fails (FUN_00024080): its attack goal drawn
again", "GOAL_PURSUE done: a contact seen: its attack goal drawn again"). `BF_GOAL_WATCH` shows
"GOAL_DODGE (EVT_SHOT_AT)" or "a hit reaction" as the goal while one runs. `BF_TEST_AIM_HOSTILE` and
`BF_TEST_NPC_HP` stage a fight that shoots at the enemy.
