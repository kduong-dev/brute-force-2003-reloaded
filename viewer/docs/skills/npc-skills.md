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
0x13dc10, FUN_0013e410, 0x37070, FUN_000370b0, 0x37440, 0x374b0, 0x2c630), the analyst's answers (`todo/npc-skills/answer.md`
§3.1, §5; `todo/132-mutants/leads.md` §4, §6) and the takes of `todo/132-mutants` (take02 / 09 / 10 / 11: the Molotov
Mutant's run, lunge and burst; take03 / 04 / 14: the Supermutant's pounds).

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
* **GOAL_ATTACK_SM_GROUNDSHAKE** (start 0x37440, run 0x374b0): the start **refuses while the skill is on**, else sends the toggle and succeeds
  if the skill is then on; the run is busy while it is on and done once it is off. A start that refuses is struck out and the draw
  comes to ATTACK_FALLBACK (weight 0): the Supermutant backs off a target it can't pound at. The event stays queued while the goal runs,
  as the fallback's does (inferred from #383's reading of the goal machine, not seen for this goal).
* **The footage.** The Molotov Mutant ([the page](molotov-mutant.md)): take02 / take09 / take10 / take11. The Supermutant: take03 (it pounds at 4.15 s
  with Brutus 2.5 m from it, again 3.05 s later; backs off at 10.2, 14.2 and 42.2 s when the squad is within 3 m), take04 (a pound every ~2.2 s
  with Tex at 2.7 m, **each costing every squad member within range the same 29 HP** at 2.7, 3.9, 5.9 and 7.1 m: no falloff) and take14 (a live
  Brutus runs off; the Supermutant stays 7-8 m from Tex and pounds at that range: Tex is inside its 7.5 m).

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
  overlay's, so the class gives its own numbers (`SkillKind::stand_in_events`: the clip's 0.70 / 0.73 and 0.97 / 1.97 s). A knock-down or the death drops
  the clip and the events it hadn't reached. (Tex's and Hawk's toggle overlays keep their own timer, `Toggling::switch_at`, which is the same event read at the clip's start:
  the event path is for the whole-body motions of a toggle's return 2, `Toggling::pose`.) **This replaced the two classes' clocks** (#211's lunge and #212's pound counted the clip's times in their `update`): the
  player's Molotov lunge is frame for frame what it was (the burst at the 11th frame of 15 fps, the same HP and stamina; the unit and capture comparisons are
  under Verified), the pound's burst comes one 15 fps frame later than it did, **0.97 s after the toggle's frame, the clip's own event time**, where the clock had counted
  the toggle's own frame and fired 0.93 s after it.
* **The Molotov Mutant** ([its page](molotov-mutant.md)): for a character the AI plays the holder is filled as the character is made (`SkillKind::made`, the first frame
  it is stepped), so **the lit bottle with its flame is in the left hand from the start**; the toggle is the game's whole (`Toggle::Motion`: the gates, the skill on, the pose);
  it holds fire in no case and is never held back from acting; and **killed with the skill off it bursts where it falls** (`SkillKind::died`: the death hook, whatever the
  skill's state). The squad's slots keep the product owner's player design (the bottle lit by a press, put away by one).
* **A character the AI plays is held where it stands while the pose plays** (`enemies::hold`: the drive, its motion and its velocity dropped, the MOTION's h_f6a410e6
  skipping the stick's move; the footage's burst is 0.1 m from the toggle's place), and its AI callers don't put its aim up (`m.aim = !skills::holds_still(m)`: a body that follows the
  gun's aim turned with the pose's arms and spun). A hit reaction under way has no transition 45 and refuses the toggle (`enemies::reacting`).
* **GOAL_ATTACK_MOLOTOV** (`special_goals::molotov`, from `goals::fight`): the draw of EVT_ENEMY_SEEN gives the Molotov Mutant's personality goal 114, and the run is the game's:
  the route to the target by GOAL_PURSUE's start (`goals::pursue_start`: refused when the target is outside the home leash), planned afresh every 3 s or when none is left, walked at the
  dash (`goals::go` with `Move::held(DASH)`: the pace ramps up from a walk as for every goal), no fire, and at **5 m or under** (the squared distance between the position records over
  25) the toggle sent (`skills::send`); on, the goal is busy for good (it stands, fires nothing); off (the toggle refused), the goal fails and the run starts again. A start that
  refuses leaves it standing and firing as before, trying again after 3 s. The shout f937e583 is not said (the one run that logged the chatter gate had it refuse every call, and the
  NPCs' chatter is #36's).
* **GOAL_ATTACK_SM_GROUNDSHAKE** (`special_goals::pound_start`, from `fallback::take`): the Supermutant's EVT_TGT_TOO_CLOSE draw (a seen target within 3 m, #383) gives 116 first; its start sends
  the toggle if the skill is off and succeeds if it is then on, refuses while it is on, and a refusal is struck out so the draw comes to ATTACK_FALLBACK. The goal is busy while the skill
  is on (`fallback::Out::Special`: the character stands, fires nothing) and done once the clip's end event switched it off, when the attack goal is drawn again; the event stays queued meanwhile (no
  new post). The pound is [the page's](ground-pound.md).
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
  the MT 45 clip (1.97 s), the burst at 0.97 s at its root node and **30.0 HP** to Tex over the second (50 POWERBLADE x STANDARD 0.6; take04 measured 29 at every distance to 7.1 m), the skill off at 1.97 s, the goal over, the attack goal drawn
  again, and the next pound **3.07 s** after the first (the 1.5 s re-arm, set each time the distance test passes whether or not the 85 is posted, ran out at 3.0 s). take03's pounds are 3.05 s apart; take04's 2.0 - 2.2 s apart,
  which the demo doesn't reproduce (the footage's frozen squad may have been shoved out of the 3 m by the blast, the demo doesn't shove a living body: not read). The frames show the fists raised, the green burst with its white ring and the dust.
  Spawned within 3 m of its target at the map's start the NPC is asked its pound before its model and skill exist and falls back (staging: give it room).
* **The level** (`BF_MAP=e23`): the F1 staging (`BF_TEST_WARP=25,me,-57.7,64.8,180`): the level's Molotov Mutants draw GOAL_ATTACK_MOLOTOV, walk the world points at the pace ramp, toggle at 4.89 m and burst (27.6 -> 0 HP), and the one at its home killed by an
  Ugly's Molotov bursts where it falls. The Supermutant (a spawn-trigger's copy with a brain, `BF_TRIGGER_FIRE=h_f8b26376,ENTER_DETECTOR,3`, Tex warped 2.4 m from its home at 55 s, `BF_NO_SQUAD=1`): the same pounds through `think` (the 85 post at 2.44 m, the toggle, the burst
  at its root node (35.57, 21.55, -19.61), Tex 30.0 HP, off at 1.97 s, the next pound 3.07 s later).
* **Unchanged against main** (0584b22, the logs line for line but the wall-clock lines and the hash-ordered hardpoint lines, and the frames pixel for pixel: none of the 60 to 150 compared differs in any of them): the four squad skills switched on and off
  (`BF_CHARACTER=<tex|brutus|hawk|flint> BF_TEST_SKILL=1.5,4.0`: 90 frames each), the Squad Command menu's Toggle Ability on Hawk (`BF_TEST_FULL_SQUAD=1 BF_TEST_SQUAD_SKILL=hawk,1.0,3.0`, #333: the logs identical too), the Orbital Beam (`BF_TEST_GIVE_SKILL=9`), the Wrath of
  Garner given to Brutus (the logs identical), the player's Molotov lunge (the Mutant Horde, `BF_TEST_SKILL=1.0` and a frozen enemy at 3.5 m: only the log's wording of the lunge's events differs, the burst at the same frame, the HP and stamina lines the same) and Tex given the
  Molotov Mutant's skill (the stand-in clip and its numbers); and the NPC and level scenarios with no skill sent: a Filthy Mutant backing off (#383's recipe, 120 frames), a Red Hand, a Confed Marine (its Orbital Beam stepped and never toggled), Edward Kingman (his Berserker),
  an Ugly Mutant (150 - 240 frames) and the tutorial's first patrol (the level brains). **Differing by design**: the Supermutant's pound given to Tex (`BF_TEST_GIVE_SKILL=17`) and the squad slot's (`mp_supermutant`), one 15 fps frame later (the burst at 2.07 s of the press at 1.07, where it was 2.00),
  61 and 53 of 90 frames differing from the burst on.
* Unit tests (`cargo test`: 118 in the library, 455 in the demo): the skill's step by the type's flag for an NPC, the holder filled for an NPC only, the events delivered once at their times whether or not the type has the stamina update, the dead NPC's death hook once,
  the Molotov class's AI mode (the game's toggle, the burst, killed on its run) and its player design's events, the pound's events and the stand-in's numbers, the goals' numbers and the pound start's refusals.

### Not done

* **GOAL_ATTACK_SHADOON_TOO_CLOSE (117)** is the pound's function (0x37440, 0x374b0) for the Shadoon's BOSS_SHADOON skill (class 18, `get_back` 0.93 s with the event at 0.60 s, 65 PSYCHIC within 5 m), which the demo
  doesn't have: one more arm in the family's three dispatch points and its own page, not built. Its entry draws 117 and the demo's draw says "not run by the demo".
* The Molotov Mutant's **shout** f937e583 between 5 and 20 m, the **throw before it** (EVT_TGT_IN_GROUP's THROW_GRENADE with the Molotov kit: #78, whose bottle the game's mutants carry five of in e23), the **loose bottle's second burst**
  (the grenade rules on its first contact, [the page](molotov-mutant.md)) and what **char+0xdc** is.
* **The run-up's pace**: the demo's pace ramp (#344, `routes::pace_ramp`) climbs the goal's dash from a walk, a notch a second, so a mutant reaches the dash about 3 s after its goal starts, where take09's does 1.0 s after (take02's, with a
  throw in between, 3.6 s): the ramp isn't this ticket's. From 10 m the toggle comes 1.9 s after the goal starts in the demo, 1.6 s after in take09 (1.16 to 2.76 s).
* The pound's **2.2 s cadence of take04** (above) and the **EVT_TGT_TOO_CLOSE re-arm during a pound**: read as #383 has it; the footage's two takes disagree with each other (3.05 and 2.2 s).
* The campaign's **Kingman** (his holder with the briefcase, its drop at death: FUN_0013da10, `todo/drafts/done/npc-skill-kingman.md`) and the **Confed allies' Orbital Beam** (nothing posts goal 127): a skill that is
  stepped now but that no goal toggles.
* A character knocked down mid-skill: the pound's off is asked for (the demo's choice, play_ground_pound.rs); what the game does isn't traced.
