*Part of [brain/](README.md), the former page `brain.md`.*

## Sight and contacts

The brain's sensor (FUN_0004d140 with the fov test 0x3d300; the scan FUN_00044140; the contact
clock FUN_00054950; the target pick FUN_0004a780), each frame:

* **Seen**: a living hostile within its sight distance x 1.15 once it's a contact, or once the brain's
  alert state is set (FUN_000481c0) x the hostile's visibility (a stealthed Hawk's near 0); within the placement's
  `field-of-view` (h_1b2327a0) either way of the way it looks (its aim while it fires, else its
  facing); with the world's sight ray between the two characters clear ("The sight ray" below,
  #244). The sight distance is the
  type's `vision-range` (the Red Hand 75 m, the marines 80), or the placement's own `vision` when
  its h_11cddd9f says so (the sniper lesson's target: 10 m). The field of view: 60 degrees the Red
  Hand, 90 the marines. The gun's range plays no part in sight. (The game's field-of-view test,
  0x3d300, looks from the head node's place, char+0x3e8, along its matrix's Z column at the
  target's root node; the character's position and facing serve only one without a head node. Its
  reach test, FUN_0004d140, measures the owner's position record to the target's. The demo takes
  its own eye (1.6 m over the feet) and the target's hips, the root node's place the game looks at
  (since #244; it used a chest 1.1 m up), and looks along its aim or its facing: only the ray's
  ends are the game's.)
* **Hostile** means the team table's (0x3ffd80, `damage::hostile(theirs, mine)`: the candidate's row,
  my column, as the scan FUN_00044140 asks the candidate's sensor +0xc0 with my team; the table is
  symmetric) (#175). Not "another team": the squad
  (0) takes teams 1 (the Shrike), 7 and 8 and not a neutral (2), which is hostile to nobody but
  team 7; teams 3-6 are hostile to each other and not to their own, and 7 (PC_NO_TEAM) to itself, so two
  of team 7 see each other. e34's
  Shrike Hounds are neutral (team 2): the squad and they ignore each other. The same test holds for
  a shooter it's told of (`attacked`, EVT_SHOT_AT), the contacts kept (`Sensor::update`) and the aim
  helper's pick (BF_TEST_AIM_HOSTILE). The test map's NPCs use the same scan, so a neutral set to
  fight doesn't fire at the squad, nor the squad at it.
* **Contacts**: a new sighting becomes one; one unseen 15 s is forgotten, a dead or vanished one
  at once, a stealthed one (visibility 0.2 or under) at once, after the step's sightings as the
  scan's tail does (0x443f1): so a stealthed Hawk never keeps the 1.15 (#197).
* **The target** (#547; FUN_000377b0 at 0x37833 -> FUN_0004a860 -> FUN_0004a780 -> FUN_0004ab70,
  `play_brain.rs` `pick`): each step, but under the grenade throw, a dodge, a stun or a knock-down,
  the nearest contact seen once (its entry's bit 0) whose ray (bit 3) and muzzle line (bit 4) are
  both clear is taken (a squad type's brain: the most threatening one identified with both clear,
  0x49a70). With none, the target it had is kept unless the give-up drops it: its ray or muzzle line
  blocked, an EVT_ENEMY_SEEN queued, its own brain not in a cover goal, and FUN_0002e330 posting
  EVT_TGT_LOST_SIGHT (the ray blocked 3.75 s) or EVT_SHOT_BLOCKAGE (the muzzle line blocked as long,
  "The muzzle corridor" below), or the target unseen over 10 s. A new target has an EVT_ENEMY_SEEN
  posted about it (the attack goal's event: the running one ends and is drawn afresh); a target given
  up leaves the brain with none until a contact's lines clear ([alert-and-the-fight.md](alert-and-the-fight.md)).
  **The threat reads the targets in the brains' order** (#868): the x1.5 for a contact whose target is the brain
  asking (FUN_0004a3a0 through FUN_00049ca0) reads that contact's target as it stands when the brain runs, so the
  brains before it in the frame's loop have made this frame's pick and those after it not yet, as the game's brains
  run one after another, each its whole AI update (FUN_000d9770, the AI update at 0xd97b5; the pick inside it at
  0x37833). Each brain's sense step puts its pick in its profile at once (`brain::sense` -> `cover::retarget`).
  **Reloaded's own:** the loop's order, the squad list's (a deathmatch's bots by slot); the game's list is the order
  its brains were set up in (FUN_000de540 puts each at the end), not traced for these characters. Before #868 every
  brain read the targets from the frame's start, and two squad-type bots each between the other and a third swapped
  every frame in step (each took the other while the other's target was it, the third while it wasn't:
  [pair-table.md](pair-table.md)). GOAL_DEBUG1's take-cover test (FUN_00036970, `cover::outnumbered`: its target's
  threat against twice its own) reads the same list, so a contact that picked the brain earlier in the frame can tip
  its verdict to cover: three times in pair-table.md's 180 s runs, each with no cover point to be had, so the bot
  ran ATTACK_VARY as on main ([cover.md](cover.md), DEBUG1).
  Before #547 the demo took the nearest seen contact (one whose line wasn't blocked 3.75 s first) and
  always had a target while it knew one. **A departure**: the shooter a brain is told of (`attacked`) becomes a
  contact marked as seen once, so the pick takes it once its lines clear, wherever the brain faces; the game's
  EVT_DAMAGED case makes it a kind-1 contact (FUN_00039880 with 1, 0x3ea5c-0x3eaad) and sets no bit 0, so its
  non-squad pick passes the shooter over until the scan sees it. Kept so that the tutorial's shot in the back
  turns and fights as before #547 (#547's review).
  **A deathmatch bot's pick has a rule more** (#951, Reloaded's own): with no target, it takes whoever hurt it past a corner only once it
  has seen him for 0.4 s, and lets one it took as he hurt it go when a line to him is cut within as long ([bots.md](bots.md), "Whoever
  hurts it", "Till it has seen him").

**Identified, and the alert state** (#389, #434; [alert.md](alert.md)): a contact is **identified** (its entry's +0x80
bit 2, FUN_00054f90) at once within 15 m, and beyond it once its stealth less half the seconds it has been seen without a
break comes down to the brain's perception (a standing Tex 4.7 s for an enemy). **Reloaded's own** (#951): a deathmatch bot has
whoever hurts it identified at once, from any distance and in its sight or not ([bots.md](bots.md), "Whoever hurts it"). The brain's **alert state** (brain+0x770,
FUN_00047730) is 0 until a contact is identified, then 1 (2 while its attack check passed within 5 s), back to 0 when it
knows no contact. Once it is set the sight reach is x1.15 for every candidate, not only a known contact (FUN_000481c0,
`Sensor::engaged`), and the pace ramp takes its fast settings (#434). The first contact identified and seen posts
EVT_FIRST_ENEMY_KNOWN, once a life: the alert personality's GOAL_ALERT.

**The sight ray** (#244, #340; the world's pair table, FUN_00057a30 -> FUN_00057730 ->
FUN_0004cfd0; `play_brain.rs` `ray_point` and `line_of_sight`). The world casts it once for a pair
of characters, and a brain reads the result as bit 0 of the pair's entry (FUN_00043000; the radar's
FUN_000572a0 reads the same bit):

* **Its end points** are each character's FUN_0004cea0 point: for a character, where its "Bip01
  Head" node is (char+0x3e8, looked up by name at 0x12f95d, the name being the type's bone prefix,
  "Bip01" by default, and " Head": the demo looks up "Bip01 Head" only; the node's +0x38..+0x40,
  the three floats the aim capsule 0x121d00 reads for the head) in the pose it has now; a
  character with no head node gives its root node's place (the hips, vtable +0x40). So the ray runs
  from head to head, not from an eye to a chest, and a crouch lowers its end. A standing Red
  Hand's head node is 1.76-1.83 m over its feet (the sighting line of `BF_BRAIN_LOG`), Tex's 2.01
  (his camera pivots on the same bone: 1.985 at idle, [camera.md](../camera.md)). The demo's ray used
  to run from 1.6 m to 1.1 m over the feet.
* **The ray** runs from the first character's point along the line to the second's over the whole
  distance (FUN_000df6f0 -> FUN_000df0a0; two points within 0.01 m of each other are in sight
  with no ray; the length is 0.9 of it when either object is of class 0x18, the live grenades and
  mines by the code map, which no character is).
  The two characters are on its exclusion list.
* **What it meets** is the standard line-of-sight filter's (vtable 0x39cc18, which FUN_00057730
  builds with the kind mask 0x58 and FUN_0004cfd0 adds 0x150 to, 0x158, and the object-type mask
  0x415a1018): FUN_000df0a0 leaves out the PID kinds whose bit is set, 3, 4, 6 and 8
  (PROJECTILE, BLOCKER, HINTER, FLY_BLOCKER; with 4, 6 and 8 all set it doesn't walk the blockers'
  list at all) and the object types 3, 4, 12, 17, 19, 20, 22, 24 and 30 (characters, effects, items,
  grenades, liquids ...). It meets the terrain and the placed objects' collision, and **never the
  level's blockers and hinters, nor a character** (#340): an out-of-bounds wall or the band round a
  lava pit hides nobody from the AI. The Roller's sight line is the same filter with the mask 0x58
  ([grenades.md](../grenades/roller.md)); the demo's AI ray is the same function (`roller::clear`,
  `Arena::ray_shot`'s filter). take08's radar agrees: it shows the lava yard's terrorists, across
  the pit's hinter band, for seconds at a time while Tex stands in reach of them ("Verified", the
  lava yard).
* **Not modelled**: the pair table casts the ray only for the pairs due for it, five at most an
  update, each again after FUN_00057890's interval (1.5 s while neither of the two is alerted
  (brain+0x770), 0.53 s with one, 0.083 s when either has the other as its target (a target only shortens
  it: the test itself asks for none, so a calm pair's bits are renewed too), 5 s when one is dead
  or has no brain, 4 s when the flag in a brain's +0x794 object (+0xd) is set, 0.53 s for a pair that
  isn't two characters and 2.5 s for one with a turret; all but the 4 s x 1
  to 1.7 by a load figure of the world's (+0xc58), and a random fraction of n x 0.0867 s added for
  the nth pair of an update), and only while one of the two has the other in reach; the bit keeps
  its value between. **A deathmatch bot reads its pairs' bits on that schedule since #928**
  ([pair-table.md](pair-table.md): the pairs with a bot at one end, the soonest-entry rule and the cursor
  too). Every other brain casts it every frame for every
  candidate in reach and in its field of view, so a sighting can be up to a second or two sooner
  than the game's (the pair's first test too; #564). The game also casts a pair's ray at once when a
  contact is added by "ADD OBJ TO CONTACTS" (FUN_0004a860's tail) and in GOAL_ATTACK_COVER's update,
  which the bots' table doesn't model (the other brains cast every frame anyway).

**The muzzle corridor** (#244; the pair table's second bit; `play_brain.rs` `muzzle_line`,
`corridor`, `Sensor::lines`, `fire_gate`). Seeing a target isn't enough to shoot it: the attack
check (FUN_00024f80) refuses, in this order (the reason is written to brain+0x3b8): 1 no target,
2 no entry for it, 0 the skill's hold (Hawk's stealth), [the gun raised or kept raised,
FUN_00123ea0 at 0x2509c], **4 the entry's bit 4 clear (0x250a1)**, 5 no allow_combat, 6 the burst
pause (FUN_00024950), 7 no weapon, 9 not seen with a clear ray, 10 the lob hold, 11 the gun's
aim more than the goal's angle off. Reason 4 is a second bit of the pair's entry, beside the
ray's, that the demo didn't have:

* **The bit** is the pair table's muzzle bit (entry+0x14 bit 1 or 2: FUN_00057570 sets both
  after a clear ray, FUN_00057360 each; with the ray blocked they keep their old values).
  FUN_00043000 copies "my muzzle to this contact" into the contact entry's +0x80 bit 4 while the
  contact is in reach (clear out of it). FUN_00057360 (shooter, target): the shooter's ready
  timer (char+0x7dc) **over 4.0 is clear without a test** (the raise is under way: FUN_00123f60
  starts it at 4 + the type's in-time); no gun in hand is blocked; else **the corridor from the
  gun's muzzle 0** (FUN_00232180) **to the target's head node** (its +0x3e8's place, the sight
  ray's own end), and when that is blocked **to its hips** (vtable +0x40), clear when either is.
* **The corridor** is a plain world ray over the whole distance (FUN_0004cd10) with FUN_00056d20's
  filter: the sight ray's kinds 0x58 but the object-type mask **0x415a1010**, the sight ray's
  0x415a1018 with the characters' bit clear. So it meets the terrain, the placed objects'
  collision and **a third character** (anyone but the shooter and the target), and still not the
  blockers, hinters or projectiles.
* **What a third character is to it** (#923): its hit parts as they are posed, **whoever controls it**.
  The query walks the objects near the line (FUN_000df0a0) and asks each character for its own ray test (its
  vtable's +0x104, 0x1148f0): its bounding sphere first, then each hit part's body, against a line with no
  thickness. Neither reads who drives the character, so the player's in an AI member's line holds its fire as
  anyone else's does. Reloaded asks the same of the parts (`Seen::parts`; play_damage.rs `HeldParts`: every
  body's as its last step posed them, held for the frame, in the sphere of its model as it is posed, where the game
  keeps the one of the pose of its first use, FUN_00236670), **and** of the cylinder its shots hit (`ray_cylinder`,
  0.4 m radius, 1.9 m high), since a round stops on that on its way past the parts; the game's strikes the
  parts themselves. Until #923 it was the cylinder alone, and a line over its 1.9 m was clear through a head:
  Tex's reaches 2.23 m over his feet, the Shrike Heavy's 2.17 and Brutus's 1.97, his arms 1.45 m out. So Hawk,
  8 m behind Tex with her target up a slope, shot him in the neck: her line to its head went through his at
  2.12 m, the one to its hips, where her rounds go, through his chest at 1.94. A body lying down isn't met (the
  game's is: its test takes a ragdoll's bodies, char+0x7d8 & 3).
* **The muzzle's point** (#548; `play_reticle.rs` `muzzle`, `gun_muzzle`) is the gun in hand as it is
  drawn: the model's root where it is drawn (`damage::model_root`: the character's place raised by its
  height **and the model's lift**, `Player::lift_now`) times the hand bone's posed frame, the gun's mount and
  the muzzle hardpoint. It had left the lift out (the shots' root too, in the third person), where the head
  point (`head_point`) has had it: the game's muzzle and head are frames of the same drawn model's scene
  nodes (FUN_0022e780 composes the muzzle part's node frame with its hardpoint; FUN_00057360 reads the head
  node's +0x38..+0x40, 0x57470), so what lifts the model lifts both. The lift is the demo's solution for the
  soles on the floor (`sole_lift` for the stance, `clip_lift` for a crouch clip, mixed by the layers'
  weights) and it is **the game's own number** to a few millimetres for a standing character: the clip's
  `root-height` (FUN_0023d4f0 puts the root node there over the feet) is 0.931 m on the Ugly's idle against
  the demo's pelvis 0.933 m over its soles (GROUND 1.05 m + its -0.117 m), 1.119 on a Red Hand's against 1.122
  (+0.072), Tex's 1.190 against 1.218 (+0.168); the crouch clips are measured in
  [squad/standing-on-the-floor-and-scopes.md](../squad/standing-on-the-floor-and-scopes.md) (`BF_LIFT_LOG`).
  **So the lift is not always up**: an Ugly's lowered gun is 0.117 m lower than before (0.78 m over its feet
  became 0.66 m), a Filthy Mutant's 0.109, a Red Hand's 0.072 higher (1.20 m became 1.27 m).
  **The game's own height, read live (#548)** (`todo/548-muzzle-lift/notes.md`, retail e23, xemu-previous 0.8.122,
  `[gun+0x22c].y - [char+0x458].y` at 10 Hz, thousands of samples): the ledge Ugly's calm standing lowered gun
  (motion 19, the pistol hanging, ready timer 0.00) is **0.65 m over its feet** (median 0.64-0.66, sway 0.52-0.84), the
  demo's 0.66 m with the lift, so the lift is right and 0.78 m was too high. Crouched with the gun down it holds
  0.50-0.95 m (median 0.75, about 1.0 m ahead of the feet); gun up standing (timer 3.96-4.0) 1.11-1.28 m (1.40-1.46
  for 0.3 s after the raise); the idle's look-around gesture 1.26-1.52 m, then up to 1.94 m. **The game's Ugly does not
  take Tex from the hanging pose either**: at take01's places the recorded take never picked in 26 s (the contact's
  "own muzzle line clear" bit, +0x80 bit 4, stayed 0) and 2 of 7 headless runs never picked in 15 s; the bit flipped 0 -> 1
  only when an idle variant (GOAL_IDLE_VARY: the look-around, the crouch, the stand-up) put the muzzle over 1.0 m or a
  metre ahead of the feet (11 of 11 flips, a correlation, not a controlled test: the cache is rewritten every update, so the muzzle was not forced), and the pick came in the same 0.1 s sample or 0.1-0.2 s later in 10 of the 11 (take02's 0.94 s later). At e23_vary's
  place the game's Ugly takes Tex 7 of 7 (take02 and six headless runs, first picks 1.35 to 24.84 s, each after such a flip bar run 6, which walked off the ledge and flipped on the way down with the muzzle at 0.41-0.81 m). So the demo's
  take01 never-pick is the game's too (#548's re-recording of take01, not #385's, whose Ugly picked at 2.814 gt); **what the demo lacks is the idle variants** (its Ugly hangs the gun for good),
  not a taller carry height: a follow-up. Other poses read: a Shrike Heavy's idle 0.85-1.09 m (mean 0.93), a soldier's
  rifle across the body 1.0-1.13 m or hanging 0.34-0.50 m (e34, spawned and blinded, one run each: low confidence).
  What cuts the demo's line at 0.66 m is a placed object's collision 2.5 m ahead (the corridor clears from about 0.77 m;
  [verified.md](verified.md) "#548"), which fits the game's Ugly not picking from 0.65 m either (the game's collision
  at that place was not read: that is a reading, not a measurement).
  The `sees ... a contact` log line's "its muzzle X m" is this point over the feet.
* **In the demo** each AI, every frame, tests the corridor to each contact in reach whose ray is
  clear, whichever way it faces (since #547; the pair table's test needs no field of view: the ray
  is cast for a contact in reach outside it too, `Sensor::lines`), and keeps the pair's last value
  for the others (`Contact::pair`); the entry's bit is the pair's while the contact is in reach
  (`line`). A deathmatch bot tests none: its bits are its pair entries' in the world's pair table,
  renewed at the pairs' tests (#928, [pair-table.md](pair-table.md)).
  `fire_gate` (play.rs `update_player`, after the skill's hold and before the command mode's
  allow_combat) leaves a blocked bit nothing to fire at: the AI turns to the target with the gun up
  (`hold_up`: raised, or kept raised, before the bit is read, so no raise is needed when the corridor
  clears; until #569 the first round still waited `ai_fire`'s 0.2-0.8 s delay, which the game hasn't: since then the burst
  gate decides, [burst-gate.md](burst-gate.md)) and
  holds fire. A brain's target pick reads the bit too since #547 (FUN_0004ab70's scorers take a
  contact only with it set); the squad's AI (`glance`) and the sighting log keep their target
  unfiltered.
* **Where the gun of a refused target points** (#923; `gun_stays`, `Player::ai_held`): at that target still, while the
  goal keeps the gun up and looks within the check's 25 degrees of it. In the game the refusal leaves the character
  its old aim point (0x250a1-0x250c2), so its gun stays there for 0.2 s (char+0x594, FUN_0011afa0 at 0x11b0ff) and then
  sinks to the way the character looks, 8.6 degrees down for an AI that moves (-0.15 rad, 0x1b43f); ATTACK_COVER's
  update puts it back on the target before each check (0x30210). It never rises, so a line that somebody's shoulders
  block stays blocked until one of the two moves. **Reloaded's own** is leaving it on the target past the 0.2 s: the spine here takes
  an aim in one frame, where the game's arm turns 0.31 of what is left in each (FUN_00266bf0), so a gun that sank
  would be back up in the frame it fires, the line tested from one place and the round gone from another. That
  was the fault here until #923, the other way up: a refused gun went to the ray through a follow camera's crosshair, which passes
  5 degrees over an AI's target, so its muzzle rose (Hawk's by 7.7 cm), read a clear line from there the next frame,
  and the round left from the aimed pose into whoever stood in it, each time the gun was ready. (A gun refused for
  another reason, no leave to fire or a pause, still goes to that ray: "The gun's pose in a pause",
  [burst-gate.md](burst-gate.md).)
* **A round can still strike the one in between**, as the game's can (#923): the corridor is clear when **either** of its
  lines is, and the round goes at the hips whichever it was (0x25391). With Tex lower than his member's target on a slope, the line to
  its head passes beside his head while the one to its hips goes through his back. The game's answer is the
  shooter's own, EVT_SHOT_BLOCKED_BY_FRIEND ([alert-and-the-fight.md](alert-and-the-fight.md)), which the squad here doesn't have yet
  ([not-done.md](not-done.md)).
* **What it changes in practice**: with the gun up the muzzle is at about head height, so the
  corridor to the head is the sight ray's twin and is rarely cut once the target is seen. Reason 4
  holds fire mainly for **a third character in the line** (a friend, a dummy, the controlled
  character), for a gun not yet up (a patrol's walk carries it low, 1.06 m on the first patrol's
  leader at its sighting: both corridors blocked until the raise starts), and for a frame now and
  then. It does not stop the rounds that strike the terrain on the way to a target's hips with
  its head in view (the first patrol at take07's spot, under "Verified").
* **EVT_SHOT_BLOCKAGE** (FUN_0002e330, called from the target pick FUN_0004a780 in the goals
  ATTACK 7, VARY 8, GUARD 14, MOVE_STRAFE 51 and DEBUG1 120 only): the entry's +0x38, how long the
  bit has been clear in a row (FUN_00054950), over T = 3.75 s, with the ray blocked no longer than
  T (else it is EVT_TGT_LOST_SIGHT, 7) and the target not raising its own gun (FUN_00054920: its
  timer 4.0 or under), posts EVT_SHOT_BLOCKAGE (0x21), and the target pick gives the target up. The pick's
  call to it is made only while the brain's event heap holds an EVT_ENEMY_SEEN (FUN_00023110 with the id 4, 0x4a7fb-0x4a80f);
  the give-up deletes that event about the target (FUN_0003d920) and the re-pick (FUN_0004ab70) takes a
  contact only with its ray and muzzle bits set, so the next post needs a fresh EVT_ENEMY_SEEN, which the
  pick posts once it has a contact again: one post per spell ([vary.md](vary.md) "REPOSITION can loop").
  `default`'s draw for it (the first patrol's h_e176c6ce and the lava yard's h_eed3a76a inherit
  it) is REPOSITION_LOS_TO_TGT (110, weight 1), GOAL_PURSUE (weight 0). Of the demo's goals, the attack goals
  with nothing over them, the stuck handling's ATTACK_GUARD and a turret's ATTACK_GUARD (14 too, #540) are
  among those five; a call's INVESTIGATE or USER9's INVESTIGATE_GUARD (11 and 13), the scripted goals, ALERT,
  HIDE, the throw, the walk home, the fallback and a goal pushed over the attack goal aren't
  (`Goals::loses_sight`, #547's review). A brain's pick does as the
  game's since #547 (`pick`, `lost_event`, `Goals::loses_sight`): the give-up drops the target and the
  EVT_ENEMY_SEEN about it, and the event's goal is drawn (`goals::draw_lost`; a brain in a cover goal
  keeps its target, the give-up not being asked, FUN_0002e2e0 on its own brain at 0x4a7c3); a test map
  NPC (`glance`) passes over a target whose line is blocked that long in those goals, its stand-in, and
  the squad's AI, which has no attack goal, keeps its own. The goal drawn: since #385's third
  round GOAL_REPOSITION_LOS_TO_TGT first (a step to the first link of its own point that has a clear
  line to the target, over 1.5 m off, then the attack goal drawn again: [vary.md](vary.md)), and
  GOAL_PURSUE when no link has, which ends at once while a contact is in sight (0x2c886), so nothing
  walks, and the AI holds fire facing the target until the corridor clears. **The pick tests the sight
  ray, not this corridor** (FUN_0002a110 asks FUN_0004cbc0: the ray from the point at the hips' height to
  the target's hips, characters left out), so the point it takes can still have the muzzle line cut, and
  the approach the attack goal then starts walks the character back to its stop (26.25 m): a loop of posts
  and repositions that the game's code goes round too wherever the line clears now and then (its pick must
  take the contact back, and so post the EVT_ENEMY_SEEN that draws the attack goal, before it comes again;
  #452, e34's Heavies: "REPOSITION can loop" in [vary.md](vary.md); since #547 the demo goes round it only
  there too, and a point whose line never clears holds the character with no target). (#244's plate staging:
  the second terrorist's post at 32.7 s now steps it 8.6 m to h_f748ef1b in 2.7 s, after which its
  attack goal is drawn again: DEBUG1's ATTACK_VARY, its approach to 26 m.) A brain in DEBUG1's cover half,
  or in ATTACK_COVER, posts nothing and keeps its target (FUN_0004a780 asks FUN_0002e2e0 of its own brain
  first, 0x4a7c3). **T is 1.5 s when the
  *target's* brain is in a dodge, stun, knock-down or cover-attack goal** (FUN_0002e2e0 reads the
  contact's brain, 0x2e35d-0x2e365, not the shooter's), for both of the function's clocks, the
  ray's (EVT_TGT_LOST_SIGHT) and the muzzle line's: the demo applies it where the target's goal is
  known, a level character's brain in ATTACK_COVER or DEBUG1's cover half, stunned, knocked down
  or dodging (`brain::quick`, `Seen::quick`; the squad's and a player's
  characters are 3.75 s: their dodges and falls aren't brain goals here).
* **Logs**: `BF_BRAIN_LOG` (and `BF_SIGHT_LOG` for the squad and the NPCs) print `muzzle corridor
  to <who>: head clear, hips not tested` / `head blocked, hips blocked: the attack check refuses
  it, reason 4` / `the gun is still rising: taken as clear` each time the result for a contact
  changes (the hips' corridor is tested with the log on even when the head's is clear, to show
  both); the brain log also prints the `EVT_SHOT_BLOCKAGE` post, and its `sees ... a contact`
  line the ends of the sight ray, the target's hips and the gun's muzzle in metres over the feet
  ("its sight ray runs from 1.82 m to 2.01 m over their feet, their hips 1.19 m, its muzzle
  1.06 m", the first patrol's leader at its sighting, its gun still down: the corridor starts at
  the muzzle and ends at the head or the hips).
* **Not modelled but for the deathmatch bots** (#928, [pair-table.md](pair-table.md), where the bots' swaps
  fell from 341 to 52 in mp1's 60 s): the pair table renews the bits every 0.083 s x 1 to 1.7 with a target (0.53 s
  alerted, 1.5 s neither, FUN_00057890), so the game's bit trails the geometry by about 0.1 to
  0.15 s with a target, and the raise shows through it (clear while the gun rises, renewed at the
  next retest after). Every brain but a bot's reads it every frame, and the target pick with it (#547): a contact
  is taken on a single clear frame of its lines where the game's pick takes it at its pair's next
  test (0.53 s apart for one that isn't the target), so with several contacts in sight at a similar
  distance the demo's target switches more often, and each switch draws the attack goal afresh, as
  the game's post does (FUN_0004a860, 0x4aaff-0x4ab2d): in the AI sweep's e05 open-ground case (60 s) the
  brains switched 62 times, 19 of them under 0.5 s after the brain's last switch, and in e23's throw
  staging with the squad on (50 s) 55 times, 26 under 0.5 s (main before #547: 11 and 6, without the
  redraw). The bots' table spaces theirs as the game's are (#928); the other brains wait for #564.

**Turret contacts, kind 5** (#540; `play_turret_contacts.rs` `sense`, kept in `Sensor::turrets` beside the
characters; [play/turrets.md](../play/turrets.md) "Turrets 8" has the rest). The contact map holds more than
characters: an entry's kind (+0x64) is, by FUN_00039880's callers, 1 a character (the scan, EVT_DAMAGED), 4 a
class-0x18 object (FUN_00043210), 6 the target pick's (FUN_0004a860) and **5 a turret** (FUN_000435f0). After its
scan, the sense step walks the world's turret list (FUN_00044030, the list at world+0x88 that a turret joins as it
enters the world) and, for each turret:

* not hostile by the team table (a team of -1 is hostile to nobody): a contact of it is forgotten (FUN_0003eee0) and
  the events about it dropped (FUN_0003d8e0);
* hostile and **under 50 m** (FUN_000435f0: the squared distance from the character's root node to the turret's
  placement origin against 2500, 0x3a5348): it becomes a contact (FUN_00039880 with kind 5) when the pair table's
  sight ray for the two is clear, a ray from the character's head to the turret's muzzle 0 that the turret's own pair
  entries carry (play_turret_ai.rs, [play/turrets.md](../play/turrets.md) "Turrets 6"); then its perception record
  (FUN_00043000 with kind 5) reads the same reach (x 1.15, a contact), field of view, ray bit and muzzle bit as a
  character's, the muzzle bit being the character's corridor to the turret's bounding sphere's centre (FUN_00057360
  with a target that isn't a character). **With the ray bit** allow_combat is set with no timer and EVT_TURRET (95)
  is posted (one at a time): no field of view in that test;
* 50 m or more: nothing for a squad brain (another brain's +0x794 record is woken, FUN_00055390: not modelled).

Its entry runs the contact clock (FUN_00054950: unseen 15 s, a living turret's entry goes) and goes at once when the
turret leaves the world. **A kind-5 entry with its ray bit counts as an enemy known** (FUN_000447b0 clears brain+0x3c4
bit 7 for it as for a seen character: the free function `brain::knows_enemy`, which a level character's damage path
reads, play_enemies.rs `damaged`: hit with such a turret its only contact, it posts EVT_DAMAGE_LIGHT or _HEAVY, not
EVT_DAMAGED_NO_ENEMIES; and the rest of its hit handling, `brain::attacked`), and the alert state's 1 and 2 don't drop
to 0 while one is held (FUN_00047730 counts the whole map: `Sensor::alert_step`); it doesn't raise the state from 0,
which needs an identified character. The target pick (FUN_0004ab70, FUN_0004ad00) hands over kind-1 entries only: a turret is fired at
only through the goal EVT_TURRET draws. `BF_BRAIN_LOG` (and `BF_SIGHT_LOG`) print the contact made, its bits as they
change, the post and the contact forgotten (play/turrets.md "Turrets 8": its hooks and logs).

**The driver of the player's hummer** (#558; `play_vehicle_ai.rs`, [play/vehicles.md](../play/vehicles.md#vehicles-6-the-ai-and-a-driven-hummer-558)
"Vehicles 6" has the rest). The game has no drivable hummer and no contact kind for a vehicle, so this is **the demo's own**, made of
the game's rules for a character: the driver stays a kind-1 contact, keyed by his `Who`, and only where he is seen changes. While a ride
runs, the body parked in it (beside the hummer, where nobody sees it) is seen at an invented seat inside the hull, on
the driver's side at the doors, its hips 1.15 m and its head 1.8 m over the model's origin (`seat_of`, `sight_list`), and is a target
there; the attack goals' list of characters has his head and hips there too (play_follow.rs `Lead::of`: the cover's flank test and
ATTACK_VARY's line). The scan, the identification, the sight ray, the muzzle corridor, the attack check, the target pick, the broadcast
and the forgetting run on it unchanged. What isn't the seat's is the parked body's: **the identification reads the parked body's
stealth** (`Seen::stealth`, `brain::stealth`: the type's, the posture's and the flag of the world point under the body, beside the
hummer), and its visibility (`skills::visibility`), and the goals walk to and measure from the body's place (`Lead::at`). **The game's
part** is why the rays to him pass the hummer: the pair table's ray has the objects of both its ends on its exclusion list
(FUN_0004cfd0), which the world's ray query skips (FUN_000df0a0), and the driver's end is his hummer, so a ray that ends at the seat's
head or hips (within 0.1 m, `SEAT_END`: the sight ray, the muzzle's corridors and the flank test end there, ATTACK_VARY's line 0.05 m
past the hips) leaves out the hummer and its cargo (`line_of_sight` and `corridor` through `world_clear`; `Arena::ray_shot_past`): he is
seen through it. Any other ray meets the hummer as before, though its end be inside the hull's box: the corridor from a muzzle over
the bonnet or against a door to an enemy across the hummer is blocked by it (#558's review: the first build took any end inside the
box, and 0.05 m round it, for the driver's, which would have let such a ray through). **The demo's part**: the seat, and that the
shots, aimed at the seat's hips, pass the hummer as the rays do and hit him there ([since 2027-01-01](../play/vehicles.md#vehicles-whoever-is-at-the-controls-can-be-hurt); they met the
hull until then, and the driver took nothing, #649), while nothing meets the parked body. When he gets out the seat is
cleared that frame and the same contact goes on with the body where it stands. Squad riders (#561) are seats of their own, seen the
same way. The turrets' AI finds a driver in his seat too since 2027-01-01, as it finds a rider; it left him alone until then (#554).

The sensor is `play_brain.rs`'s `Sensor` (`Player::sensor`: its sight distance, field of view
and contacts), and the squad's AI and the test map's NPCs, which have no brain, see by it too
(#197, `glance`): the same reach, 1.15, field of view (the placement's, else the type's
`half-fov`: 90 degrees for the squad) and ray; their contacts are forgotten as the brain's
(unseen 15 s, gone, or stealthed to 0.2), and they fire at the nearest contact they see within
the gun's reach. One that hits them becomes a contact at any range when it's over 0.1 visible
(EVT_DAMAGED's registration, 0x3ea02; a near miss tells them nothing), and with nothing to fire
at they turn to the last place of the nearest contact seen in the last 3.75 s (the target's
EVT_TGT_LOST_SIGHT time), gun up, as a brain turns to its target's: so a squadmate shot from
behind, outside his 90 degrees, turns and fires back, and one whose enemy steps behind cover
keeps facing where it went.

The squad tells each other of its targets (FUN_00045090 after every sense step, FUN_00045250:
EVT_ENEMY_BROADCAST, 39): a member holding a target (a brainless one's, a following brain's,
the controlled character's nearest hostile in sight) tells every other living member at once
and then every 2 s while it holds it (a look every 1 s without one). The wingmen's personality
maps it to GOAL_WINGMAN_PURSUE and the quick goal "ADD OBJ TO CONTACTS": the demo makes it a
contact of each (its last place renewed), so they turn to it and fire once they see it
(`broadcast`; the pursuit is #26's). A wingman that knows no enemy and is hit gets
EVT_DAMAGED_NO_ENEMIES, GOAL_INVESTIGATE_GUARD in its personality, which registers no one: the
demo's registering and turning to the shooter stands in for that goal. With `sqbehind`'s
staging (a Shrike behind Brutus's left on the test map, out of the squad's 90 degrees) Brutus is
hit at 6.27 s and turns, Flint and Hawk are told at 6.40 and see it at 6.53 and 6.93: 24, 8 and
23 shots (main, which saw all round: 29, 9, 24).

(`BF_SIGHT_LOG=1` still logs a brain finding or losing its target, as the squad's; for the squad
and the NPCs it also logs each contact found and forgotten.)
