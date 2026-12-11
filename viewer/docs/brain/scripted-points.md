*Part of [brain/](README.md).*

## Scripted goals at a point: m01_a's escort (#655)

`src/bin/play_ai_triggers.rs` (`attack_start`, `idle_start`, `investigate_start`, `alert_start`, `walk_update`,
`home_set`, `home_clear`), over the stack of [scripted-goals.md](scripted-goals.md) (#428). m01_a's escort is four
Feral colonists that the level's ai-triggers order, plate by plate, from their huts to the Starport: each order is a
goal list on their brains. Since #655 the demo runs the goals those lists hold: GOAL_ATTACK (7) and GOAL_ATTACK_VARY
(8) at a world point with no record object, GOAL_IDLE (1) at a point, GOAL_HOME_POINT_SET (128), GOAL_HOME_POINT_CLEAR
(129) and the dormancy check's two (130, 131); and, from its review, the campaign's GOAL_INVESTIGATE (11) at a point
(e05's Red Hands) and GOAL_ALERT (16) records (e16's). Read from default.xbe (the rows are in
[code-map/ai.md](../code-map/ai.md)), todo/234-npc-squads/leads.md §4, spec-655.md and 655-code-answers.md, and checked
against takes 01-05 of todo/234-npc-squads (the NPC squads epic, #234).

### What the game does

* **The timeout's clock.** FUN_0003abe0 counts a record's timeout only while its +0x88 bit 1 is set. The fire sets it
  unless the list's record has h_f1ab4905 (0x203c83-0x203c97); GOAL_ATTACK's, ATTACK_VARY's and IDLE's walks set it at
  their route's end. So a walking record with h_f1ab4905 is timed from its arrival, and one that doesn't walk is never
  timed.
* **brain+0x460**, the move mode a goal gets when it asks mode 0 (FUN_0004d970): 3, the run, from the brain's init
  (0x175c4) until an ai-trigger's h_f27d26c9 writes it (0x203949). take02 reads 3 on the colonists before their first
  order and 4 from it.
* **GOAL_ATTACK at a point** (start FUN_0002e490, update FUN_0002e9c0, end FUN_0002e7b0), a record with no object: the
  record's +0x88 bit 13 (an ai-trigger's) gives approach 3 (0x2e601-0x2e615) and, with a world point, a route to it
  (FUN_000416a0, the walk started by FUN_00025730). With no route it stays in approach 3 with nothing to walk: it is
  never refused. The update walks the route at 2 m (FUN_00026d80, or the point's own h_e6564e8a when that is over 0) at
  **mode 3, the run, whatever brain+0x460 holds** (`local_e4 = 3` at 0x2ebc2), held to the pace level and slowed near
  the end. At the route's end it sets bit 1 and stands in approach 2 (0x2ee8f-0x2eeb1). With no record object it takes
  the brain's own target (FUN_00049c60 / FUN_00049ca0, allowed by bit 13 alone): the look (brain+0x488) on it, and the
  attack check at 25 degrees (FUN_00024f80 at 0x2efce) on the route and standing, so it fires at a target it holds
  while it runs and while it stands. Its end resets the route and the view's override.
* **It can leave its point for the target.** The update's top (0x2eae9-0x2eb47) has no bit-13 test: with a target, in
  any approach but 3 (the route) and 1 (the approach), FUN_00023d00 asks whether the target is within the held gun's
  reach. Beyond it, and approachable (FUN_00023ee0: the contact's unreachable mark isn't running), it goes to approach
  1 with the re-plan flags cleared (0x2eb20-0x2eb47): the brain's own approach, a budgeted route to the target
  (FUN_0002e800) at the dash beyond the stand-off, holding fire, until it is within its stop, (near bound + 3 x
  stand-off) / 4, of the target (0x2ed8d-0x2ed9a: approach 2 again); no route, or no target left (0x2ebdd), and the goal
  fails. Beyond the reach and not approachable, EVT_DEBUG1 (93, `default`'s CANT_ATTACK) is posted and the goal fails
  (0x2edc0). Only approach 2's own test, the target beyond the stand-off, is skipped for bit 13 (0x2ef40-0x2ef63): a
  target between the stand-off and the gun's reach is fired at from the point. It matters for the records that stand
  on at their point, with no timeout: m01_a's h_f31b1deb (the militia at the Starport), m14_a's h_05086d10 and
  h_f27e7175, m14_b's h_ec768203, h_081217a0, h_01152736 and h_1a1c768c (its h_16bce081 and h_fbdf45b4 name no
  character). A t 0 or t 1 order (m01_a's colonists, most of m14's) ends 0-1 s after its arrival.
* **GOAL_ATTACK_VARY at a point** (start FUN_0002c9d0, update FUN_0002d710), no record object: the same start (state 3,
  FUN_00041660's route); the route walked at mode 3 at once (0x2e1d1: neither of FUN_0004d970's last two arguments),
  bit 1 at its end and state 2, where an update with no record object fails (0x2d7a4-0x2d7ae): it pops one update
  after the arrival. Its attack check (0x2e194) needs the record's object, so it neither looks nor fires.
* **GOAL_IDLE at a point** (start 0x272f0, update FUN_000279d0, end FUN_00027460): a route to the point, refused when
  there is none (0x27452). State 0 walks it at 2 m (the point's own radius when over 0: the Starport point's 1.2) at
  **mode 0, which is brain+0x460** (0x27cd3), sets bit 1 at its end, then stands (state 3, then 1; with the turn to
  open space, FUN_00027540 and FUN_000337f0, and the step aside from a push within 1.5 m). It never runs the attack
  check, never writes the look (brain+0x488) and returns 1 in every state: it ends only by its timeout (counted from
  the push without h_f1ab4905, from the arrival with it, never with none), an exit event or another push. While it
  runs the goal machine takes no event (+0x88 bit 13), so a target or a hit changes nothing until one of those ends
  it. The target pick still runs for a scripted record with no object (FUN_0004a780, FUN_0004ab70: the nearest seen
  hostile), so the character holds a target it neither turns to nor fires at: the attack check FUN_00024f80, the only
  caller of the AI's fire command (0x254a9) and the one that raises the gun, is called from goal updates alone, and
  IDLE's isn't one of them (todo/234-npc-squads/655-code-answers.md §1b).
* **An exit event the personality gives no priority never ends a record.** FUN_0004c970's four compare filters
  (h_08267484 and the others) pass when the queue front's priority (FUN_0003a990 in the brain's current mode's table)
  is at least the exit event's, both 0 or more; an event with no entry reads -1 (0x3a9f9), and the test fails at
  0x4ca30-0x4ca4c. e05's two Red Hands (h_e0b6bc92's and h_1fdb788b's lists: INVESTIGATE, then IDLE with no timeout,
  exits 35 and 13) have personality h_f0330ad7, whose chain (h_f0330ad7, `default`, h_ff1e6600) has neither: no hit
  ends their IDLE, no later ai-trigger names them, and their event-triggers start only talk and sounds. **They stand
  at their points until they are killed** (655-code-answers §1a).
* **GOAL_INVESTIGATE at a point** (11; start 0x32890, update FUN_00032980, CLOSE's update 0x32b90 and end 0x32b60), no
  record object: the start sets holder+0x5f8 to 3, takes the record's +0x14 as the point (FUN_000329f0) and is
  refused only when that lies outside the home area (FUN_00023630 at 0x328c4). Then GUARD's start (0x33ea0): 0 under
  FLT_EPSILON or over 200 m, a turn set up under 80 m, and at 80 m or more a turn only for a record with an event copy
  whose contact is seen (FUN_000125b0 at 0x34205), which a scripted record hasn't. Without the turn CLOSE's start
  (0x32aa0) plans a route to the point (refused with none) and starts it; CLOSE's update runs it at **mode 3**
  (+0x5f8, 0x32c54) and returns 2 at its end, so the record pops and the one under it starts. No look, no attack
  check. The campaign has seven: e05's six and m14_a's h_e17f409e (655-code-answers §1c).
* **GOAL_ALERT at a point** (16; start 0x2bc90, update FUN_0002bf60, end 0x28e70), no record object: the start takes
  the record's +0x14, else the first alert point (kind 9) within 80 m (none refuses, 0x2bde6), plans a route (none
  refuses, 0x2be5c; standing on the point, one entry), starts it (FUN_00025730 at 0x2be6f) and **posts
  EVT_ALARM_LONG_RANGE (38) to the characters within 40 m** with the record's +0x58 as its subject, none here
  (0x2bea6), whatever happens next. The update asks the contact entry of the record's +0x58, which a null key hasn't
  (FUN_000388b0, 0x388b6-0x3892f), and returns 2 before any state work (0x2bfdd-0x2bfed): the record lasts from the
  push to the brain's next AI step (its exit test, run first there, can end it too), never looks, fires, runs or plays
  its alert motion. The campaign's six are all e16's: h_e1157cc7 and h_e8124c51 at a point, four with none
  (655-code-answers §3).
* **GOAL_HOME_POINT_SET** (128, start 0x36cd0): the record's point becomes the brain's home (brain+0x1ec) with
  +0x21c bits 0 and 1 cleared (0x36d1e, 0x36d2e); a timeout over 0 sets both radii (+0x214 across, +0x218 high) to
  max(timeout, 4) (0x36d37-0x36da6), none leaves them. Then, with a home, the leash test FUN_00023630 on the character's
  place (0x36dd5), which answers "inside" for a record whose bit 1 is clear, as it just was: **bit 1 is set wherever the
  character stands** (0x36dde), and the EVT_RETURN_HOME post of the other branch (0x36dee-0x36e21) is never reached.
  From then on the leash holds round the new home; a character outside it is the sense step's (EVT_PAST_HOME_AREA).
  **GOAL_HOME_POINT_CLEAR** (129, 0x36e40): no home, bit 0 cleared, both radii 9999999. **GOAL_DORMANT_CHECK_DISABLE**
  (130, FUN_00036930) and **ENABLE** (131, 0x36960) switch the brain's dormancy check off and on. All four are
  instant: the start returns 1 and the update 2 (0x2814e0), so each pops as it starts and the record under it starts
  in the same step.

### m01_a's escort (the data)

spec-655 §1-§8 has the chain with the takes' times. In short:

* **The orders** (each colonist's own ai-trigger, locomotion 4). Tex on the squad plate h_ff3ce667 (P_start) starts a
  line whose FINISHED (5.6 s on) fires the first orders: GOAL_ATTACK (col5: GOAL_ATTACK_VARY), timeout 1 with
  h_f1ab4905, at a point by the huts; HOME_POINT_SET, timeout 5, at the same point; DORMANT_CHECK_DISABLE. A colonist
  on plate P_col1 (detector_plate261, the colonist type only) enables the next squad plate and spawns the second feral
  pair; Tex on that one (P_sq2, detector_plate269) fires the second orders (the same three, at points by P_col2). A
  colonist on P_col2 (h_e930d5d6) enables P_sq3 (detector_plate270), and Tex on it fires the third: GOAL_IDLE with no
  timeout and h_f1ab4905 at the Starport's point h_1c912179 (51.87, 130.57, -53.66), a route of about 220 m up the
  ramps.
* **The Starport**: the destroyer on P_port (trigger_destroyer233) removes each colonist that reaches it. Each removal
  is a score of 250 (x0.6 at STANDARD) and a "N colonist(s) saved!" line; two saves complete "Save Feral colonists.";
  the escort's end (router h_eff468f2: 3.9 s of lines after the second save, or 7.5 s after the third death) orders the
  colonists to the Starport again and the two militia marines there (GOAL_ATTACK and HOME_POINT_SET at h_1c912179).
  Three deaths fail the objective. NPC Brutus's death ends the mission (its level-over 0.1 s on).
* The two ambush ferals of P_start get GOAL_IDLE 0.1 s (h_f1ab4905) at a point by the huts (h_f511ba2e, h_e8124c51); the
  militia get DORMANT_CHECK_DISABLE as the level starts. One feral pair comes per step: their spawn-triggers aren't
  re-armed (h_0f95f576 false), so the later colonists on a plate spawn nothing, and a dead colonist isn't replaced.

### What the demo does

* `push` writes brain+0x460 (`Stack::locomotion`, LOCOMOTION_INIT 3 until a trigger gives one) and each record's
  `counting` (bit 1: without h_f1ab4905). The log line says "(counted from its walk's end)" for a walking record with
  h_f1ab4905.
* `run` starts the top record: GOAL_ATTACK and ATTACK_VARY with no record object (`attack_start`: the route reset, a
  route to the world point over the level's graph, `routes::plan`; with none it stands), GOAL_IDLE with a point
  (`idle_start`: refused with no route), GOAL_INVESTIGATE with a point and no object (`investigate_start`), GOAL_ALERT
  with no object (`alert_start`), HOME_POINT_SET and CLEAR (`Brain::home_point_set` / `home_point_clear`, which
  move the brain's home and run `home_set` / `home_clear` on its leash; a point not on the level is a null home), and
  the dormancy check's two (accepted: the demo has no dormancy, #660). The instant ones pop as they start, so an
  order's HOME_POINT_SET and DORMANT_CHECK_DISABLE follow its walk in the frame it ends.
* `walk_update`: the route walked by `routes::step` at 2 m (a point's own radius over 0), moved by `goals::go` /
  `go_facing` at GOAL_ATTACK's `Move::held(3)` (the run, held to the pace level, slowed near the end), ATTACK_VARY's
  mode 3 at once, and IDLE's `Move::held(brain+0x460)` (the colonists' 4: the dash). The mode becomes the type's speed
  as the brain's own goals' do (the colonist type's `speeds`: run 6.5, dash 7.3). At the route's end `counting` is set
  and the record stands (`goals::stand`); ATTACK_VARY fails on its next update; ATTACK and IDLE stand on.
* **GOAL_ATTACK's look and fire**: `think` hands the stack the brain's target (`Target`: the target, `goals::Foe`, with
  its place, own point and hips this frame; the hips the fight's checks would fire at: seen, in the gun's reach, the
  muzzle line clear; the character's stand-off and near bound). The walk keeps its gaze on the target (`go_facing`,
  the motion picked against it: forward, a side step or backing off), and the character fires when the target is
  within 25 degrees of the look (`vary::within`), through the AI's shot (`testtools::npc_ai`) with the brain's accuracy
  (`aim`). IDLE and ATTACK_VARY hold fire, the gun down.
* **GOAL_ATTACK's chase**: standing (`Walk::There`), each frame tests the target with `vary::beyond_reach` (the held
  gun's reach, `BF_TEST_REACH` to stage it). Beyond it and `goals::approachable`, the record goes to `Walk::Chase`
  (`goals::chase_begin`: the re-plan timer cleared) and `goals::scripted_approach` runs the brain's own approach for it
  (`fight`'s approach state, over the same `replan` and `unreachable` clocks: a budgeted route by `approach_route`, the
  dash beyond the stand-off and the run inside it, the stop point for the pace, holding fire with the gun up). Within
  its stop it stands, looks and fires again (`Walk::There`); a route's end sets `counting` and plans again the next
  frame; no route, or the target gone, fails the record. Not approachable: `hide::post` posts EVT_DEBUG1 (93) about the
  target and the record fails, as the brain's own GOAL_ATTACK does (play_hide.rs, #453).
* **No gun up where the game runs no attack check**: play.rs's sense step raises a brain's gun when its target is in
  sight but the shot is blocked (`brain::fire_gate`, the stand-in for the attack check's refusal 4). While a scripted
  IDLE, ATTACK_VARY, INVESTIGATE or ALERT is on top (`Stack::checks_no_attack`) the gate raises nothing, as their
  updates never call FUN_00024f80: the gun stays down, and the record's `Busy` (none) neither turns nor fires. The gate
  still filters the target by its muzzle line, so a goal that takes over when the record pops in the same step never
  fires down a blocked line (the review's N1). The stuck handling's ATTACK_GUARD over such a record runs the check, so
  the gate raises the gun under it (`goals::stuck_guarding`).
* **A hound's turn at a stand**: a standing brain turns its body to its aim (play.rs `stand_aim_yaw`) while the gun
  comes up, then only by the aim's residual beyond the spine's share (`AIM_SPINE_YAW`), the feet taking up the twist.
  A hound has no spine bone under its gun (`Loaded::arm_chain` empty: its TRIGGER_HAND hardpoint is the head bone,
  and the spine carries the front paws, which the demo takes for its feet), so it had no residual and its turn stopped
  about 70 degrees in: a hound standing well off its target (e13's after their scripted walks, or one whose target
  ran round it) stayed off it and stopped firing. Its feet now turn to the aim all along, at TURN_RATE, as the game's
  standing body follows its view (FUN_00119fa0). The four and the bipeds, whose arm chains aren't empty, turn as
  before ([enemies.md](../enemies.md)).
* **The stop point** (brain+0x1b4, `Router::stop`, which the pace goes by first: `routes::pace_near`): the AI update
  zeroes it every step before the goals run (FUN_0001afe0 at 0x1b2c5-0x1b2d1), and a goal that wants it sets it again
  in its own update. `run` clears it at the top of each step while a record is on the stack, so a GOAL_ATTACK chase cut
  short by a timeout, a pop or a push leaves none behind for the walks after it (the review's B1). The brain's own
  goals keep theirs as before (the fallback's straight walk sets its own once and relies on it).
* **The stuck handling on a scripted walk** (FUN_000426b0, play_routes.rs `stuck`, from the AI update in every mode:
  2 s without getting nearer the current route point):
  * the detour (FUN_00042280) with the current or the next entry the route's last marks the route done: `walk_update`'s
    next `routes::step` finds no route, which is the walk's arrival (FUN_00026d80 returning 0): `counting` set, the
    record stands. e13's IDLEs (timeout 0.01 with h_f1ab4905) end so a step later, wherever the walk stopped;
  * a detour whose search finds nothing, for a brain out of the squad whose target was seen in the last second: the
    stuck handling's GOAL_ATTACK_GUARD for 6 s (FUN_00042620, `goals::stuck_guard`: pushed by FUN_00024540 in its mode
    2, `push 2` at 0x42663, the goal on top ended and the guard started at once, and +0x88 bit 1 set on the guard's own
    record, 0x42672-0x42697, so its 6 s count from the push). An ai-trigger's record doesn't refuse it (no +0x88 bit 14;
    IDLE's class has no bit 5, 655-code-answers §5.2), so `run` lets the brain's own goals run the guard (it stands,
    turned to its target, and fires) while the record waits under it, its timeout not counted; when the guard is over,
    what the brain's own goals took up meanwhile is ended (`end_own`) and the record starts again, its route planned
    anew (`Stack::guarded`; before #655's round 2 the record stood on with no route, never counted). A push while the
    guard runs (`cover_guard`) puts its list over the guard's record and starts it at once, as FUN_00203830 does
    (0x2040ea, the guard's end called: `end_own`); the guard's time waits under the list, uncounted, and when the list's
    records are all popped the guard is on top again and runs the rest of it (`Stack::covered_guards`,
    `goals::guard_resume`, its call for help posted again), over the record under it or the brain's own goals (before
    the third review the push's records waited for the guard's time to run out). A pop to the bottom (h_e4d873b1, a
    personality) takes the guard with the rest, running or covered (`goals::guard_popped`); h_ed64ffe3's pop
    (FUN_00039980) pops a running guard first, as it has no +0x88 bit 8, so an unlocked record under it stays and starts
    again, and a covered one as its pops reach it;
  * the third stuck in a row at the same own point puts the character on the route's current point (FUN_000425b0), and
    the walk goes on from there.
* **e05's Red Hands** run as the game's: the exit test of their IDLEs is never reached (BF_BRAIN_LOG: "front 100,
  exit's none: not reached"), so once at their points they stand there for good, a target held, not turned to, not
  fired at. A hit ends nothing and raises nothing. The gun that comes up and sweeps left and right about 80 s into the
  recipe below is #620's cautious idle, the look-around clip (`cautious-idle`, clip 28, 5.3 s): the brain's alert state
  went to 1 when the Red Hand identified Tex at 74 s, which sets the cautious timer char+0x578 to 20 every step
  (FUN_00047730, from the AI update before the goal machine, whatever the goal), and the idle pick (0x116ea0) takes the
  look-around when the general idle's clip ends ("The idle clips" in [idle-vary.md](idle-vary.md)). It comes at 80.00 s
  with or without the hit at 80.07 s, so the hit only looked like its cause. It moves the head and arms, not the
  character's facing.
* **GOAL_INVESTIGATE at a point** (`investigate_start`, `investigate_update`): play_alarm.rs's start and update for the
  calls' INVESTIGATE (`alarm::scripted_start`, `scripted_update`), with the record's point as its subject and the
  brain's home area (`Brain::leash`) as its leash: GUARD's turn (`guard_turn`) under 80 m, else CLOSE's run at mode 3
  (`close_start`), done at the route's end; the record then pops and its route is reset (`resets_route`: CLOSE's end
  0x32b60, also at a push over it). The goal is kept in the record (`Record::investigate`) while it runs.
* **GOAL_ALERT** (`alert_start`, play_alert.rs `scripted_start` / `scripted_update`): the record's point, or the alert
  point search (`alert_point`, the event-drawn ALERT's own), a route to it, EVT_ALARM_LONG_RANGE at 40 m with no
  subject (play_alarm.rs `long`), then done at its first update, popped, its route reset (0x28e70). The demo starts and
  updates a record in the same frame, so ALERT pops as it starts, where the game's lasts to the next AI step. A friend
  that hears the 38 draws its personality's goal for it (`default`'s GOAL_INVESTIGATE at 14.1), which play_alarm.rs
  refuses with no point: the event is dropped (the game's draw for a 38 with no subject wasn't traced: a guess).
* A push over a record whose walk had started resets the route at the brain's next step (`Stack::stop_route`); a
  popped walk's end resets it too (FUN_0002e7b0, FUN_00027460).
* `BF_GOAL_WATCH` reads "ATTACK (scripted)", "ATTACK_VARY (scripted)", "IDLE (scripted)" and "INVESTIGATE (scripted)"
  (play_goals.rs); ALERT pops in the frame it starts, so it never shows. The stuck handling's guard over a record reads
  "ATTACK_GUARD (stuck)".

### Test hooks

* The chain, Tex put on each squad plate by a warp, at the takes' difficulty:
  `BF_MAP=m01_a BF_DIFFICULTY=standard BF_TEST_GOTO=60.07,-42.07,63.9,-35.4,104 BF_TEST_HEALTH=5000
  "BF_TEST_WARP=30,me,44.5,-61.9,,107;50,me,69.7,-67.7,,107" BF_TEST_OBJECTIVES=104 BF_TRIGGER_LOG=1 BF_BRAIN_LOG=1
  BF_GOAL_WATCH=0.5 BF_CASH_LOG=1 BF_HINT_LOG=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=1650`. The warps need their height
  (107): without it Tex lands on the level above the plates.
* The deaths: the same without the warps, with `BF_TEST_HURT="h_e5ae25fd,500,20;h_15c9e925,500,26.6;h_eaa42d3c,500,33.2"`
  (take03's 6.6 s apart). `BF_TEST_HURT` names a level character by its brain's name since #655
  ([chatter.md](../chatter.md)).
* NPC Brutus: `BF_MAP=m01_a BF_DIFFICULTY=standard BF_TEST_GOTO=1.0,-13.5,1.0,-13.5,86 BF_TRIGGER_FIRE=h_ef179507,0,1
  BF_TEST_HURT=m01_npc_brutus_0,10000,3` (his spawn-trigger takes signal 0; `BF_CAPTURE_FRAMES=300` shows the end
  screen counted down). The `BF_TEST_GOTO` puts Tex by the huts: at the level's start the intro's bit blocks the hit.
* e05's Red Hands (INVESTIGATE, then IDLE for good): `BF_MAP=e05 BF_NO_SQUAD=1 BF_TEST_HEALTH=99999
  "BF_TRIGGER_FIRE=h_eca0e5d7,0,1;h_f7a9b46d,0,1;h_fa0cfdff,10,3" BF_TEST_GOTO=0,0,0,0 BF_BRAIN_LOG=1 BF_GOAL_WATCH=1
  BF_CAPTURE_FRAMES=1350`: their spawn triggers, then the timer that fires h_e0b6bc92 and h_1fdb788b (on the copies
  h_0832c2f1 and h_1cf1fadf). Add `"BF_TEST_HURT=h_0832c2f1,10,80;h_1cf1fadf,10,80"` for a hit at 80 s,
  `"BF_TEST_WARP=74,me,25.5,-21.5,,38"` to put Tex 15 m from h_0832c2f1's point (it takes him as its target and
  stands), and `BF_VIEW_AT=16.5,38.9,-42,-157,-6` to watch it from behind Tex.
* e16's scripted ALERT: `BF_MAP=e16 BF_BRAIN_LOG=1 BF_ALARM_LOG=1 BF_GOAL_WATCH=1 "BF_TRIGGER_FIRE=h_1ad5b356,ENTER_DETECTOR,1;
  h_01dce2ec,ENTER_DETECTOR,1;h_190c01e3,ENTER_DETECTOR,1;h_ec9e91c9,ENTER_DETECTOR,1;h_fe90f0e5,ENTER_DETECTOR,1;
  h_f1c49310,ENTER_DETECTOR,1"` (one string, no spaces): the spawns, whose SPAWNED fires h_e1157cc7's [ALERT at
  h_e3b363d4, ATTACK t 1] on h_fe2a914f at 1.00 s.
* e13's hounds (IDLEs of 0.01 s with h_f1ab4905 at a point, locomotion 4): `BF_MAP=e13 BF_TEST_GOTO=37.3,25.6,37.3,25.6
  BF_TEST_HEALTH=5000 BF_TRIGGER_LOG=1 BF_BRAIN_LOG=1 BF_GOAL_WATCH=1 BF_ROUTE_LOG=1 BF_CAPTURE_FRAMES=900`: the squad's
  walk to Tex crosses the plates that spawn them (Brutus's h_fb9429d2 at 12.00 s spawns the two by Tex, h_f7798c6b's
  and h_ec70ddd1's). The squad kills those two within 2 s; `"BF_TEST_WARP=12.1,brutus,144.5,66.7;12.1,flint,146.2,64.3;
  12.1,hawk,146.6,66.5"` (one string) puts the three back at the start before they spawn, so the two run their IDLEs
  with Tex alone in sight. `BF_ROUTE_LOG` names every hound "Fire Hound"; the brain log's lines name the brain.
  (`BF_NO_SQUAD` plays e13 as an arena: no plate fires, no hound spawns.)
* take08's fire-team (e13; h_f2939c4e's IDLE of 0.01 s with h_f1ab4905, locomotion 3, on the Red Hand leader):
  `BF_MAP=e13 BF_TEST_GOTO=-46.7,-142.4,-63.7,-154.4 BF_TEST_HEALTH=5000 BF_TRIGGER_LOG=1 BF_BRAIN_LOG=1
  BF_GOAL_WATCH=0.5 BF_CAPTURE_FRAMES=450`: Tex walks west through squad plate h_10c1e3c9, which spawns the leader
  h_0c096eb4 and the follower h_f7f51b44 (spec-656 §1).
* A GOAL_ATTACK's chase: `BF_TEST_REACH=<brain name>,<m>` ([hide.md](hide.md)) shortens a standing militia's or
  colonist's gun so a target beyond it is chased; BF_BRAIN_LOG has "goes after it (approach 1, 0x2eb20)", the approach's
  route and "the scripted approach stops ... (approach 2)", or the 93 post and "fails". Give it a reach over the
  character's stop ((near bound + 3 x stand-off) / 4: 26.25 m for a colonist): under it the chase stops where the
  target is still beyond the reach and starts again, frame after frame (a 3 m reach does that), which a gun reaching
  past the stop never does.
* `BF_VIEW_AT=58,108,-41,-139,-10` watches the colonists gather at their first points.
* `BF_BRAIN_LOG=1`: "sets its move mode (brain+0x460) 3 -> 4", each start ("starts in approach 3 ... a route of N
  entries", "GOAL_IDLE ... starts: a route of N entries ... at its move mode 4"), "at its route's end (1.88 m from its
  point): its timeout counted from now", "timed out after 1 s from its walk's end", the home set ("its home the point
  ..., 5 m across and 5 m high (max(5, 4)), the leash on") and cleared, the dormancy check's no-op, and a refusal's
  reason (#235's goals). `BF_ROUTE_LOG=1` has the walks.
* `BF_TEST_AI_GOALS` ([scripted-goals.md](scripted-goals.md)) pushes such goals by hand; it has no world point to
  give, so a GOAL_ATTACK it pushes stands in approach 3 and a GOAL_IDLE is refused.

### Verified (#655)

(`bf_play` on m01_a at STANDARD, `BF_MUTE=1 BF_BACKGROUND=1`, 15 fps captures, the recipes above; against takes 01-05
of todo/234-npc-squads and spec-655's measurements. Times are the trigger log's; the brain log's lines for the same
frame can read one frame earlier.)

* **The chain**: Tex on P_start at 2.13 s, the first orders at 7.80 (5.67 s on; takes 5.62-5.64): four pushes in one
  frame, each brain+0x460 3 -> 4, three records each (the third orders one). Routes of 5-9 entries to points 12-27 m
  off, run at 6.45-6.50 m/s (take01 6.41-6.49: the type's run). col5 crosses P_col1 at 11.33 s, 3.53 s after the
  orders (take02 3.62, col5 too): one feral pair spawns, the other colonists' enters spawn none. The arrivals are
  1.66-1.93 m from the point; the three GOAL_ATTACKs pop 1.0 s later at 1.26-1.57 m (take01 1.38-1.50), col5's
  ATTACK_VARY a frame after its arrival (1.70 m); order to pop col5 4.73 s
  (take02 4.94), col6 5.73 (9.37), colA 6.53 (6.77), col2 14.33 (8.73; see Not done). Each pop's HOME_POINT_SET: the
  point, 5 m and 5 m (take02 5.00 / 5.00), the leash on; DORMANT_CHECK_DISABLE accepted, not refused. Second orders at
  30.13 s; col5 on P_col2 at 35.00, 4.87 s on (take01 4.90, take02 4.57). Third orders at 50.20: IDLE routes of 60-63
  entries, 219-227 m (take02 222 m), at the dash; the removals at 85.60, 86.13, 88.13 and 89.00 s; each "+ 150" in
  green and its "N colonist(s) saved!" line (frames 1290-1395: "4 colonists saved!" steady once its 3 s blink is
  over); "Save Feral colonists. (completed)"; the escort's end at 90.20, 4.07 s after the second save (takes 3.89).
* **Deaths**: the three hits at 20.0, 26.6 and 33.2 s: a dark red "- 120" for each (-200 x 0.6), no replacement,
  "Save Feral colonists. (failed)" in the objectives, the escort's end at 40.73 s, 7.53 s after the third death
  (take03 7.54); the colonist left takes its IDLE to the Starport.
* **NPC Brutus**: dead at 3.07 s, cash -6000, the level-over at 3.13; MISSION FAILED with "Brutus must survive.
  (failed)" in red, "$-6000" beside "$7320", 0/4, Operatives Lost 0, No DNA Found: take05's end screen.
* **The look**: from `BF_VIEW_AT` the colonists gather before the hut's brazier at their first points, as take02's do
  (v19-v24).
* **Repeats**: two runs of the chain, 110 of 110 frames the same.
* **Unchanged against main** (dddb517; frames with `tools/capture_diff.py`, the logs line for line but the
  timestamps): sdm_e34's fight (`BF_TEST_GOTO=0,0,10,10 BF_TEST_FIRE=1`, 150 of 150), e34's squad run
  (`BF_TEST_GOTO=-103,-96,-70,-96`, 60 s: 180 of 180; no scripted goal fires), e23's F1 staging (300 of 300; the log
  gains the "sets its move mode" lines of h_ffc20f92's push, whose ATTACK_COVER is still refused) and #428's
  Supermutant recipe (225 of 225, its GUTTERBALL log the same). e13, e16 and e01, whose ai-triggers hold 54 IDLEs and
  19 ATTACKs at a point, fire none in their first 60 s.
* Unit tests (play_ai_triggers.rs): the game's numbers; HOME_POINT_SET and CLEAR on the leash; a walk's timeout
  counted from its arrival; ATTACK_VARY failing after its arrival with the instant records following in the same
  step, and IDLE standing on; GOAL_ATTACK firing at the brain's target within 25 degrees and the others not; the
  goals still refused.

After the review (the branch merged with main aab4b05; the recipes above):

* **e05's Red Hands**: at 4.00 s h_e0b6bc92's push on h_0832c2f1: GUARD's start gives no turn (87.9 m, 80 m and over),
  INVESTIGATE runs to the point at mode 3 (a route of 58 entries); off the ledge by the stuck handling's warp at
  18.87 s (Not done), at 5.4-5.5 m/s from there; done at 70.67 s, popped, and the IDLE starts (a route of 1 entry,
  2.0 m) and stands 1.98 m from h_0893d3c3 to the end (91 s: the watch's place within 0.05 m, facing 179 throughout).
  Tex warped 15 m from it at 74.00 s: it takes him as its target (EVT_ENEMY_SEEN, alert 1) and neither turns (he is
  about 25 degrees off its facing), raises its gun nor fires. Neither Red Hand raises its gun after the push
  (BF_BRAIN_LOG's muzzle corridor reads "the gun is still rising" at 1.07 s alone, before it; without
  `checks_no_attack` h_1cf1fadf's rose again at 26.07 s on its IDLE) and no EVT_SOUND_WEAPON_FIRE comes after 3.93 s.
  The hit at 80.07 s: "front 100, exit's none: not reached"; it stands on. h_1fdb788b's
  INVESTIGATE is refused by the leash (#659), its IDLE (54 entries, 104.4 m) starts at locomotion 3.
* **e16's ALERT**: at 1.00 s h_fe2a914f's push [ALERT at h_e3b363d4, ATTACK t 1 at h_e70ad84f]; ALERT starts 1.0 m from
  its point (a route of 1 entry) and posts 38 at 40 m about nothing: h_e523c0f5 4.6 m off hears it (four others 66-76
  m off don't), draws INVESTIGATE (14.1), refuses it (no point) and drops the event. The exit test (20 at 9.5, the
  front 1: not reached), then the update's return: popped; ATTACK starts in approach 3 (17 entries, 87.7 m) and times
  out at 1.93 s (no h_f1ab4905: counted from its push).
* **The chase in m01_a**: the chain's recipe without its logs but BF_BRAIN_LOG, with
  `"BF_TEST_REACH=h_e5ae25fd,27;h_0ec0b89f,27;h_15c9e925,27;h_eaa42d3c,27"` (over the colonists' 26.25 m stop) and
  `BF_CAPTURE_FRAMES=900`: h_e5ae25fd, standing at its first point since 13.27 s, sees a feral 55.2 m off at 13.33 s and
  goes after it (approach 1, a route of 18 entries, 55.1 m, under its budget 82.8 m); h_eaa42d3c at 21.47 s, a feral
  37.8 m off (13 entries, 35.4 m). Both records time out 1 s after their arrival (t 1, h_f1ab4905) before the stop, and
  their HOME_POINT_SET and DORMANT_CHECK_DISABLE follow as in the chain.
* **The chain, the deaths and Brutus again**: the chain 110 of 110 frames the same as before the review (round 0's
  build), its log the same but for 9 lines of the colonists' gun on their IDLE walks ("the gun is still rising" no
  more: `checks_no_attack`); the removals at 85.60-89.00 s, the deaths' escort end at 40.73 s, Brutus's end screen as
  above.
* Unit tests: GOAL_ATTACK going after a target beyond its reach and standing within its stop, failing with 93 when it
  can't (`attack_goes_after_a_target_beyond_its_reach`); INVESTIGATE's run and its refusal outside the home area,
  ALERT's post and pop, and its refusal with no alert point (`investigate_and_alert_with_no_record_object`). All 1212
  of `cargo test --bin bf_play` pass.
* **Unchanged against main** (aab4b05, the same four runs as above): sdm_e34 150 of 150 frames, e34 180 of 180, e23's
  F1 staging 300 of 300, #428's Supermutant 225 of 225, the logs line for line.

After the second review (the stop point, the gate's filter, m14_b's list, and 655-code-answers §5; the recipes above):

* **The stop point**: `attack_goes_after_a_target_beyond_its_reach` times a chase out in the middle of its walk: the
  record pops, its route stopped, and `Router::stop` is empty after it.
* **The stuck handling on a scripted walk** (`idle_walk_and_the_stuck_handling`): a detour that ends the route is the
  IDLE's arrival, counted at once and popped a step later; under the stuck handling's ATTACK_GUARD the record waits 10
  steps (not started, not counted, its 0.01 s left) while `run` hands the brain its own goals, and walks again when the
  guard is over.
* **e13's hounds** (the first recipe of "e13's hounds" above, 60 s): their IDLEs carry h_f1ab4905, so the 0.01 s counts
  from the walk's end, not from the push; that is why they last. Seven routes end by the detour ("its next entry is
  the last: the route is done"), each IDLE counted then and popped a step later: the walks of 2 entries at their first
  stuck (h_fd04caba 2.87 to 6.60 s, h_e60d9b00 4.33 to 8.40, h_02690ea3 4.80 to 8.60, h_1ffee182 12.73 to 17.20), the
  longer ones after the detours have planned them again (26 in the run: h_ef0aab96's 3 entries 3.33 to 23.47 s,
  h_f29d44b7's 5 entries 14.87 to 60.73; h_fb9a7421's 6 dead at 40.73 before their end); 4 warps (FUN_000425b0), no
  ATTACK_GUARD. The log is the same line for line before and after the guard's change, but the route searches'
  microseconds: no detour's search came back empty, so the guard never ran over a record.
* **e13's two hounds by Tex** (the second recipe, 40 s): h_f7798c6b's h_0df080ae and h_ec70ddd1's h_16f9d114 spawn at
  12.13 s, identify Tex and walk their IDLEs (2 entries, 9.2 and 11.1 m) at the walk's pace; each is held at its first
  corner (its next leg blocked) and drifts on, stuck after 2 s without getting nearer, and the detour ends the routes
  at 16.00 and 15.93 s, 6.94 and 15.38 m from their points: both popped a step later (3.9 s after the spawn) and their
  attack goal started on Tex (a route of 3 entries; inside the stop: they stand and fire). On main both IDLEs are
  refused at 12.13 s and the two attack at once. With the squad (the first recipe) both die on their walks at 13.87 and
  14.87 s, on main at 13.87 and 15.87. That build's hounds stopped their turn to Tex about 70 degrees in once their
  walks were over, so they never fired at him: the hound's turn at a stand (below) mends it.
* **e05**: the gun that comes up about 80 s in is the cautious idle's look-around (BF_IDLE_LOG: "t=80.00 Red Hand: the
  idle pick takes cautious-idle (the look-around) (clip 28 (5.3 s)", the cautious timer at 19.9 s), at the same frame
  with the hit at 80.07 s and without it (the two captures alike from 80 s to the end, but for the blood); no "raises
  the gun" line after the push (BF_SHOT_LOG). The hit recipe's 270 frames are the same before and after this round.
* **The chase, the chain and e16**: their logs line for line the same as the first round's build (the chain's removals
  at 85.60-89.00 s, the chase's two pursuits as above, e16's ALERT and ATTACK).
* **Unchanged against main** (aab4b05, the four runs): 150 of 150, 180 of 180, 300 of 300 and 225 of 225 frames the
  same, the logs line for line. Unit tests: all 1213 of `cargo test --bin bf_play` pass.

After the hound's turn at a stand (the recipes above; `BF_MISSILE_LOG=1` added to e13's second):

* **The hound has no arm chain** (the load's chains, a log since taken out): the Fire Hound's aim chain is the 7 bones
  from the head h_f6e2e9f1 down, its TRIGGER_HAND hardpoint is the head bone itself, and its lowest bones on each side
  (h_057841d8 and h_0fb0fa10, the front paws) hang from the whole spine: `arm_chain` is empty. Brutus's, Flint's,
  Hawk's and Tex's have 4 bones each (h_f3ca3e73, h_1c23050f, h_072a54b5, h_eff86f3a), the hand on h_0fb0fa10. The
  load's "no spine bone carries its trigger hand" comes for e13's nine Fire Hounds and e34's two Shrike Hounds, for no
  other character in the runs below.
* **e13's two hounds by Tex** (the second recipe, `BF_VIEW_AT=37.3,31,18,180,-12`): their IDLEs pop at 16.00 and
  16.07 s as before; from 17.00 s the watch has them facing 22 and -68 (Tex at 21 and -68 from them), alert 2
  throughout, and they launch 14 Breath Attacks from 16.73 s, about every 1.7 s each, until the squad, back from the
  start, kills them at 26.27 and 29.13 s; the frames have the fireballs coming in at Tex from 17 s on. The second
  review's build: facing -63 and 29 from 16.27 s, alert 2 to 1 at 17.07 s, one launch in all (29.80 s, the squad
  back), killed at 26.40 and 30.47 s, nothing coming at Tex in the frames. Main (aab4b05): 18 launches from 12.73 s
  from their spawn points (their IDLEs refused), killed at 26.53 and 27.73 s.
* **e13 with the squad** (the first recipe, 60 s): the routes the detour ends at 6.60, 8.40, 8.60, 17.20 and 23.47 s
  as before; the fights go otherwise where a hound now turns at a stand (the brain log's deaths: h_0df080ae 13.93 s
  against 13.80, h_16f9d114 15.33 against 14.80, h_f29d44b7 60.13 against 60.87, and h_fb9a7421 alive at 60 s, dead
  at 40.73 before): 8 routes ended by the detour, 33 detours, 3 warps, no ATTACK_GUARD.
* **A hound with no scripted goal** (the test map's NPC: [enemies.md](../enemies.md), "Verified"): a Fire Hound whose
  target runs 90 degrees round it fires six times where main's fires twice and loses him; standing in front of it,
  the same nine launches as main's.
* **The chase, the chain, e05's hit and e16**: their logs line for line the same as the second review's build.
* **Unchanged against main** (aab4b05, the same four runs): sdm_e34 150 of 150 frames, e34 180 of 180 (its two Shrike
  Hounds are on the neutral team and never aim), e23's F1 staging 300 of 300, #428's Supermutant 225 of 225, the logs
  line for line. Unit tests: all 1213 of `cargo test --bin bf_play` pass.

After the third review (a push while the stuck guard runs, the pops under it; the recipes above):

* **A push over the stuck guard** (`a_push_over_the_stuck_guard`): with the guard over a record and 4 of its 6 s left,
  a push's ATTACK of 1 s starts at the brain's next step and runs its 1 s, no guard running; when it pops the guard is
  on top again with its 4 s and the record under it waits, to start again when the guard is over; over the brain's own
  goals alone the guard comes back with its time, the stack empty. h_ed64ffe3's pop takes a running guard first and
  keeps the unlocked record under it, which starts again, and takes a covered guard as its pops reach it; h_e4d873b1's
  takes a covered one with the rest. All 1214 of `cargo test --bin bf_play` pass.
* **take08's fire-team** (the recipe above, 30 s): Tex crosses h_10c1e3c9 at 3.20 s (take08 v3.3); the leader spawns
  at 3.27 s (take08 v5.72) and h_f2939c4e pushes its IDLE: a route of 2 entries to h_18eea10a, 4.7 m off, at move
  mode 3; at its route's end at 5.93 s, 1.98 m from the point, popped at 6.00 s: 2.73 s after the push, where take08's
  GOAL_FINISHED came 3.34 s after it (spec-656 §2). The goal's timing is the game's; where the walk stops isn't (Not
  done).
* **The chain and e13's two hounds by Tex**: their logs line for line the same as the build before this review (no
  guard came up in either).
* **Unchanged against main** (aab4b05, the same four runs): sdm_e34 150 of 150 frames, e34 180 of 180, e23's F1 staging
  300 of 300, #428's Supermutant 225 of 225, the logs line for line.

### Not done

* **The view's turn**: GOAL_ATTACK's look turns the view at the type's rate (the attack check's reason 11 until it is
  within 25 degrees); the demo's gaze is on the target at once, as ATTACK_VARY's walks are (play_vary.rs `WalkFire`).
  How the body runs while it looks away (shot A5 of the takes' list) wasn't filmed.
* **GOAL_IDLE's stand**: the turn to open space and the step aside from a push aren't modelled (as in
  [idle-vary.md](idle-vary.md)); the colonists stand as they arrive.
* **ATTACK's line 0f79cae7** (its start's taunt, #36) isn't said.
* **An IDLE with no point** (state 3, then 1), **an ATTACK, ATTACK_VARY or ALERT with a record object** (a target of
  its own) and **an INVESTIGATE with a record object or no point** are still taken as refused (#235); no record of the
  data is an ALERT or INVESTIGATE of those kinds.
* **Lists with refused goals between their walks run only the walks**, back to back. e16's lists (h_eabedbc3,
  h_ecbc6860, h_1fe58c47, h_0336aadc) alternate a GOAL_ATTACK t 0 to a cover point with an ATTACK_COVER (19) of 2-12 s
  at it: the holds are refused, so the enemies run from cover point to cover point with only the slow-down of each
  arrival between (about 0.6 s in the tester's run), where the game holds each cover point for its timeout.
* **e05's runs to their points** don't go as the game's would. h_1fdb788b's INVESTIGATE is refused by the demo's leash
  (100 m across for its spawn's -1 radii, where the game reads 100000: #659), its point 104 m off; its IDLE then walks
  there at locomotion 3, which is the same run to see. Both Red Hands' routes leave their spawn ledge (y 38.4-39.1) by
  a leg that comes down 16 m in about 12 m across, to h_f5a189b3 / h_0a0e37ef (y 22.4), which the demo's walker doesn't
  get down (stuck 2 s short of it, again and again: BF_ROUTE_LOG): h_0832c2f1 reached the ground
  only by the stuck handling's warp (FUN_000425b0, 18.87 s; its point at 70.67 s), h_1cf1fadf never left the ledge in
  90 s (its detours change its own point, so the three-in-a-row warp never comes). The brain's own approach before the
  push sticks at the same edge (3.60 s), so it isn't the goals': a walker follow-up. The takes don't show e05.
* **The scripted ALERT** pops in the frame it starts: the game's lasts to the brain's next AI step, where its exit test
  (20 at 9.5 in h_e399930f's chain) runs first; the order is the same, the one step isn't. What a friend draws from its
  38 with no subject wasn't traced: the demo's `default` draws INVESTIGATE and refuses it for want of a point (a
  guess, 655-code-answers §3). e16's four ALERTs with no point (the alert point search) weren't staged in a level; a
  unit test has the refusal.
* **INVESTIGATE's turn under 80 m** (GUARD's start for a scripted record within 80 m of its point: e05's h_0c0cada5,
  h_011987a0, h_e6c3ab70 and h_f362999f, m14_a's h_e17f409e) wasn't staged; it is the calls' turn of
  [calling-for-help.md](calling-for-help.md).
* **Gunthar in e16** (h_14e09ade, spawn-trigger h_1e745fda) doesn't run his ATTACK: the script E16_Gunther_Run, started
  in the frame he spawns, names him as a COMPOUND entity, and the demo's script start holds every COMPOUND character
  (play_script.rs, the rule until #517), so his brain is skipped. The game holds only a character a player drives
  (the hold rule in [cutscenes.md](../cutscenes.md); 655-code-answers §2): his chain would run toward h_17772279. Out
  of #655's scope (#517).
* **Dormancy** (#660): DORMANT_CHECK_DISABLE and ENABLE are accepted with nothing to switch.
* **The run up the ramps** is faster than take02's: the removals come 35.4-38.8 s after the third orders against
  41.0-45.6 (5.95-6.33 m/s over the routes against 5.4). The pace on slopes and round the route's corners isn't
  tuned.
* **col2's first walk** took 14.33 s (take02 8.73): after its target died its look ended (10.40 s), and in the hut's
  doorway, col6 ahead of it, the walk's avoidance turned it round to the east, away from its next point, for 2.4 s,
  until the walker found it stuck and planned a detour (12.80 s; BF_TURN_LOG, BF_ROUTE_LOG). The avoidance's, not the
  goal's. take02's walks wandered too with live ferals, by other ways.
* **A dead colonist's body** stays: the game's spawn-trigger lets its copy go 6.5-16.3 s after the death (spec Q6),
  not traced.
* **The spawn's home radii**: the takes read 100000 / 100000 on the colonists at their spawn (their triggers' -1
  radii) where the demo gives 100 and 20 ([spawn-home.md](spawn-home.md), #659); no colonist walks home before its
  first HOME_POINT_SET, so the escort doesn't show it.
* **The militia** run their records too but weren't checked against the takes: marine h_fb1ecc27 walks toward its new
  home (HOME_POINT_SET 5 at the Starport) over and over from 7.4 m off, and h_0e537e71's GOAL_ATTACK (no timeout)
  routes end 3.2 and 6.4 m short of the point.
* **The hound's standing turn** goes at TURN_RATE (9 rad/s) with no dead zone, where FUN_00119fa0 turns an AI at its
  type's rate (type+0x2d0) and leaves it alone within 10 degrees of its view: not measured, and no take shows a hound
  turning at a stand. The bipeds' stands keep the demo's own turn (the feet take up the aim's residual beyond the
  spine's share), not FUN_00119fa0's follow ([not-done.md](not-done.md)).
* **e13's IDLE walks** (the walker's and the drive's: a follow-up ticket): the hounds walk them at the walk's pace (pace
  level 2 of the 4 asked, about 2 m/s), are held at corners whose next leg is blocked, drift and stick short of their
  points, as the hound's body turn makes it circle ([hide.md](hide.md)); so a walk of 3 entries or more lasts 20-46 s,
  planned again by the detours, and the two by Tex end 7 and 15 m from their points. The game's are over in seconds:
  655-code-answers §5.2 reads 2-4 s, and take08 (e13, todo/234-npc-squads) has one. h_f2939c4e (an IDLE of 0.01 s
  with h_f1ab4905 at a point 4.7 m from the spawn, locomotion 3, on the Red Hand fire-team's leader) fires at clk
  140775 (raw/take08.events.log); his squad-trigger hears his GOAL_FINISHED (signal 23) at clk 144116, 3.34 s on, the
  walk over within 0.09 m of the point (spec-656 §2), and at clk 144842, the first row that tracks him
  (raw/take08.rows.csv), rh_lead1 is in his own goal 2, IDLE_VARY: the game's IDLE was over within 4.07 s of the push.
* **IDLE's arrival** stops 2 m short (the walker's arrival at 2 m: 1.98 m in take08's staging, popped 1.87 m off),
  where take08's leader walked to within 0.09 m of its point (spec-656 §2). IDLE's update hands FUN_00026d80 a radius
  of 2.0 too (0x27bf1-0x27c07), and h_18eea10a's own radius (h_e6564e8a) is -1, so the game's arrival is at 2 m as
  well; what carries its walker on to the point after it wasn't traced (a question for the analyst). (After the pop the
  staging's leader drew GOAL_RETURN_HOME from IDLE_VARY, 12.9 m back to its spawn's point, where take08's drifted 8.7 m
  the other way in IDLE_VARY over v14-33, spec-656 §3: IDLE_VARY's draws, not the scripted goal's.)
* **The stuck handling's ATTACK_GUARD over a record** came up in no recipe (no detour's search came back empty in e13,
  e05, m01_a or e16), nor a push or a pop while it runs: only the unit tests run them
  (`idle_walk_and_the_stuck_handling`, `a_push_over_the_stuck_guard`). Under it the brain's own goals run (`think`'s
  guard); whether the game's guard over a scripted record leaves anything else of the record's running wasn't traced
  past 655-code-answers §5.2. When FUN_00039980 pops a running guard and stops at the unlocked record under it, the
  game marks that record for no new start (its end was called at the guard's push); the demo starts it again, as
  after the guard's time.
