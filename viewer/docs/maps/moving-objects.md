*Part of [maps/](README.md).*

## Moving objects (#553)

A placed object can move while the game runs, with everything solid about it: its collision, its
level blocker (`<blocker object-instance>`) and the faces shots meet are where its model is drawn,
every frame, and a character standing on it is carried along. It is the shared machinery of the
vehicles (#552) and of the mover-trigger (#747, [triggers/mover-triggers.md](../triggers/mover-triggers.md):
the bridges of m02_a and m02_c, and the pieces m04_a, m07_c and m14 raise or sink, `Triggers::put_movers`).
The test hook moves one too (`BF_TEST_MOVE_OBJECT`, below), and so does the map editor's selection (#187, [editor.md](../editor.md) "The selection": play_editor_select.rs
`Things::move_level`, a move or a turn of a level's object at a time, and a deleted one put 1000 m under
where it was, so its undo can put it back; the scenery tool's pieces since #622, `move_collision`; a
turret with its stand, placed or the level's, since #623; what the level keeps for an object elsewhere,
a door's own triggers, a console's use point, the lamps and effects hung on it, since #624,
play_editor_follow.rs).

* **What the game does.** It moves no type-2 game object (the hummer's class) by itself:
  FUN_001590a0 keeps object types 2 (OT_STATIC_GEOMETRY), 0x1a (OT_PLATFORM) and 0x1f
  (OT_WORLDBUTTON) off the world's list of moving objects ([code-map/other.md](../code-map/other.md)).
  A mover-trigger sets its object's position or turn itself, each frame it runs (FUN_00205350,
  through the object's vtable +0x48 / +0x4c; #747). Its queries take every collidable object where it is that frame (the follow camera's wedge,
  todo/126-follow-camera/answers.md Q8), so what's wanted is "solid where it's drawn". Standing on
  something that moves has one rule in the engine, the platform carry
  ([code-map/characters-and-motion.md](../code-map/characters-and-motion.md), 0x11da43-0x11daeb):
  after its physics step (FUN_0012cd10) a character whose ground object is an OT_PLATFORM has the
  platform brought up to date for the frame (FUN_00156290, its update 0x15f4a0) and is moved by the
  platform's change of position in x and z since before its last move (FUN_0010ff50: the position
  its setters 0x15f360 / 0x15f400 saved), when that isn't nothing; no turn and no change of height
  (the platform's vtable 0x39aab0, [code-map/levels-and-triggers.md](../code-map/levels-and-triggers.md)).
  The data's one platform type, the m05 elevators (#236), is never moved. The demo carries a
  character on any object that moves: its choice, as the game moves none of them.
* **The arena** (`src/arena.rs`: `Arena::movable`, `Arena::move_object`, `Moving`). The static
  triangles stay in their cell index: nothing is rebuilt and the arena isn't copied (`Arena::place`'s
  7-12 ms, [testtools/scenery.md](../testtools/scenery.md)). An object made movable has its bodies
  (its parts', its blocker's and, for a breakable one, what it leaves behind) copied out with their
  flags and marked detached: the static index's triangles of those bodies are left out of every
  query from then on (`solid`), and each query looks through the moving copies after the static
  triangles with the same tests: the floors (`floor_at` and the others), the sweep's walls
  (`move_body`, `clear`, `holding`), the push-out, a rock's inside and the way out of it, every ray
  (the shots' single and multi-hit rays, their material and breakable, the crosshair's object, the
  AI's feelers and sight, the decals' ray back), the follow camera's wedge and a ragdoll's faces. A
  query skips an object whose box is nowhere near it, and a static face wins a tie. A move puts the
  copies where the object is (its placement now times the inverse of its placement in the level),
  makes their normals again from their corners, finds again which twin of a pair is the back of a
  floor stood on (`Tri::floor_back`: a tilt changes which faces look up), and their box. Not moved,
  the copies are the triangles themselves, so an object made movable is met as before. A map where
  nothing moves runs the queries it ran before, but for a relaxed load of the `moves` flag for each
  static triangle a query tests (`solid`) and one for its moving pass. An object with no collision
  isn't made movable. **A liquid** is (#625; before, `Unmovable::Liquid` refused it, its volume read
  from the static index alone): its copies carry their liquid (`Tri::liquid`) and pass every solid
  query by as its static faces do (`live`), and the liquid queries (`liquid_at`, `liquid_inside`,
  `liquid_below`, and `liquid_crossing` through `liquid_at`) read the static index but for a
  detached body and then the copies of each moving liquid whose box is over the point
  (`Arena::liquid_tris`, `Moving::liquid`), so a moved pool is waded, sunk in, splashed and shot
  through where it is and nowhere where it was; with nothing moving they read what they read before.
  **A broken object moves no more** (`Arena::set_broken`; one that dies and stays, with
  no debris list, #263, still does; a hummer that dies is swapped for its wreck at the place it was moved to, #559,
  [../play/vehicles.md](../play/vehicles.md#vehicles-7-a-hummers-damage-and-death-559)): what it leaves behind stays where it broke, where its drawn
  remains are made (play_scenery.rs `break_scenery`, from its scenery record, which stops there
  too), and it carries nothing. In the game the remains are a new object made from the debris list
  as it breaks (FUN_00157260), and the broken one is taken out of the world when its countdown ends
  (FUN_0015ae30 -> FUN_000db3e0). A floor without an object's own faces (`Arena::floor_below_except`,
  #187, as `hull_triangles_except` leaves the camera's target out): the map editor's selection stands a
  level object it moves on the floor under it so, made movable or not (its parts' and its blocker's
  faces left out by their object number, the static ones and the moving copies alike; test
  `an_object_is_no_floor_to_itself`). It takes a list of numbers (#623): a turret and the stand it's on are
  moved as one, and neither one's faces are the pair's floor. **What the map editor puts down** (#622) is an object of the
  arena's too: `Arena::place` (a scenery tool's piece) and `Arena::place_turret` (a turret, a stand)
  give its triangles a number of their own past the level's objects (`next_object`, the count of a
  level's objects at its load, 0 on the flat floor), so it's made movable and moved as a level's
  object is, and `Arena::take_out` takes an object's collision out for good: its bodies are left
  out of the static index with no copy, and its copy dropped if it moved (the editor's deletion of
  one, whose undo puts a new one in under a new number; `movable` refuses it after that). Test
  `a_placed_piece_moves_and_goes`. A driven hummer carries none of them (`Arena::objects_within` finds
  them in its bed, but bf_play's play_driving.rs `Car::board` carries the level's objects alone: the
  model, listing and record of one are the editor's, so its collision would ride away alone).
* **The model and the scenery record** (bf_play's play_moving.rs `move_placed`): the object's placed
  root moves (its parts hang under it), and so does its scenery record if it has hit points
  (play_scenery.rs `Scenery::moved`: its placement, its centre and where its last hit landed, until
  it breaks), so its hits, its blasts and its break happen where it is.
* **Its decals** (play_fx.rs `untie_decals`): a decal tied to the object (a breakable's shot holes,
  the blood and scorches found on it, #301, [scenery.md](../scenery.md)) moves by its model's change
  of place and turn since the last frame. The game clips a decal to the object's own nodes and its
  record keeps the object and the node (FUN_00214710, FUN_00213770), so it is drawn with them: our
  reading, the decals' drawing wasn't traced. A shot's hole is tied to where the object stood at the
  hit (`Arena::breakable_place`, kept in play.rs `Shot::struck_pose` and play_bolts.rs `deal`):
  an instant ray's hole is laid a few frames after its hit (its beam's first two frames,
  `Projectile::wait`), a flying shot's when it lands, and the game lays it in the hit's frame
  (0x22d0b0), so the hole is taken on by the object's move since and lies on the face the shot met.
  A decal on an object that doesn't break isn't tied to it (#301 ties only breakables'), so it stays
  where it was laid. Moving decals with their model reaches the objects a script moves along a path
  too (#392, [cutscenes.md](../cutscenes.md) "Attachments and objects on paths"), whose collision
  stays where the level puts it: a hole laid where a shot met that collision now rides the model off
  the spot.
* **The carry** (play.rs `update_player`, after the ground loop, while any object moves): the moves
  are brought up to date once a frame (`Arena::settle_moves`, as the platform's update: one that
  hasn't moved since the last frame has its position before its last move set to where it is, and
  carries nothing), then each character on its feet whose floor (its feet within a step) is a moving
  object's face is moved by that object's last move in x and z (`Arena::carry`), and where it stood
  (`prev_xz`) with it, so the move isn't its own (the AI's ledge stop reads its own). Two moves in a
  frame carry the last one's, as the game's setters keep only the position before the last.
* **Cost.** A move of the hummer's 588 triangles took 12.8 µs on average and 22.6 µs at most (61
  moves of the 4 s slide below, `BF_MOVING_LOG`; 13.5-14.0 µs on average over 181 moves of a 12 s
  one; a crate's 1.8-2.0 µs). The queries' passes through the moving copies, timed in a scratch
  build around each pass: about 91 queries a frame went through them with the hummer moving by Tex
  and his squad, 3.7-3.8 µs a frame on average and 7.3 µs at most, with Tex standing and with him
  firing at it. So a frame with the hummer moving costs about 17 µs more, 0.1% of a 19 ms frame;
  the frame times of runs with and without the move differ by less than the runs of one build do
  ("Verified"). A map where nothing moves pays a relaxed load of the `moves` flag per triangle a
  query tests and one per query.

### Test hooks

* `BF_TEST_MOVE_OBJECT=<object>,<s>,<x>,<z>[,<yaw>[,<start>]]`: slides a placed object from where
  the level puts it to (x, z) over `s` seconds (0: at once), its height kept, turning it `yaw`
  degrees about the vertical on the way (counter-clockwise seen from above; 0 by default), from
  `start` seconds into the map (the controlled character's clock; 0 by default). The object is a
  placement's name (`fv_hummer_0`, hashed, or `h_` and eight hex digits) or else a type (the first
  placed object of that type). It waits for the scenery's list (play_scenery.rs, which finds a
  breakable's model by where it stands). Nothing stops the object (the driven hummer is
  Vehicles 3's, #555, [play/vehicles.md](../play/vehicles.md#vehicles-3-drive-the-hummer-555)): it goes through walls, and a character in its way doesn't stop it but is pushed out
  of it, as by a door shut on him (`push_out` meets the moving copies): #553's tester saw one
  pushed ahead of a sliding hummer, ending flush at its rear (x 78.33 = 75 + 3.3), and one pushed
  out by a 90-degree turn in place. An object with no collision has its model moved alone (said:
  "it has no collision"); a liquid moves with its volume (#625). Once the object has broken it stays where
  it broke, its model too (said under `BF_MOVING_LOG`: "object 261 has broken: it stays where it
  broke"). Any map. Its system is added only with the hook.
* `BF_MOVING_LOG=1`: the object found ("BF_TEST_MOVE_OBJECT: object 131 (h_e48c8f5d, type
  h_f624d98a) at [47.60, 16.93, -31.51]"), each move ("t 1.000: object 131 at [50.102, 16.926,
  -31.510], turned 0.0 deg: its collision moved in 14.9 us") and, at the end of the slide, the moves'
  count and their average and longest cost.
* `BF_FRAME_TIME_LOG=1`: each frame while playing, `frame <n>: main <ms> ms, whole <ms> ms`: the
  time from the start of the `First` schedule to the end of `Last` (the game's systems, the arena
  queries among them) and from one frame's start to the next (drawing and a capture's pictures too).
  For runs with and without a moving object, the same hooks otherwise. Its two systems are added
  only with the hook.

### Verified

On sdm_e10, whose hummer `fv_hummer_0` (object 131, type h_f624d98a, breakable 82 with 100 hp)
stands in a garage bay at (47.60, 16.93, -31.51): its own body 360 (476 triangles) and its blocker,
body 274 (112, `blocker of object 131`). `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, 15 fps
captures, the baseline main 1405d1b.

* **The slide** (`BF_MAP=sdm_e10 BF_TEST_MOVE_OBJECT=fv_hummer_0,4,57.6,-31.5,0,1 BF_TEST_TYPES=none
  BF_TEST_FREECAM=0.2,52.6,21.5,-20,0,-15 -- --test`, 100 frames): the hummer leaves the bay from 1 s
  and is at (57.60, -31.50) at 5 s, drawn where its collision is; the ticket's 10 m along x takes it
  through the bay's side wall (nothing stops the hook's slide), into the open on the other side.
* **Its collision and blocker where it is** (`BF_TEST_MOVE_OBJECT=fv_hummer_0,4,57.6,-31.5
  BF_TEST_GOTO=<x>,-24,<x>,-38 BF_TEST_GO_AT=5 BF_HELD_LOG=1 BF_MOVE_LOG=1`, 150 frames): at the new
  spot (x 57.6) Tex is held at z -29.36 to -29.44 "by body 274 (blocker of object 131)" and slides
  along it west; main's build without the move runs there to z -34.40 (held by object 52). At the old
  spot (x 47.6) he runs through to z -35.08 (object 52); main holds him at z -29.38 by body 274. The
  stop at the new spot is main's at the old one, 10 m east.
* **The AI's sweep** (`BF_TEST_NPC=0.3,shrike soldier@sdm_shrike,neutral,dummy,<x>,-24,18
  BF_TEST_NPC_MOTION=3,1,run,<x>,-38 BF_ENEMY_LOG=1 -- --test`, 135 frames): the Shrike driven
  through the new spot stops at z -29.37 to -29.44 and slides along the hummer (main: on to -34.41);
  through the old spot it runs on to -35.20 (main: held at -29.39 to -29.46). (Spawned without the
  height, 18, it stood on the bay's roof and ran over both spots on main too.)
* **Shots and the crosshair** (`BF_TEST_MOVE_OBJECT=fv_hummer_0,0,57.6,-31.5
  BF_TEST_GOTO=<x>,-24,<x>,-24 BF_TEST_FIRE=hip BF_SCENERY_LOG=1 BF_RETICLE_LOG=1`, 60 frames):
  facing the new spot the crosshair is on h_e48c8f5d at 10.2 m once it has moved, and the hummer
  takes Tex's shots, 100 -> 95.06 -> 89.52 ... -> 37.42 hp by 5.47 s, the same hits main's hummer
  takes at its own spot; main there hits breakable 3 (h_e739601c) behind, 15 m off. Facing the old
  spot the crosshair goes to h_e739601c at 15.8 m and the shots kill breakable 3: none hits the
  empty bay. The frames show the holes and sparks on the moved hummer.
* **The carry** (`BF_TEST_GOTO=47.6,-31.5,47.6,-31.5,22 BF_TEST_MOVE_OBJECT=fv_hummer_0,4,47.6,-25.5,0,1
  BF_MOVE_LOG=frame`, 105 frames): Tex stands on the hummer's top (feet 19.299) and rides it out of
  the bay, 0.30 m every 0.2 s from 1 s to 5 s, z -31.50 to -25.49 (the hummer's move: 6.01 m), his
  feet at 19.299 throughout. With a 30-degree turn on the way and Tex 1 m off its middle
  (`BF_TEST_GOTO=48.6,-31.5,...`, `...,47.6,-25.5,30,1`, `BF_MOVE_LOG=1`), he goes from (48.60,
  -31.50) to (48.59, -25.49) facing -180 throughout: carried by its position alone, as the game's
  rule has it.
* **Its decals** (sdm_e34's crate 206 of #301, `h_e45338bd`: `BF_MAP=sdm_e34 BF_NO_SQUAD=1
  BF_TEST_GOTO=-42.37,22.5,-42.37,40 BF_TEST_GO_AT=100 BF_CAMERA_AIM_AT=-42.37,29.4,28.3
  BF_TEST_TRIGGER=1.0-1.9 BF_TEST_MOVE_OBJECT=h_e45338bd,2,-41.37,28.89,45,3 BF_SCENERY_LOG=1`, 100
  frames): Tex's two bolts (1.27 and 1.73 s, 25 -> 14.52 hp) leave their hole at the bottom of the
  V on the crate's face; from 3 s the crate slides 1 m and turns 45 degrees, and the hole stays at
  the V's bottom in every frame (40, 52, 60, 68, 80, 99), none left in the air where the face was.
* **A shot's hole on a moving face** (the hole tied where the object stood at the hit; the review's
  fix, against d262171's build, which tied it where the object stood as the hole was laid): the same
  crate sliding 3 m in 1.5 s (`BF_MAP=sdm_e34 BF_NO_SQUAD=1 BF_TEST_GOTO=-46,24,-42.37,28.3
  BF_TEST_GO_AT=100 BF_CAMERA_AIM_AT=-42.37,29.75,28.3 BF_TEST_WEAPON=MK-ASLT BF_TEST_TRIGGER=1.1-1.6
  BF_TEST_MOVE_OBJECT=h_e45338bd,1.5,-42.37,31.89,0,1 BF_SCENERY_LOG=1`, 60 frames) takes three
  MK-ASLT rays (1.33, 1.47, 1.60 s, 25 -> 17.68 hp), and each hole is laid "on breakable 206 at
  [0.29, 0.66, -0.77] in its frame, where the shot met it; it has moved 0.40 m since the hit: taken
  on with it". Frames 40 and 59 show the three holes on the crate's face; d262171's build shows one
  of them in the air off the crate, over the floor. The two builds' pictures differ from frame 22 on,
  only around the holes (`capture_diff.py frames --list`). On sdm_e10 the hummer's back, its west
  face as it slides east (`BF_TEST_MOVE_OBJECT=fv_hummer_0,4,57.6,-31.5,0,1
  BF_TEST_GOTO=43.5,-31.5,60,-31.5 BF_TEST_GO_AT=100 BF_CAMERA_AIM_AT=48,18.0,-31.5
  BF_TEST_WEAPON=MK-ASLT BF_TEST_TRIGGER=1.5-4.5 BF_SCENERY_LOG=1`, 100 frames), takes 12 holes,
  each "moved 0.50 m since the hit" and laid at -2.11 to -2.87 m along the hummer in its frame, its
  back; the bay is too dark in the frames to see them. The tester's recipe, the hummer going away
  from Tex as he fires the minigun at its flank (`BF_MAP=sdm_e10 BF_TEST_WEAPON="RVG50 Minigun"
  BF_TEST_MOVE_OBJECT=fv_hummer_0,4,47.6,-41.5,0,1 BF_TEST_GOTO=47.6,-24,47.6,-24 BF_TEST_FIRE=hip
  BF_SHOT_LOG=1 BF_SCENERY_LOG=1 BF_MOVING_LOG=1`, 100 frames): its 24 holes on the hummer are each
  laid three frames after their hit, when the hummer has moved 0.50 m, and taken on to within 0.03 m
  of the flank's z that frame ("taken on with it, to [47.68, 18.73, -30.99]" for the first, the
  hummer at z -32.345 then; the flank is the hummer's z plus 1.355: body 360's faces facing +z there
  are at z -30.17 to -30.14 with the hummer at -31.51). d262171's build leaves the same 24 holes 0.46
  to 0.51 m in front of the flank. The two builds' pictures differ from frame 20 on, only around the
  holes (x 621-653, y 265-300).
* **A broken object stays where it broke** (sdm_e34's breakable 178, `h_128f3de2`, object 233 at
  (-61.58, 42.63), 1 hp, whose remains are body 252: a plate 0.3 m high with two posts on it;
  `BF_MAP=sdm_e34 BF_NO_SQUAD=1 BF_TEST_MOVE_OBJECT=h_128f3de2,3,-55.58,42.63,0,1 BF_TEST_HIT=2.0
  BF_TEST_HIT_NEAR=-59.58,42.63 BF_TEST_GOTO=-58.78,48,-58.78,36 BF_TEST_GO_AT=4.5 BF_HELD_LOG=1
  BF_MOVING_LOG=1 BF_SCENERY_LOG=1`, 105 frames): the hit breaks it 1.87 m along its slide ("t 2.000:
  object 233 has broken: it stays where it broke", after 14 moves), and Tex, run at one of the posts
  where the wreck is drawn, is held "by body 252" from 5.27 s at z 43.07 to 43.03, standing on the
  plate (feet 29.19): frames 78, 81 and 84 show him stopped at the drawn post. d262171's build slid
  the remains' collision on to the slide's end (46 moves), and its Tex ran through the drawn post to
  z 40.34, where a wall (body 92) held him. Crate 206 (no remains collision), broken mid-slide
  (`BF_TEST_HIT=2.0 BF_TEST_HIT_NEAR=-42.37,30.9`), stops its slide the same way.
* **Frame time** (`BF_MAP=sdm_e10 BF_TEST_GOTO=47.6,-24,47.6,-24 BF_FRAME_TIME_LOG=1`, 200 captured
  frames, three runs without and three with `BF_TEST_MOVE_OBJECT=fv_hummer_0,12,57.6,-31.5,0,0.5`,
  alternated; the frames after the 30th): the main schedules' median was 18.6, 31.5 and 23.6 ms
  without the move and 21.3, 29.6 and 19.3 ms with it. The runs of one build spread by 13 ms (the
  machine's other work; one run with the move stalled three times for 2.8-8 s), so the move's 17 µs
  a frame doesn't show: not measurably worse.
* **Unit tests** (`cargo test --lib arena::`): `a_moved_object_is_met_where_it_is`,
  `a_turned_object_is_met_in_its_new_pose`, `a_character_on_a_moving_object_is_carried`,
  `a_broken_object_leaves_its_remains_where_it_broke` (until #625, also that a liquid isn't made
  movable; now `a_moved_liquid_is_waded_where_it_is`); and
  play_moving.rs's `the_hook_reads`, `the_slide_goes_from_the_placement_to_the_end`.
* **Nothing changes where nothing moves.** Without the hook, 120 frames of each of five maps against
  main's build 1405d1b with `BF_STATE_LOG=1` (`tools/capture_diff.py frames` and `state`): the
  tutorial (`BF_TEST_GOTO=44,91,34.4,94.3 BF_TEST_FIRE=hip`), e34 (`BF_SCRIPT=off
  BF_TEST_GOTO=-83.39,-82.79,-43,-80,27 BF_TEST_FIRE=hip`), e05 (`BF_TEST_GOTO=43.96,-59.89,43.70,-59.74,48.5
  BF_TEST_FIRE=hip`), sdm_e34 (`BF_TEST_GOTO=14.7,84,14.7,112 BF_TEST_FIRE=hip`) and m09_b
  (`BF_TEST_GOTO=-1.89,-331.28,2.33,-327.03,9.5 BF_TEST_FIRE=hip`): 0 of 120 pictures differ on each,
  and the `state` lines differ in entity ids alone (and `lights.order`, which follows them), as two
  runs of one build do ([testtools/captures.md](../testtools/captures.md)). `BF_SCHEDULE_DUMP=1`
  lists every schedule's systems in the same order in both builds.

### Not done

* Routes: the navigation graph isn't changed by a move, so the AI's routes still go round the object
  where the level put it (its sweep and feelers meet it where it is). Vehicles 6. The same for an object
  the map editor's selection moves or deletes (#187).
* What hangs on the object (its lamps and effects, #308) and loose pickups on it don't go with the
  hook's move. The map editor's selection takes the lamps and effects along (#624, [editor.md](../editor.md)
  "What goes with a level object"), not the pickups.
* Nothing stops a moving object: the hook goes through walls, and a character in its way doesn't
  stop it either (the push-out moves him out of its way instead, "Test hooks" above).
* A character carried along isn't turned with the object (the game's rule: x and z alone), and one
  in the air isn't carried.
* An instant ray's sparks and debris (play.rs `world_hit`) play where the ray met the object at the
  shot, when the ray lands a few frames on (`Projectile::wait`): on a moving object that's off its
  face by the object's move in those frames. The hole is put on the face (`Shot::struck_pose`); the
  effect isn't. Worse, `world_hit` looks the material up again along the ray (`ray_material` to the
  shot's distance + 0.1 m), so once the face has moved more than 0.1 m away the ray meets nothing: the
  hit takes material 0's row (its debris h_030b8265) and plays no hit sound. The developer's run of the
  minigun at the receding hummer logs all 24 hits as "world material 0 ... sound none". The fix belongs
  with the sparks: keep the material from the shot, as a bolt's sweep does, and play in the struck pose.
* The hummer isn't registered as movable at a map's load (Vehicles 2, #554, [play/vehicles.md](../play/vehicles.md)):
  getting in and out of it leaves it where the level puts it, and registering it would make every
  query on its map look through its moving copies for nothing. The ride reads where it is through
  `Arena::moving_place` (`Vehicle::place`), so a hummer `BF_TEST_MOVE_OBJECT` has moved (that hook
  makes it movable) is offered, entered and left where it now stands: the exit spots and the camera's
  walls are measured there (the blocked-side runs of #554 put it by a wall that way). Vehicles 3
  (#555) registers it at its first drive (`Arena::movable`), not before, and each frame it moves puts its collision,
  model and scenery record where it has driven to (`move_placed`, this module's, shared); its body and wheels meet the
  faces round it without its own (`Arena::faces_near_except`: its parts, its blocker and its remains), which move with it.
