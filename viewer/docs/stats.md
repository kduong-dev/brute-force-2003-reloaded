# Stats: the player's counts (#214)

Reloaded counts the player's kills, deaths, shots fired, shots that hit, score and time played as
`default.xbe` counts them (`play_stats.rs`; the research is todo/214-stats-counting/leads.md, the
functions are in [code-map/stats.md](code-map/stats.md) and their areas' files). The [match score board](play/score-board.md) (#808) shows score, kills and
deaths during play. Other readers are SELECT PROFILE's panel (#745, done: each made
profile's stats are saved after every game and the panel shows them, [saves.md](saves.md) "Profile
stats"), a match's [results screen](play/results.md) (#217: its Accuracy column, the player's from
this record) and RECORDS (#216). Until RECORDS comes, `BF_STATS_LOG` is the readout of a game's own
(the product owner's call). The stats' **score** is not the **cash** the end
screen counts (#176, [campaign.md](campaign.md)):
the score moves by 1 per kill or death, with no award or difficulty step, and the two are kept apart.

## The record

The game keeps one stats object per player slot (slot+0x2c, made with the slot by FUN_0008b010): a
record of nine fields for the slot in all, and the same record for each character type the slot
played, keyed by the type's display name (type+0x120, `CharacterType::label`; an object type's
display name for a turret's bolt). Reloaded has one player, so one record (`Stats::slot`).

| Field | Attribute (default-playerstats) | What adds to it |
|---|---|---|
| 0 | `score` (h_ea106ff9) | +1 a kill of a hostile, -1 a kill of one's own side or oneself, -1 a death with no attacker |
| 1 | `kills` (h_ea1d0f05) | +1 a kill of anyone not of one's own side |
| 2 | `deaths` (h_fa91c6ae) | +1 the player's death |
| 3 | `shots-fired` (h_0ea1a88a) | +1 a round of the fire loop (a zero-delay burst once) |
| 4 | `shots-hit` (h_e5bfaea3) | +1 a character struck by a ray, a bolt or a missile's contact |
| 5 | `time-played` (h_ee09718f, seconds, a float) | the frame's time while the player controls a character |
| 6-8 | `dm-matches-won`, `sdm-rounds-won`, `sdm-matches-won` | a match's ([play/results.md](play/results.md) "Counters"): a round at a time, the matches at a limit, never a quit |

The derived values 9-15 (FUN_0008e620, which the screens and the log read): accuracy hits / fired,
professional kills / score, ironman kills / (kills + deaths), hitman 20 kills / fired, lethality 10
kills / hits, meatgrinder kills / (time / 30 s), clone bank deaths / (time / 100 s), each
min(x, 1) x 100 and 0 when its divisor is 0. Professional divides as the game does, so a negative
score makes it negative. An int field is written truncated toward 0 (FUN_0008e950's cvttss2si).

## Who counts

Only what the player's slot does (todo/214 leads §2.1): the slot that controls a character (0x8cf60),
or the slot the damage record carries (+0x1c: the shooter's at the shot, the throw or the swing). An
AI character has no slot, so its shots, hits and kills count for nobody, and an AI character's death
is nobody's death. Reloaded's record has the slot as `damage::Hit::slot` (and `chatter::Cause::slot`),
set where each hit is made from whether the player made it (`Hit::from_slot`): the controlled
character's rays, bolts and missiles, his grenades' blasts (a thrower under `OTHER`), gas and Energy
clouds, the Power Blade's and the Vengar charge's hits, his skills' effects (`EffectSpawn::slot`), a
barrel's break and its chain (`Breakable::killer_slot`, the object keeping its killer's slot as
FUN_00156e50 does), a bioreactive vaporise's carrier (FUN_001252b0 keeps the slot at +0x1ec) and the
turret he runs.

## Where each field is counted

| Field | The game | Reloaded |
|---|---|---|
| shots-fired | FUN_0022f690, called for each round by the fire loop FUN_0022f2a0 at 0x22f461: +1 when a slot controls the holder (0x22f707). A burst with no delay runs the per-round block once (0x22f3da), so a Bower shell and an MNR-7 pull are one shot. No grenade throw, melee swing, skill or turret runs this loop | `stats::fired` from play.rs `step_player`'s rounds, which count by the same rule (play_shots.rs `FireState::run`), for the controlled character |
| shots-hit, rays | FUN_00230860 (0x230c2b-0x230caf): each character the ray meets the first time, alive, not the shooter, the shooter in a slot; **no friend test** | play.rs `update_player`'s ray, play_bolts.rs `deal` for the pass-through rays: each pellet, each body a rail goes through, a friend too |
| shots-hit, bolts | FUN_00225440 (0x225965-0x2259d2): a living character that isn't a friend of the bolt's slot's team (0x3d2c0: the same team, not hostile to itself), the bolt carrying a slot (+0x6c, set at its launch) | play_bolts.rs `deal` (`stats::bolt_counts`); a turret's bolt keyed by the turret's type (`stats::turret_shot`) |
| shots-hit, missiles | 0x227b90 (0x227c12-0x227c69): a contact with a living character's body, not the shooter's, the shooter controlled by a slot at the contact; a direct hit only | play_missile.rs `go_off` |
| not counted | a blast's share (a missile's splash, a grenade, a barrel), melee, skills, damage areas: none reaches FUN_0008df50 | |
| kills, score, deaths | FUN_00125f40, from the CBT_DEAD handler FUN_00115f90 at 0x116028 (below) | `stats::died` from play.rs `take_hit`, the one path of every death (a vaporise's too), and `stats::death_counts` |
| time-played | FUN_0011caa0 (0x11cbb9-0x11cc23): += the frame's time while a slot controls the character; not on a turret (the slot's +0x10 is 0), not while the world is paused | `stats::pass` with `frame_dt` (0 while paused, under a menu or the level's warm-up), not while running a turret (`turret_control::connected`), not for a character not yet in the world (`Player::absent`) or the map editor's stand-in. Dead, the time goes on until the hand-over (the slot still points at the body: an inference, leads §2.5) |

## Kills, score and deaths (FUN_00125f40)

Read line by line (0x125f40-0x12631c, todo/214 leads §2.4). **Self** is the victim's slot equal to
the record's (both none too) or the victim the attacking character; **A** the attacker slot's
squad's team, **V** the victim's; the table is the team table 0x3ffd80 (`damage::hostile`).
* The attacker's part, when the record has the slot: not self, and A != V or A hostile to itself ->
  **kills +1**, and **score +1** when A is hostile to V; otherwise **score -1** (one's own side, or
  oneself). The key is the attacker object's type: the shooter's character type, a turret's for its
  bolt, none (the global record alone) for a record with no attacker object.
* The victim's part, when the slot controls the victim: **score -1** when the record has neither an
  attacker object nor a slot, then **deaths +1**, the victim's type key.

| What happened (a campaign, the player on team 0) | The player's counts |
|---|---|
| he kills an enemy (team 1, 7, 8) by any means: a shot, a grenade, a missile's splash, melee, a turret he runs | kills +1, score +1 |
| he kills a character of team 2 or 9 (not hostile, not his) | kills +1 |
| he kills an AI squad member (team 0) | score -1, no kill; nobody's death |
| he kills himself (his own grenade or missile) | score -1, deaths +1 |
| he dies of a fall, a liquid, a damage area or a trigger: no attacker and no slot | score -1, deaths +1 |
| an enemy or an AI squad member kills him | deaths +1 |
| an AI squad member kills an enemy | nothing for anyone |
| a deathmatch: he kills a rival (two of teams 3-6) | kills +1, score +1 |
| a turret's ray he runs kills an enemy (its record names no attacker, the slot set) | kills +1, score +1, the global record alone |

A deathmatch of slots (#853, play_slots.rs `Slots::credit`; [menu.md](menu.md#dm-score)) keeps a
score, kills and deaths for each of its slots by the same rules (`stats::death_counts`), its bots
each a slot of Reloaded's own (the game's AI has none): the record's slot is the attacking
character's, the victim's its own, and `Death::own_slot` says the two are one (for the player's own
record, both his). **Reloaded's one exception** (#884, #885): a Molotov Mutant's death by his own
Self-Destruct takes no point off in a deathmatch (`Death::own_burst`), and where one hostile mutant's
bursts while another is still in his lunge within 7 m, each one's is the other's kill
([molotov-mutant.md](skills/molotov-mutant.md#what-a-match-credits)). A bot that kills him counts kills +1 and score +1 to its slot, a teammate's kill
of one's own colour -1, and so on as the table, for every slot. The player's record here counts
what it always has.

## Per level, and the running totals

A slot lives for one world (a level load: a zone, a match, a restart; leads §3.2). At the world's
teardown (FUN_000d6b30 -> the player manager's 0x8cdf0) each slot's stats are folded into its
profile (S.vt+0x16c, 0x7d6e0): `coop-playerstats` in the campaign's mode, `dm-playerstats` in a
match, with "Saving..." for a second; none, and no word, for no profile, a built-in one or one named
DEFAULT or INVERTED (the string table's "Profile stats will not be saved for Default or Inverted
profiles.", h_ec01474d, is shown by no code); then the slot goes with its stats.

Reloaded, as the product owner decided: the record is **zero at each level's start**
(`stats::begin`, from play_flags.rs `begin_level`) and at its **end** (`stats::fold`, from play.rs
`end_play`, `OnExit(Playing)`: a zone change, a restart, a quit, a level switch) it is added to the
running total of its mode, `Stats::campaign` (a mission, the tutorial, a test session on a campaign
level) or `Stats::matches` (a deathmatch or squad deathmatch map), which stay in memory. The test
map (no level) is counted and logged but folded into neither. `fold` gives the world's record and its
mode to play_profile_stats.rs `after_game` (#745), which **adds it to the made profile in force's
file** and says "Saving...": never for DEFAULT and INVERTED, the test map or a test session
(`--test`, `--edit`, the EDITOR's: Reloaded's own rule), nor in a run without a saves folder
([saves.md](saves.md) "Profile stats").

## Reloaded's own

* **The hummer** (the game has none; the product owner's call): a run-over and a ram are the
  driver's, and carry the player's slot while the driver is the character he controls
  (play_vehicle_impacts.rs `players_drive`), so a run-over kill counts as his kill by his character's
  key, and the time at the wheel is time played. After a hand-over to a rider (#561) the AI left at
  the wheel runs over and rams for nobody, as its shots count for nobody.
* **The turret's key** is the type of the turret the player last fired a bolt from
  (`stats::turret_shot`): he runs one turret at a time.
* The counts reach `Stats` through a queue: each is noted where the game makes it, with who did
  it, and `stats::pass` (from play_flags.rs `deaths`, every frame after the characters' update, on
  every map) takes them, finds the keys and applies the rules. So no system was added and the
  schedule's order is main's to the system.

## Test hook

`BF_STATS_LOG=1` prints:
* the level's start: `stats: e34 starts, the campaign's (coop-playerstats): the player's record is zero`;
* each count as it's made: the field, +1 or -1, the record's new total, the character's entry, who
  did it to whom, and the game's site: `stats: t 3.27: shots-hit +1 -> 2 (Brutus 2): brutus strikes
  tex (NPC 1) (FUN_00230860 ray, 0x230c2b)`;
* a death that counts nothing (an AI's kill of an AI): `... kills ...: nothing counted (no player
  slot in the record or the victim)`;
* the killer as the record has it: a character by name; `the player's turret` for a record with his
  slot and no character (his turret's bolt, its ray, or an object it broke); `a turret` for an AI's
  turret's bolt; `nothing` for a record with neither (a fall, a liquid, a trigger, an AI's turret's
  ray);
* the level's end: the record (in all and per character, with the derived values) and the running
  total; then the save to the profile (#745): `stats: added to "PLAYER001"'s saved stats, the
  campaign's (coop-playerstats): the campaign's score -1, deaths 1, shots-fired 36, time-played
  32.066696 (2 characters); the matches' zeros (0 characters)`, or why there is none (`stats:
  "DEFAULT"'s stats not saved: DEFAULT is a built-in profile, whose stats the game never keeps
  (0x7d6e0)`, `... the run has no saves folder`, `... a test session's games are no profile's
  (Reloaded's own rule)`);
* a capture's run (`BF_CAPTURE_FRAMES`) ending on the map: the record so far, not folded.

## How it was checked

Unit tests (play_stats.rs): `the_death_rules` (each row of the table above, by `damage::hostile`),
`the_table_as_the_rules_read_it`, `the_derived_values` (the cap, the zero divisors, kills over a
negative score), `the_tally` (the add, the key 0, the fold, the clear),
`a_record_adds_as_the_game_writes` (the truncation), `the_field_names_are_the_files` (the nine names
hash to default-playerstats' ids), `a_bolts_friend_test`, `the_killer_named` (the log's killer, the
player's turret only with his slot); play_scenery.rs's kill and area tests keep the killer's slot;
play_vehicle_impacts.rs's `the_player_at_the_wheel` (the slot only with the controlled character at
the wheel: not an AI left there after a hand-over, nobody, or the map editor's stand-in).

Runs with `BF_MUTE=1 BF_BACKGROUND=1 BF_STATS_LOG=1 BF_COMBAT_LOG=1` and `BF_CAPTURE` at 15 fps (the
test map is `-- --test`; the recipes are the pages' named):

| What | Recipe | The log |
|---|---|---|
| a Bower 20 shell | `-- --test BF_CHARACTER=0 BF_NO_SQUAD=1 BF_TEST_GOTO=4.5,20,4.5,19.5 BF_TEST_NPC=0.5,tex,enemy,dummy,5.1,11.5 BF_TEST_WEAPON="Bower 20" BF_TEST_TRIGGER=3.0-3.08 BF_CAMERA_PITCH=-0.16 BF_TEST_INSTANT_KILL=0`, 90 frames | shots-fired 1, shots-hit 2 (the two pellets that strike Tex, [play/damage.md](play/damage.md)'s #115 shell), accuracy 100 (capped) |
| a Rail RVR through two | [play/ricochet-and-pass-through.md](play/ricochet-and-pass-through.md)'s two Shrikes in line, two shots | shots-fired 2, shots-hit 4 |
| a Rail RVR at a friend | the same with one friendly Shrike, one shot | 1 shot, 1 hit: a ray has no friend test |
| a Jax-iC bolt | [play/bolts.md](play/bolts.md)'s standing Shrike 25 m out, an enemy, then a friend | 1 shot and 1 hit at 2.53 s (the sweep 0.33 s after the shot); 1 shot and no hit (the friend was struck, x0.7 own side in the combat log) |
| a Sweeper V | [play/missiles-checks.md](play/missiles-checks.md)'s Brutus dummy 45 m out, his HP 3000; then a real one | 1 shot, 1 hit at the contact; then the hit, kills 1 and score 1 |
| a Therm Sweeper | the same | 1 shot: the split adds none. Its two children found no target and timed out, so no child's contact was made |
| a vaporise chain | Hawk's MNR-7 Bio ([play/rail-clvr-ion-beamer-and-mnr-7-bio.md](play/rail-clvr-ion-beamer-and-mnr-7-bio.md)'s recipe) at three dm Shrike Soldiers 2 m apart, instant kill on, `BF_BIO_LOG=1` | 1 shot (a pull of the 3-dart burst), 1 hit; the dart's kill vaporises the first (kills 1, score 1) and its carrier's blast 0.27 s later the other two (kills 3, score 3: the carrier keeps the slot) |
| a barrel | e34's radiation barrel by Tex (`-- --test BF_MAP=e34 BF_TEST_GOTO=-31.52,16.64,-31.52,16.64 BF_TEST_HIT=2.0 BF_TEST_HIT_BY=tex`) with a Soldier of 1 HP 1.5 m from Tex; then with no `BF_TEST_HIT_BY` | its area's kill is Tex's: kills 1, score 1 (the barrel keeps its killer's slot); broken by nobody, "nothing counted" |
| a Frag | a tap at two Brutus dummies 12 and 17 m ahead (`BF_TEST_GRENADE_TYPE=Frag BF_TEST_THROW=1.5,0.1`) | kills 2, score 2, no shot, no hit |
| the Power Blade | [skills/special-actions.md](skills/special-actions.md)'s Hits, a real Soldier | kills 1, score 1, no shot, no hit |
| a team kill | `-- --test BF_TEST_KILL=2` (Tex shoots Hawk) | 1 shot, no hit (a bolt at a friend), score -1; no kill and no death |
| a death with no attacker | `-- --test BF_TEST_DIE=1` | score -1, deaths 1 |
| a fall | `BF_MAP=e34 BF_TEST_GOTO=-83.39,-82.79,-83.39,-82.79 BF_TEST_FALL=40`, 150 | score -1, deaths 1, Tex's; Tex's time 6.07 s, to the hand-over, then Brutus's 5.40 s |
| the AI's kills | `BF_MAP=e34 BF_TEST_GOTO=-83.39,-82.79,-60,-79,27`, 450 | Hawk's kill of a Shrike Hound: "nothing counted"; the time 31.47 s and nothing else |
| a run-over | [play/vehicles.md](play/vehicles.md)'s #557 run-over on sdm_e10, 105 | kills 1, score 1 by Tex's key, the time on through the drive (8.47 s), in the matches' mode |
| a level's end | `-- --test BF_MAP=e34 BF_TEST_GOTO=-83.39,-82.79,-60,-79,27 BF_TEST_FIRE=1 BF_TEST_LEVEL=6,e05`, 180 | e34's record (10 shots, 6.13 s) printed and folded into the campaign's total, "not saved", then e05's from zero (76 shots by the run's end) |
| two level ends | the same with `BF_TEST_LEVEL="4,e05;3,tutorial"`, 240 | e34's 6 shots and 4.13 s, e05's 25 and 3.13 s, the running total after e05 31 shots and 7.27 s; the tutorial from zero |
| a turret | [play/turrets.md](play/turrets.md)'s e05 take-over (`BF_TEST_TURRET_TAKE=2.0,h_e6c32f56 BF_TEST_RT=3.0,1.0,1.5`), 120 | the time stops at 2.00 s, the take-over; the turret's fire is no shot |
| a turret's ray | m03_b's ray turret (the turrets page's player's session: `-- --test BF_MAP=m03_b BF_TEST_TURRET_TAKE=2.0,h_17ffb9f3 BF_TEST_RT=3.0,1.0,1.5`) with an enemy Shrike Soldier of 1 HP on its ray (`BF_TEST_NPC="0.3,shrike soldier@e34,enemy,dummy,209.09,-32.11,36" BF_TEST_NPC_HP=0.5,1,1`), 75 | the first ray kills him at 3.00: kills 1 and score 1 with no character's key, logged as "the player's turret kills Shrike Soldier (NPC 1)"; no shot, no hit (a turret's ray has no holder to count for); the time stops at 2.00 s |

**The schedule and the pictures are main's.** `BF_SCHEDULE_DUMP=1` on sdm_e34, grouped by schedule
(`grep ^SCHED log | sort -s -k2,2`): the same 745 lines as main's. With no `BF_STATS_LOG`,
`tools/capture_diff.py frames` against main's build: the tutorial (300 frames), sdm_e34's fire run
(`BF_TEST_GOTO=0,0,10,10 BF_TEST_FIRE=1`, 150) and e34's fight (`BF_TEST_GOTO=-83.39,-82.79,-60,-79,27
BF_TEST_FIRE=1`, 150): 0 differ in each. Both checks ran against main at bb9029a and again, with
#747 merged in, at f4ed30d. After the review's round (the hummer's driver rule, the log's killer, the
comments) the #557 run-over on sdm_e10 (105 frames, no `BF_STATS_LOG`) against f4ed30d's exe: 0
differ; the same run with `BF_STATS_LOG=1 BF_COMBAT_LOG=1` is frame for frame main's too (the hit at
4.73, its kill counted at the next frame's pass, 4.80).

## Not done, and guessed

* The match counters (fields 6-8) are [play/results.md](play/results.md)'s (#217). The profiles are
  #744's; the save to a profile, the DEFAULT / INVERTED rule and its "Saving..." are #745's ([saves.md](saves.md) "Profile stats").
* No footage: todo/214's shot list wasn't filmed, so the rules are the code's, not checked live
  (the live layout, a vaporise kill, the turret's key and time, the fold at a zone's end, what an
  explosion chain's kill credits).
* A level-placed Sentry (thrown by no one Reloaded names, `OTHER`) that kills the player counts as a
  death with an attacker (deaths +1, no -1): whether the game's record names one isn't read. An AI's
  grenade does name its thrower.
* The test hooks' own grenades (`BF_TEST_EXPLOSION` without `enemy`) count as the player's.
* **A chain with no attacker.** A barrel (any breakable) broken by an AI's grenade (its thrower is
  `OTHER`, so the object blast names no one) or by a turret's bolt or ray (the turret is no character)
  keeps no killer, so its blast's record has no attacker. A player such a chain kills with no slot on
  the record (an AI's grenade, an AI's turret) counts score -1 and deaths +1, as a death with no
  attacker, where the game's object keeps the attacker (FUN_00156e50's +0xd8: the thrower, the turret
  object) and would count deaths +1 alone. The player's own turret's chain keeps his slot: its kills
  are his with no key (the game's would key them by the turret), his death in it score -1 and deaths
  +1, as the game's.
* No run had a hand-over to a rider while the hummer ran someone over: the AI-at-the-wheel rule is
  checked by `the_player_at_the_wheel` only.
* No run had a turret's bolt strike a character (the e05 session's struck no one), so a turret's
  key (`stats::turret_shot`) wasn't seen in a log.
* The time while dead until the hand-over is an inference (leads §2.5).
* The map editor (Reloaded's own) wasn't run: whether time counts in its edit mode isn't checked, and
  a map with no level would fold nowhere, as the test map.
* A death dealt after the pass in its frame is logged at the next frame's time (its counts are the
  same).
