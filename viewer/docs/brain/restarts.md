*Part of [brain/](README.md), the former page `brain.md`.*

## The goals run over the attack goal and its start again (#385, #405)

`src/bin/play_restart.rs` (`Goals::pushed`), from play_brain.rs `think` and play_goals.rs `npc_fight`,
before the attack goal's frame. A goal run over the attack goal ends it, and the goal machine starts it
again when that goal is over (todo/26 answers-385.md §2; the rows on [code-map/ai.md](../code-map/ai.md),
"AI"). (The second round built this to end a stand that never ended, the pause timer being read as never
counted down; #385's third round found the AI update's tick, FUN_000126f0, so a pause ends by itself
([vary.md](vary.md)) and the restart drops the behaviours as it should, no more:)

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
  kept, so the next draw is fire-true when the fire timer runs, else fire-false, and a pause runs out
  into the fire timer within its 1-2 s (take02: STAND fire-true, the fire timer at 2.00, 0.6 s after the
  hit at 37.4 s; after each THROW_GRENADE and PATH_TOWARD_HOME it fired again within 2 s).
* **No event over a dodge.** The dodges (59-61) are of the goal class 0x30 (FUN_000560c0, with STUN,
  KNOCKDOWN and DIVE), over which FUN_0003abe0's queue loop takes no event (0x3b3bc-0x3b3e1): what is
  posted while EVT_SHOT_AT's GOAL_DODGE runs waits for its end (`restart::dodging`, #386's review): the
  grenade throw's events (play_throw.rs `take`), EVT_TGT_TOO_CLOSE (play_fallback.rs `run`) and
  EVT_PAST_HOME_AREA's walk home (play_brain.rs `think`), as they wait out a hit reaction.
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
  * Over GOAL_ATTACK_GUARD on a turret (#540, [play/turrets.md](../play/turrets.md) "Turrets 8"): EVT_TURRET's
    18.5 is under EVT_SHOT_AT's 20.15 and a reaction's 21, so they're pushed over it as over the attack goal, and
    it starts again after (FUN_000377b0 at 0x37d85), taking up where it stood. In a fight `restart::run` runs
    before it; on the calm path, a turret the brain's only enemy (play_brain.rs `think`), it runs while the
    brain's AI holds a turret (`turret_contacts::holds`), so a near miss is taken at the next step rather than at
    the next fight. The calm goals take no push of their own (a brain with no turret runs as before). A test map
    NPC set to fight has the same two places (#619, play_goals.rs `npc_fight`, `npc_calm`: `restart::run` before the
    turret goal in a fight, and on the calm path while `turret_contacts::holds`; its near miss is posted by
    `attacked` from the turret contact alone, which it counts as a known enemy as a brain does).
  * An event's GOAL_THROW_GRENADE (#386, play_throw.rs: EVT_TGT_IN_GROUP, EVT_TGT_ENTRENCHED) ends the
    attack goal as it starts (`begin`: `cover::end`, `Goals::took_over`) and its end starts it again
    (`finish`: `Goals::restart_attack`, FUN_000377b0 at 0x37d85, #386's review), ATTACK_VARY's start
    dropping its behaviours. A cover grenadier's own push (FUN_00024540 mode 1) clears the bits of the
    goal under it, which resumes.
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
  * The target beyond the held gun's reach and unreachable: ATTACK_VARY's update fails and posts event 93
    (HIDE, 27; 0x2d94f-0x2d958). Since #453 the demo runs HIDE for it ([hide.md](hide.md)): the post, the
    failure and the draw again as for the other attack goals, and the event 93 takes the goal machine at 27 over
    the fight's 18 (the game's post is synchronous, FUN_0004dff0 -> the brain's handler 0x3dce0, so the failed goal's
    pop takes the 93 in the same step, 0x37e73, and EVT_ENEMY_SEEN waits for the next; the demo's post is a frame later),
    so the draw again waits for the hide (before #453 it stood there, the draw again coming every frame: the start
    decides the approach anew and the update fails again). A hide that fails to start (no point, no route) arms the
    retry timer and the posts go on, dropped, until it runs out: an attack goal that restarts every step, [hide.md](hide.md)
    "An attack goal that can't hide: the loop".
* **A lone enemy with its target idle** (answers-385 §3): no event ranks above 18, so nothing starts its
  attack goal again, and none needs to: its pause runs out and it fires again (todo/385-vary-stand take01,
  60 s of the ledge Ugly with Tex idle 20 m off: the fire timer running in 86% of its ATTACK_VARY rows,
  never stopped for over 1.1 s). The second round's "it stands holding fire for good" was the missing
  pause tick.

Test hooks: `BF_BRAIN_LOG=1` says each EVT_SHOT_AT draw ("EVT_SHOT_AT (...'s [(59, 1.0), (86, 9.0)]):
GOAL_DODGE (DODGE_LEFT) over its attack goal", "NOOP", "dropped (GOAL_DODGE refused: ...)"), each hit
reaction run over the attack goal ("a hit reaction runs over its attack goal: its end ..."), each start again
("GOAL_DODGE over: its attack goal starts again"; the lines name a turret's ATTACK_GUARD, "its ATTACK_GUARD on a
turret", or out of a fight "its calm goal", when that is the goal they go over), and each failure drawn again
("ATTACK_VARY fails (FUN_00024080): its attack goal drawn
again", "GOAL_PURSUE done: a contact seen: its attack goal drawn again"). `BF_GOAL_WATCH` shows
"GOAL_DODGE (EVT_SHOT_AT)" or "a hit reaction" as the goal while one runs. `BF_TEST_AIM_HOSTILE` and
`BF_TEST_NPC_HP` stage a fight that shoots at the enemy.
