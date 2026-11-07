*Part of [brain/](README.md), the former page `brain.md`.*

## ATTACK_VARY's behaviours (#385)

`src/bin/play_vary.rs` (`Goals::vary`), from `goals::fight`: what GOAL_ATTACK_VARY (8), and GOAL_DEBUG1's
(120) ATTACK_VARY half, do once their approach has stopped; part C of #26. Read from ATTACK_VARY's update
FUN_0002d710 (its states 2 and 5-10), the draws FUN_0002ce60 / FUN_0002cd20 / FUN_0002ced0, MOVE_LATERAL's
start 0x297e0, GOAL_DODGE's start 0x40420 and DODGE_SHORT's 0x40630 with FUN_0003fff0, FUN_0004cbc0, and
the attack check's burst gate FUN_00024950 ([code-map.md](../code-map/ai.md), "AI");
`todo/26-enemy-behaviour/leads.md` §4, with the corrections below. Every enemy's personality inherits
`default`'s two entries (no other enemy personality has its own):

| event | goals (weight, seconds) |
|---|---|
| EVT_ATTACK_DATA_FIRE_TRUE (61) | STAND_STILL 2 (2 s), CROUCH 1 (5 s), RUN_LATERAL 3 (4 s) |
| EVT_ATTACK_DATA_FIRE_FALSE (62) | DODGE_SHORT 2 (1 s), RUN_LATERAL 2 (2 s) |

(the seconds are each goal's quick goal h_ed46a645; the fire-false entry lists a CROUCH of 4 s without a
weight, never drawn).

* **The fire and pause timers.** Before it fires, the attack check (FUN_00024f80, past its reasons 1, 2, 0,
  4 and 5) asks its burst gate FUN_00024950. In ATTACK_COVER and DEBUG1's cover half the gate sets the
  brain's fire timer (brain+0x398) to the type's `<ai>` h_03a79b6a (2 s on the Red Hand and every mutant),
  stops the pause timer (brain+0x3a8) and fires; ATTACK_FALLBACK's update sets the fire timer to 1 s and
  stops the pause timer every frame (0x317a8-0x317ce); within 60 m the goals 5, 7, 14, 15 and 43 fire
  always. In ATTACK_VARY the gate counts the fire timer down by the frame's time and fires while it runs;
  when it runs out it stops it and starts the pause timer at the type's h_11300061 (2 s), and the gun is
  lowered while it holds (char+0x7dc = 0). **Nothing counts the pause timer down:** it is on no timer list
  and no code ticks it (every access to brain+0x3a8 / holder+0x368 was looked at), so only its "running
  with time left" is read. The brain's init starts it at h_03a79b6a (FUN_00016ff0 at 0x174fd).
* **The draw** (FUN_0002ce60, each frame of states 2 and 5-10): with no fire behaviour held (brain+0x4ec 0)
  and the fire timer running, EVT_ATTACK_DATA_FIRE_TRUE is due, the pause behaviour dropped; else with no
  pause behaviour held (+0x4f0 0) and the pause timer running, EVT_ATTACK_DATA_FIRE_FALSE, the fire
  behaviour dropped. The set-up (FUN_0002ced0 with FUN_0002cd20): the entry's goals by weight
  (FUN_00054c40), the drawn goal's seconds into whichever timer runs (the fire timer first), the gun
  lowered for a fire-false draw, the character stood up, and the goal's start; one that refuses is struck
  out and the draw made again, STAND_STILL with nothing left. ATTACK_VARY's start (FUN_0002c9d0) drops both
  behaviours (holder+0x4ac / +0x4b0); the timers are the brain's and stay.
* **The behaviours** (the goal record's +0x94 is their pace: 3 a run, 2 a walk):
  * STAND_STILL (89): stands (state 2), the route reset.
  * CROUCH (95): crouches (state 7, FUN_0003f0e0(1) each frame) and fires from the crouch.
  * RUN / WALK_LATERAL (90 / 92): MOVE_LATERAL's start 0x297e0: **a coin for the side** (the leads' "dot
    test" was this coin), the body's right or left (its transform's first column), and the link walk
    (`Graph::away`, [nav/link-walk.md](../nav/link-walk.md)) within cos 0.6 of it for the lateral length,
    3 m (brain+0x4f4, which the draw sets), walked to within the walk radius brain+0x4f8 (state 5).
  * RUN / WALK_BACK (91 / 93): MOVE_BACK's start (FUN_00029a00: the link walk 7 m behind it), the same
    walk (state 6).
  * DODGE (94) and DODGE_SHORT (96): GOAL_DODGE's start 0x40420 and DODGE_SHORT's 0x40630: a type with the
    motions (MT_DODGE_LEFT / _RIGHT for the one, MT_DODGE_SHORT_* for the other), the DODGE cooldown
    (brain+0x104, 3 s after any dodge, the cover's peeks' too) off and, for the short one, not crouched; a
    coin for the side; FUN_0003fff0's feelers 5 m along it (FUN_00018c40 with the forced length brain+0x364
    = 5 on its three rays; the other side when blocked, none when both are; the feelers are off at the
    pace level 1, so a character standing takes the coin's side); CT_DODGE_* (FUN_00040280 /
    FUN_00040510: the cooldowns DODGE 3, STUN and KNOCKDOWN 2 s) and the stand. It waits for the motion
    (states 9 / 10, 0x37790); **at its end the other timer is started at 1 s** (a pause running is stopped
    and the fire timer started, 0x2d9ce-0x2da5a), so the next draw is the other kind. The data's sets
    without the motions: ms_hound, ms_kingman and ms_hunter_lord have no short dodges (nor a crouch:
    their CROUCH stands), ms_shadoon no short dodges, ms_shadoon_head none. (The demo's stands during
    the wait keep the dodge's drive, `vary::stand_keeping_dodge`: a test map NPC sent one before its
    model was in would lose it otherwise.)
  * RUN_FORWARD (124): a route to the target of more than one entry (state 8), walked to within 2 m. No
    enemy entry draws it (only the squad's personalities list it, at weight 0).
  * Each move but the stands is taken only when its end has a clear line to the target (FUN_0004cbc0: the
    sight mask's ray from the end's place, raised by the character's height over its own point, to the
    target's hips, 0.05 m longer); refused, it is struck out and the draw made again.
* **The moves fire.** In every state but the approach FUN_0002d710's tail (LAB_0002de36) puts the look on
  the target (brain+0x488, across) and calls the attack check at 25 degrees, so the strafes and the
  back-offs fire as they go while the fire timer runs; the move is FUN_0004d970 at the pace, neither held to
  the pace level nor slowed near its end (0x2e1d1: the update's last call wins over MOVE_LATERAL's own
  `(.., 3, 1, 1)`). The approach (state 1) alone holds fire (#336). The campaign Hunter Lord has no
  MT_RUN: its MOTIONs' transitions send a run request to its WALK, so its runs walk
  (`goals::run_stand_in`, for every goal's walk; before #385 a run asked of it had no clip and never
  moved it).
* **The walk radius.** The lateral and back draws set brain+0x4f8 to 0.6 (and brain+0x4f4 to 3), and nothing
  puts the constructor's 1.5 back: ATTACK_FALLBACK's walk, the same update 0x29920, arrives within 0.6 m of
  its points from the first such draw on (`play_fallback.rs` reads `Vary::walk_radius`).
* **Back to the approach.** In state 2 with no draw due, a target beyond the stand-off whose approach may go
  (FUN_00023ee0) starts the approach again, standing up; in any state, a target beyond the held gun's reach
  (FUN_00023d00) does. At its home area's edge with the target outward the update fails before its states
  (FUN_00024080 at 0x2d866) and the attack goal is drawn again, its start refusing there too: `default`
  comes to ATTACK_GUARD_CROUCH ([restarts.md](restarts.md); #385's second round: before, the demo stood
  and fired as ATTACK_VARY). Beyond the gun's reach with the target unreachable the update fails and
  posts HIDE (event 93), which the demo hasn't: it stands there.
* **What it comes to for `default`:** the enemy fires for the 2, 5 or 4 s of its fire behaviour, standing,
  crouched or strafing 3 m, then holds fire through a short dodge (fires again when the dodge ends) or a
  2 s-drawn strafe after which **it stands holding fire**, nothing being due and the fire timer stopped,
  until its goal starts again (the approach's end doesn't restart it): a goal run over it ending
  (EVT_SHOT_AT's GOAL_DODGE, a hit reaction, ATTACK_FALLBACK, PATH_TOWARD_HOME), or the attack goal drawn
  again (a failure: the pursuit over, its home area's edge), whose start drops the behaviours and keeps
  the timers, so the next draw is a pause one again (DODGE_SHORT, whose end starts the fire timer, or
  another strafe): [restarts.md](restarts.md). With its target idle in the open and not shooting at it,
  nothing does, as read; no take shows an ATTACK_VARY enemy left alone long enough (todo/26's shot V1).

**Fire on the move elsewhere (#385).** The cover goal's walk to its point fires at 20 degrees with the look
on the target unless it dashes (FUN_0002fd40 0x31341-0x3139d, the leads' §3.3; the burst gate's cover branch
keeps it firing), and its walk back from a peek (state 3) at 35 degrees of the look it has (0x30f38); the step
out (4) doesn't fire. The walk's pick that backs off takes 0.8 off the speed (FUN_0012cb40's backward case,
as ATTACK_FALLBACK's walk). The demo turns the aim onto the target at once where the game's view turns to the
look first (FUN_0004dc10's angle on the gun's aim).

**#383's review, in `play_fallback.rs`:** the EVT_TGT_TOO_CLOSE a goal was drawn from stays queued while that
goal is on the stack and goes with its own end (FUN_000377b0's done path pops the front event when it is the
ending goal's, FUN_000230d0 at 0x379ae), for the ATTACK_COVER its draw comes to as for ATTACK_FALLBACK; an
ATTACK_FALLBACK that PATH_TOWARD_HOME or a hit reaction runs over keeps it queued and starts again when that
goal is over (FUN_000377b0 restarts the goal under a popped one, 0x37d85; take07's 18.56, 26.05 and 41.93 s);
the event is taken before the attack goal's draw when both are due (its 20.17 over EVT_ENEMY_SEEN's 18); the
cover drawn from it clears the approach's stop point; and the fallback's start ending the cover is the demo's
stand-in for the game's suspend and restart, not a call the game makes ("The fallback").

**Corrections to the leads** (todo/26 §4 and the code map's rows before #385): FUN_0002ce60's handshake is
FUN_00024950's fire and pause timers, the pause never counted down; MOVE_LATERAL's side and GOAL_DODGE's are
coins (0x29810-0x29856, 0x40464-0x404a4), not dot tests; a drawn goal FUN_0002ced0 doesn't know (125
RUN_ANY) stands (state 2) rather than being drawn again; the drawn behaviour's seconds go into the timer that
runs, so a fire-false behaviour's seconds (1 s, 2 s) never count; GOAL_DODGE's start is gated by the DODGE
cooldown and its side by a 5 m feeler (FUN_0003fff0 returns 0 when clear); ATTACK_VARY's start sets the goal
record's +0x84 to 4 s, which only the goal machine's restart path reads (0x37e07: a goal restarted under a
popped one with +0x84 run down to 0 is ended at once), not a lifetime of a running ATTACK_VARY.
