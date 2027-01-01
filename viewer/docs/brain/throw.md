*Part of [brain/](README.md), the former page `brain.md`.*

## The AI's grenade throw (#386)

`src/bin/play_throw.rs` (GOAL_THROW_GRENADE, 44, and the two events that post it), from `think`: part
D of #26. Read from the goal's start 0x34c70, end 0x35440 and update 0x35490, the sense step
FUN_00044560 and its clustering FUN_00049cf0, ATTACK_COVER's pushes of the goal (0x312b9, 0x30cb7,
0x306f3) and FUN_00122ea0 ([code-map/ai.md](../code-map/ai.md), "AI"); `todo/26-enemy-behaviour/leads.md` §6 and
`todo/132-mutants/leads.md` §5.3 were the first reading and are corrected below; checked against
todo/132-mutants take06 and take08 (the Uglys' Frags). The throw itself is the squad's: the stance's
`throw_grenade` clip and its release ([grenades/throwing-and-placing.md](../grenades/throwing-and-placing.md), "The AI's throw").

* **Who.** A level character whose brain holds grenades: the placement's `<inventory>` items are
  given to it at the spawn (`State::stock`, the ammo among them; e23's Frag Ugly h_eef1a370 carries 4
  Frags, its ledge Ugly h_e8008de4 8 Molotovs; the tutorial's terrorists carry none, so
  `BF_TEST_GRENADES` gives some) and whose personality has an entry for EVT_TGT_ENTRENCHED (18) or
  EVT_TGT_IN_GROUP (91) over the fight's 18: `default`'s (priority 21.5 and 21.75, GOAL_THROW_GRENADE
  alone: todo/26 leads §2.1), which e23's Uglys' personalities (h_e399930f, h_eed3a76a, h_032b0602)
  draw from. The Molotov Mutant's personality (h_f082a809) has none over 18: a post draws nothing
  ("event 18 has no entry over the fight's priority", logged); its own throws are ATTACK_MOLOTOV's
  (#78, #374). The squad's members have no brain goals in the demo, so they don't throw (their
  personalities have the entries too).
* **What posts it** (the sense step, FUN_00044560 from FUN_00044480; `sense`, once the brain has
  a contact): **EVT_TGT_ENTRENCHED (18)**, while the brain is in a fight (an EVT_ENEMY_SEEN for its
  target is queued, 0x44674-0x44697: `Goals::attack`) and its target is a character a human
  controls (FUN_00112800) whose own world point (char+0x24c, `Router::own`) is a cover point (kind
  10): the counter brain+0x60 runs and at **3.0 s** ([0x39a848]) it is reset and the event posted, with
  the target as its subject and the cover point as its object, unless one is queued; a frame
  that fails the condition resets it (0x446d8). So the posts come 3.0 s apart (the demo carries a
  frame's overshoot into the next period, so the cadence is the same at any frame time). (An AI
  target is entrenched while its brain is in a cover goal, a stun, a knock-down or ATTACK_REPOS:
  the squad has no goals, so the demo has no such post.)
  **EVT_TGT_IN_GROUP (91)**, from the timer brain+0x168 (length 1.0, set at each evaluation,
  0x446fb-0x44719): FUN_00049cf0 clusters the contacts seen now by single linkage within **10 m**
  (the squared distance under [0x3a4fec] = 100, so clusters overlap), takes the largest (a later
  one only when strictly larger) and, with **three or more**, posts it with the member nearest the
  centroid as its subject (brain+0x454). The demo's period is 1.0 s plus one 30 Hz step (a **fit**,
  below). Both posts are dropped when the fight is over (no contact left), and a post that is
  already queued isn't posted again.
* **The draw** (FUN_0003b580: highest priority first, not while a hit reaction plays nor while
  EVT_SHOT_AT's GOAL_DODGE runs over the attack goal, both goals of the class 0x30 over which
  FUN_0003abe0 takes no event, FUN_000560c0: `restart::dodging`, #385; `take`): the personality's entry (FUN_00054c40), over the fight's 18; a goal that refuses is struck
  out of the draw (FUN_00054bc0) and the draw repeated, and with none left **the event is dropped**
  (FUN_00016150): a refused throw is tried again at the next post, not at once. **A refusal changes
  nothing that lasts** (todo/26 answers-386): FUN_0003b750 calls the running goal's end before the
  first candidate's start, but saves the brain's goal-level state first (FUN_00048360, 0x3b7a6) and
  puts it back when every candidate refused (FUN_00048da0, 0x3ba61), so the cover goal goes on as it
  was, not restarted (take06's crouches hold across the refused draws). The one trace is the cover
  point's own claim bit: ATTACK_COVER's end (0x2f900) clears `[brain+0x510]+0x28` bit 0 and the
  restore doesn't set it again, so a refused draw leaves the point unclaimed while the Ugly keeps it;
  the demo doesn't model that (cosmetic, no footage). The cover goal's
  hook keeps EVT_TGT_ENTRENCHED while it holds the point and lets it through in states 3, 4, 7 and
  8, out of cover (FUN_000313e0, [cover.md](cover.md); `cover::takes`): an Ugly crouched at its
  point is thrown at only by the IN_GROUP post, one that steps out of it by either.
* **The start** (0x34c70; `start`), the gates in the asm's order. **Refused** without a grenade
  (FUN_000356b0: the first stack of inventory category 2 with a count); while the cooldown timer
  (holder+0x24) runs, left over 0; for a squad brain (brain+0x3c4 bit 8) with one grenade left (it
  keeps its last; the demo has none). Then the **throw point** (holder+0x48): the target's last place
  (its contact entry's +0x3c, FUN_000388b0); for an event that carries a cover point (the
  ENTRENCHED post) **6.0 m from that point along its own right axis** (its orientation's first
  column, FUN_0001fd10), **the sign that points to the side of the target's last place** (dot over
  0, else minus: 0x34e04-0x34f4d), so the grenade lands beside the cover, not on it; with no
  subject (the cover grenadier's push) the brain's target where it is now. Its distance D from the
  thrower's node position (the hips) is at least **11 m (9 m for a cover grenadier**, holder+0x424
  bit 2; 0x34cfc, 0x34d06) and at most **40 m** ([0x3a5510]) and its height within **8 m**
  ([0x3a51b0]); the **power is min(D x 0.025, 1)** ([0x3a502c]: 0.275 at 11 m, 1.0 at 40 m); **no
  friend** (a living character the team table doesn't make hostile to it, the world's two
  character lists, FUN_00034b20) **within 18 m of the throw point**; and two world rays clear
  (0x4ce30, `nav::clear`): from the hips + 1 m to 0.8 of the way (at most D x 0.81, [0x3a550c]) and
  from the hips + 2 m to the middle of the lob, (the way + 2 m up) / 2 (at most 1.05 of its length,
  [0x3a5508]). Passed: char+0x748 bit 2 is set (0x353ce, `Player::ai_throw`: the throw's impulse
  becomes 12 + 18 p^2, FUN_00122ea0), the cooldown is set to **5.0 s** (2.0 in a squad deathmatch) and the line 18ca248c is said
  (not in the demo: the chatter is #36's). The demo takes the brain's grenade flag (holder+0x54
  bit 0) as set: its setter wasn't found.
* **The update** (0x35490; `update`), the character standing (its move output zeroed) and turned to
  the throw point. The facing test (FUN_000337f0 with 0.98: the throw point's horizontal direction
  against the sensor's facing, under acos 0.98 = 11.5 degrees) passes at once in the demo, which
  turns an AI's view (`cam_yaw`) to the point on the first frame (the body follows it with its gun up
  and the throw clip turns it the rest of the way, so the grenade leaves along the point's
  direction; the first version tested the body's yaw, and a character whose gun's offset kept its
  body 14 degrees off the point stood there for good). Then the grenade is selected and used
  (FUN_00035740, FUN_000357e0, FUN_00035770 -> FUN_00121170 with the power at brain+0x84): the
  standing throw (`Sc_w1_throw_grenade`, the clip's release event at ~0.67 s), **a fixed 0.25 s
  after the goal starts** (take06 / take08: a **fit**, `SELECT_DELAY`),
  a timer of **1.0 s** (holder+0x34), then EVT_FRIENDLY_GRENADE_THROWN (54) to the friends within
  **30 m** (FUN_00023990 with 0x41f00000; no personality has an entry for it: logged only) and the
  cooldown **9.0 s** (0x41100000; 1.0 s for a throw at an explicit point; **2.0 s in a squad
  deathmatch**, below). The goal is done once the timer is out: **1.0 s after the
  use** (take06: 1.0-1.1 s), the end (0x35440) clearing the impulse bit and, with no grenade left, the
  grenadier bit. The grenade is the squad's `Thrown` with the AI's impulse along the throw point's
  direction, 15 degrees up (the sensor's frame is the demo's level facing: a **guess** for the pitch),
  its team the thrower's.
* **In a squad deathmatch** (the mode h_efb18d28, #855; the map's `Type` in campaign-bf.xmb, `find_mode`)
  the start leaves a cooldown of **2.0 s** (0x353d5-0x3540c, else 5.0) and the use sets **2.0 s**
  (0x355a9-0x3563d, else 9.0). The brain's handler of EVT_FRIENDLY_GRENADE_THROWN (54, case of 0x3dce0 at
  0x3de17) also restarts each told friend's cooldown, whatever it had left: **2.0 s** in this mode
  (FUN_000124f0 at 0x3de34), 10.0 s elsewhere (0x3de4f). Reloaded holds the friends in squad deathmatch
  only; the missions' 10 s hold is a separate change and isn't made. The game calls a friend's handler at
  once (FUN_0004b8f0); Reloaded does so for a friend stepped after the thrower in the same step
  (`step_told`, round the brain's step in `update_player`: its cooldown restarts before its own step, a
  cover grenadier's push still clearing it as FUN_00024540's does), and holds every told friend again
  before the next brains' step (`hold_friends` from `before_step`), which reaches those stepped before
  the thrower. Since #936 Reloaded's other squads in a squad deathmatch have a deathmatch bot's brain
  ([bots.md](bots.md#the-other-team-hunts-in-squad-deathmatch-936-temporary-until-856)), but no grenades
  (a brain's are its placement's), so no AI throws there yet; `BF_TEST_GRENADES` gives them some. The unit
  tests (`play_throw.rs`) run the use, the start and both holds with the mode passed in, and
  `find_mode` over an sdm map, an arena and a mission, and `before_step` in a world.
* **The pace record while it runs** (#431; `Out::Busy`'s `turning`, `goals::stand_unasked`, `think`). The update calls FUN_0004d970 in one place only: when the facing test above fails (FUN_000337f0 returned 1, 0x3553a) it
  sets up a route (one entry, a point 10 m along the throw point's direction, FUN_00025730 on **brain+0x684, the holder's +0x644**) and the update then runs the holder's +0x5c0 (0x33c80), which walks that turn route. Its call comes out of the
  steering's answer (FUN_000255d0 with mask 0 says which avoidance stage acted: 1 the feelers, 2 a later stage, 0 none): an answer 2, or an answer 1 and then 2 from a second steer with the feelers masked, zeroes the move and returns with **no call**;
  an answer 1 and then anything but 2 asks `FUN_0004d970(brain, dir, 1, 1, 0)`, **a stand** (0x33d76-0x33da7, 0x33e42); with the first answer 0, 4 or 8, FUN_00033b00 decides between that same stand and `FUN_0004d970(brain, dir, 2, 1, 0)`
  (0x33e3e-0x33e4a: a **walk**; it also stores one of three constants at holder+0x860, its use not read): it says stand when the own point's record +0x34 is at most 1, or 2 with a turn of over 120 degrees between its two neighbours' directions
  (cos under -0.5), and walk with no own point. The grenade's
  selection, the use and the 1 s timer (0x3555a on) call nothing: **the record's mode asked stays what the last call wrote**. The demo stood the character with `goals::stand`, which writes a stand (asked 1) every frame of the goal, so
  the level fell to 1 a notch after the throw began and the attack after it began again from a walk, where take02's and take10's Molotov Mutants run at once (RUN, then DASH a second on: [skills/npc-skills.md](../skills/npc-skills.md)
  "Verified (#431)"). `think` now stands the thrower without a call (`stand_unasked`) and writes asked 2 in a frame the facing test fails (the first frame, mostly: the view is turned at once after it, above), so the mode asked after the throw is the
  turn's 2 when it turned and the attack's own (a Frag Ugly's approach at 3, the mutant's dash at 4) when it already faced the throw point. **The walk branch is the one the footage shows** (take02's and take10's RUN at once after the throw: a stand's 1 would have
  the level fall and the run start from a walk, and no call would leave the attack's 4 and the level at the dash by the restart), and the only one the demo has. A character walking at the dash when the throw starts has its level fall a notch a second toward 2 and hold
  there. **Not modelled:** the game's thrower walks along the turn route while it turns (take02's mutant kept walking 0.4 s at 2.2 m/s into the goal, 0.9 m); the demo's stands; and the stand and no-call branches of the turn.
* **A throw from a crouch fizzles** (take06's crouched Uglys): when the use falls in a one-shot
  motion (the stand-up of motion 46, a dodge, a jump, a hit reaction) the throw motion isn't taken
  (FUN_0012eab0 refuses a motion whose record waits for the current animation, and the mutants'
  `throw_grenade` has h_f6a410e6): no grenade leaves the hand and none is spent, but the goal's
  timer and the 9 s cooldown run all the same (`body_takes`: "uses its grenade but a one-shot motion
  plays: nothing is thrown"). So an Ugly at the cover point of h_157fd721 (crouched, h_18ed19af)
  throws nothing at its first IN_GROUP draw and every 9.3 s after, which is what take06 shows.
  **So does a throw while a weapon switch plays (#931)**: the item's use asks FUN_001210c0 first, which says no with any overlay in
  the slot (char+0x214, 0x12112d), and the switch is one ("uses its grenade but a weapon switch plays"). A level's enemies never switch
  guns, but a deathmatch bot does: without the test its throw could start in the middle of one.
* **The goals it interrupts** (FUN_0003b750 calls the running goal's end first; the goal machine
  starts the goal under a popped one again, 0x37d85): an event-started throw ends the cover goal
  (`cover::end`: the point let go, the crouch cleared), the attack's approach and pursuit, a walk
  away (ATTACK_FALLBACK, MOVE_BACK: `fallback::interrupted`) or home (PATH_TOWARD_HOME), and those
  start again once the throw is done: take06's DEBUG1 runs its start again after every throw, finds
  its own point under 0.75 m from its hips, runs ATTACK_VARY and picks a point again
  ([cover.md](cover.md), "A goal pushed on top"). The throw's end starts the attack goal again as a
  goal pushed over it does (`finish`: `Goals::restart_attack`, as play_restart.rs's pop; #385, #386's
  review), so ATTACK_VARY's start drops the behaviours it held; its timers stay, and its pause runs
  out into the fire timer as the AI update counts it ([vary.md](vary.md)).
* **The cover grenadier** (the quick goal h_e1575d8d of h_032b0602's EVT_CREATED entry: only e23's
  ledge Ugly; brain+0x464 bit 2, `State::grenadier`, cleared when the last grenade is gone): it
  pushes the goal itself (FUN_00024540(brain, 0x2c, 1, its target, 0, 1.3, 0): priority 1, a life of
  1.3 s; `push`) from ATTACK_COVER's **walk to the point** (**every frame until the goal's start
  accepts it**: brain+0x534 bit 8 is set only when FUN_00024540 returned 1, 0x31308-0x3132d, and a
  push whose start refuses is popped, so the walk asks again next frame; the cover pick clears the
  bit, 0x2f635-0x2f641, so the start's pick and every re-pick lets the walk to the new point push
  once more; `Cover::throw_asked`, `thrown_on_walk`), from **state 7** (stepped out) and from
  **state 8** (the pop-up) while the
  peek timer runs, each of the last two after clearing the throw's cooldown and stopping the peek
  timer, *instead of* the fire. The throw point is then the target where it is now, the least
  distance 9 m. The cover goal is **paused**, not ended: it goes on where it was when the throw
  pops (state 8 then holds 2-3 s and goes to state 1). Its refusals are the same gates (the friend
  guard, the range, the two rays), which a walk's per-frame ask passes as the grenadier moves.

**Against the footage** (todo/132-mutants take06 and take08, the Uglys 83302960 / the demo's h_eef1a370; the
runs are the recipes of [test-hooks.md](test-hooks.md), `BF_MUTE=1 BF_BACKGROUND=1`, at the capture's 15 Hz
unless a 60 Hz step is said; the other mutants put away where the friend guard would refuse). Since #389 the Frag
Ugly runs GOAL_ALERT when it first identifies Tex (its personality h_e399930f, [alert.md](alert.md)), which comes before
its fight: the ENTRENCHED, crouch, MOVE_BACK and cover-grenadier recipes give it its parent h_f0330ad7
(`BF_TEST_PERSONALITY`, the same entries without event 88) to stage the throw as they were written; take06's own
staging keeps the alert, as take06 does (its first throw at 28.60 s, after ALERT's 2.2 s):

* **The cadence and the timings** (take06's staging, the squad on, a 60 Hz step): the Frag Ugly's goal
  starts at 28.62 s (the cluster's nearest member 29.9 m off, power 0.75), it **uses the Frag 0.23 s
  later** (take06's five throws: 0.25 s), the grenade leaves the hand **0.68 s after the use** (the
  clip's release event, 0.67 s), the goal ends **1.02 s after the use** (take06: 1.0-1.1 s); the
  next throw starts at 37.92 s, **9.30 s after the first** (take06's uses 9.28, 9.24 and 9.26 s apart,
  take08's about 9.4): the IN_GROUP evaluations come 1.033 s apart, the 8th finds 0.96 s of the 9 s
  cooldown to run, the 9th starts. (Before the timer's overshoot was carried into its next period
  the cadence followed the frame time: 9.45 s at 60 Hz, 9.60 s at 15 Hz.) At the capture's 15 Hz
  the same run has the use 0.20 s after the start, the release 0.73-0.74 s and the end 1.07 s after
  the use (the step's rounding).
* **The flight** (15 Hz): the grenade leaves 2.35 m up at 19.5 m/s for a 22 m throw (power 0.56) and
  comes down 1.33 s later, 1.20-1.27 s for 13-17 m ones, against take06's ~0.9-1.15 s (a follow-up, "Not
  done"); the blast follows the first contact by 1.53 s (the Frag's fuse, 1.5 s) and comes **~7 m past the
  throw point** (7.0 and 8.3 m in the ENTRENCHED run; the tester measured the same: the grenade bounces
  and rolls on from a first contact the ballistics put ~2.5 m past a 23 m point, 15 degrees up, 12 + 18
  p^2). (The `BF_GRENADE_LOG` flight distance was measured from the controlled character; since the fix
  round an AI thrower's is from the hand it left, and "leaves the hand .. m over the floor" is over the
  floor under the hand.) The blast hurts the squad (Tex 10 at 5.9 m, Brutus 6 at 6.7 m: the existing blast);
  their dive from a grenade that lands within 6 m of them (`DIVE_RADIUS`) is the existing one, now filtered
  by side (not rechecked frame by frame).
* **The 11 m rule and the friend guard**: the group's first events are refused as the Ugly backs off ("its
  throw point (..) is 10.8 m off (11-40 m)"), the next starts at 13.2 m; take06's first throw comes as the
  Ugly passes 11 m. With a Molotov Mutant 17 m from the throw point every group event from 28.7 to 41 s is
  refused ("Npc(20001, ..), not hostile to it, is within 18 m of its throw point"); with the other mutants
  put away the same staging throws at the first evaluation after the cooldown.
* **A throw from a crouch fizzles** (take06's crouched Uglys; no squad, `BF_TEST_AI_THROW=31`): the Ugly has
  been crouched at h_157fd721 since 30.0 s; the goal starts at 30.93 s (13.5 m off, power 0.34), ends the cover
  (the crouch is let go: the frames show it rising, 31.07-31.60 s), the use at 31.13 s finds the stand-up
  playing and **nothing is thrown** (the timer and the cooldown run), the goal ends at 32.20 s (1.07 s after the
  use); DEBUG1's start runs again, finds the point **0.67 m from its hips** (take06's 0.60 m: it can't take it)
  and runs ATTACK_VARY; the post at 33.0 s is refused by the cooldown (7.2 s to run). (The demo's body
  refuses the throw in the crouch's idle loop, `Action::Crouched`, as well as in the stand-up: that
  isn't read from the code, `body_takes` says so; an event-started throw ends the cover goal first and
  never meets the idle loop.)
* **EVT_TGT_ENTRENCHED** (no take shows it; no squad, Tex on his cover point (-65.3, 54.8) from 24 s, the Frag Ugly
  put 17 m off): the posts come **3.00 s apart at 60 Hz** (19.88, 22.88, 25.88, 28.88 s, ...; 3.06-3.07 s apart at
  15 Hz before the overshoot was carried). In the 15 Hz run the cover goal's hook keeps the posts that come while the
  Ugly holds its point (19.87, 29.07, 35.20 s); the one that comes as it steps out draws the goal (22.93 s: refused,
  the throw point 4.8 m from it, under 11 m); the one at 26.00 s starts it with the throw point (-61.0, 59.0)
  **6.0 m from the cover point** (offset (4.3, 4.2)), 23.0 m off, power 0.57: use 26.20, release 26.93, down
  28.27, blast 29.80, the goal done at 27.27 s; the one at 32.13 s is refused by the cooldown (3.1 s to run);
  the one at 38.27 s throws to the other side, (-69.6, 50.6) (offset (-4.3, -4.2)), 14.3 m off, power 0.36: the
  sign follows Tex's offset of a few centimetres from his point's axis, so it can differ between throws. The
  60 Hz run's first throw: 25.88 s, 19.8 m off, power 0.49, use 26.12, release 26.80, done 27.13 s.
* **The pose** (Tex's camera 17 m off, 15 fps, frames 388-412 of the ENTRENCHED run): the Ugly stands, leans into the
  wind-up (26.40-26.67 s), brings the arm up over its head (26.80 s), lets go (26.93 s, the log's release) and
  follows through, standing again by 27.4 s: the squad's clip. No grenade is drawn in its hand (not done).
  The take's Ugly is 25 pixels tall at its distance: its pose isn't comparable frame by frame.
* **The cover grenadier**: the ledge Ugly's event throws (IN_GROUP at the squad 32-35 m off to the east, the
  rays passing) throw its Molotovs: start 31.35 s, use 31.58 s (0.23 s), release 32.27 s (0.69 s), end
  32.60 s (1.02 s), at 60 Hz. Its own pushes at Tex on the plain below its ledge (no squad, Tex at (-65.3,
  54.8), 24 m off): the first build asked once on the walk, and the throw's first world ray refused it
  every time ("the world blocks the first 80% of the throw"); asked every frame of the walk since the fix
  round, the first walk's push is refused at 12.40 s and **accepted at 12.73 s** as the grenadier
  moves (24.4 m, power 0.61): use 13.00, release 13.73, the goal done at 14.07 s ("its cover goal goes
  on"), the walk arrives at 14.93 s; a second walk's push (a re-pick) is refused through 26.13 s and
  accepted at 26.53 s (23.5 m, power 0.59), done at 27.87 s. The Molotovs land ~10 m past Tex (the
  15-degree overshoot from a ledge 4.8 m up) and, the second, 57 m from the hand over the edge.
  `BF_TEST_GRENADIER` on the Frag Ugly: its walk to cover (Tex 14.5 m off) pushes the goal at 16.93 s
  (power 0.36), it uses a Frag at 17.20 s, the goal ends at 18.27 s ("its cover goal goes on") and the
  walk arrives at 20.80 s; later walks start with the Ugly rising from its crouch, so the pushes at 30.93
  and 44.53 s find the stand-up playing and throw nothing. The pushes from state 7 and state 8 weren't
  reached in a run.

**Corrections to the leads** (todo/26 §6, todo/132 §5.3 and the code map's rows before #386, all from
the asm): the friends told of a throw are within **30 m**, not 15; the ENTRENCHED throw point is **6 m
along the cover point's own right axis on the target's side**, not "6 m beyond the cover along the
line to the target"; EVT_TGT_ENTRENCHED is posted **only in a fight** (an EVT_ENEMY_SEEN for the target
queued), not "unless one is queued"; the push of a cover grenadier **clears the cooldown** (states
7 and 8); the start's gates are the ones above in that order, the 18 m friends' radius among them;
a popped goal's under-goal **starts again**, it isn't resumed (answers-384 §3), which take06's
DEBUG1 shows; and todo/26 leads.md §3.4 and §6 have the ENTRENCHED hook **reversed**: case 0x12 of the
cover goal's hook FUN_000313e0 returns 0 in states 3, 4, 7 and 8 (the event passes through to the
draw) and 1 otherwise (kept), so an Ugly out of cover is thrown at on ENTRENCHED and one holding the
point isn't (the leads' "swallows it while out of cover" is the other way round; `cover::takes` has had
it right since #384, [cover.md](cover.md)).

**Fitted or guessed** (the comments say so too): `SELECT_DELAY` (0.25 s from the start to the use: the
selection FUN_00035740 / FUN_000357e0 is the likely cause, its latency not read); the IN_GROUP
period of 1.0 s + one step (take06's four intervals between the uses, 10.13, 9.28, 9.24 and 9.26 s,
and take08's 9.4 to 10.2 s are whole numbers of a period of about 1.03 s: 9 of them, 9.3 s, where a
period of exactly 1.0 s would have had the second throw 10.0 s after the first); the throw's frame
(the demo's level facing: a game's aim frame may carry a pitch); the grenade flag holder+0x54
bit 0 taken as set; a pushed goal's life of 1.3 s ending the goal before the use.

**Not done:** an AI target's ENTRENCHED (the squad has no brain goals); the cover grenadier's pushes from
state 7 and state 8 (the code is written, a run hasn't reached them: only the walk's has been seen); the grenade in the
thrower's hand and its hiss before the release (it appears at the release event); a throw cancelled by a hit
reaction before the release loses its grenade (the game's use isn't read for that); the handler's 10 s
hold outside a squad deathmatch on the friends told of a throw (0x3de4f: a mission's behaviour, left as it was
by #855; no personality has an entry for the event itself) and the dive of the
thrower's friends from its grenade (the game's scan takes a friend's grenade within 7 m,
FUN_00043f00); the line 18ca248c; the squad's own throws (their goal tables, #26's squad part);
the Molotov Mutant's ATTACK_MOLOTOV (#78, #374); any throw of a squad deathmatch's AI outside the
test hooks (its squads' brains hold no grenades). **Follow-ups,
the tester's:** the demo's flight is ~1.2-1.4 s against take06's ~0.9-1.15 s; its grenades land ~7 m past
the throw point (the 15-degree pitch is a guess: the release is at 0x117be4, the frame it rotates by at
0x117d68); and the throwing arm's apex comes ~0.1 s before the take's.

**Squad deathmatch (#855, verified).** sdm_e34 with brains on the other squad's characters (`BF_MAP=sdm_e34
BF_MATCH=5,-,0,0,0 BF_TEST_SQUAD_BRAINS=1 "BF_TEST_GRENADES=squad bot,Frag:3" BF_TEST_HEALTH=5000
BF_BRAIN_LOG=1 BF_THROW_LOG=1`, 900 frames, `BF_MUTE=1 BF_BACKGROUND=1`): the first goal starts at 23.60 s with
"cooldown 2 s"; its use at 23.80 s (a one-shot motion played, so nothing flew: the cooldowns run all the same)
tells 3 friends, "cooldown 2 s, and theirs", and at 23.87 s the three are held 2 s; the posts after are refused by
the cooldown (the thrower's "1.1 s to run" at 24.67, a told friend's "0.5 s to run" at 25.33). The missions' throw
(the e23 MOVE_BACK recipe of [test-hooks.md](test-hooks.md)) keeps "cooldown 5 s" and "cooldown 9 s" with no hold. That run
and a deathmatch's ([bots.md](bots.md), the throw recipe) match the build before: the frames identical, the logs the
same but for the "cooldown 5 s" the start's line gained, the state lines but for entity ids.
