*Part of [skills/](README.md).*

## NPC skills: the command path, the boss event path and the AI's goals (#374)

Until #374 only the squad's skills were stepped (`skills::update_skills` ran the player and the squad), so a
character nobody controls had a skill it never used: a test map NPC Molotov Mutant never lit its bottle, and a
Supermutant never pounded. This page is what the demo does for **every other character**, the test map's NPCs
(`BF_TEST_NPC`, the N menu) and the level's characters (a spawn-trigger's copy with a brain, #227), and the pieces
it needed: the stepping itself, the character's **animation-event path** that carries a toggle clip's events to
the skill (`src/bin/play_skills.rs` `deliver`), the AI's **goals that send the toggle**
(`src/bin/play_special_goals.rs`: GOAL_ATTACK_MOLOTOV 114 and GOAL_ATTACK_SM_GROUNDSHAKE 116) and a test hook
that sends it without a goal. From default.xbe (the rows are in [code-map/skills-and-stamina.md](../code-map/skills-and-stamina.md)
and [code-map/ai.md](../code-map/ai.md): FUN_00117660 at 0x11768d / 0x118bbc, 0x13b800, 0x13b830, FUN_0013dce0, FUN_0013dc90,
0x13dc10, FUN_0013e410, 0x37070, FUN_000370b0, 0x37440, 0x374b0, 0x2c630, 0x44b57-0x44cc0, FUN_000377b0, the GOAL_ table 0x3bcbb4), the
analyst's answers (`todo/npc-skills/answer.md` §3.1, §5; `todo/132-mutants/leads.md` §4, §6; `todo/132-mutants/answers-374.md` §1-§3, the
pound's cadence) and the takes of `todo/132-mutants` (take02 / 09 / 10 / 11: the Molotov
Mutant's run, lunge and burst; take03 / 04 / 14: the Supermutant's pounds). **#431** added the pace record's part of the Molotov Mutant's run-up: the ramp that
holds its dash request ([what the game does](#what-the-game-does)) and what its grenade throw leaves of it ([what the demo does](#what-the-demo-does), [Verified (#431)](#verified-431)).

### What the game does

* **The command.** A character's skill is toggled by CT_TOGGLE_SPECIAL (8), sent to the character's command handler
  (0x122040, the case at 0x1224a5), which calls the skill's toggle (vtable +4) and, by its return, asks for the overlay
  (1) or the whole-body motion MT_TOGGLE_SPECIAL 45 (2). The sender is the player controller's White button, the
  squad's GOAL_TOGGLE_COMBAT_SKILL ([the toggle](the-toggle.md)), the stamina update at 0, the skill's own `update` and,
  for the non-squad classes, **a goal of the personality**: the Molotov Mutant's h_f082a809 maps EVT_ENEMY_SEEN (4, priority
  18) to GOAL_ATTACK_MOLOTOV (114, weight 3), the Supermutant's h_08cf55a2 EVT_TGT_TOO_CLOSE (85, 20.17) to
  GOAL_ATTACK_SM_GROUNDSHAKE (116, weight 1; ATTACK_FALLBACK 107 at 0). The handler is synchronous: the goals read the
  skill's state (FUN_00023c80) right after the call.
* **The skill is stepped for every character**: FUN_0011a840 runs for all of them (its stamina update only for a
  type with h_e78efbb2, `type+0x1a8` bit 0, which the campaign's AI-only types have **false**: the stamina of a
  Molotov Mutant, a Supermutant or a corpse eater stays 100, nothing drains it and the skill's `update` is never
  called), and so does the character's animation-event handler FUN_00117660, whatever the type's flag.
* **The event path** (FUN_00117660 at 0x11768d): each event of a clip the character plays goes to **the skill's +0x18
  first**, and the handler's return replaces the event's hash, 0 ending the handling. The base's (0x262a40) returns its argument (takes none); the
  boss base's (0x13b800, the Supermutant's, the Shadoon's and the Molotov Mutant's) takes **04592c53**: it calls the class's
  **+0x138** (0x50b40, nothing, for the bosses; FUN_0013dce0 for the Molotov Mutant: the bottle let go, 500 FLAME to the mutant
  itself) and then the spawner **FUN_0013e410(0)**, which makes the skill's effect at the boss base's target point, the
  character's own root node (0x13b7c0). Every other event is the character's own case: the generic toggle event
  **ead033a3** (0x118bbc) asks FUN_00023c80 and switches the skill off (FUN_0010e3e0) if it is on, else on (FUN_0010e470).
  The three boss clips carry both at their ends: `Sc_w1_molotov` 0.73 s (04592c53 at 0.70, ead033a3 at 0.73),
  `Sc_w1_ground_pound` 1.97 s (0.97 and 1.97), the Shadoon's `Sc_w1_get_back` 0.93 s (0.60 and 0.93).
* **The skill item holder** (the skill's +0x68 makes it, +0x5c fills it as the inventory is made, FUN_0014cc90 at 0x14cd04):
  the Molotov Mutant's holds the lit bottle h_e8eb77f8 in its left hand **from the moment the character is made**, whatever the
  skill does (take09's idle shows the flame at its belly). Its death hook (+0x70, FUN_0013dc90, from the ragdoll build FUN_00127290
  and the vaporise FUN_001252b0) lets a bottle still in the holder go and calls the spawner, **whatever the skill's state**: a
  mutant shot dead on its run bursts where it falls (take11).
* **GOAL_ATTACK_MOLOTOV** (start 0x37070, run FUN_000370b0): step 1, GOAL_PURSUE's start for the route to the target (the
  goal holder's vtable +0x98 is 0x2c630) and two 3 s timers; the run, while the step is 1, walks the route (planned afresh every 3 s or
  when it has none left), moves at **mode 4, the dash**, fires nothing (it never calls the attack check) and, with the squared distance
  between the two position records over 25, goes on (shouting f937e583 from 5 to 20 m); **at 25 or under, 5 m**, with the skill off
  it sends CT_TOGGLE_SPECIAL, the step goes to 2 and the goal returns whether the skill is on. From step 2 the run returns 1 and does
  nothing more: the lunge's motion holds the character and the burst kills it.
  **The dash is held to the pace ramp** (#431: the call read from the disassembly, 0x371e3-0x371eb, `push 1; push 1; push 4; push dir; push brain`:
  FUN_0004d970(brain, dir, **4**, **clamp 1**, **place 1**)). With the clamp the move is the lower of the mode asked (4) and the pace record's level
  ([brain+0x1a8]+0), and the ramp FUN_00058670 (each AI frame, before the goal) steps the level a notch toward the mode asked each time its timer
  runs out: **1.0 s a notch for a brain that isn't a squad member in FOLLOW or WINGMAN and has brain+0x770 clear** (0x586be / 0x586d5: the step
  0.17 s only for those: brain+0x770 is the alert state of FUN_00047730, set while an enemy of its contact map is within 15 m, [Not done](#not-done)). So a mutant
  standing at level 1 with its timer long out and no such enemy goes to a walk in its first frame, a run a second later and the
  dash a second after that, and the dash flag (FUN_00047a40: CT_DASH, 0x13, a toggle) is sent at level 4 only; the place argument lowers it again
  within 6 m of the route's end (a run) and 3.2 m (a walk). **Nothing in the code skips the ramp for a mode 4.** What the footage shows of it (#431): take08's
  second Molotov Mutant (8330a820 of todo/132-mutants/notes.md, `0a820` in the `a:83326580:80` column of take08's watch csv: the analyst's scan of every live
  enemy within 80 m of Tex, one cell per 0.25 s video row, each enemy as `<last five hex digits of its id> <type> <motion> <goal> hp d<distance to Tex> (x,z)`;
  a long ATTACK_MOLOTOV run) climbs WALK 1.1-1.5 s, RUN 0.8-1.25 s, DASH, then after a
  drop to a walk (1.5-2.0 s) RUN 1.0-1.5 s and DASH again: the 1.0 s notch three times over; take02's and take10's second runs (after the throw) are RUN
  0.8-1.2 s then DASH. (Two starts reach the dash sooner than that, **probably the alert state's 0.17 s notch, not verified**: take09's, DASH about 1.0 s after the goal's first row, and take08's first mutant's
  RUN-to-DASH in under 0.5 s: [Not done](#not-done).)
  **What leaves them at RUN at once is the throw before them** (GOAL_THROW_GRENADE's update, 0x35490): the thrower's update zeroes its move and calls FUN_0004d970 in
  one place, the turn to its throw point (the holder's +0x5c0, 0x33c80, mode **2** for a walk: 0x33e3e), and never during the grenade's selection, the use
  or the 1 s timer, so the record keeps asked = 2 and the level, which was climbing toward 4, falls to 2 and holds there with its timer run out;
  when ATTACK_MOLOTOV starts again (0x37070) the first frame steps 2 -> 3 and the dash comes a notch (1.0 s) later. (take02's mutant keeps walking 0.4 s
  into the throw goal: that turn walks.)
* **GOAL_ATTACK_SM_GROUNDSHAKE** (start 0x37440, run 0x374b0): the start **refuses while the skill is on**, else sends the toggle and succeeds
  if the skill is then on; the run is busy while it is on and done once it is off. A start that refuses is struck out and the draw
  comes to ATTACK_FALLBACK (weight 0): the Supermutant backs off a target it can't pound at. The toggle (0x13b830) is refused while the skill is on
  (only the clip's end event switches it off) and from a MOTION with no transition to motion type 45: the pound's own clip, the crouch transitions,
  the dodges, the stun and the knock-down have none (the idles, walk, run, crouch idle and dashes have one). **The cadence** (the analyst's reading,
  todo/132-mutants answers-374 §2): the sense step restarts the 1.5 s re-arm timer every time a seen target is within 3 m, **posted or not**
  (0x44c68-0x44c85, before the walk over the queue at 0x44c8b); the event that drew the pound **stays queued while 116 runs** (decay 0; the pop of the
  finished goal, FUN_000377b0, leaves the queue alone); so the timer's run-out at 1.5 s finds it queued and restarts, and the one at 3.0 s posts. When
  the clip's end pops the goal, the same pass draws the queued event again and **116's start is refused** (the MOTION is still the clip's, or the crouch
  the goal beneath asks for: neither has a transition 45): it is struck out and the draw comes to ATTACK_FALLBACK, which walks away 7 m when a link walk
  exists and otherwise every goal is refused and **the event is dropped**; the next pound waits for the next post. Hence a pound every 3.0 s plus an AI
  step while the target stays within 3 m, and a back-off in the cycles where a walk is found.
* **The footage** (the Supermutant's times are the game's seconds of the analyst's watch csvs). The Molotov Mutant ([the page](molotov-mutant.md)): take02 / take09 /
  take10 / take11. The Supermutant: take03 (pounds at 3.75, 6.70, 26.02, 30.72 and 33.87 s, 2.94 and 3.14 s apart where a target stayed within 3 m, 4.70 s
  where it had backed to 5 m; ATTACK_FALLBACK at 9.64 and 13.58 s, the Supermutant backing off), take14 (pounds at 1.85, 4.96, 14.67 ... 33.65 s, 3.11 to 3.14 s apart,
  a back-off at 7.87 s; a live Brutus runs off, the Supermutant stays 7-8 m from Tex and pounds at that range: Tex is inside its 7.5 m) and take04 (a pound every
  2.0 to 2.2 s with Tex at 2.7 m, **each costing every squad member within range the same 29 HP** at 2.7, 3.9, 5.9 and 7.1 m: no falloff). **Take04's cadence is not the
  AI's**: e23's level script pushes GOAL_ATTACK_SM_GUTTERBALL (115) over the running 116 about a second into each pound and the goal machine restarts 116 from under it
  when it pops, a "scripted GUTTERBALL interleave" (todo/132-mutants answers-374 §1.3, §2.5): take03 and take14 are the reference for the pound's own cycle.

### What the demo does

* **Every character's skill is stepped** (`update_skills`: the controlled one, the squad, then the NPCs and the level's characters). A
  character that is not a squad member runs the stamina update by **the type's own flag** (`Skill::type_update`, kept as `Skill::new` was given it:
  the data's copy is forced on for the Molotov Mutant, the corpse eater and the Supermutant for the squad's player design), so the
  campaign's AI-only skills keep the stamina at 100 and drain nothing; its refill is not the skill's but play_enemies.rs's, as before
  (`skills::refills`). With no sender (a type whose class no goal toggles: the Confed Marine's Orbital Beam, Kingman's Berserker) its skill stays off and nothing
  about the character changes: the NPC scenarios of Verified are frame for frame main's.
* **The command path** (`skills::send`, the character's command handler): the same `command` the key's press and the order's goal use, carried out
  at once, returning whether the skill is on after. Its senders are the goals below and `BF_TEST_NPC_SKILL`.
* **The event path** (`Skill::events`, `skills::deliver`): `start_pose`, the toggle's return 2, takes the events of the type's own MT 45 clip
  (`OverlayClip::events`: for the Molotov Mutant `faea99c9 at 0.00, 19f8311b at 0.57, 04592c53 at 0.70, ead033a3 at 0.73, 03670002 at 0.73`), and the skill's step
  delivers each at its time, once, in order, **whether or not the type has the stamina update**: to the skill's `event` (+0x18) first, which takes 04592c53
  for the boss classes (`SkillKind::event`: the spawner is asked for, and the Molotov Mutant's +0x138 lets the bottle go), then the generic ead033a3, which
  switches the skill off if it is on (`deliver`). A squad member the test hooks give the skill plays his own overlay for the pose, whose events are his
  overlay's, so the class gives its own numbers (`SkillKind::stand_in_events`: the clip's 0.70 / 0.73 and 0.97 / 1.97 s). The death drops
  the clip and the events it hadn't reached; a knock-down or a hit reaction cuts the pose short too, which is [its own bullet below](#a-pose-cut-short).
  (Tex's and Hawk's toggle overlays keep their own timer, `Toggling::switch_at`, which is the same event read at the clip's start:
  the event path is for the whole-body motions of a toggle's return 2, `Toggling::pose`.) **This replaced the two classes' clocks** (#211's lunge and #212's pound counted the clip's times in their `update`): the
  player's Molotov lunge is frame for frame what it was (the burst at the 11th frame of 15 fps, the same HP and stamina; the unit and capture comparisons are
  under Verified), the pound's burst comes one 15 fps frame later than it did, **0.97 s after the toggle's frame, the clip's own event time**, where the clock had counted
  the toggle's own frame and fired 0.93 s after it.
* **The Molotov Mutant** ([its page](molotov-mutant.md)): for a character the AI plays the holder is filled as the character is made (`SkillKind::made`, the first frame
  it is stepped), so **the lit bottle with its flame is in the left hand from the start**; the toggle is the game's whole (`Toggle::Motion`: the gates, the skill on, the pose);
  it holds fire in no case and is never held back from acting; and **killed with the skill off it bursts where it falls** (`SkillKind::died`: the death hook, whatever the
  skill's state). The squad's slots keep the product owner's player design (the bottle lit by a press, put away by one).
* **A character the AI plays is held where it stands while the pose plays** (`enemies::hold`: the drive, its motion and its velocity dropped, the MOTION's h_f6a410e6
  skipping the stick's move; the footage's burst is 0.1 m from the toggle's place), **in the toggle's frame and in every frame the pose plays** (`enemies::step` holds it again
  whichever goal or hook drives it meanwhile, so a goal that sent a drive after the toggle, or `BF_TEST_NPC_MOTION`, can't walk it out of its clip), and its AI callers don't put its aim up
  (`m.aim = !skills::holds_still(m)`: a body that follows the gun's aim turned with the pose's arms and spun). A hit reaction under way has no transition 45 and refuses the toggle
  (`enemies::reacting`); one the pose is cut by is left playing (`hold` doesn't drop a reaction).
* **<a id="a-pose-cut-short"></a>A pose cut short** (the demo's guess throughout: what the game does with a skill whose clip is cut isn't traced). A knock-down (the ragdoll replaces the pose: the Energy
  bolt's `knock_request`, `BF_TEST_NPC_KNOCK`) or a hit reaction's clip (`enemies::reaction_playing`: it replaces the MOTION; the Molotov Mutant's personality draws NOOP for every damage event, so it never plays one,
  and the Supermutant's has the default draws: a heavy hit, over 334.5 damage in 2.7 s, draws KNOCKDOWN 1 : STUN 1 : NOOP 3) drops the pose and its events, and the generic ead033a3 that would have switched the skill off never comes. In the game that would leave the skill on for good:
  its toggle refuses while on, and the goals that wait on it (0x374b0 returns 1 while it is on, FUN_000370b0's step 2) stay busy for ever, which nothing in the data supports. So `skills::step` asks the class
  whether the skill goes off (`SkillKind::cut`, the default **yes**) **outside the stamina flag's gate** (an NPC of the campaign's types never passes it, which is why the first version hung) and switches it off as the
  event would (its end sound and line), in the frame of the cut and after that frame's drain, as a squad member's pound did before the event path. The classes: **the pound** takes the default: off at the cut,
  no late burst, its goal over (the run reads the skill's state) and the queued event drawn again as after any pound's pop (the fallback's walk on a level where a link walk exists, else dropped), the next pound after
  the 1.5 s re-arm and once it is up. **The Molotov Mutant's player design**
  (the squad's slots) cut before the burst is holding the bottle again, the skill still on (`cut` returns false and sets the phase back: his update asks for the lunge again with the hostile in reach, as #211
  had it); cut after the burst the bottle is gone and he is simply off. **The Molotov Mutant a goal plays** cut before the burst is **off with the lit bottle still in its hand** (`off` keeps the holder's bottle for a
  character the AI plays, and so a death still bursts it): GOAL_ATTACK_MOLOTOV reads that state at step 2 (`special_goals::lunge_cut`) and **starts again** (the goal machine would draw EVT_ENEMY_SEEN again, 0x37070
  resets the step): the dash on if the target is over 5 m off, the toggle once it is within 5 m and the mutant is up. A knocked-down character is refused (no transition 45) until its limp 0.7 s is over, and the
  AI loop skips it meanwhile (its clock stands still).
* **GOAL_ATTACK_MOLOTOV** (`special_goals::molotov`, from `goals::fight`): the draw of EVT_ENEMY_SEEN gives the Molotov Mutant's personality goal 114, and the run is the game's:
  the route to the target by GOAL_PURSUE's start (`goals::pursue_start`: refused when the target is outside the home leash), planned afresh every 3 s or when none is left, walked at the
  dash (`goals::go` with `Move::held(DASH)`: **the pace ramps up as the game's does for an AI with no enemy within 15 m of it, a notch a second, #431**: from a walk in the first frame for a mutant that has lived a while, a run a second later and the dash two seconds in, and
  at once after a throw, below; within 15 m of an enemy the game's notch is probably 0.17 s, which the demo's ramp doesn't have: [Not done](#not-done)), no fire, and at **5 m or under** (the squared distance between the position records over
  25) the toggle sent (`skills::send`); on, the goal is busy for good (it stands, fires nothing: but for a lunge cut short, [below](#a-pose-cut-short), which starts it again); off (the toggle refused), the goal fails and the run starts again. A start that
  refuses leaves it standing and firing as before, trying again after 3 s. The shout f937e583 is not said (the one run that logged the chatter gate had it refuse every call, and the
  NPCs' chatter is #36's).
* **The throw leaves the pace record as the game's does** (#431; `play_throw.rs` `Out::Busy { turning }`, `goals::stand_unasked`, `play_brain.rs` `think`): while GOAL_THROW_GRENADE runs the character stands and, in the frames its facing test
  fails (`facing_ok`: the throw point more than acos(0.98) off the view), asks the record for a **walk** (`router.asked = 2`, the holder's +0x5c0); the selection, the use and the 1 s timer ask nothing, so the mode
  asked stays what it was. `goals::stand` had written a stand (asked 1) every frame of the goal, which made the level fall to 1 mid-throw and the run after it start from a walk. Now a Molotov Mutant that threw on its way (the game's did in take02 and take10, from 19 and 30 m)
  holds level 2 through the throw and, the attack starting again, is at RUN in its first frames and DASH a second on. It reaches every thrower: an Ugly's Frag throw leaves its pace level as the approach had it (take08's staging on e23:
  the first log difference against main is an Ugly Mutant's `asked 3` for `asked 1` at 31.27 s). The body stands, as before: the game's thrower walks on a step or two while it turns (take02's mutant, 0.4 s at 2.2 m/s into the goal).
* **GOAL_ATTACK_SM_GROUNDSHAKE** (`special_goals::pound_start`, from `fallback::take`): the Supermutant's EVT_TGT_TOO_CLOSE draw (a seen target within 3 m, #383) gives 116 first; its start sends
  the toggle if the skill is off and succeeds if it is then on, refuses while it is on, and a refusal is struck out so the draw comes to ATTACK_FALLBACK. The goal is busy while the skill
  is on (`fallback::Out::Special`: the character stands, fires nothing) and done once the clip's end event switched it off (or the cut of a clip a knock-down interrupted, [below](#a-pose-cut-short)); the event stays queued meanwhile
  (`State::queued`: no new post, and the sense step's timer restarts all the same, so the next post is 1.5 s on: **the 3.07 s cadence is the game's rule**, 23 frames of 15 fps twice, and not "the goal's end + 1.5 s":
  `BF_BRAIN_LOG=1` shows the post, "not posted ... one is queued while its GOAL_ATTACK_SM_GROUNDSHAKE runs; the timer restarts" 1.53 s on, and the next post 1.53 s after that). When the goal is done the queued event
  is **drawn again at once with 116 refused** (its toggle needs a MOTION with a transition 45, which the pound's own clip hasn't: `fallback::run`, `take` with 116 struck out) and the draw comes to ATTACK_FALLBACK:
  **on a level (a link graph) its start walks the Supermutant away 7 m when the link walk finds a way** (`Graph::away`: the geometry decides; the attack goal is drawn again when the walk is over, beyond 8 m), **else the
  event is dropped** and the attack goal is drawn again, the next pound waiting for the next post. On the test floor, which has no world points and so no links, the event is dropped (the ordinary fallback's straight 7 m
  walk, which stands in for a link walk there, is not used for this redraw: the takes found a walk in 3 of about 12 cycles, and with it the floor could not show the 3.0 s cadence, take03's and take14's). The toggle's gate
  refuses the crouch transitions as ms_mutant's MOTION table does (`molotov::has_transition`, shared with the Molotov Mutant's). **The pound hurts the Supermutant that makes it**, as the game's areas have no owner test
  (FUN_0021ade0): **about 4 HP of its 669 a pound** (50 x its POWERBLADE factor 0.059 x the enemy step 1.4 at STANDARD; take04's 0.8 HP a 0.2 s row for the second). The game's damage path never asks who the attacker is (0x3dce0), so the hit is
  drawn like any other: the 4 HP posts **EVT_DAMAGE_LIGHT**, whose `default` entry (-20.2) never acts in a fight, and the Supermutant isn't stunned by its own pound. For the demo's test-map NPC, which has no level brain, that took one fix: during the pound its goal holds its aim and fire off
  (`Out::Special`: `ai_fire` gets no target, so `ai_target` is None) and `enemies::damaged` read it as knowing no enemy (EVT_DAMAGED_NO_ENEMIES -> EVT_USER2: DIZZY or KNOCKDOWN 50/50, cutting its own pound); an NPC **set to fight whose sensor holds a contact** now knows its enemy ([enemies.md](../enemies.md), "Hit reactions"), a dummy still does not.
  Only a squad member's pound spares its owner, the demo class's (95 HP, `play_effect_skills.rs` `spares`). The pound is [the page's](ground-pound.md).
* **Not the squad's**: the Squad Command menu's Toggle Ability refuses an attack skill ([the toggle](the-toggle.md)); the squad's AI never lunges or pounds on its own.

### Test hooks

* **`BF_TEST_NPC_SKILL=<n|all>,<s>[,<s>...]`**: at those times (the controlled character's clock) CT_TOGGLE_SPECIAL is sent to the n-th test map NPC spawned (`BF_TEST_NPC`'s numbers: 1, 2, ...) or to every
  NPC and level character, through `skills::send`: the command path of an AI goal, without the goal. `BF_SKILL_LOG=1` prints the send, the toggle's answer, the pose's events, each event as it is
  delivered, the burst and the damage to the mutant. An effect skill that aims (the Orbital Beam's, the Air Strike's, the Wrath's: not the boss base's, which starts at the character) is given
  the nearest hostile's root node as its target point first, as GOAL_TOGGLE_COMBAT_SKILL's start (0x36e80) writes the brain's target's position into the skill before it sends the toggle (its other refusal, a friend within
  20 m of the target, isn't made): a `confed marine@sdm_ferg` NPC toggled at 2.0 s with Tex 14 m off drops its beam on Tex, who loses 18 HP at once and 9 over the second, and on the Marine himself
  (11.2 HP at 14 m, the 15 m area). The squad-type NPCs (`mp_tex`, `mp_hawk`, `mp_brutus`) toggle by their own overlays and switches as the squad's do.
* The goals' own: `BF_TEST_NPC="0.5,molotov mutant@e23,enemy,fight,0,-12"` (the Molotov Mutant runs at the player, 20 m off; the player at `BF_TEST_GOTO=0,8,0,8`; farther than ~25 m the test map's pillars may hide him from it),
  `BF_TEST_NPC="0.5,supermutant@e23,enemy,fight,0,-3"` with the player walking in (`BF_TEST_GOTO=0,12,0,-1,0 BF_TEST_WALK=1`: it stands 10.5 m off and pounds once he is within 3 m).
  `BF_BRAIN_LOG=1` prints the goal's start, the toggle sent and its answer, the pound's start and end; `BF_GOAL_WATCH=<s>` shows the goal as ATTACK_MOLOTOV (toggled) or ATTACK_SM_GROUNDSHAKE.
  (An NPC spawned within 3 m of its target is asked its pound before its model and skill exist: it falls back instead. Give the player room.)
  **Staging traps.** (1) A Molotov Mutant **stands still when the player is at the world's origin, (0, 0), exactly**: `avoid::steer`'s NO_TARGET guard (play_avoid.rs:772) reads a target at (0, 0) as none, so
  the dash never moves it; keep the recipes' player off the origin (`BF_TEST_GOTO=0,8,0,8` is fine, `0,0,0,0` is not). (2) The characters' logs (`t=`) are each character's **own clock**: an NPC's starts when it is spawned
  (`BF_TEST_NPC`'s first number, 0.5 s) and stands still while it lies knocked down (play.rs `update_player` skips a knocked-down character), so an NPC's line reads 0.5 s or more under the player's clock,
  which the hooks' times and `BF_GOAL_WATCH`'s "watch t=" lines use. (3) `BF_TEST_AIM_HOSTILE=<s>` aims **and fires** from that time (play_brain.rs `aim_hostile`), so a dummy NPC is dead before a hook's toggle
  at a later time: shoot from the time the pose is wanted cut, with `BF_TEST_TRIGGER`, and `BF_TEST_INSTANT_KILL=0 BF_DIFFICULTY=0` so a hit isn't lethal. (4) Two demo windows at once spoil each other's captures (the first run's
  frames came out 1x1 pictures: a regression comparison's "79 of 90 differ" that alone was 0): run one at a time. (5) **A test map NPC's first second is a fresh brain's** (#431): its pace record starts at a stand with its
  0.3 s timer running (FUN_00058530), and a goal that starts in its first frame (`BF_TEST_NPC` with the player in sight) walks 0.4 s late, which a mutant of the takes (alive 20 s at its home) doesn't: stage the run the takes' way, the NPC facing
  away and the player warped into its view once it has lived a second or two: `BF_NO_SQUAD=1 BF_TEST_GOTO=40,8,40,8 "BF_TEST_WARP=2.0,me,-9.2,-2,0" "BF_TEST_NPC=0.0,molotov mutant@e23,enemy,fight,0,-2,0,180"` (the mutant faces -x with the
  player 40 m behind it and out of its view; at 2 s he appears 9.2 m in front of it, take09's distance to the nearest of the squad).
* **A Molotov Mutant that throws, then runs** (#431; the e23 placement, whose brain has the Molotovs, and the take02 staging): `BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 "BF_TEST_PUT=25,h_e2d31cac,-71.08,84.6,-138"
  BF_TEST_AI_THROW=26.0,h_e2d31cac BF_BRAIN_LOG=1 BF_GOAL_WATCH=0.1` puts the placement mutant where take02's stood (22.5 m from Tex, facing him), its attack starts at once and the group event is posted at 26.0 s, a second later as the footage's
  was (the demo's own sense step posts it at the first sight, with the squad in view: not the footage's cadence, [Not done](#not-done)); with the squad present the AI squad shoots it dead first, hence `BF_NO_SQUAD=1`.
* **`BF_TEST_NPC_KNOCK=<n|all>,<s>[,<s>...]`**: at those times (the controlled character's clock) the n-th test map NPC (or every NPC and level character that lives and isn't down) is thrown down, as
  `BF_TEST_KNOCK` does the player and the Energy bolt does any character (play_energy.rs: `knock_request`, 4 m/s back and 1.5 m/s up): the ragdoll's knock-down, which cuts a toggle's pose short
  ([above](#a-pose-cut-short)) without a weapon. The knock-down's check is `BF_TEST_NPC_SKILL` (or a goal) started a pose a moment before: a time 0.3-0.5 s into the pose is before its burst
  (the pound's 0.97 s, the lunge's 0.70 s). `BF_SKILL_LOG=1` prints "thrown down" and the cut's line.
* A level: `BF_MAP=e23` with Tex warped to the mutants' camp (`BF_TEST_WARP=25,me,-57.7,64.8,180`, [the brain's recipes](../brain/test-hooks.md)): the level's Molotov Mutants run, dash and burst.

### Verified (#374)

(`bf_play --test` with `BF_MUTE=1 BF_BACKGROUND=1`, 15 fps captures, the build against main's exe 0584b22 with `tools/capture_diff.py frames`, logs by `BF_SKILL_LOG`, `BF_BRAIN_LOG`, `BF_DAMAGE_LOG`.)

* **The bottle in the hand from the start** (a `molotov mutant@e23` NPC standing, a free camera 2.5 m in front, `BF_NO_HUD=1`): "the skill item holder is filled: the lit bottle h_e8eb77f8 is in his left hand" in its
  first frame (0.07 s), and the frames show the upright flame beside his hip on the side of the hand, the picture take09's idle gives ("the flame at his belly, beside the torso"); the squad's player design lights it at a press as before.
* **The hook**, that NPC standing 3 m from Tex, `BF_TEST_NPC_SKILL=1,2.0`: the toggle answers `Motion`, the clip's events are delivered at 0.00 / 0.57 / 0.70 / 0.73 s of the clip, "the bottle is let go, 500 FLAME to himself" ("takes 350.0 of its
  own burst (55.0 -> 0.0 hp), dead": 500 x the enemy step 1.4 x its type's FLAME 0.5), the cloud at its root node (0.00, -0.12, 3.00), 78 FLAME a second x (1 - d / 7) for 1 s: Tex at 5.01 m loses 13.3 HP (0.89 a tick, x0.6 the squad's step).
  `BF_TEST_NPC_SKILL=1,2.0` on a `confed marine@sdm_ferg` 14 m from Tex: "orbital beam: stamina -55 -> 45.00", the target point Tex's root node (the nearest hostile's, `Skill::point`), Tex 18 HP at once and 9 over the second, the Marine
  himself 11.2; on `mp_tex`, `mp_hawk` and `mp_brutus` NPCs (`all`, at 1.5 s and 3.5 s) each switches on and off by its own overlay or switch.
* **GOAL_ATTACK_MOLOTOV** (`BF_TEST_NPC="0.5,molotov mutant@e23,enemy,fight,0,-12"`, Tex at (0, 8), 20 m): the goal starts at 22 m (its first contact), the walk climbs the pace ramp to the dash (walk 1.0 s, run from 2.0, dash from 3.1), the toggle is sent at
  **4.90 m**, the pose holds it where it toggled (its yaw and place don't change in the 0.73 s: before the aim was kept off, `m.aim = !skills::holds_still(m)`, the body turned with the pose's arms, 35 degrees a frame), the burst comes 0.70 s after the
  toggle and the cloud 4.4 m from Tex, who loses 17.0 HP over the second (78 x (1 - 4.4 / 7) x 0.6 = 17.4). From 10 m: the toggle at **4.98 m** (the goal starts 1.9 s before it), dead 0.73 s on, Tex at 4.7 m 15.0 HP (take09's Tex at 6.0 m lost 7, 78 x (1 - 6 / 7) x 0.6 = 6.7).
  The takes' toggle distances are to the mutant's target, the nearest contact: Hawk 4.3 - 4.5 m from the burst in take09 and take10, Tex 4.4 m in take02: all within 5 m, as the demo's. The frames: it runs with the flame at its hand, raises the bottle in the lunge,
  leaps (the picture's root travel, as the player's lunge does) and the fireball bursts with its body flung out of it, as take02 shows. Its burst-to-death 0.73 s matches take09's toggle 2.76 s to dead 3.56 s (0.8 s).
* **Shot dead on its run** (`BF_TEST_NPC_HP=2.0,1,1 BF_TEST_AIM_HOSTILE=2.4`, 14 m off): "killed holding the bottle: it bursts where he falls", the cloud at its root node (take11's M2).
* **The Supermutant on the test map** (Tex walking in on a `supermutant@e23` NPC, personality h_08cf55a2): it stands 10.1 m off, and when Tex is 2.88 m from it "EVT_TGT_TOO_CLOSE (85)", "GOAL_ATTACK_SM_GROUNDSHAKE: CT_TOGGLE_SPECIAL sent, the skill is on: the pound starts",
  the MT 45 clip (1.97 s), the burst at 0.97 s at its root node and **30.0 HP** to Tex over the second (50 POWERBLADE x STANDARD 0.6; take04 measured 29 at every distance to 7.1 m) and **4.1 HP to the Supermutant itself** (15 ticks of 0.28, "type 11 x0.059", 669 to 664.9, 660.7 and 656.6 over three pounds: 50 x 0.059 x the enemy step 1.4; take04's 0.8 HP a 0.2 s row) with no reaction to its own blast (its first tick logs "0.3 damage, record 0.3 of max 669: light"), the skill off at 1.97 s, the goal over, the attack goal drawn
  again, and the next pound **3.07 s** after the first, then every 3.07 s (posts at 5.07, 8.13, 11.20, 14.27, 17.33 and 20.40 s on the NPC's clock): the game's rule, not "the goal's end + 1.5 s" (`BF_BRAIN_LOG=1` prints the post, then "EVT_TGT_TOO_CLOSE (85) not posted ...
  one is queued while its GOAL_ATTACK_SM_GROUNDSHAKE runs; the timer restarts" at 6.60, 9.67, 12.73, 15.80 and 18.87 s, 1.53 s after each post: the re-arm restarted while the event stays queued; the redraw of the event when the goal pops finds no links on the floor and drops it).
  take03 and take14 are 2.94 to 3.14 s apart, the cycle's reference; take04's 2.0 - 2.2 s is e23's scripted GUTTERBALL interleave, not this cycle. The frames show the fists raised, the green burst with its white ring and the dust.
  Spawned within 3 m of its target at the map's start the NPC is asked its pound before its model and skill exist and falls back (staging: give it room).
* **The pound's redraw after its pop, on a level** (`BF_MAP=e23 BF_NO_SQUAD=1 BF_TEST_GOTO=-56.5,101.8,-56.5,101.8 BF_TRIGGER_FIRE=h_f8b26376,ENTER_DETECTOR,3 BF_TEST_WARP=55,me,38.0,-19.9,0 BF_TEST_TURN=56,25 BF_TEST_HEALTH=5000`:
  the spawn-trigger's Supermutant with Tex warped 2.4 m from its home): the post at 56.00 s, the burst at 57.00 s, "not posted ... the timer restarts" at 57.53 s, off at 58.00 s and the goal over; then "the queued EVT_TGT_TOO_CLOSE is drawn again after the pound's pop:
  GOAL_ATTACK_SM_GROUNDSHAKE's toggle is refused ..., ATTACK_FALLBACK next" and **"ATTACK_FALLBACK starts: 2.4 m from its target"** (the link walk found a way: route 2/4, the BACKSTEP at 1.84 m/s, 4.7 m off at 60.07 s), "ATTACK_FALLBACK over: its target is 8.0 m off, over 8.0 m (the too-close radius
  3.0 + 5)" at 61.87 s: the Supermutant has backed off and no pound follows until its target comes within 3 m again, as take03 after its walks. Whether a level's redraw finds a walk is the geometry's (the takes: 3 of about 12 cycles).
* **A pose cut short** ([above](#a-pose-cut-short); `BF_TEST_NPC_KNOCK`, the review's blocking case: before it, an NPC knocked down mid-pose kept the skill on for good, the pound goal busy and the lunge's goal at step 2 for ever).
  *The pound, a goal's* (`BF_TEST_GOTO=0,12,0,-1,0 BF_TEST_WALK=1 BF_TEST_NPC="0.5,supermutant@e23,enemy,fight,0,-3" BF_TEST_NPC_KNOCK=1,6.0`): the pound starts at 5.07 s (its clock), the knock throws it at 5.47 s, 0.40 s into
  the 1.97 s clip, before the burst at 0.97 s; the next step logs "the pose's clip is cut short ... the skill goes off", "skill off" at 5.53 s, the goal "over: its skill is off" at 5.60 s, **no burst** (the run's next
  04592c53 is the next pound's), and after the limp 0.7 s and the 1.5 s re-arm the next EVT_TGT_TOO_CLOSE draws a new pound at 7.13 s that runs its course (burst at 8.13 s, off at 9.13 s, the goal over) and so on every
  3.07 s. *The pound by hook* (`BF_TEST_NPC="0.5,supermutant@e23,enemy,dummy,0,3" BF_TEST_NPC_SKILL=1,2.0 BF_TEST_NPC_KNOCK=1,2.4`, a free camera 5.5 m to its side): the toggle at 1.40 s (its clock), the knock at 1.80 s,
  off at 1.87 s, no burst; the frames show the fists raised, the body thrown into the air, lying, rising and standing at its idle with no pose or flash left.
  *A hit reaction's cut, the pound* (the route a stun or a knock-down clip takes, `enemies::reaction_playing`; `BF_TEST_NPC="0.5,mp_tex,enemy,frozen,12,-4;0.5,mp_tex,enemy,frozen,-12,-4;0.5,mp_tex,enemy,frozen,18,-4;0.5,supermutant@e23,enemy,fight,0,-4" BF_TEST_NPC_HP=0.8,4,45
  BF_TEST_NPC_SKILL=4,1.75 BF_TEST_TRIGGER=1.6-2.2 BF_TEST_INSTANT_KILL=0 BF_DIFFICULTY=0 BF_ENEMY_LOG=1 BF_SKILL_LOG=1`: three frozen decoys make the Supermutant NPC 4, whose own random draw gives the reaction, its max HP 45 makes a hit of 24.7 "heavy"; Tex fires from 1.6 s): the pound
  toggled at 1.20 s (its clock), the hit at 1.33 s, and at 1.67 s the personality h_08cf55a2's event 15 drew **goal 63, STUN** (its goals [(65, 1), (63, 1), (86, 3)]: KNOCKDOWN, STUN, NOOP): the stun clip replaces the pose, "the pose's clip is cut short by a knock-down or a hit reaction:
  the skill goes off, its events never reached", "skill off" at 1.67 s, 0.47 s into the clip and before the burst (no 04592c53); the frames show the stagger. The draw is each NPC's own: with the toggle at 1.4 s (the hit at 1.73 s, the burst at 1.80 s) NPC 2 and NPC 4 drew STUN at 2.07 s,
  which cut the clip between its burst and its end (the skill off at 2.07 s instead of 2.80 s), and NPC 1 and NPC 3 drew NOOP (the 60% case: the pound ran its course).
  *The pound on a level* (the e23 recipe of the redraw bullet below with `BF_TEST_NPC_KNOCK=all,56.4`, which throws every NPC and level character down): the pound at 56.00 s is cut at 56.47 s ("the pose's clip is cut short ...", "skill off"), the goal is over at 56.53 s
  (its clock stood still through the limp), and the redraw runs: "the queued EVT_TGT_TOO_CLOSE is drawn again after the pound's pop ... ATTACK_FALLBACK next", "ATTACK_FALLBACK refused: no link walk of 7 m within 0.6 of its direction (me - target 4.92 m across ...)" (the knock threw it
  to another place), "no goal started: the queued event is dropped, the next pound waits for the next post": nothing hangs.
  *The lunge, a goal's* (`BF_TEST_GOTO=0,8,0,8 BF_TEST_NPC="0.5,molotov mutant@e23,enemy,fight,0,-2" BF_TEST_NPC_KNOCK=1,2.7`): the toggle at 1.93 s, 4.98 m off; the knock at 2.13 s, 0.20 s into the 0.73 s clip, before the burst at 0.70 s;
  off at 2.20 s, the bottle still in its hand, **no burst**; the limp lasts 0.7 s (the character's clock stands still meanwhile), the goal reads the cut when it is up, at 2.27 s ("its lunge was cut short, the skill is off, the bottle still in its hand: the goal starts again"),
  starts again 5.7 m from its target (the knock threw it 0.7 m back), sends the toggle at 4.95 m at 2.53 s, in the get-up's blend, and the second lunge runs its course (burst and "takes 350.0 of its own burst, dead" at 3.60 s: the clock
  ticks twice a frame while the body gets up, seen in the log: the get-up's blend steps the character a second time, play.rs, so that is 0.70 s of the clip). The frames: the lunge's
  leap, the body thrown with the pose's arms still up and the flame at its hand, lying crumpled, rising, then the second lunge's raised bottle and the fireball. **Unchanged against main** (0584b22; the pictures
  identical, 120 of 120 each): the squad slot's pound knocked down mid-clip (`BF_TEST_SQUAD_SLOT=0.3,me,mp_supermutant BF_TEST_SKILL=1.5 BF_TEST_KNOCK=1.9`: off at 2.00 s in both, no burst, the stamina bar the same: the cut's switch comes
  after that frame's drain, where main's `update` asked for the off) and the player's Molotov lunge knocked down mid-clip (the Mutant Horde, `BF_TEST_SKILL=1.0 BF_TEST_KNOCK=2.2` and a frozen enemy at 0.5 m: the first lunge cut at 1.93 s,
  holding again, the second lunge at 2.33 s bursting at 3.53 s, the same in both).
* **The level** (`BF_MAP=e23`): the F1 staging (`BF_TEST_WARP=25,me,-57.7,64.8,180`): the level's Molotov Mutants draw GOAL_ATTACK_MOLOTOV, walk the world points at the pace ramp, toggle at 4.89 m and burst (27.6 -> 0 HP), and the one at its home killed by an
  Ugly's Molotov bursts where it falls. The Supermutant (a spawn-trigger's copy with a brain, `BF_TRIGGER_FIRE=h_f8b26376,ENTER_DETECTOR,3`, Tex warped 2.4 m from its home at 55 s, `BF_NO_SQUAD=1`): the same pounds through `think` (the 85 post at 2.44 m, the toggle, the burst
  at its root node (35.57, 21.55, -19.61), Tex 30.0 HP, off at 1.97 s, the next pound 3.07 s later).
* **Unchanged against main** (0584b22, re-run on the final build of the cut-and-cadence round: the logs line for line but the wall-clock lines, the wording of the lunge's and the pound's events and the hash-ordered hardpoint lines, and the frames pixel for pixel: none of the 60 to 150 compared differs in any of them): the four squad skills switched on and off
  (`BF_CHARACTER=<tex|brutus|hawk|flint> BF_TEST_SKILL=1.5,4.0`: 90 frames each), the Squad Command menu's Toggle Ability on Hawk (`BF_TEST_FULL_SQUAD=1 BF_TEST_SQUAD_SKILL=hawk,1.0,3.0`, #333: the logs identical too), the Orbital Beam (`BF_TEST_GIVE_SKILL=9`), the Wrath of
  Garner given to Brutus (the logs identical), the player's Molotov lunge (the Mutant Horde, `BF_TEST_SKILL=1.0` and a frozen enemy at 3.5 m: only the log's wording of the lunge's events differs, the burst at the same frame, the HP and stamina lines the same) and Tex given the
  Molotov Mutant's skill (the stand-in clip and its numbers); and the NPC and level scenarios with no skill sent: a Filthy Mutant backing off (#383's recipe, 120 frames), a Red Hand, a Confed Marine (its Orbital Beam stepped and never toggled), Edward Kingman (his Berserker),
  an Ugly Mutant (150 - 240 frames) and the tutorial's first patrol (the level brains; against main e39e74e, which has #38's screen blur, two of its 60 frames, 270 and one more, differ by that blur's softening of the whole picture, and differ the same with the `damaged` `knows` clause switched off, so they are main's, not this branch's). **Differing by design**: the Supermutant's pound given to Tex (`BF_TEST_GIVE_SKILL=17`) and the squad slot's (`mp_supermutant`), one 15 fps frame later (the burst at 2.07 s of the press at 1.07, where it was 2.00),
  61 and 53 of 90 frames differing from the burst on.
* Unit tests (`cargo test`: 118 in the library, 460 in the demo; the pound's gate refusing the crouch transitions, a dodge and a jump, and the pound sparing its owner only for a squad member, among them): the skill's step by the type's flag for an NPC, the holder filled for an NPC only, the events delivered once at their times whether or not the type has the stamina update, the dead NPC's death hook once,
  the Molotov class's AI mode (the game's toggle, the burst, killed on its run) and its player design's events, the pound's events and the stand-in's numbers, the goals' numbers and the pound start's refusals, and the cut pose: an NPC pound
  (type flag off) and an NPC lunge switched off at a hit reaction's cut with their events dropped, the lunge's bottle kept before the burst and gone after it, no late burst, the class's `cut` for the player's design and the AI's, and the goal's
  `lunge_cut` reading at step 2 only. (The ragdoll's knock-down can't be built in a unit test; the demo runs above are its check.)

### Verified (#431)

(`bf_play --test` and `BF_MAP=e23` with `BF_MUTE=1 BF_BACKGROUND=1`, 15 and 30 fps captures, `BF_BRAIN_LOG` and `BF_GOAL_WATCH=0.1`; the branch against the build before the change (same frames) and against main's exe dfc969c, which had moved from the branch's base 9cedbb3
by #429's scope focus alone; the takes' numbers are the game seconds of the analyst's watch csvs (`todo/132-mutants/take*.watch.csv`), rows 0.2 s apart; take08's rows are 0.25 s of video time apart, and its mutants other than 832902d0, the second Molotov Mutant
among them (`0a820`, the notes' 8330a820), are read from its `a:83326580:80` column, the all-enemies scan.)

* **The ramp for a dash request, no throw** (the code is [above](#what-the-game-does); the demo's ramp is unchanged by this ticket): a mutant that has lived 2 s, the target 10.0 m off: the goal starts at 2.03 s, it walks from 2.1, runs from 3.1 and the toggle is sent at **4.96 m, 1.77 s** after the start;
  at **9.2 m** (take09's distance to the nearest of the squad: 4.2 m of travel to the toggle) **1.60 s**, where take09's goal-to-toggle is **1.52-1.71 s** (the goal's first row at 0.80 s, its toggle between the rows 2.17 and 2.37 s, 5 m from Hawk, the nearest of the squad, at about 2.32 s). (That match is the toggle time only: within 15 m of an enemy the game's notch is probably 0.17 s, [Not done](#not-done), so take09's DASH came about 1.0 s in
  after a 0.5 s back-step, where the demo walks a second and runs; the 1.0 s notch itself is checked by the starts beyond 15 m, take02's and take10's second runs and take08's second mutant.) The staging of the tester's measurements (an NPC spawned at 0.5 s with the goal
  starting in its first frame) toggles **2.00 s** after the start at 10 m and **3.57 s** at 20 m, because the NPC's record is a fresh brain's, a stand with its 0.3 s timer running ([staging trap 5](#test-hooks)), and it travelled 5.06 m to take09's 4.2: that was the "1.93 s against 1.6 s". The first second of the walk
  matches take02's first start (the game's, up to its throw at +1.0 s): speed at +0.2 / 0.4 / 0.6 / 0.8 / 1.0 s from the goal's first row (the goal began up to 0.19 s before it), take02 1.42 / 1.95 / 2.14 / 2.23 / 2.26 m/s, the demo 1.28 / 1.92 / 2.15 / 2.25 / 2.27.
* **The throw, then the run** (the e23 placement mutant put where take02's stood, 22.5 m from Tex, the group event at +1.0 s: the staging [above](#test-hooks)). Main: the throw (25.93-27.20 s) wrote `asked 1` each frame, the level fell to 1 (`pace 1 asked 1` from 27.0), and the attack restarted at 27.20 walked 1.2 s, ran from 28.53 and
  dashed from 29.53: **14.9 m of travel at 3.43 s after the restart (3.33 s after the first move), the toggle at 4.13 s**. The branch: `pace 2 asked 2` through the throw, **RUN in its first frames after the restart (27.40 s), DASH from 28.53 s** (1.3 s), **5 m at 1.23 s, 10 m at 2.03 s and 14.9 m at 2.63 s after the restart (2.60 s from the first
  move)**, the toggle at 3.40 s: take10's 14.9 m in 2.4 s from the first move, take02's 14.9 m in 2.6-2.76 s from its restart, RUN 0.8-1.2 s then DASH in both. The "about a second slow over 20 m" was 0.9 s in main and is 0.2 s now.
* **Unchanged**: the three no-throw NPC recipes (10 m and 20 m with a fresh NPC, 10 m with the warp-in): **0 of 120, 120 and 240 frames differ** from the build before the change, their logs line for line; the tutorial's first patrol (the plate's script, the walk past the camera, the fight; 300 frames) against main:
  0 differ, the same 38 behaviour lines. The e23 staging with the squad (`BF_TEST_WARP=25,me,-57.7,64.8,180`, 600 frames): its first behaviour difference against main is an Ugly Mutant's Frag throw at 31.27 s (`asked 3` for `asked 1`: the throw's pace record reaches every thrower), and 74 of the 600
  frames differ from the 526th on, by 0.002 of the picture's mean at most, in a 32 x 21 px patch.
* Unit tests (`cargo test`: 118 in the library, 469 in the demo): a walk (level 2, its timer out) held while the mode asked is 2 and then asked the dash is a run in the first frame and the dash 1.0 s later, where a stand asked drops it to 1 and the run starts from a walk (`routes::tests`); `goals::stand_unasked` keeps the mode asked and `stand` writes 1; the throw's update reports a turn only in the frames its facing test fails, none while it waits for the selection or after the use (`throw::tests`).

### Not done

* **GOAL_ATTACK_SHADOON_TOO_CLOSE (117)** is the pound's function (0x37440, 0x374b0) for the Shadoon's BOSS_SHADOON skill (class 18, `get_back` 0.93 s with the event at 0.60 s, 65 PSYCHIC within 5 m), which the demo
  doesn't have: one more arm in the family's three dispatch points and its own page, not built. Its entry draws 117 and the demo's draw says "not run by the demo".
* The Molotov Mutant's **shout** f937e583 between 5 and 20 m, the **throw before it** (EVT_TGT_IN_GROUP's THROW_GRENADE with the Molotov kit: #78, whose bottle the game's mutants carry five of in e23), the **loose bottle's second burst**
  (the grenade rules on its first contact, [the page](molotov-mutant.md)) and what **char+0xdc** is.
* **Two fast starts: probably the alert state's 0.17 s notch, not verified** (#431): take09's mutant (a fresh start, 9.2 m from the nearest of the squad) is at DASH about 1.0 s after its goal's first row (rows 0.2 s apart) and the toggle comes 1.52-1.71 s after it, and take08's
  first mutant (832902d0, INVESTIGATE then ATTACK_MOLOTOV, 15.2 m from Tex) goes from RUN to DASH in under 0.5 s, where the code's 1.0 s notch (FUN_00058670, [above](#what-the-game-does)) gives 2.0 s from a stand and a second from a run; take08's second mutant (29 m from Tex), take02's
  (19-21 m) and take10's (29-30 m) runs show the 1.0 s exactly. **The likely cause is FUN_00047730**, which the AI update runs for every brain with EDI = brain+0x770 (0x1b0f9 `lea edi, [esi + 0x770]; call 0x47730`, and 0x1a2fd in the off-update; a search for `+ 0x770]` misses its writes, which go
  through EDI, and this note's first version, saying only 0x2b7a6 and the snapshot restore wrote brain+0x770, missed them): its state 0 writes **1 when the brain's contact map (brain+0x358) holds a living enemy character (an entry of kind 1) with entry+0x80 bit 2**, which FUN_00054f90 sets within 15 m
  (else a score test, not read), and its states 1 and 2 hold until the map is empty (3 is GOAL_HIDE's, 0x2b7a6). FUN_00058670 reads brain+0x770 != 0 as its fast settings, **0.17 s a notch**, distances 2.7 / 4.0. So an AI with an enemy within 15 m would climb a notch in 0.17 s and one farther off a notch a
  second, which fits all five starts (take08's first mutant at 15.2 m from Tex, a squad member perhaps nearer). **Not verified**: no take read brain+0x770, and FUN_00054f90's second test and the timer at brain+0x784 aren't read. The demo has no such state (`routes::pace_ramp` takes the 0.17 s step for the
  squad's FOLLOW / WINGMAN only), so **a run that starts within 15 m of an enemy is slower in the demo than in the game**, and the 10 m recipes' toggle time coming within 0.1 s of take09's ([Verified (#431)](#verified-431)) is a back-step and a slower walk cancelling out: a ticket of its own (the state in
  `pace_ramp`, and its distances 2.7 / 4.0 m, which FUN_00058590 uses too). The other writers of the level and of the step override were searched and only lower or reset them (the feelers, the hard turn, the door step, the follow's states and the blocker lower the level; +0x24 is written 0.1 only by
  ATTACK_FALLBACK, 0x31899, and -1.0 by FUN_00058530 and FUN_00058590).
* **The demo's sense step posts EVT_TGT_IN_GROUP at the first sight**, the throw then starting before the attack goal: take02's and take10's group event came 0.8-1.0 s after ATTACK_MOLOTOV started (their throw goals at 1.78 and 1.79 s, the attack's first row at 0.80 and 1.0). The IN_GROUP timer (brain+0x168) is #386's
  (`play_throw.rs` `GROUP_EVERY`); what delays the game's first evaluation isn't read. `BF_TEST_AI_THROW` stages the footage's order.
* **A mutant killed on its run in take11** is flung clear of the cloud and cartwheels; the demo's stumbles in the fireball and lies down (the tester's comparison; the cause isn't looked into: the death's shoves are the ragdoll's, `ragdoll::death_shoves`, and
  the burst's own push on a body that falls where the bottle goes off).
* **Take04's 2.0 to 2.2 s pound cadence: a scripted GUTTERBALL interleave**, not the Supermutant's AI (the analyst's answer, todo/132-mutants answers-374 §1, §2.5): e23's level script pushes GOAL_ATTACK_SM_GUTTERBALL (115) over the running 116 and the goal machine
  restarts 116 from under it when it pops. The demo's pound cycle is take03's and take14's (3.0 s). **Since #428** the scripted goals run ([brain/scripted-goals.md](../brain/scripted-goals.md): e23's ai-triggers, GUTTERBALL with
  its Roller and `gutter_ball` overlay, the pound started again from under it: 2.00-2.14 s apart with GUTTERBALL pushed a second into each pound). What pushed it every pound in take04 is the plate's edge
  ([triggers/ai-triggers.md](../triggers/ai-triggers.md): its timers never disable it, and the Supermutant stood 6 mm outside h_e21b5696's corner; an inference), which the demo's detector doesn't reproduce.
* **The back-off after a pound is the level's geometry on a floor with no links**: on the test floor the redraw always drops the event (no links), where the game's 3 of about 12 cycles found a walk (see the demo bullet above). Not modelled: the toggle's pending-request refusal (char+0x748 bit 3) and the
  frame order that gives the pound's last frame or the crouch as the refusing MOTION (both refuse: the redraw strikes 116 on that pass).
* **Take04's Supermutant body glows green from the toggle to the burst** (the tester's observation); the demo has no such glow, the effect being the spawner's at 0.97 s. What makes the body glow (a material or light the skill or the clip drives) isn't looked into.
* The campaign's **Kingman** (his holder with the briefcase, its drop at death: FUN_0013da10, `todo/drafts/done/npc-skill-kingman.md`) and the **Confed allies' Orbital Beam** (nothing posts goal 127): a skill that is
  stepped now but that no goal toggles.
* **What the game does with a pose cut short** (a knock-down or a hit reaction mid-clip): not traced. The demo's switch off at the cut and the Molotov's restart are guesses ([above](#a-pose-cut-short)); the game's Molotov Mutant draws NOOP for every damage event,
  so only an outside shove (an Energy bolt's knock, a blast) could cut its lunge, and the Supermutant's pound only a heavy hit that draws its stun or knock-down (over 334.5 damage in 2.7 s, 40% of the draws), or the same shove; nothing in the footage shows either.
  The reaction route is seen in the demo too, [Verified](#verified-374) ("A pose cut short": a heavy hit stuns a pounding Supermutant).
