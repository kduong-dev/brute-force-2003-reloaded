*Part of [play/](README.md).*

### The arm that aims: the Shadoon (#952)

`play_arm_aim.rs`: the Shadoon brings his hand onto the crosshair with his right arm alone, swung from
the shoulder as one stiff piece. His spine and head stay as the clip has them. Standing, his feet follow the
view; on the move they follow the move, on a clip that turns his chest back to the view. The game aims every
character this way. Reloaded turns the spine bones that carry the trigger
arm instead (play.rs `step_player`), which takes a few degrees for a gun already held ready. The
Shadoon's hands hang at his sides: his stand plays the same clip with the gun down and up. So the spine
folded his chest 45 degrees back and his head about 60 to bring the hanging hand up, and his feet turned
up to 108 degrees off the aim to point its yaw.

Written from the code and the data ([code map](../code-map/characters-and-motion.md): FUN_0011e3f0,
FUN_0011e9d0, FUN_00232290, FUN_00266bf0, FUN_00280180, FUN_00119fa0, FUN_001195c0, FUN_0012c6c0;
`todo/952-shadoon-attack/leads.md`).
**No footage shows him firing**, so how he looks rests on those alone.

* **Who** (`one_clip_stand`, Reloaded's own gate): the types whose default stand names the same clip in
  its script and its ready-script. Of the 22 motion sets only `ms_shadoon` does (`idle_cautious` twice):
  the deathmatch's Shadoon h_f1dead6f, the squad deathmatch's h_fcc10a43 and m07_c's h_1eabe1bd and
  h_e904cfa4, played or driven by the AI. An arm aim for everyone is a ticket of its own: a two-handed gun
  needs the left hand's reach to its grip, and the first-person view, the hummer's seats and the second
  gun's arm are posed round the spine's aim. `Loaded::arm_aim` is where it would widen.
* **All his gaits.** The arm aims standing, walking, running and stepping aside, as in the game. This
  replaces #952's "walking and running unchanged" (the lead's decision).
* **On the move** (FUN_001195c0; `pick`, on the AI walkers' own, play_avoid.rs `pick`). With the gun up his
  body faces the move or its exact reverse, never the view: the move up to 75.5 degrees off the view, the
  reverse from 104.5, and between them the one it leans to already (the move from square). Within 45 degrees
  of the view he runs, or backs off; from there on he steps aside. That clip turns his chest and head back to
  the view, so the arm has little left to swing. Running ahead whatever the view, as everyone else does in
  Reloaded, put the arm across his neck when he went right. The game moves every character so, gun up or
  down: for the others that is #968, and for him with the gun down no ticket has it yet.
* **Where he goes** (FUN_0012c6c0; `along`): where his stick points, at his type's run speed
  ([ground-speed.md](ground-speed.md), #935), backing off too (`picked`), however far his body has still to turn.
  Everyone else's step goes along the body, and with that a trigger pulled as he ran toward the camera swung him
  0.8 m aside while he turned round to back off. At a stand and down a slide his step is his clip's own, as
  everyone's is: the slope carries him, and nothing of the run goes on under it.
* **Walked** (Ctrl, with fire or the aim button held) he takes the same steps at his clips' own pace, 3.8 to 3.9 m/s
  (`side_paces`). The game's speed goes by the motion type, not the clip (FUN_0012c6c0): its slow side steps and its
  back step are walking states (FUN_00126b40), at the type's walk, his 3.75 m/s, and not the run's 5.5. Every walk keeps
  its clip's pace in Reloaded (#350).
* **The step to the right**, body that way and gun up, has no clip: `Sc_w1_rp_f_side_lev_r` is in none of the
  three copies of his animation set. By the code the game leaves the forward run on, with the arm stuck about
  50 degrees right of the crosshair (FUN_00150670; nobody has seen it). Reloaded puts the clip together
  (`fill_in`, **Reloaded's own**): the same step with the gun down, and from the right clavicle down the arm
  of the back step to the left, whose body faces the same side. His other side steps are the same but for that
  arm with the gun down and up, and all his `lev` clips last 1.17 s, so the two parts keep in step. Only the arm
  that aims has it (`SlotClips::rp_side_run`); in the first-person view he steps to the right on the gun-down
  clip, as before (`rp_side`).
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
  crouch at rest is no move; its transitions are. (He himself never crouches: his set has no crouch clips.)
* **An aimed side step** (the right mouse button's, Reloaded's own: the game has no aim button) turns the body
  against its clip's gun, as everyone's does, starting from the heading he stands at (`side_off`). To the side, and
  ahead and aside, it goes at the run's speed (5.5 m/s, 3.8 before #935; `aimed_side`): Reloaded's own, the speed the game
  gives a running side step, whose clip he plays; back and aside, and backing off, at its clip's own (3.9), as everyone's. In the first-person view
  all his side steps keep their clips' own speed.

**Reloaded's own, and not done**

* The gun is up while Reloaded's aim has it up: 0.7 s after a shot, where the game's timer runs 4 s
  (#277), and an AI's at its target or a contact before the brain raises it to fire, where the game's is
  still down. So a raise holds back only an arm that isn't up yet, and an AI's arm stays on the aim through
  its raises, the raise's first bolt leaving the raised hand. And 0.7 s after his last shot a player's Shadoon
  turns to face his run again, where the game's would go on stepping aside or backing off.
* The keyboard's eight ways put his body exactly 45 degrees off the view, or square to his move, where the
  game's stick hardly ever rests. Both count as the game's comparisons have them, the side step and the move,
  within 0.06 degrees (`TIE`), and the clip is the one for the heading he is turning to, not for the body as it
  stands. With neither, forward and right held changed his clip at every frame.
* The feet follow the view only with the gun up; in the game at every stand.
* The head keeps the clip's pose. In the game it turns to the aim too, gun up or down, by a controller of
  its own (slot 3, FUN_0011e1d0), for every character. It shows on the diagonals: the side steps' clips turn the
  head a quarter turn back from the body, which is made for a step straight across, so 45 degrees off the view
  he looks 44 degrees past it.
* The solver steps from the pose wanted, not from the arm as drawn, which through the fade-in puts it one
  to one and a half game frames ahead of the game's; it doesn't stop at 0.01 rad.
* An AI running sideways past its target faces the run all the way: the arm comes as near as 0.24 m to the neck, and
  at the 104 degrees it leaves the aim until he stops, for 0.1 to 0.5 s in the fight below; a bolt fired then
  leaves the low hand. The game's pick (FUN_001195c0) turns to its backward case at that same angle and has his
  body turn round to back off; Reloaded's walk (play_enemies.rs `steer`) doesn't.
* An AI that comes to a stand with its back to its target turns round at its type's 90 degrees a second, the arm on
  the aim from 114 degrees off. For half a second it lies across his neck, 0.17 m from it at the nearest (the fight
  in m07_c below). By the code the game's does so too, from 104 degrees, once the gun is raised.
* The first-person view's body keeps the spine's aim and all its own gaits. With the clip put together his raised
  hand stood in the picture on a step to the right, the gun down or up.
* His velocity on the move follows the stick over the 0.2 s of the clips' crossfade (`along`), where the game eases
  it at 4.5 a second (7 to a lower speed). So when the view is flicked round very fast his movement lags the stick: by up
  to 35 degrees with the view turning 360 degrees a second for half a second, by 2 at 90 (at 60 fps). By the code the
  game's lags more: 54 and 19 degrees in a steady turn, computed.
* **Point blank** the bolts leave the raised hand 0.4 to 0.5 m right of centre, as the game's would from the
  same hand: at a pillar 0.6 m wide, 1.2 m off, all 11 pass beside it (they hit it before #952); from 2 m on
  all 11 hit.

#### Hook and recipes

`BF_ARM_AIM_LOG=1` prints, each frame, how the controlled character and every other whose arm aims stand
to the aim: how far the chest and the head are back from upright (the line to each from the foot of the
spine, then the bone's own tilt), the feet's heading off the aim's, the gun off its goal, the elbow, the
muzzle's height, the arm's weight with the clip under it, the ready timer's time left (over 4 s through
a raise), how near the forearm and the hand come to the neck, and the chest's and the head's headings off the
view (+ left).

```sh
# standing and firing from 3.5 to 6 s, seen from his side (BF_CAMERA_PITCH=0.5 or -0.5: up or down)
BF_MAP=flat BF_TEST_SQUAD_SLOT=0.3,me,h_f1dead6f BF_TEST_GOTO=0,10,0,8 BF_CAMERA_PITCH=0 \
BF_TEST_TRIGGER=3.5-6 BF_VIEW_AT=4.5,0.5,8.6,90,-3 BF_ARM_AIM_LOG=1 BF_SHOT_LOG=1 \
BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=125 bf_play --test
# running to the right with the trigger pulled on the way, seen from the front, on a lane clear of the pillars
# (BF_TEST_STRAFE=-1,-1: back and left; ... from 4.5,0 for the ways back; BF_TEST_WALK=1: walked)
BF_MAP=flat BF_TEST_SQUAD_SLOT=0.3,me,h_f1dead6f BF_TEST_GOTO=4.5,4.5,4.5,-60 BF_TEST_GO_AT=99 BF_CAMERA_PITCH=0 \
BF_TEST_STRAFE=1,0 BF_TEST_TRIGGER=1.6-4.6 BF_VIEW_AT=16.4,0.8,4.08,90,-8 BF_ARM_AIM_LOG=1 BF_HEADING_LOG=1 \
BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=46 bf_play --test
# running up a slope that slides him back down, the trigger held (BF_TEST_JUMP=2.8: a jump out of the slide)
BF_MAP=e05 BF_SCRIPT=off BF_NO_SQUAD=1 BF_SLIDE_LOG=1 BF_HEADING_LOG=1 BF_TEST_NO_HOSTILES=1 BF_TEST_HEALTH=99999 \
BF_TEST_SQUAD_SLOT=0.3,me,h_f1dead6f BF_TEST_GOTO=-20.3,-32.2,-20,-42 BF_TEST_TRIGGER=0.5-7 \
BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=135 bf_play --test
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
* **Moving ahead**: walking level, and running level and 30 up and down, his chest stays at 0 and the gun within
  0.6 degrees of its goal. In Reloaded he walks and runs with the one clip (`rp_lev`), the walk at its own 3.8 m/s
  and, since #935, the run at his type's 5.5; the game's `rp_walk` isn't played, so it isn't tested.
  Starting and stopping with fire held keeps the arm up.
* **Firing on the move**: the stick held each way for two seconds from a stand level with the view or turned 15
  degrees to either side of it, the gun up before he sets off or the trigger pulled 0.6 s into the run, at 15
  and 60 fps: 96 runs (the second recipe's, with `BF_TEST_STOP_AT=3`, from `BF_TEST_GOTO=0,10,0,-60` and before
  #935), and 8 longer ones at 60 fps for the stop.
  Once up the arm never leaves the aim, through the stop too; he keeps to one clip a run, on his stick's line to
  0.1 degrees. A jump or a dodge out of a side step takes the arm off for its clip and ends in the side step
  again, and the view turning at 90 degrees a second changes nothing. With the gun up before he sets off, the game's
  camera shows the arm every way. With the trigger pulled on the way the elbow stays as that clip had it: his head
  covers part of the hand ahead, back, and back and aside, and going left his head and shoulder hide the arm.
  *Before*, going right, he ran facing his move with the arm back across him, 0.12 to 0.14 m from the neck
  (computed, `leads.md`), and the camera showed none of it. The headings below are off the view (+ left); the
  neck's column is the forearm's and the hand's least distance from it over all of a row's runs.

| The stick | Clip | Body | Chest | Head | Neck, as he turns | after |
|---|---|---|---|---|---|---|
| *right, before* | the run (`rp_lev`) | -90 | -90 | -90 | | *0.12* |
| right | the one put together | -90 | -52 | 0 | 0.32 m | 0.38 m |
| right, his body leaning left | `rp_b_side_lev_r` | 90 | 50 to 52 | 3 | 0.52 | 0.55 |
| left | `rp_f_side_lev_l` | 90 | 52 | 1 | 0.50 | 0.51 |
| left, his body leaning right | `rp_b_side_lev_l` | -90 | -49 | -3 | 0.32 | 0.40 |
| ahead and right | the one put together | -45 | -7 | 45 | 0.45 | 0.47 |
| ahead and left | `rp_f_side_lev_l` | 45 | 7 | -44 | 0.47 | 0.47 |
| back and left | `rp_b_side_lev_l` | -45 | -4 | 42 | 0.39 | 0.39 |
| back and right | `rp_b_side_lev_r` | 45 | 5 to 7 | -43 | 0.47 | 0.47 |
| ahead; back | `rp_lev`; `rp_back_lev` | 0 | 0 | 0 | 0.45 | 0.45 |

* **The barrel on the move** points at the aim point to 0.2 degrees on the run and the step to the left, to 2 (once
  4) on the back run and the back steps, to 3 to 6 there for a moment as the arm
  comes up when the trigger is pulled on the way (2 once it is up), and swings up to 6 either
  way of it going ahead and right, on the clip put together. Straight across with his body facing right it points
  along the view itself, 3 to 9 degrees under the crosshair: from his hand the line to the aim point goes back past his
  body there, where `direction` takes the view, as the game does. The bolts go to the crosshair all the same, and
  nothing shakes (the muzzle moves 2 cm a frame at most, at 60 fps). A body square to the view is on the edge of that
  rule: at 15 fps the log can give the step to the left a gun 6.7 degrees off its goal, taking the view for it, with the
  barrel 1 degree off the crosshair's ray.
* **How fast**, at 60 fps, from the log's places (`BF_TEST_SQUAD=3:h_f1dead6f BF_NO_SQUAD=1 BF_TEST_GOTO=4.5,4.5,4.5,-60
  BF_TEST_STOP_AT=3`, `4.5,0` for back and right; the walk with `BF_TEST_WALK=1`, the aim button with
  `BF_TEST_AIM=1`), each of the eight ways, in m/s:

  | | fire held | walked | aimed | aimed and walked |
  |---|---|---|---|---|
  | ahead | 5.50 | 3.80 | 3.80 | 3.80 |
  | across, and ahead and aside | 5.50 | 3.79 left, 3.81 right | 5.50 | 3.79 left, 3.81 right |
  | back and left; back; back and right | 5.50 | 3.86; 3.91; 3.91 | 3.86; 3.91; 3.91 | 3.86; 3.91; 3.91 |

  Main 1d69a7f9's are the same but for the aimed steps across, and ahead and aside, 3.79 and 3.81 there, and walked with
  fire held 3.80 every way, on the clip ahead. Let go, he comes to a stand over the 0.2 s in even steps, and so he
  slows from 5.50 to the aimed back step's as the aim button goes down while he backs off firing
  (`BF_TEST_AIM_FOR=2.5,3.2`: 0.14 m/s a frame). Seen from the front and by the game's camera, he walks a side step in
  the pose he runs it in.
* **Down a slide** (the slope's recipe, at 60 fps, with the jump and without) he does as main 1d69a7f9's: every slide
  starts and ends in the same frame, he comes to rest in it and sets off again over 0.2 s, and the jump goes straight
  up. His place is within 1 cm of main's all along. At 15 fps, before #935, he did as main 8ac44ecd's too, within
  3.5 cm of its places while he fired.
* **Turning** at 360 degrees a second for half a second, the feet fall at most 23 degrees behind, the gun 11.
* **Jumping**: the arm leaves the aim for the crouch, takes it at the launch, leaves it in the fall and is on
  it again within 0.4 s of the landing. A running jump, a dodge and a dash take it off for their clips. He
  stays upright through all of them.
* **Aimed side steps** turn from the heading he stands at, with no start the wrong way, the one to the right on
  the clip put together too. After one he stands 16 to 18 degrees off, inside the player's dead zone.
* **The bolts**: the first leaves as the raise ends, 0.13 s after the press, from the hand still low, as the
  game's would (nothing there compares the barrel with the aim); the others from the raised hand, 1.4 m over
  his root, with the barrel 1 degree off. Level and 30 up they fly within 1.4 degrees of the crosshair's
  ray; 30 down up to 14 degrees off (15 before), as the point aimed at is near.
* **The AI** in a match of 7 bots on mp1 (60 s, 25 bolts, 486 frames with the arm on the aim): chest -4 to 4,
  head -9 to 2, the standing feet a median 7 degrees off, the gun a median 0.9 off its goal.
* **The campaign's two types** (m07_c's) give the deathmatch type's numbers on the test map, standing, stepping right
  and left and backing off. In a fight in m07_c itself (the AI's recipe with `BF_MAP=m07_c`,
  `BF_TEST_NPC=0.3,h_14dd1e54,enemy,fight,-58.0,-7.0,53`, `BF_TEST_GOTO=-58.0,0.0,-58.0,-1.0,53` and
  `BF_VIEW_AT=-51.7,52.9,-8.5,-36.7,-6`; h_f56b2c00 is the other) the chest stays at 0 to 4 and the head at -7 to 2.
* **As a squad mate** (Hawk's place in the test map's fight of [nav/verified.md](../nav/verified.md), #363) he plays
  his own back side steps where the pick asks for one, the back run having stood in for them; seen in
  `BF_GAIT_LOG` only.
* **The AI's raises**: in the fight at 15 and 60 fps he has the arm up at his target before each of the 6, and it
  stays there; the first bolt of each leaves the raised hand. In two matches of bots on mp1 (90 s each, he
  raised the gun 19 times) the arm falls inside a raise twice, for a dodge and with his body 118 degrees off.
* **Phase** (mp1) runs as it did, the arm off from the press to the chain's end. **Killed while he fires**, he
  falls from the upright pose.
* His **first-person view** is main 1d69a7f9's, picture for picture: standing and moving each of the eight ways, the
  gun down and firing, and the same with the aim button held: 18 runs of 60 pictures (the second recipe without
  `BF_VIEW_AT`, from `BF_TEST_GOTO=0,10,0,-60`, with `BF_FIRST_PERSON=1`, `BF_TEST_TRIGGER=1.6-3.0`, `BF_TEST_AIM=1` for
  the button, and `BF_TEST_SQUAD=3:h_f1dead6f BF_NO_SQUAD=1` for the slot's hook).
* **Everyone else is unchanged**: the Seer Priest, the Lesser Priest, Tex and the feral outcast, each
  controlled (`BF_AUTOPILOT=1`, 390 frames) and driven by the AI (120), 2,040 pictures and the state logs
  against main 8ac44ecd's; with #935 merged the Seer Priest, Tex and the deathmatch Hunter Lord, controlled, 1,170
  pictures against main 1d69a7f9's. The schedules are the same (`BF_SCHEDULE_DUMP=1`, sorted).
* **Unit tests** (`play_arm_aim.rs`): which types, the share of a frame, the way to the point, the swing, the
  feet's dead zones, the clip put together and where his running side steps come from; and `step_player` itself
  at 15 and 60 fps, for a player and an AI: the arm up, through a raise, at the limit and down, the pick each way
  from each lean, the keyboard's diagonals under a shaken view, where he goes and that a slide has none of it, how
  fast (`how_fast_he_goes`: each way with fire held, aimed, walked and in the first-person view, easing from the one to
  the other), and the first-person view's side steps. An ignored one reads the types, the clip put together and his side
  steps' speeds from the game's data.

**Not checked against the game**: no take shows the Shadoon firing, standing or on the move. His look on the
aim, the first bolt from the low hand, the elbow held as it was, the feet's rates, and his side steps and backing
off rest on the code; the clip put together is ours. The rule itself was checked on
Tex (`todo/126-follow-camera` take13 and take14, `leads.md`).
