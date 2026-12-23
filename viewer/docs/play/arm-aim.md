*Part of [play/](README.md).*

### The arm that aims: the Shadoon (#952)

`play_arm_aim.rs`: the Shadoon brings his hand onto the crosshair with his right arm alone, swung from
the shoulder as one stiff piece. His spine and head stay as the clip has them, and his feet as the view
has them. The game aims every character this way. Reloaded turns the spine bones that carry the trigger
arm instead (play.rs `step_player`), which takes a few degrees for a gun already held ready. The
Shadoon's hands hang at his sides: his stand plays the same clip with the gun down and up. So the spine
folded his chest 45 degrees back and his head about 60 to bring the hanging hand up, and his feet turned
up to 108 degrees off the aim to point its yaw.

Written from the code and the data ([code map](../code-map/characters-and-motion.md): FUN_0011e3f0,
FUN_0011e9d0, FUN_00232290, FUN_00266bf0, FUN_00280180, FUN_00119fa0; `todo/952-shadoon-attack/leads.md`).
**No footage shows him firing**, so how he looks rests on those alone.

* **Who** (`one_clip_stand`, Reloaded's own gate): the types whose default stand names the same clip in
  its script and its ready-script. Of the 22 motion sets only `ms_shadoon` does (`idle_cautious` twice):
  the deathmatch's Shadoon h_f1dead6f, the squad deathmatch's h_fcc10a43 and m07_c's h_1eabe1bd and
  h_e904cfa4, played or driven by the AI. An arm aim for everyone is a ticket of its own: a two-handed gun
  needs the left hand's reach to its grip, and the first-person view, the hummer's seats and the second
  gun's arm are posed round the spine's aim. `Loaded::arm_aim` is where it would widen.
* **All his gaits.** The arm aims standing, walking, running and stepping aside, as in the game. This
  replaces #952's "walking and running unchanged" (the lead's decision): his `lev` clip carries the hand
  nearly level, so there the change is small.
* **When** (FUN_0011e3f0). The gun is up and its raise is over (the ready timer at 4 s or less, so as the
  first shot may leave); the MOTION playing has `aim="true"` (`Motion::aims`: not his dash, dodges,
  jump's crouch, fall and landing, nor a teleport); nothing else has the hands; and the body faces within
  about 104 degrees of the view, 114 with the ready timer out (`BEHIND`).
* **Where to** (FUN_0011e9d0, FUN_00232290; `direction`, `level`). The gun lies along the line from the
  hand to the aim point, level across. For a point under 2.5 m from his head it takes the view's own
  direction, blended out by 5 m, and so it does where that line goes back from his body (the body's forward
  plane, not the view's).
* **How** (FUN_00266bf0; `swing`, `over`). The upper arm, the forearm and the hand take the same turn in
  the world, 1 / (3 + 0.5²) = 30.77 % of what is left each game frame, so the elbow and the wrist keep
  their angles and nothing limits the turn. Reloaded takes the share by the frame's time, so the arm is at
  the same angle at 15, 30 and 60 fps, and finds the goal three times over, as the hand moves with the arm.
* **In and out** (FUN_00280180, FUN_002668e0). A linear fade from the clip over the ready in-time (0.1 s
  for the player, 0.2 s for the AI) and back over the out-time (0.2 s). Once in, the arm leaves the clip
  alone, with the elbow bent as it was in that frame. His idle bends it anywhere from 16 to 85 degrees, so
  the hand isn't raised to the same place each time.
* **The feet** (FUN_00119fa0; `Feet`, `feet`). Standing with the gun up he turns to the view's heading
  and to no gun's. A player's body starts once it is 20 degrees off (35 with the ready timer out), at
  twice the greater of its type's 90 degrees a second and the view's rate, four times facing away; an
  AI's at 10, at its type's rate. The body's step (0x11d7fb) takes 0.4 to 1 of that by how far is left, an
  AI's at least 0.72, or 0.89 for a type with the squad bit, as the deathmatch's Shadoon (80 degrees a
  second). Both go on to 10 degrees, but a body that has just come to rest from a move stops at the edge. A
  crouch at rest is no move; its transitions are.
* **An aimed side step** turns the body against its clip's gun, as everyone's does, starting from the
  heading he stands at (`side_off`).

**Reloaded's own, and not done**

* The gun is up while Reloaded's aim has it up: 0.7 s after a shot, where the game's timer runs 4 s
  (#277), and an AI's at its target or a contact before the brain raises it to fire, where the game's is
  still down. So a raise holds back only an arm that isn't up yet, and an AI's arm stays on the aim through
  its raises, the raise's first bolt leaving the raised hand.
* The feet follow the view only with the gun up; in the game at every stand.
* The head keeps the clip's pose. In the game it turns to the aim too, gun up or down, by a controller of
  its own (slot 3, FUN_0011e1d0), for every character.
* The solver steps from the pose wanted, not from the arm as drawn, which through the fade-in puts it one
  to one and a half game frames ahead of the game's; it doesn't stop at 0.01 rad.
* Firing while he runs back toward the camera, he faces the run, past the 104 degrees: his arm is the
  clip's, and the bolts leave from it. The game would have him back off facing the aim.
* The first-person view's body keeps the spine's aim.
* **Point blank** the bolts leave the raised hand 0.4 to 0.5 m right of centre, as the game's would from the
  same hand: at a pillar 0.6 m wide, 1.2 m off, all 11 pass beside it (they hit it before #952); from 2 m on
  all 11 hit.

#### Hook and recipes

`BF_ARM_AIM_LOG=1` prints, each frame, how the controlled character and every other whose arm aims stand
to the aim: how far the chest and the head are back from upright (the line to each from the foot of the
spine, then the bone's own tilt), the feet's heading off the aim's, the gun off its goal, the elbow, the
muzzle's height, the arm's weight with the clip under it, and the ready timer's time left (over 4 s through
a raise).

```sh
# standing and firing from 3.5 to 6 s, seen from his side (BF_CAMERA_PITCH=0.5 or -0.5: up or down)
BF_MAP=flat BF_TEST_SQUAD_SLOT=0.3,me,h_f1dead6f BF_TEST_GOTO=0,10,0,8 BF_CAMERA_PITCH=0 \
BF_TEST_TRIGGER=3.5-6 BF_VIEW_AT=4.5,0.5,8.6,90,-3 BF_ARM_AIM_LOG=1 BF_SHOT_LOG=1 \
BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=125 bf_play --test
# driven by the AI, in a fight
BF_MAP=flat BF_TEST_NPC=0.5,h_f1dead6f,enemy,fight,4.5,14 BF_TEST_GOTO=4.5,32,4.5,32 \
BF_TEST_HEALTH=5000 BF_VIEW_AT=11,1.4,15,90,-6 BF_ARM_AIM_LOG=1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=135 bf_play --test
```

#### Verified

`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, a scratch `BF_SAVES_DIR`, `--test`, 1280 x 720 at 15 fps.
*Before* is main e563e976's aim, switched back into this build to be logged (a switch since removed): its
pictures are the ones main's own exe draws, all 747 of the cases in the table. Degrees back from upright,
the lines from the foot of the spine to the chest and the head, as #952 measured them. The feet are off
the aim.

| Fire held | Chest before | after | Head before | after | Feet before | after |
|---|---|---|---|---|---|---|
| *the idle, gun down* | 3 to 4 | the same | -5 to -3 | the same | 5 to 9 | the same |
| standing, level | 42 (at most 45) | 4 | 51 (54) | -5 to -4 | 73 to 81 | 6 to 9 |
| standing, 30 up | 49 (50) | 4 | 61 (63) | -5 to -4 | 73 to 80 | 6 to 9 |
| standing, 30 down | 34 (37) | 4 | 42 (44) | -5 to -4 | 73 to 80 | 6 to 9 |
| stopped from a run | 41 (44) | 3 to 4 | 50 (53) | -5 to -3 | to 79 | 0 |
| the view turning, 45 a second | 42 (50) | 2 to 4 | 51 (64) | -7 to -2 | 50 to 125 | to 18 while it turns |
| driven by the AI, in a fight | 31 (44) | 0 to 4 | 36 (52) | -7 to 3 | 55 to 81 at rest | 6 to 9 at rest |

* **Standing**: the squad deathmatch's type gives the same numbers. After the release the feet were left 75
  off the aim; now they are where they were. The gun is within 1.1 degrees of its point 0.5 s after the
  press, with the same angles left on the way at 15, 30 and 60 fps, and goes back to the clip in an even
  0.2 s.
* **Moving**: walking level, and running level and 30 up and down, his chest stays at 0 and the gun within
  0.6 degrees of its goal. In Reloaded he walks and runs with the one clip (`rp_lev`) at one pace, so the
  walk's captures are the run's, picture for picture; the game's `rp_walk` isn't played, so it isn't tested.
  Starting and stopping with fire held keeps the arm up.
* **Turning** at 360 degrees a second for half a second, the feet fall at most 23 degrees behind, the gun 11.
* **Jumping**: the arm leaves the aim for the crouch, takes it at the launch, leaves it in the fall and is on
  it again within 0.4 s of the landing. A running jump, a dodge and a dash take it off for their clips. He
  stays upright through all of them.
* **Aimed side steps** turn from the heading he stands at, with no start the wrong way. After one he stands
  18 to 20 degrees off, inside the player's dead zone.
* **The bolts**: the first leaves as the raise ends, 0.13 s after the press, from the hand still low, as the
  game's would (nothing there compares the barrel with the aim); the others from the raised hand, 1.4 m over
  his root, with the barrel 1 degree off. Level and 30 up they fly within 1.4 degrees of the crosshair's
  ray; 30 down up to 14 degrees off (15 before), as the point aimed at is near.
* **The AI** in a match of 7 bots on mp1 (61 s, 39 bolts, 548 frames with the arm on the aim): chest -4 to 4,
  head -9 to 1, the standing feet a median 8 degrees off, the gun a median 0.9 off its goal.
* **Phase** (mp1) runs as it did, the arm off from the press to the chain's end. **Killed while he fires**, he
  falls from the upright pose. His **first-person view** is main's, picture for picture.
* **Everyone else is unchanged**: the Seer Priest, the Lesser Priest, Tex and the feral outcast, each
  controlled (`BF_AUTOPILOT=1`, 390 frames) and driven by the AI (120), 2,040 pictures and the state logs
  against main e563e976's. The schedules are the same (`BF_SCHEDULE_DUMP=1`, sorted).
* **Unit tests** (`play_arm_aim.rs`): which types, the share of a frame, the way to the point, the swing, the
  feet's dead zones, and `step_player` itself for a player and an AI at 15 and 60 fps. An ignored one reads
  the types from the game's data.

**Not checked against the game**: no take shows the Shadoon firing. His look on the aim, the first bolt from
the low hand, the elbow held as it was and the feet's rates rest on the code. The rule itself was checked on
Tex (`todo/126-follow-camera` take13 and take14, `leads.md`).
