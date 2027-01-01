*Part of [testtools/](README.md), the former page `testtools.md`.*

## Verified

Test map, captures at 15 fps, frames looked at (the Frag at a rack, the Energy and Sonic, and the
Frag beside a dummy were thrown before #161 made the throw the game's, which now goes faster and
higher: where they land and who stands in a blast don't hold as written; not run again):
* Help: hidden at the start with "H: help"; `BF_TEST_HELP=2` shows the panel with the tools'
  line.
* Free camera and teleport (`BF_TEST_GOTO=0,10,0,10 BF_TEST_FREECAM=1.5,6,5,16,20,-30
  BF_TEST_FLY=2,3,0,0,1 BF_TEST_TELEPORT=3.5`): the view cuts to the pose and flies 6 m along
  the view while Tex stands still; the teleport puts him at 1.96, 4.91, where the crosshair ray
  from the flown-to pose meets the floor, with the follow camera behind him. `camera` put him
  under the camera (30, 40). (With a `BF_TEST_GOTO` goal off the start the autopilot walks him
  back: use one equal to the start.)
* NPCs (`BF_TEST_FULL_SQUAD=1 BF_TEST_GOTO=4.5,24,4.5,23.5 BF_TEST_FREECAM=0.5,17,2.5,14,90,-10
  BF_TEST_NPC="1,flint,enemy,dummy,1.5,15;1,hawk,friend,dummy,7.5,16;3,brutus,enemy,fight,4.5,9"
  BF_TEST_NPC_FIGHT=8,1 BF_TEST_NPC_TEAM=11,1 BF_TEST_NPC_REMOVE="13,2;14.5,all"
  BF_COMBAT_LOG=1`): the two dummies stand facing Tex and nobody fires at them; enemy Brutus
  (fight) opens up on the squad's Hawk and they fire back (Hawk, Flint, Brutus), the enemy
  Flint dummy in the line taking some of the squad's Brutus's shots; Brutus is knocked down
  and killed. Flint switched to fight is fired on by the squad and fires back; switched to
  friend, the firing stops. The removals take Hawk, then the rest.
* Spawning at the crosshair (`BF_TEST_NPC=2,hawk,enemy,dummy` with the free camera and the
  menu open): Hawk stands where the crosshair meets the floor; `aim` switched his team and
  removed him.
* A facing (#167; `BF_TEST_GOTO=0,8,0,8 BF_TEST_FREECAM=0.5,0,6,7,0,-35
  BF_TEST_NPC="0.3,flint,neutral,dummy,-4.5,0,,0;0.3,flint,neutral,dummy,-1.5,0,,90;0.3,flint,neutral,dummy,1.5,0,,180;0.3,flint,neutral,dummy,4.5,0,,270;0.3,flint,neutral,dummy,0,-3"
  -- --test`, frame 28 looked at): from left to right the four face +x (screen right), +z (the
  camera), -x and -z (away), logged "turned -90 / 180 / 90 / -0 deg"; the fifth, with no
  bearing, faces Tex as before ("turned 180 deg").
* Character types (#128, character-types.md "Verified"): a Shrike Soldier, Shrike Heavy and
  Shrike Hound (`@m09_a`), a Lesser Priest, a Filthy Mutant and a Feral Outcast by name each
  stand with their own model, skin and gun beside an NPC Flint ("NPC 2: enemy Shrike Soldier
  (dummy) at [2.00, -1.05, 14.00], type h_fcec1024"). The names: `shrike soldier@sdm_shrike`
  gave h_e08868ca, `mp_brutus` the deathmatch Brutus, `h_f678d520` m09's Shrike Heavy, `2` Hawk,
  `SHRIKE HOUND` the first loaded (dm's h_18ce0512); `h_e96829a0` (e34's, not loaded on the test
  map) "no character type h_e96829a0 in the loaded data". The menu (`BF_TEST_NPC_MENU=0.5`): the
  four, then "Brutus (mp_common/dm, 75 hp)", "Brutus (mp_common/sdm_bf, 75 hp)", "Confed Marine
  (mp_common/dm, 80 hp)" ..., "(1 of 55 character types)". The NPC run above, captured with
  main's build and this one: the same frames (within the noise of two runs of main's) and the
  same combat log, the spawn lines now naming the type.
* Sentry (`BF_TEST_FULL_SQUAD=1 BF_TEST_GRENADE_TYPE=Sentry BF_TEST_GOTO=4.5,24,4.5,24 BF_TEST_THROW=1,0.1
  BF_TEST_FREECAM="2.5,30,3,40,30,-25;8,9.5,2.5,29,30,-22" BF_TEST_TELEPORT=3,camera
  BF_TEST_NPC=9,flint,enemy,dummy,4.5,22 BF_SENTRY_LOG=1`): Tex sets one down, is teleported
  away with the squad following, an enemy Flint dummy is spawned 1.6 m from it and it goes off
  at the first check, killing him.
* Objects (`BF_TEST_GOTO=4.5,30,4.5,30 BF_TEST_FREECAM=1,4.5,2,25,0,-45
  BF_TEST_PLACER="1.2,medkit,0;3,Confed LZR-50,45;4.5,frag,0;6.3,Confed LZR-50,135"
  BF_TEST_PLACE="2;3.8;5.3;7" BF_TEST_FLY=...`): the copy stands at the crosshair, turned
  45 and 135 degrees as asked, and each click leaves the real one there. Walking over them
  (`BF_TEST_GOTO=4.5,30,4.5,12 BF_TEST_HEALTH=50 BF_TEST_GRENADE_TYPE=Sentry BF_TEST_THROW=0.3,0.1
  BF_TEST_PLACE="0.2,medkit h_f5123ace,4.5,26,0;0.2,sentry,4.5,22,0;0.2,Saryl-45,4.5,18,30"`):
  the Medkit goes into the inventory, "Took Sentry" (9 to 10), "Took Saryl-45" (the character
  respawned with it, 30 / 300; since the rack's swap, the Saryl-45 is a lying gun the prompt
  offers instead).
* Breakable scenery: `BF_TEST_GOTO=6,30,6,29.5 BF_TEST_FIRE=1 BF_CAMERA_PITCH=-0.12
  BF_TEST_PLACE="0.2,missile rack,6,18,0;0.2,radiation barrel,3.5,18,0;0.2,radiation
  barrel,9.5,17,0;0.2,supply crate,1.5,15,0" BF_SCENERY_LOG=1`: Tex's first shot stops on the
  rack (1 hp) and breaks it; its blast (Type 10, x10) breaks both barrels and the crate the
  next frame; the fireballs, the pieces flying, the rack's stand left behind; and the shot no
  longer flies on through it into Flint 18 m behind (it did before `ray_hit` met the boxes).
  A Frag thrown at a rack (`BF_TEST_THROW=1,0.6 BF_CAMERA_PITCH=-0.15`, rack at 6,16, barrel at
  8,11): the blast breaks the rack 4.5 m away, and the rack's area the barrel 9.6 m from the
  blast, outside the Frag's 8 m. A barrel hit next to a rack (`BF_TEST_HIT=1.5
  BF_TEST_HIT_NEAR=3.5,18`): the barrel goes, the rack stays (the data's Type 3 x0). The
  rack's see-through copy shows turned 30 degrees.
* The hand-over (`--test BF_TEST_INSTANT_KILL=0 BF_TEST_GOTO=4.5,24,4.5,24 BF_TEST_FIRE=1
  BF_TEST_NPC="1,brutus,enemy,fight,12.5,14" BF_TEST_SELECT=0,2.2 BF_TEST_NPC_FIGHT=4,1
  BF_SHOT_LOG=1`): the squad's Brutus, firing at the enemy Brutus, is taken control of at
  2.8 s; his body turns from 116 degrees off onto the crosshair within 0.4 s (`BF_SHOT_LOG`:
  residual 106 at 2.93 s, 10 from 3.33 s on, the standing aim's own) and his shots follow the
  crosshair (dir along the ray), where before the fix they stayed on the old target for 6 s and
  more.
* Energy and Sonic (`BF_TEST_FULL_SQUAD=1 BF_TEST_GRENADE_TYPE=Energy` / `Sonic BF_TEST_GOTO=4.5,24,4.5,24
  BF_CAMERA_PITCH=-0.4 BF_TEST_THROW=1.5,0.3
  BF_TEST_NPC="0.5,flint,enemy,dummy,4.5,18;0.5,tex,enemy,dummy,6,16;0.5,hawk,friend,dummy,3,15"
  BF_TEST_INSTANT_KILL=0 BF_COMBAT_LOG=1`): each bolt and ring lands on its own body, the NPCs
  at their places ("flint (NPC 1)" 1.4 m out, the squad's Flint 2.6 m out, each its own
  damage); Tex, the thrower, takes his own share (33.2 at 7.4 m), the NPC Tex the blast's
  (77.4 at 1.9 m).
* A Frag beside a dummy (`BF_TEST_THROW=1.5,0.3`, enemy Flint dummy at 4.5,19, friend Hawk
  set to fight at 7,19): Flint stands where he was put, hurt (2.6 m); Hawk dives off to 10.8,
  18.0.
* The main game is unchanged (after #85 merged): `BF_MAP=sdm_e34 BF_TEST_GOTO=0,0,0,-20
  BF_TEST_FIRE=1 BF_TEST_HIT=2`, 75 frames, the same as main's build but for frames that also
  differ between two runs of main's own build (frames 2-3 and a few 1-level pixels: run to run
  noise); on the test map the Sentry's
  `BF_TEST_HOSTILE=flint,4,0,0.5` run logs the same checks and blast (a few pixels of smoke
  differ: effect seeds come from entity numbers, and the tools add an entity).
* Putting pickups back (Home, `BF_TEST_RESET_PICKUPS`; `BF_PICKUP_LOG=1 BF_TOOLS_LOG=1`, frames
  looked at). The grid's two medkits (`BF_TEST_GOTO=0,0,0,0
  BF_TEST_FREECAM='0.5,-1.4,2.5,-12,0,-36.5;1.8,<same>;2.7,<same>' BF_TEST_TELEPORT='1.2;2.4,camera;4.5'
  BF_TEST_RESET_PICKUPS=3.3`: the free camera 5.6 m off looking at their spot, Tex teleported onto
  it, away and back): both lie on the floor in frame 8; Tex lands on them at 1.20 s and takes
  them ("2x Medkit", medkits 2; the spot is bare in frame 28); he is teleported 6 m off at 2.40 s;
  the hook at 3.33 s puts both back ("2 of 44 pickups put back: Medkit at [-2.10, -0.75, -17.60],
  Medkit at [-0.70, -0.75, -17.60]"; "2 pickups put back" under the camera from frame 50): they
  fall and come to rest where and as the first ones did (frame 66 against the frames 15-70 of a
  run with no take: the same two poses, the same places), and the teleport back at 4.53 s takes
  them again ("4x Medkit" with the earlier line's two, medkits 4). The same with the grid's DNA
  canister (a camera at `2.1,2.5,-9`: taken at 1.27 s, put back at 3.40 s, listed again by
  `late_pickups`, taken at 4.60 s) and with the object tool's pickups
  (`BF_TEST_PLACE='0.2,medkit h_f5123ace,3,-3,0;0.2,medkit h_192d5337,4.5,-3,0,2.0'`, the second
  dropped from 2 m: taken at 1.27 s and the editor's placements 1 and 2 `Gone` at 1.33 s; put
  back at 3.40 s, the second dropping again from 2 m (frames 58-60), both `Here` at 3.47 s; taken
  again at 4.60 s and `Gone`; the dropped one came to rest at 4.9, -2.9 both times). In the edit
  mode (`BF_TEST_EDIT=1.8,-1.4,2.5,-12,0,-36.5 BF_TEST_RESET_PICKUPS=2.5 BF_TEST_PLAY=3.5`): "2
  pickups put back" on the edit status line at 2.53 s with both medkits on the floor in the edit
  camera's view; F5 plays from the pointer's place and Tex takes them at 3.67 s. On a level
  (`BF_TEST_GOTO=-51.7,82.1,-51.7,82.1 BF_TEST_LEVEL='0.5,sdm_e34' BF_TEST_ON_MAP=2
  BF_TEST_PLACE='1.0,medkit h_f5123ace,-52.4,82.1,0'`): the medkit placed there is taken at 1.07
  s, "1 of 1 pickups put back" at 3.07 s (the shelf has the placed one alone; the level's own
  stay taken) and it's taken again at 3.20 s. With nothing taken: "0 of 46 pickups put back" and
  nothing moves.
* Not tested in a capture: the keys themselves (the hooks drive the same code, but the key
  and mouse handling is only read, not run; Home included), PageUp / PageDown, Shift+Delete.

Every character type (#180), `--test` with `BF_TOOLS_LOG=1 BF_COMBAT_LOG=1 BF_ENEMY_LOG=1`,
captures at 15 fps, frames looked at:
* The menu: "NPC menu: 128 entries" (55 with `BF_TEST_TYPES=none`, 65 with `terrorists`),
  among them "Red Hand (e05, 31 hp)", "Red Hand (e13, 128 hp)", "Red Hand (tutorial, 23 hp)",
  "Terrorist (e16, 57 hp)", "Terrorist (m03_c, 25 hp) h_0571d345", "Terrorist (m03_c, 25 hp)
  h_11fe9c5e", "Terrorist (m08_a, 72 hp)", "Subversive (m03_c, 36 hp) h_0de6c6dd", "Subversive
  (m03_c, 36 hp) h_1597807e", "Subversive (m08_a, 88 hp)". After a switch to e16
  (`BF_TEST_LEVEL=0.5,e16 BF_TEST_ON_MAP=2 BF_TEST_NPC_MENU=0.8`) the menu reads "(1 of 128
  character types)" there too (e16's own two come from its level: "71 more").
* The ten terrorists by key in a row (`BF_TEST_GOTO=6,30,6,30 BF_TEST_FREECAM=0.3,6,2.4,24,0,-5
  BF_TEST_NPC="0.5,h_12073efa,enemy,dummy,-0.75,14;..."`, 1.5 m apart): each stands in its idle
  with its model, skin and LZR-23: the Red Hands' red-marked armour, the Terrorists' black, the
  Subversives' olive.
* Fights (`BF_TEST_FULL_SQUAD=1 BF_TEST_INSTANT_KILL=0 BF_TEST_GOTO=6,30,6,30 BF_TEST_FREECAM=0.3,6,7,36,0,-25`, each
  `enemy,fight` 14 m in front of the squad): e05's Red Hand, m03_c's Terrorist and m08_a's
  Subversive fire on Tex ("Red Hand (NPC 1) -> tex: ... = 2.15"), the squad fires back, and each
  dies (ragdoll, blood) with its death line from terrorist_chatter ("Red Hand's death line
  e0027b57 of 18"). Gunthar Ghent, Edward Kingman, the Militia, McTavish and the Supermutant (HP
  set to 60) all fire and take hits; Ghent and Kingman die with their lines, the squad falls
  before the rest. The Hunter Lord, a Shadoon, the Feral Shaman, the Seer Spy, e13's Fire Hound,
  Corporal Stout and m01_a's Feral Colonist (HP 40) all fire, are hit and die, each with its
  death line.
* `BF_DUMP_TYPES=1` on `--test` gives the full dump's line: "128 character types (0 models not
  loaded, 0 without a motion set, 0 without clips; 30 MOTION clips missing), 22 motion sets",
  and each of the 128 types' blocks (model bones and vertices, face clips, motion set and
  clips, flesh, HP, weapons, chatter loaded) is the same as `BF_DUMP_TYPES=all`'s, which loads
  the whole archives.
* Unchanged: the rack (27 weapons) and the pickups (44); the NPC run above with
  `BF_TEST_TYPES=none` and with the default: the same log, and the frames differ only as two
  runs of `none` differ from each other (a few pixels of effects in 128 of 240 frames, both
  ways). With `none` the `BF_DUMP_TYPES` outputs on `--test` and with `all` are the same as
  before the change (`Game::load_archive`'s parts were split out for this).
* Cost (this PC, 20 threads): the data loads in about 2.9 s against 1.9 s with `none` (the
  types 0.8-0.9 s, 1.7 s on a cold file cache; with the threads bounded to one per core, measured
  later with the PC busier, 1.7-1.9 s while the unchanged weapon step took 1.7-2.1 s instead of
  1.2 s); the window's start to its first frames takes
  8-10 s either way. The process is about 145 MB larger (`BF_TOOLS_LOG`'s "process 1074 MB"
  against 931 MB; `terrorists` 963 MB), mostly the objects' whole .ivd / .ipn of the archives
  whose models it takes. Every level switch of the session loads them again with the test
  map's weapon data.

The world menus and air placement (#116), captures at 15 fps with `BF_TOOLS_LOG=1`, frames
looked at:
* The scan: "53 levels, 51 with a sky, 50 with a music bank (listed in 1.5-2.6 s)": every zone
  of the game's list but sdm_m07 and m07_c has a sky mesh; mp2, mp3 and mp6 have no music.
* Skies on the test map (`BF_TEST_GOTO=0,10,0,10 BF_TEST_FREECAM=0.5,0,3,12,0,12
  BF_TEST_SKY_MENU=0.6 BF_TEST_SKY="2,sdm_e34;5,sdm_e10;8,none;9.5,sdm_e34"`): the black
  background gives way to sdm_e34's mountains and clouds (4 layers at 0,100,0, background 0.76
  0.71 0.52, about 1 s to load), then sdm_e10's hazy olive sky (2 layers at 0,-500,0), black
  again with none, and sdm_e34's at once the second time (made ready already).
* Skies on sdm_e34 (`--test BF_MAP=sdm_e34 BF_TEST_GOTO=-44.4,15.5,-44.4,16.3
  BF_CAMERA_PITCH=0.3 BF_TEST_SKY="2,sdm_e10;5,e01;8,none;10,map"`): its own clouds, sdm_e10's,
  e01's night sky with its moon (7 layers), the beige background alone with none, its own again.
* Music (the same runs, `BF_TEST_MUSIC=...`): sdm_e10 "music ferix_action8, ambience
  amb_ferix_02", next "sdm_e13: music tmp_full-on1a-f, ambience amb_singe_02", sdm_e40
  "creepy_estuary_mutant_01, light_bird_bed_1", off, the map's own "caspian_action20": the
  pairs maps.md's table lists. On sdm_e34 prev / next go from its own bank: sdm_m03, back to
  sdm_e34, then sdm_e01; after off, next starts at the list's first (sdm_e40).
* In the air (`BF_TEST_GOTO=4.5,32,4.5,32 BF_TEST_FREECAM=0.5,2,2,28,0,-12 BF_TEST_AIR=0.8,5
  BF_TEST_PLACER="1,medkit,0;5,Confed LZR-50,45;8,supply crate,0;10,frag,0"
  BF_TEST_PLACE="4;7;9;11;12,radiation barrel,9,18,0;12,medkit,10,20,0,3"` and flights between):
  each copy hangs 5 m along the crosshair, 2.46 m up, a cyan line down to a ring on the floor;
  the medkit, the LZR-50 and the Frag each drop from there when placed and land on the floor
  under it ("came to rest at [3.67, -0.89, 23.55]" for one, the medkit put 3 m up at 10, 20 at
  [10.68, -1.00, 20.14] 1.6 s later); the supply crate hangs where its copy was, a yellow ring
  round its foot; the barrel put at height 0 stands on the floor.
* On the ground (the follow camera, `BF_CAMERA_PITCH=-0.6 BF_TEST_PLACER="1,supply crate,30"
  BF_TEST_PLACE=3`): the copy stands on the floor under the crosshair, no line or ring, and the
  crate is put there ("on the ground", y -1.05).
* The medkit's copy didn't show in the air (and by the same cause on the ground): its texture's alpha is a
  shine mask (about 0), which the see-through copy took for coverage. The copy of an opaque
  surface now keeps its colours only (its texture with full alpha).
* Switching (`BF_TEST_FULL_SQUAD=1 BF_TEST_LEVEL="3.5,sdm_e34;3,flat;3,sdm_e10;3,m01_a;3,flat"`, with an enemy
  Flint, a supply crate, a medkit in the air, sdm_e10's sky, sdm_e40's music and the free
  camera on the first map): six maps in a row, no panic. Each "left <map>: 6 entities remain (6
  from before it, 0 of its own), 0 sounds"; each new one starts with "6 from before it", its own
  sky layers and music only, "squad 3 (0 NPCs), 0 placed boxes" and the tools closed (the free
  camera off). sdm_e34 lists 38 breakables, sdm_e10 13, m01_a 71, the flat floor 0. m01_a loads
  (the player at 0, 0: missions have no start points, levels.md).
* The tools on a map switched to (`BF_TEST_ON_MAP=2`, the test map then sdm_e34 then mp1): the
  free camera, a medkit dropped from the air (it fell on Tex, who took it), a missile rack
  hanging, an enemy Hawk dummy under the crosshair, e40's sky, music; then on mp1 the
  deathmatch arena alone ("squad 0"), with its own 7 sky layers.
* Missions, one per act (`BF_TEST_LEVEL="2.5,tutorial;2,e05;2,m05_c;2,m09_b;2,m14_d;2,sdm_e10;2,flat"`
  with `BF_TEST_LEVEL_FAIL=sdm_e10`): tutorial (71 breakables), e05 (56), m05_c, m09_b (360) and
  m14_d each load and play (at 0, 0: views from inside or under the scenery). sdm_e10's load
  panicked as asked: "sdm_e10 didn't load: back to m14_d", m14_d came back with the note "sdm_e10
  didn't load (the loading thread stopped): m14_d instead" on screen (frames 208-224; now without the reason, see below), and the
  next entry took it to the test map. Each "left ..." line: "0 of its own"; the screenshots on
  their way are left to finish (all 260 frames saved). Picks during a load: "sky pick ignored:
  still loading the sky of sdm_e34", the same for music.
* `--test BF_MAP=mp1`: "squad 0", alone as through L.
* A red frame at each switch: the damage tint's quad (play_grenade.rs `tint`), made anew for
  each map's camera, started at its deepest red for a frame. It starts at the tint of the moment
  (none) now: 0 red frames in 660 over 20 switches (a frame counted red when its mean red is
  over 1.6 times its green and blue), where the earlier run had them on the switches' first
  frames. The first two frames of a level can still show its clear colour alone, before its
  meshes are on the GPU.
* Memory over 20 switches (sdm_e34 and the flat floor in turn,
  `BF_TEST_LEVEL="2,sdm_e34;2,flat;..."`, `BF_TOOLS_LOG` prints the asset counts and the
  process's working set at each map's start and between maps): the asset counts are the same on
  every visit (the flat floor: meshes 150, images 359 (28 MB), materials 1681, sounds 8; sdm_e34:
  meshes 558, images 486 (45 MB), materials 2823, level materials 142, one lamp buffer; no
  clips or graphs), so nothing of Bevy's assets is kept. What grew was each level's collision
  (`arena::Arena`), leaked on purpose ("a few MB a map"): it's freed now (an `Arc`, dropped when
  the next map's replaces it). The working set settles instead of climbing: the flat floor
  918, 987, 995, 999, 1027, 1040, 1076, 1083, 1081, 1079 MB on visits 1-21, sdm_e34 985 ...
  1066, 1075, 1079, 1081, 1089, 1085 MB (private bytes 1262-1367, flat over the last eight
  visits). The first visits' rise is the allocator and the renderer's caches filling once. (#1058 measured
  that rise over 41 restarts, and it isn't all so: two leaks of bevy's never settled, and the heap came
  apart a little more with every map. The recipe, what grew and what stops it: [memory.md](memory.md).)
* A bank picked before the level list is in (`BF_TEST_MUSIC="0.6,sdm_e10;4,next"`, the list in
  at 1.5 s): next plays sdm_e13, the bank after sdm_e10 (it went to the list's first before):
  the picked level is kept and looked up in the list when it's needed.
* The note for a level that didn't load is short ("sdm_e10 didn't load: flat instead", the
  reason in the log), clear of the radar.
* Capturing across a switch panicked once: `end_play` despawned a screenshot the renderer was
  still finishing. It's left alone now, with its observer (the save to disk: without it the
  last frame before a switch wasn't saved).
* Not tested: the keys and the mouse (Y, U, L, Left / Right, Shift + the wheel, the clicks):
  the hooks drive the same code. A real load failure (none found: the fallback was driven by
  BF_TEST_LEVEL_FAIL), the second step of the fallback (the test map when the map it came from
  fails too). Mission zones other than the six above.

The scenery menu (#185), `--test` with `BF_TOOLS_LOG=1`, captures at 15 fps (60 for the
grenade), frames looked at:
* The list: "test tools: scenery of 53 levels, 2412 pieces (19671 placements of 675 types),
  listed in 0.5 s", the counts the decoded XML gives (`decompiled/xml`, the same rule).
* As in its own level: Bulgar's barracks set (sdm_e34:0, h_0baf091a, 19 parts) hung 40 m over a
  hill of sdm_e34 (`BF_MAP=sdm_e34 BF_TEST_SCENERY_PLACE="0.3,sdm_e34:h_0baf091a,-73,-40,-29,40"`),
  turned as its level turns the original (-29 degrees), and seen from the same offset from each
  ((12, 6, 14) m, `BF_TEST_FREECAM`): the walls and pillars clear of the original's cactus match
  its pixels (95% within 8 levels, mean colour 34.4 38.8 38.5 against 34.5 39.0 38.6). On the
  flat floor from that offset: the same geometry and textures under the flat floor's warmer key
  light (and from 49 m away, its fog: 25 to 90 m, where sdm_e34's starts at 50).
* Collision, on the flat floor, with Bulgar's Kingman silo (sdm_e34:4, h_ebace085, 15 m across,
  14 m tall):
  * Tex running at it from 32 m (`BF_TEST_FULL_SQUAD=1 BF_TEST_GOTO=4.5,10,4.5,-60
    BF_TEST_SCENERY_PLACE="0.3,sdm_e34:4,4.5,-30,0" BF_MOVE_LOG=1`; the squad since #302) stops at its wall (z -22.5,
    its face -22.4) and stays there, running into it; Flint stops beside him. (At the capture's
    0.4 m steps he ends about 0.1 m from the wall rather than his 0.4 m radius: the arena's
    push-out, on a level's walls the same.)
  * Teleported onto its roof from the free camera (`BF_TEST_FREECAM="0.3,-40,25,-8,0,-80"
    BF_TEST_TELEPORT=2.5`, silo at -40, -15): "teleported tex to [-40.00, 12.36, -11.32]", he runs
    across the roof, "walks off a ledge at [-40.0, 0.0, -22.6]: 13.0 m to the floor" (its edge)
    and "lands at [-40.3, 0.0, -27.7] after a 13.0 m drop".
  * Firing at it from 7 m (`BF_TEST_FIRE=hip`, `BF_SHOT_LOG=1`): every shot ends at 6.7 m, where
    each ended on the floor at 15 m before it was placed; a mark on the wall.
  * A Frag thrown at its wall from 4.4 m (`BF_TEST_GRENADE_TYPE=Frag BF_TEST_THROW=2,0.8
    BF_CAMERA_PITCH=0.1 BF_CAPTURE_FPS=60 BF_GRENADE_LOG=1`): "down 0.50 s after leaving the
    hand, 2.2 m from the thrower", back off the wall; the same throw without it, 11.1 m.
  * Bulgar's 39 m rock ridge (sdm_e34:1; the squad's members with `BF_TEST_FULL_SQUAD=1` since
    #302): Brutus and Hawk climbed it ("hawk walks off a ledge ...
    4.8 m to the floor"); Tex, running into its steep end, went into it: a slope steeper than
    about 51 degrees (under the 65-degree wall limit, so not a wall) rises more than the 0.5 m
    step in one 0.4 m capture step. That's the demo's floor rule on any level. Since #285
    (`BF_TEST_GOTO=4.5,10,4.5,-60 BF_TEST_SCENERY_PLACE="0.3,sdm_e34:1,4.5,-30,0"
    BF_TEST_SPRINT=1.0 BF_INSIDE_LOG=1`) he runs up its steep end in the ground step's 0.12 m
    steps and along its flank; where the flank steepens past 65 degrees (at 6.1 s, and once more
    before 8.5 s) he's on it as on terrain too steep to stand on and slides down it to its foot,
    and sprints on along it to the goal at z -60, never in it: nothing logged
    ([maps.md](../maps/rocks-and-boulders.md), Rocks and boulders).
* In the air (`BF_TEST_FREECAM="0.3,-30,4,10,0,5" BF_TEST_SCENERY="0.5,sdm_e34:13,45"
  BF_TEST_AIR=0.6,12 BF_TEST_SCENERY_PLACE=2.5`): the see-through cactus hangs 12 m along the
  crosshair with the yellow ring at its foot, turned 45 degrees; the click leaves it "7.08 m up
  (hangs) turned 45 deg", the copy still at the crosshair as the camera flies on.
* Twelve of sdm_e34's pieces placed over two runs, one a frame as each was built: the barracks
  set, the silo, a water tower, two sheds, a catwalk with its ramp, two rocks, the cactus.
* Common's two pieces (m02_a:46 and m02_a:48, blue hologram markers) built from common.tgz.
* Memory and load (`BF_TEST_SCENERY` picking the largest piece of 30 levels in turn, 0.8 s
  apart; 26 were reached, the first while the list was still being read; three pieces placed on
  the way): each archive read in 0.02-0.08 s on its thread (4-16 MB of vertex, collision and
  texture data held), its Game started in 0.3 ms on the main thread, each piece built in 0-5 ms
  (the barracks' 172 meshes in 3 ms). The process's working set: 1071 MB at the map's start,
  1089 MB once the list was read, 1094-1143 MB while browsing, 1135 MB at the end; images 401,
  at most 542, 431 at the end; at most 7 pieces built and not placed (6 and the one picked).
* A level switch with two pieces on the flat floor (`BF_TEST_LEVEL="4,sdm_e34;3,flat"`): "left
  flat: ... 0 of its own"; back on the flat floor its assets are as before any piece (meshes
  152, level materials 0, buffers 0).
* Unchanged: sdm_e34 (`BF_MAP=sdm_e34 BF_TEST_GOTO=0,0,0,-20 BF_TEST_FIRE=1 BF_TEST_HIT=2`, 75
  frames), whose objects `spawn_level` now makes with `object_parts`: frame for frame the same as
  main's build. The flat floor's NPC run (the "NPCs" check above, to 7 s): the same as main's
  build (effects' noise: at most 0.005% of a frame's pixels), and with a piece placed out of view
  (so the floor has its arena): the same combat log (65 lines) and the same frames but for the
  "Placed ..." message.
* Not tested: the keys and the mouse (P, Up / Down, Page Up / Down, the wheel, the click): the
  hooks drive the same code. Missiles and the AI's sight at a piece (they meet the world through
  `hit_normal` and `ray_hit`, as the shots and the teleport's crosshair above do). A piece lit by
  a mission's lamps.

The squad and the music (#302), `--test` with `BF_MUTE=1 BF_BACKGROUND=1 BF_TOOLS_LOG=1`,
captures at 15 fps, frames looked at:
* The start (`BF_TEST_GOTO=0,8,0,8 BF_SOUND_LOG=1`): "test map: the squad at the start: 3 tex (tex
  leads)", the audit's "squad 0 (0 NPCs)"; the radar has Tex's face at the top alone, the other
  three places dark (no face, tab or channel fill; the channels' outlines stay). "test map: its music, m04_a's bank,
  loading", then about 1.5 s in "test tools: music of m04_a: music test_casp1_amb01 x1.00,
  ambience ambience19-2ch x0.80 (BF_MUTE: not played)".
* Filling (`BF_TEST_SQUAD_MENU=0.5 BF_TEST_SQUAD_SLOT="1.0,0,shrike soldier@m09_a;1.5,2,shrike
  heavy@sdm_shrike;2.0,1,hawk"`): each one made at its formation place round Tex ("squad slot 1
  (Brutus's place): Shrike Soldier (m09_a, 73 hp) (h_fcec1024) at [1.50, -1.05, 11.25], was
  empty"), with its type's model, clips and gun; the radar a "?" at Brutus's place (m09_a's
  Shrike Soldier has no portrait), sdm_shrike's Shrike Heavy's portrait at Hawk's, Hawk's face at
  Flint's, the four health channels; the panel lists the slots and the types. Seen from above
  (`BF_TEST_SQUAD="shrike heavy@sdm_shrike,shrike soldier@m09_a"` beside NPCs of the same two
  types, `BF_TEST_FREECAM`): the members solid, in formation behind the NPCs, the same models.
* Control (`BF_TEST_SQUAD="shrike soldier@m09_a" BF_TEST_SELECT=0,1.0 BF_TEST_GOTO=0,8,0,-20
  BF_TEST_GO_AT=3.0 BF_MOVE_LOG=1`): "SHRIKE SOLDIER" with the chevrons toward Brutus's place, the
  cut at 1.5 s; from 3 s it runs to the goal on its MOTION table's run (clip 38, about 5 m/s),
  behind it its type's camera (1.55 m at 10 degrees, so close the body fades), Tex following.
* The player's type (`BF_TEST_SQUAD=flint BF_TEST_SQUAD_SLOT="2.0,me,shrike heavy@sdm_shrike"
  BF_TEST_GOTO=0,8,0,-20`): Tex, running, becomes the deathmatch Shrike Heavy where he was ([-0.01,
  -1.05, 3.83]), on his heading, and it runs on to the goal on its own run (clip 37); the camera
  eases to its 3.2 m boom, the bars to its 55 HP, the weapon panel to its gun (80 / 600), its
  portrait at Tex's place; "You're Shrike Heavy (mp_common/sdm_shrike, 55 hp) now", and at the
  rack "Shrike Heavy cannot pick up Rail RVR."; Flint follows.
* Death and hand-over (`BF_TEST_SQUAD="shrike soldier@m09_a,flint" BF_TEST_SELECT=0,1.0
  BF_TEST_DIE=3.0 BF_ENEMY_LOG=1 BF_PICKUP_LOG=1`): the controlled Shrike dies with its type's death
  line ("Shrike Soldier's death line fb465ea7 of 3"), drops a memory chip, the death camera circles
  it with the skull at its place, "TEX" and the chevrons up, and control passes to Tex, who takes
  the chip.
* Emptying and replacing (`BF_TEST_FULL_SQUAD=1 BF_TEST_GOTO=0,8,0,7.5
  BF_TEST_SQUAD_SLOT="1.0,me,empty;1.5,1,empty;2.0,2,shrike heavy@sdm_shrike;2.5,0,flint"
  BF_TEST_KILL=2 BF_COMBAT_LOG=1`): "Your own slot can't be emptied: give it a type"; Hawk killed
  (her skull), Flint's slot emptied (her face, tab and channel fill gone, the outline stays), the dead Hawk replaced by a
  Shrike Heavy where she fell (its portrait and channel fill back; it takes her chip), which Tex's fire
  kills (its death line f80210fa, its chip, the human skull), and Brutus's place given Flint (her
  face at the bottom).
* The editor's edit mode: editor.md, "The squad menu in edit mode".
* A level (`BF_MAP=sdm_e34 BF_TEST_GOTO=-44.4,15.5,-44.6,15.1 BF_TEST_SQUAD="3:shrike heavy@sdm_shrike"
  BF_TEST_SQUAD_SLOT="1.0,0,shrike soldier@m09_a" BF_TEST_LEVEL="2.5,flat"`): sdm_e34 keeps its four
  ("squad 3"; `BF_TEST_SQUAD` is the test map's), Brutus replaced by the Shrike Soldier ("?" at his
  place); the switch back starts the test map with the Shrike Heavy leading alone in Tex's place
  ("squad 0"), and m04_a's music loading.
* The panels (`BF_TEST_GOTO=0,8,0,7.5 BF_TEST_HELP=0.5 BF_TEST_SQUAD="shrike soldier@m09_a"
  BF_TEST_SQUAD_SLOT="1.0,me,feral outcast" BF_TEST_SQUAD_MENU=1.5`): the controls panel's first line
  "Feral Outcast idle ...", its 1-4 line and the tools' T line; "You're Feral Outcast (mp_common/dm,
  75 hp) now", the dm feral's portrait at Tex's place.
* Unchanged, against main's build (a6b3af4, the same hooks): sdm_e34's `BF_TEST_GOTO=0,0,0,-20
  BF_TEST_FIRE=1 BF_TEST_HIT=2` (75 frames) frame for frame. The test map with
  `BF_TEST_FULL_SQUAD=1`: the NPC run above (135 frames) with the same combat log (51 lines), the
  frames the same but for a tracer's streak at frames 59-64 (effects' seeds follow entity numbers:
  the HUD's four "?" are new entities); the death and hand-over (`BF_TEST_DIE=1`, 100 frames) with
  the same chip lines, the frames but for the chevrons' phase (it runs on real time) and the blood
  mist's particles. Recipes with a squad hook and no flag: pickups.md's dead squad member's guns
  (`BF_TEST_KILL=1 BF_TEST_SWAP=4.0,7.0`), grenades.md's hand-over during a throw
  (`BF_TEST_SELECT=1,1.6`), skills.md's crosshair on the stealthed Hawk (`BF_TEST_HOSTILE=hawk
  BF_TEST_SQUAD_SKILL=hawk,2.0`; since #333 the hook goes through Toggle Ability's goal, which
  runs for the held Hawk too: its 75 frames the one-shot request's to the pixel, its log with the
  goal's lines added) and this page's hand-over (`BF_TEST_SELECT=0,2.2`): their logs
  main's line for line but for the loading times; the crosshair run's 75 frames the same, the
  others but for a few dozen pixels where the members, running through the pickup grid at the
  start, kick a loose item a little differently (before #356 removed the kick) (the order of two systems Bevy leaves open, which
  the new systems shift: two runs of either build agree there).
* `cargo test --bin bf_play`: the slot changes (`play_testsquad.rs` tests: the controlled slot
  changed in place and not emptied, a member replaced or removed, an empty slot filled before the
  NPCs at its formation place, a roster applied).
* Not tested: the keys and the mouse themselves (T, Left / Right, Up / Down, the wheel, Page Up /
  Down, Enter, the click, Delete): the hooks drive the same code from the menu's asks on. V's "has
  no special skill" (the key's only). The music heard: under `BF_MUTE` only its log.

After the review (the product owner's two decisions and the review's points), the same way:
* A level in a test session (`--test BF_MAP=tutorial BF_TEST_GOTO=46,-20,46,-20`, 30 frames): the
  tutorial's Tex alone with the four faces and their tabs, as on main; plain `--test`
  (`BF_TEST_GOTO=0,8,0,7.5`): Tex's face alone.
* A lone death (`BF_TEST_GOTO=0,8,0,7.5 BF_TEST_SQUAD=none BF_TEST_DIE=1 BF_TEST_HELP=3.0
  BF_TEST_SQUAD_SLOT="7.0,0,hunter lord@mp_common/sdm_shrike" BF_COMBAT_LOG=1 BF_PICKUP_LOG=1`, 150
  frames): Tex dies at 1.07 s (his skull at his place, the chip dropped), H's hook at 3.07 s on time
  over the body, "t 5.13: tex died alone: respawned after 4 s at [-0.00, -1.05, 8.00]": standing
  where he fell, "Respawned", his face back, full health; he takes his chip at once ("Memory Chip
  Recovered!"); his old guns lie at his feet. The member hook at 7.07 s, on time ("squad slot 1
  (Brutus's place): Hunter Lord (mp_common/sdm_shrike, 80 hp)": the menu's label form accepted),
  its portrait at the bottom.
* A death recipe (play.md's death box, `BF_TEST_DIE=2.0 BF_TEST_GRENADE_TYPE=Energy`, 140 frames):
  "the squad at the start: 0 brutus, 1 flint, 2 hawk, 3 tex (tex leads; BF_TEST_DIE: the four)",
  the death camera, "BRUTUS" and the cut to him with his box at full, no respawn.
* The arena in edit mode (`--edit BF_MAP=mp1 BF_TEST_SQUAD_SLOT="1.0,0,flint;1.5,me,shrike
  soldier@m09_a"`): "Flint refused: No squad here: the map is played alone", the leader's type
  taken ("(the roster, for play)").
* The combat log (`BF_TEST_SQUAD="shrike soldier@m09_a"` against an enemy Brutus set to fight):
  "Shrike Soldier -> brutus (NPC 1): roll 6.67 ...", the squad member named by its type as shooter
  and as victim.
* The controls panel keeps main's first line ("tex idle clip 48 ..."); its 1-4 line names the four
  and T.
* A lone death of a type with a stamina shield (`BF_TEST_GOTO=0,8,0,7.5 BF_TEST_SQUAD="3:shrike
  heavy@sdm_shrike" BF_TEST_SUICIDE=1.0`, 110 frames): before, X's hurt of its hit points went to
  the shield and it lived; with `enemies::lethal` it falls at 1.07 s, and "t 5.07: Shrike Heavy died
  alone: respawned after 4 s at [0.00, -1.05, 8.00]", "Respawned" over it standing where it fell.

The predefined squads (#339), `--test` with `BF_MUTE=1 BF_BACKGROUND=1 BF_TOOLS_LOG=1`, captures at
15 fps, frames looked at (the six rows come from the data: "squad menu: 6 predefined squads", each
with its types and keys in the order of the places):
* Each squad on the test map (`BF_TEST_GOTO=0,8,0,7.5 BF_TEST_SQUAD_MENU="0.3;2.0"
  BF_TEST_SQUAD_PRESET="1.0,<squad>"`, 60 frames, the squad `campaign`, `brute force`, `feral hunting
  pack`, `shrike raiders`, `seer coven`, `ferguson platoon`): at 1.0 s "squad Shrike Raiders
  (mp_common/sdm_shrike) in all four slots", then the four slots in the keys' order, the three
  empty ones filled at the formation places round Tex ("slot 1 (Brutus's place): Shrike Soldier
  (mp_common/sdm_shrike, 50 hp) (h_e08868ca) at [-1.50, -1.05, 4.75], was empty", Flint's at [1.75,
  -1.05, 4.00], Hawk's at [-0.80, -1.05, 2.25]) and Tex's own slot changed where he stood ("slot 4
  (Tex's place): Hunter Lord (mp_common/sdm_shrike, 80 hp) (h_0959b0fc) at [-0.00, -1.05, 8.00], was
  Tex"), "squad Shrike Raiders: 4 of 4 slots put", and "Squad: Shrike Raiders (you're Hunter Lord
  now)" on the screen. In the world the three members stand ahead of the player (he faces -z, the
  formation's way), each with its model and gun, and the player is the new type with its weapon
  panel (the Hunter Lord's minigun 80 / 600, the Feral Colonist 30 / 120, the Shadoon's 1 / 0,
  the Militia 30 / 200) and its health bar. The radar's four portraits are in the places by the
  types' slots, the four channels full: campaign and Brute Force Tex top, Hawk left, Flint right,
  Brutus bottom; Feral Hunting Pack the Feral Colonist top, Outcast Shaman left, Feral Outcast
  right, Feral Shaman bottom; Shrike Raiders the Hunter Lord, Shrike Hound, Shrike Heavy, Shrike
  Soldier; Seer Coven the Shadoon, Fire Hound, Seer Priest, Seer Follower; Ferguson Platoon the
  Militia, Gunthar Ghent, McTavish, Confed Marine.
* Health follows (`BF_TEST_HURT="0,40,2.0;1,20,2.0;2,60,2.0;3,30,2.0"` after the Ferguson
  Platoon, 75 frames, 80 hp each): at 4.7 s the radar's channels are at a half (Brutus's place,
  hit 40), three quarters (Flint's, 20), a quarter (Hawk's, 60) and five eighths (Tex's, 30): the
  channels' pixels counted before and after, 328 to 207 (63%) at Tex's, 344 to 268 (78%) at
  Flint's, 328 to 176 (54%) at Brutus's, 317 to 84 (27%) at Hawk's. The player's own bar is at 124
  of its panel's 199 px (the Militia's panel is shorter than Tex's 286 px one, which the new type
  changes: its health fills it, 62%); the members knocked down by the hits (then: the demo's knock-down is gone, #471).
* They are a squad: `BF_TEST_GOTO=0,8,0,-30` after Seer Coven (100 frames): the Shadoon runs on,
  the Follower, Priest and Fire Hound follow it through the pickup grid and take what they pass
  ("2x Medkit" over the Shadoon). With `BF_CHARACTER=0` Brutus leads: "slot 1 (Brutus's place): Shrike
  Soldier ... at [-0.01, -1.05, 8.01], was Brutus", the other three at their formation places.
* Over a squad already there (`BF_TEST_FULL_SQUAD=1 BF_TEST_GOTO=0,8,0,8 BF_TEST_SQUAD_PRESET=
  "1.0,shrike raiders;3.0,brute force" BF_TEST_SQUAD_SLOT="2.0,1,empty;2.2,3,flint"`, 75 frames): the
  four replaced where they stood ("was Brutus", "was Flint" ...), then the single-slot path as
  before (Flint's slot emptied, the player's given Flint), then the second squad over those ("was
  Shrike Soldier (mp_common/sdm_shrike, 50 hp)", the emptied slot filled at its formation place,
  "was empty").
* Other maps: a squad deathmatch map (`BF_MAP=sdm_e34 BF_TEST_GOTO=-44.4,15.5,-44.6,15.1`, Feral
  Hunting Pack): the map's own four replaced where they stood, the player the Feral Colonist. An
  arena (`BF_MAP=mp1`, Shrike Raiders): the player the Hunter Lord, the three others refused one by
  one in the log, "1 of 4 slots put", and on the screen "Squad: Shrike Raiders (you're Hunter Lord
  now; 3 not put: played alone)" (it read "3 not put: No squad here: the map is played alone"
  until the fixes below shortened it).
* The editor's edit mode (`--edit BF_TEST_SQUAD_MENU=0.5 BF_TEST_SQUAD_PRESET="1.0,seer coven"
  BF_TEST_PLAY=2.5,start BF_TEST_EDIT=5.0`, 100 frames): "Squad: Seer Coven (when play starts)", the
  four slots "was empty (the roster, for play)" (Tex's "was Tex"), Shift+F5 "play from the map's
  start: h_fcc10a43 leads at [0.00, -1.05, 0.00], 3 more in the squad, 0 NPCs" with the Shadoon, its
  camera and the Seers' four portraits, and F5 "Shadoon and the squad (3) out of the world". The
  help lists T as "any character type in each squad slot, or empty; or a predefined squad". An
  arena in edit mode (`--edit BF_MAP=mp1 BF_TEST_SQUAD_PRESET="1.0,ferguson platoon"
  BF_TEST_PLAY=2.0,start`): the leader's slot to the Militia, the three others refused, "0 more in
  the squad" in play.
* The panel (`BF_TEST_SQUAD_MENU` and `BF_TEST_SQUAD_PICK="0.5,feral hunting pack,1;1.0,seer
  coven,2;1.5,ferguson,3;2.0,flint,0;2.5,shrike soldier@m09_a,3"`): the six squads under
  "[predefined squads]" and the types under "[character types]", the row picked marked, the list
  window moving with it (the squads, with the types after them; the squads' last rows and the first
  types; the types alone), for a squad who goes in each place ("(you)" at the player's; the first
  version took one line a place and covered the item box, see the fixes below), for a type the
  slot's text as before ("click / Enter: put it in slot 1   Delete: empty slot 1", "you become it
  (slot 4)").
* The single slot unchanged (the "Filling" recipe above with `BF_TEST_GOTO=0,8,0,8`, and "Emptying
  and replacing"): the same log lines as before the change ("squad slot 1 (Brutus's place): Shrike
  Soldier (m09_a, 73 hp) (h_fcec1024) at [1.50, -1.05, 11.25], was empty", "Your own slot can't be
  emptied", "was Hawk").
* `cargo test --bin bf_play` (147): the seating by HUD slot (Brute Force and Seer Coven as the data
  has them, a slot taken or out of range), the hook's squad names, the list's rows, and a squad put
  slot by slot (the leader in place, the three at their places before the NPC, refused in deathmatch).
* #365's two squads (`--test` with `BF_MUTE=1 BF_BACKGROUND=1 BF_TOOLS_LOG=1`, 15 fps captures, the
  frames looked at): "squad menu: 8 predefined squads", the last two "Kingman's squad (e05, m03_c): 0
  Red Hand h_12073efa, 1 Terrorist h_11fe9c5e, 2 Subversive h_0de6c6dd, 3 Edward Kingman h_ffdc629e"
  and "Monsters (e23): 0 Filthy Mutant h_0b5f6e21, 1 Molotov Mutant h_f0c5e50e, 2 Ugly Mutant
  h_ef4ed3dc, 3 Supermutant h_ece04235". `BF_TEST_GOTO=0,8,0,8 BF_TEST_SQUAD_MENU="0.2;5.0"
  BF_TEST_SQUAD_PICK="0.4,Kingman's squad" BF_TEST_SQUAD_PRESET="1.0,Kingman's squad;3.0,Monsters"`
  (90 frames): both rows are in the panel (Kingman's squad picked, "Brutus: Red Hand   Flint:
  Terrorist / Hawk: Subversive   Tex: Edward Kingman (you)"); at 1.0 s "squad Kingman's squad (e05,
  m03_c) in all four slots", the three empty ones at the formation places and Tex's own "was Tex",
  "Squad: Kingman's squad (you're Edward Kingman now)" over his face; at 3.07 s Monsters over it, every
  slot "was Red Hand ..." and so on, "(you're Supermutant now)". The hook took both full names
  (`kingman` and `monsters` too, with `BF_TEST_SQUAD_PRESET="1.0,kingman"` and `"1.0,monsters"` in
  the runs below). All four radar places show the "?" in both squads (no portrait among the eight).
  **They follow**: `BF_CHARACTER=0 BF_TEST_GOTO=0,8,0,-60 BF_TEST_SQUAD_PRESET="0.4,monsters"`: the
  Filthy Mutant runs on by his own clips with the Molotov, Ugly and Supermutant behind and beside him
  on the follow camera. **They fight**: `BF_TEST_INSTANT_KILL=0 BF_COMBAT_LOG=1 BF_TEST_GOTO=0,8,0,8
  BF_TEST_SQUAD_PRESET="1.0,kingman" BF_TEST_NPC="2.0,shrike heavy@e34,enemy,fight,0,-6"
  BF_TEST_NPC_HP="3.0,all,400"`: the Red Hand, Terrorist and Subversive each fire on it ("Red Hand ->
  Shrike Heavy (NPC 1): ... = 11.15") and it fires on Kingman and the Subversive; with Monsters and a
  Shrike Soldier 9 m ahead (`0,3`, 240 frames) the mutants close in and "Filthy Mutant -> Shrike
  Soldier (NPC 1) ... = 15.65" from 14.9 s, 12.9 s after the spawn (a slow engagement; the Shrike's
  shots on the Supermutant and Ugly Mutant come first). With the Shrike Heavy 14 m ahead the
  mutants did not reach it in 10 s, and one stray "Ugly Mutant -> Supermutant" at 6.2 s (own side
  0.7) landed on its neighbour. The squad AI's handling of melee types isn't part of this ticket.
* Not tested: the keys and the mouse themselves (Up / Down over the squad rows, the wheel, Enter or
  a click on one): the hooks drive the same code from the menu's asks on, and `BF_TEST_SQUAD_PICK`
  sets what the keys set (the row's mapping is a unit test).

**#394's deathmatch classes** (the Kingman Posse and the Mutant Horde, `character_class.rs`), `--test` with
`BF_MUTE=1 BF_BACKGROUND=1 BF_NO_FADE=1`, 15 fps captures with the frames looked at, `BF_TOOLS_LOG=1`; the real
squads against main's build (56079a8, the same code):
* **The data** (`BF_DUMP_TYPES=all BF_DUMP_TYPES_FAST=1 BF_MAP=sdm_e34`): the totals line is main's ("128
  character types (0 models not loaded, 0 without a motion set, 0 without clips; 30 MOTION clips missing),
  22 motion sets, 542 placements"), then "8 demo classes (character_class.rs) and the 20 squad deathmatch
  types, with the columns of the rule each doesn't satisfy": all eight classes "rule gaps: none"; of the 20
  sdm types 15 "none" and five with a species trait: the Fire Hound (vulnerabilities), the Shrike Hound
  (damage-multiplier 1.8, vulnerabilities) and the Hunter Lord, Shrike Heavy and Shrike Soldier
  (vulnerabilities, the stamina shield, max-stamina 40 / 45 / 28). So the rule's skulls by slot, slots 1 - 4,
  kill reward 0, radar-range of 60 or more and hit points in 45 - 95 hold on all 20.
* **The log** (`BF_TESTMAP_LOG=1`): "test map: 8 of 8 deathmatch classes (#394)"; the NPC menu has 136
  entries, "Edward Kingman (demo/kingman_posse, 95 hp)" beside "Edward Kingman (m03_c, 311 hp)" and
  "Supermutant (demo/mutant_horde, 95 hp)" beside "Supermutant (e23, 669 hp)"; "squad menu: 8 predefined
  squads", the last "Kingman Posse (demo/kingman_posse): 0 Red Hand h_ebefd26c, 1 Subversive h_1f330430, 2
  Terrorist h_03589fbb, 3 Edward Kingman h_1b39dea1" and "Mutant Horde (demo/mutant_horde): 0 Ugly Mutant
  h_0ca8ee04, 1 Molotov Mutant h_02f7069a, 2 Filthy Mutant h_fa73c507, 3 Supermutant h_16122b66", each class
  under them with its values (hp, slot, face, skull, skill-set / cost / recovery, speeds, items,
  damage-multiplier, player flag, vulnerabilities, shield, radar-range, kill reward) and a line a value saying
  real, rule or guess. A preset's slot lines read "squad slot 4 (Tex's place): Edward Kingman
  (demo/kingman_posse, 95 hp) (h_1b39dea1) at [-0.00, -1.05, 8.00], was Tex".
* **Portraits and places** (`BF_TEST_GOTO=0,8,0,8 BF_TEST_SQUAD_PRESET="0.5,kingman_posse"`, 75 frames, the
  radar ring cropped): Kingman's cut face at the top (Tex's place), the Subversive's at the right (Flint's),
  the Terrorist's at the left (Hawk's) and the "?" at the bottom (Brutus's: the Red Hand); the Mutant Horde:
  the Supermutant's face at the top, the one mutant face at the right, left and bottom (Molotov, Filthy, Ugly).
  `BF_TEST_HURT="0,999,2.0;1,999,2.0;2,999,2.0"` (three members killed at 2.0 s, the capture's frame 55): the
  bottom place (the Red Hand, the "?") shows the wide Brutus skull, the left and the right the narrow Hawk
  and Flint skulls, Kingman's face stays at the top; `BF_TEST_HURT="3,999,2.0"` Kingman's own: Tex's skull
  at the top. **Hit points** by exact damage (`BF_TEST_HURT="0,54,2.0;0,1,3.0;1,69,2.0;1,1,3.0;2,49,2.0;2,1,3.0;3,94,2.0;3,1,3.0"`):
  all four faces alive after the first hits (frames 30 - 44, the speech icons of the hurt lines up) and all four
  skulls after the second (frame 47 on), which is exactly the Kingman Posse's 55 / 70 / 50 /
  95 for slots 0 - 3 and the Mutant Horde's (`0,74` ... `3,94`) 75 / 55 / 70 / 95. The same on sdm_e34
  (`--test BF_MAP=sdm_e34 BF_TEST_GOTO=-81.78,63.86,-81.78,63.86`, the map's own members replaced where they
  stood). The panel (`BF_TEST_SQUAD_MENU` and `BF_TEST_SQUAD_PICK`): "Kingman Posse (demo/kingman_posse)" and
  "Mutant Horde (demo/mutant_horde)" in the list, "Brutus: Ugly Mutant   Flint: Molotov Mutant / Hawk: Filthy
  Mutant   Tex: Supermutant (you)", ending at y 520 (the item box starts at 565); the window opens with the
  first type at its foot and the last six of the eight squads above it. The red flash of the faces
  for a second after a preset is every preset's, not the classes' (main's Ferguson Platoon shows it too).
* **The five real squads and the campaign squad unchanged**
  (`BF_TEST_GOTO=0,8,0,8 BF_TEST_SQUAD_PRESET="0.5,<squad>"`, 45 frames each, main's exe and this one): the
  mean absolute difference over every frame is 0.000, in the whole frame and in the radar ring, for all six
  (two different squads differ by 9 on the same frame, so the comparison sees a change), and their
  "squad ..." log lines are equal.
* **Hooks**: `BF_TEST_SQUAD_PRESET="0.4,monsters;2.0,Kingman's squad;2.6,posse;3.0,nonesuch"` puts the
  Mutant Horde, the Kingman Posse twice, and the last "no predefined squad nonesuch (they are: Campaign squad,
  ... Kingman Posse, Mutant Horde)". `BF_TEST_SKILL=1.5` as Edward Kingman: nothing toggles (the skill block is
  data, the briefcase isn't built) and nothing breaks; as Tex the same recipe gives the same berserk lines as
  main (`BF_SKILL_LOG=1`: the toggle at 1.07 s, the second gun at 1.60 s).
* **Damage** (`BF_COMBAT_LOG=1 BF_TEST_INSTANT_KILL=0 BF_TEST_WEAPON="MNR-7 Bio" BF_TEST_FIRE=1
  BF_TEST_NPC="0.5,<type>,enemy,dummy,0,-2"`, the MNR-7 Bio's damage-type 3): the campaign Filthy Mutant
  (`filthy mutant@e23`) takes "x type 3 0.00 = 0.00" on every hit; the class (`mp_mutant_filthy`, taken by
  its key) "x type 3 1.00 = 14.66", "16.29", "15.08" ..., "hit Filthy Mutant (NPC 1) for 14.7 -> 55.3 hp"
  from its 70.
* `cargo build --bins` with no warnings and `cargo test` (the library's 87, nine of them new in `character_class`:
  the rule on a campaign fixture, the eight classes as the product owner's table, the names' hashes against the
  data's, a sdm type fitting the rule, the report's lines, `add_classes` adding the loaded ones once after the
  data and skipping a base without its model or a name in the way; and `bf_play`'s 299, two of them rewritten or
  new here: the class squads' names, aliases and words, and their rosters seated by the rule with the owner's hit points).

**#394's product owner additions** (the Terrorist Cell, the real Kingman Posse, the classes' cameras), `--test` with `BF_MUTE=1
BF_BACKGROUND=1 BF_NO_FADE=1`, 15 fps captures, frames looked at. (The entry above was made before the rename: its "Kingman Posse"
of Edward Kingman, a Subversive, a Red Hand and a Terrorist is now the Terrorist Cell, `demo/terrorist_cell`; its eight squads are now
nine, and its `mp_*` types are the same.)
* **The squads** (`BF_TOOLS_LOG=1 BF_TESTMAP_LOG=1`): "test map: 12 of 12 deathmatch class types (#394)" (the eight classes and the Kingman
  Posse's four seats, `<key>@kingman_posse`), "NPC menu: 140 entries", "squad menu: 9 predefined squads", the last three "Terrorist Cell
  (demo/terrorist_cell): 0 Red Hand, 1 Subversive, 2 Terrorist, 3 Edward Kingman", "Kingman Posse (demo/kingman_posse): 0 Filthy Mutant
  h_fa85fc01, 1 Supermutant h_14899f4f, 2 Terrorist h_f0822337, 3 Edward Kingman h_f8e83106" and "Mutant Horde (demo/mutant_horde): 0 Ugly Mutant,
  1 Molotov Mutant, 2 Filthy Mutant, 3 Supermutant". The T panel lists them in that order after Ferguson Platoon. `BF_TEST_SQUAD_PRESET` takes
  `terrorist_cell`, `cell`, `kingman` (the Cell), `kingman_posse`, `kingman posse`, `posse` (the Posse) and `monsters` (the Horde): the unit test
  covers the names, and "kingman" is the Cell's, not the Posse's.
* **The Posse's ring** (`BF_TEST_GOTO=0,8,0,8 BF_TEST_SQUAD_MENU="0.3;5.0" BF_TEST_SQUAD_PICK="0.4,kingman_posse"
  BF_TEST_SQUAD_PRESET="0.6,kingman_posse"`, frame 45): Kingman's face at the top, the Supermutant's at the right, the mutant face (with its black
  box) at the bottom and the Terrorist's at the left; the panel "Brutus's place: Filthy Mutant (demo/kingman_posse, 70 hp)", "Flint's place:
  Supermutant (..., 95 hp)", "Hawk's place: Terrorist (..., 50 hp)", "Tex's place: Edward Kingman (..., 95 hp) (you)". Hit points by exact
  damage (`BF_TEST_HURT="0,69,2.0;0,1,3.0;1,94,2.0;1,1,3.0;2,49,2.0;2,1,3.0;3,94,2.0;3,1,3.0"`): all four faces alive after the first hits (frames
  29 - 44), all four skulls after the second (frame 47 on): 70 / 95 / 50 / 95. The skulls follow the seats: Tex's at the top (Kingman), the
  narrow Flint skull at the right (the Supermutant, slot 2 here, where he is slot 1 in the Horde), the wide Brutus skull at the bottom (the Filthy
  Mutant) and Hawk's at the left (the Terrorist).
* **The dm library in the rule check** (`BF_DUMP_TYPES=all BF_DUMP_TYPES_FAST=1 BF_MAP=sdm_e34`): "12 demo class types (character_class.rs) and the 40
  deathmatch types of mp_common's dm and sdm libraries": the 20 `dm` types read like the 20 sdm ones, 15 with no gap each (the Fire Hound's factor; the
  Shrike Hound's 1.8 and factor; the Hunter Lord, Shrike Heavy and Soldier's stamina shield and max-stamina, with no GAS factor in dm), and all
  twelve class types "rule gaps: none", camera included. The totals line and the data's type blocks are the same as main's.
* **The cameras** (`--test BF_MAP=sdm_e34 BF_TEST_GOTO=-81.78,63.86,<the same or -82.5,40>`, the preset `terrorist_cell` or `mutant_horde` at 0.3
  s for Kingman and the Supermutant, Tex as the map has him, camera sdm_bf's 3.9 m at 0.9; frame 60 of 75). The two bosses first had the sdm
  Hunter Lord's block (4 m at 5 degrees, a guess by body size); the product owner then chose the rule's common set for them, as for every class
  (3.2 m at 1 degree, dead 3.5 m; the log's class report reads "camera: rule" on all twelve class types), and the frames below are with it.
  **Standing**: all three are framed head to toe in the lower middle of the screen, Tex 349 px tall of 720 (his head at y 333, his boots at 682),
  Kingman 367 px (head 340, boots about 707) and the Supermutant 382 px (head 335, the left foot 693, the right foot 717: 3 px above the bottom
  edge, behind the "H: help" label): a closer camera than Tex's (3.2 m against 3.9) on bodies of 2.0 and 1.9 m against his 2.2, so the two
  bosses are drawn larger than with the Hunter Lord's block (292 and 300 px, boots at 690 and 695) and the Supermutant has almost no margin
  below his feet; the campaign type's 1.55 m camera, which the classes had at first, showed the upper body filling the lower 40% of the screen. **Running** (the autopilot to
  (-82.5, 40), up the slope: frames 60 and 70): both bosses whole in view, as Tex (the Supermutant's frame 60 had a rock rail across the view with
  the 4 m boom and has none with 3.2 m); on the flat floor (`--test BF_TEST_GOTO=0,8,0,-60`, frame 40) the three run away from the camera, the
  bosses a little larger than Tex, a squad mate in the foreground. **Firing**: `BF_TEST_FIRE=hip` (no scope) is the squad's shoulder view, the aim
  shift on the boom (play_camera.rs `params`), so it follows the boom: Tex's back at the lower right, Kingman and the Supermutant from behind at the
  lower middle with the gun arm up, larger than with the 4 m block (frame 60); `BF_TEST_FIRE=1` aims, and the Kman Auto has a scope (zoom 2: its
  first level is the framed view), so Kingman firing aimed shows the scope's view, which is the gun's and not the boom's (the Supermutant's MNR-7
  and Tex's gun have none, so theirs is the shoulder view again). The dump's camera columns: all 40 deathmatch types and the 12 class types have a
  walk boom of 2.9 - 4 m and a dead camera of 3.5 - 4 m ("rule gaps: none"); the eight bases have 1.55 m and read "camera" as a gap in the unit
  test. The origin labels of the camera (follow-up commits): **rule** for every class: the Subversive, the Red Hand and the Terrorist (the sdm
  Militia's block, as their speeds), the three mutants and, by the product owner's choice, the two bosses (the common set).
* `cargo build --bins` with no warnings and `cargo test`: the library's 91 (the squads' seats and their keys, the cameras by class and the
  camera gap in `rule_gaps`, the dm library in the report, `add_classes` adding the seats' types after the data) and `bf_play`'s 299 (the
  hook names and the seating of the three class squads).

After the product owner's two fixes (the menu opened on the Campaign squad, so Enter straight after T
changed four slots; with a squad picked the panel ended at y 630 and covered the Frag item box, x
955-1045, y 565-657), `--test` with `BF_MUTE=1 BF_BACKGROUND=1`, 45-frame captures, main merged in
(70dfaae: #338's load order, #334's nav core):
* **T opens on the old row** (`BF_TEST_GOTO=0,8,0,8 BF_TEST_SQUAD_MENU=0.3`): "> Brutus", the first
  character type, is the row picked, as on main ("(1 of 128 character types)", "click / Enter: put
  it in slot 1   Delete: empty slot 1"), with the six squads above it in the window (the list's top,
  the pick at its foot); the panel ends at y 426. Enter there puts Brutus in slot 1 as before;
  a squad needs Up first (a unit test: `Menu::default` picks `Row::Type(0)`, whatever the number of
  squads; the window's rule `window_top`).
* **The panel above the item box in every state**: its bottom edge measured in the captures (the
  rows the panel darkens, against the same frame with the menu closed; the item box's top is 565):
  the worst state, a filled squad of long names with a squad picked (`BF_TEST_SQUAD_PRESET="0.8,<squad>"
  BF_TEST_SQUAD_PICK="1.2,<squad>,3"`), ends at y 520 for the Feral Hunting Pack, Seer Coven and
  Shrike Raiders (24 lines, 45 px above the box), 504 for the Ferguson Platoon, 458 for Brute Force;
  a long type picked after a squad was put 489; the window at the list's end (the last type,
  h_115268fc) 489; the editor's edit mode with the Feral Hunting Pack in the roster 520 (no HUD there);
  an arena (played alone) 458. The unit test `the_panel_ends_above_the_item_box_in_every_state`
  counts the panel's wrapped lines over 1,728 states of the six squads' real names (every squad
  held and picked, every slot yours, play and edit mode, dead or not, three type rows): at most 24 of
  the 26 lines that fit.
* The rest rerun on the merged tree with the same logs as before: the six squads on the test map
  (the radar's four portraits by place, the channels full), the editor (`--edit`) and an arena
  refusing the three members ("3 not put: played alone" now), sdm_e34, and the single slot's
  "Filling" and "Emptying and replacing" recipes. `cargo test --bin bf_play`: 150 passed.

**#400's trooper seats and the Red Hand's face** (the Terrorist Cell's Terrorist right and Subversive left, the Kingman Posse's trooper
the Subversive, the Red Hand's recoloured portrait), `--test` with `BF_MUTE=1 BF_BACKGROUND=1 BF_NO_FADE=1 BF_TESTMAP_LOG=1`, 60-frame
15 fps captures of the radar ring, frames looked at (the crops are the lower left of the 1280 x 720 frame):
* **The seats** (`BF_TEST_GOTO=0,8,0,8 BF_TEST_SQUAD_PRESET="0.5,<squad>"`, frame 55): the Terrorist Cell has Kingman's face at the top, the
  Terrorist's helmet at the right, the Subversive's at the left and the red face at the bottom; the Kingman Posse has Kingman at the top, the
  Supermutant at the right, the mutant face at the bottom and the Subversive's helmet at the left (the same face as the Cell's left); the Mutant
  Horde is unchanged (the Supermutant top, the mutant face at the other three places). The same on sdm_e34 (`BF_MAP=sdm_e34
  BF_TEST_GOTO=-81.78,63.86,-81.78,63.86`). The log: "12 of 12 deathmatch class types", the Posse's type `mp_subversive_marine@kingman_posse`.
* **The Red Hand's face** (after the product owner's "too red", see the next bullet): the Terrorist's helmet kept as it is, no opaque box round it (the background is the texture's own transparent one, the map's floor shows through, unlike the
  mutant faces' black box); readable at its 32 x 32. The texture is cut at its left edge, as the Terrorist's is.
* **The Red Hand's face recoloured to its model** (`Refs #400`; the product owner found the all-red face too red): the helmet is kept (the
  Terrorist's grey rim, dark dome and visor) and the 15 rows below it, the collar and chest, take the ramp of the Red Hand's own skin texture
  h_e2aebd26 (e05): red on the shaded sides, tan on the lit plate, a light tan highlight at the foot, the shading and alpha the source's. The
  model for comparison: `BF_TEST_GOTO=0,8,0,8 BF_TEST_NPC="0.5,mp_red_hand,enemy,dummy,1.1,6.6,0,180" BF_TEST_HEALTH=100`, frame 35 (the
  Red Hand beside Tex: a dark helmet, a red hood and collar, tan shoulder pad with a red mark, maroon body) and the ring at frame 55 of
  `BF_TEST_SQUAD_PRESET="0.5,terrorist_cell"`: both read as a dark helmet over red-and-tan armour. The skin's palette came from a k-means in Python on
  the exported texture (`tools/tex_tool.py export`); the face's rows were read off a value / saturation grid of the Terrorist's face.
  `cargo test`: the library's 92 (the recolour test now checks that the helmet's rows and every alpha are unchanged and the body's texels are
  dark brown, red, tan and light tan by their shading).
* **Hit points** (`BF_TEST_HURT="0,54,2.0;0,1,3.0;1,49,2.0;1,1,3.0;2,69,2.0;2,1,3.0;3,94,2.0;3,1,3.0"`, the Cell's 55 / 50 / 70 / 95 for
  Brutus, Flint, Hawk and Tex's places): all four faces alive after the first hits (frame 42, in the red health flash), all four skulls after
  the second (frame 55). The Posse: `0,69;1,94;2,69;3,94` (70 / 95 / 70 / 95): the same.
* **The slot skulls** (`BF_TEST_HURT="0,999,2.0;1,999,2.0;2,999,2.0"`, frame 59): the Cell's three dead places show a skull each, the wide
  Brutus's at the bottom (the Red Hand), the narrow Flint's at the right (the Terrorist, slot 2 now) and Hawk's at the left (the Subversive,
  slot 4 now), Kingman's face at the top; the Posse with Kingman killed too (`3,999,2.5`): four skulls, Tex's at the top.
* `cargo build --bins` with no warnings and `cargo test`: the library's 92 (the Subversive's Posse type and the swapped home seats, the Red Hand's
  recolour on a fixture and its label as the demo's own) and `bf_play`'s 318 (the class squads' seating and hit points by seat).

**#402's skin under the Red Hand's visor** (the demo's own derived face), `--test` with `BF_MUTE=1 BF_BACKGROUND=1 BF_NO_FADE=1`, frames looked at:
the face texels by `BF_MAP=sdm_e34 BF_DUMP_FACES=<dir>` against the Terrorist's own `face_terrorist.tga` (exported with `tools/tex_tool.py export`,
flipped upright), all enlarged 16x. Round 1 (a flat band of the Red Hand's flesh from h_e2aebd26 over the visor's lowest rows) read as a salmon
rectangle; the product owner asked for the Terrorist's way. Round 2 keeps the Terrorist's own mauve skin patch under the visor (rows 17 - 20,
columns 3 - 11, with a half-weight ring round it): the Red Hand's opening now reads like the Terrorist's, the visor's dark blue-black on its right and
the black neck under it blending into the red hood and collar. The ring (`BF_TEST_GOTO=0,8,0,8 BF_TEST_SQUAD_PRESET="0.5,terrorist_cell"`, frame 55:
the bottom slot shows the opening under the helmet as the right slot's Terrorist does; the base `f3bca33` build for the before) and the model close
up (`BF_TEST_NPC="0.5,mp_red_hand,enemy,dummy,1.3,8.6,0,90"`, front view) were looked at. `cargo test`: the Red Hand's face test checks that the patch is
the source's untouched, the ring round it half armour, the rest armour, and that the helmet rows and alpha stay.

**#401's Mutant Horde seats and the mutants' demo-made faces** (the Molotov Mutant top, the Supermutant right; the shared mutant face with
its black box cleared and two recoloured copies), `--test` with `BF_MUTE=1 BF_BACKGROUND=1 BF_NO_FADE=1 BF_TESTMAP_LOG=1`, 60-frame 15 fps
captures, frames looked at (the crops are the lower left of the 1280 x 720 frame, 4x):
* **The Horde's ring** (`BF_TEST_GOTO=0,8,0,8 BF_TEST_SQUAD_PRESET="0.5,mutant_horde"`, frame 55): the Molotov face at the top, the Supermutant's
  gold cut face at the right, the Ugly's (original colours) at the bottom and the Filthy's at the left; no black box on any of the three. The same
  on sdm_e34 (`BF_MAP=sdm_e34 BF_TEST_GOTO=-81.78,63.86,-81.78,63.86`).
* **Hit points and skulls** (`BF_TEST_HURT="0,74,2.0;0,1,3.0;1,94,2.0;1,1,3.0;2,69,2.0;2,1,3.0;3,54,2.0;3,1,3.0"`, the Horde's 75 / 95 / 70 / 55 for
  Brutus's, Flint's, Hawk's and Tex's places): all four faces alive after the first hits (frame 42, the red health flash), all four skulls after the
  second (frame 58): Tex's skull at the top (the Molotov), the narrow Flint's at the right (the Supermutant), the wide Brutus's at the bottom (the
  Ugly) and the narrow Hawk's at the left (the Filthy). The hit points are unchanged by the seats.
* **No regressions:** the Terrorist Cell's ring is as in #400 (Kingman top, the Terrorist's helmet right, the red face bottom, the Subversive's left); the
  Kingman Posse's (Kingman, the Supermutant right, the mutant bottom, the Subversive left) differs only in its mutant face, now the Filthy's without
  its box.
* **The faces beside their models** (`BF_TEST_GOTO=0,9,0,9 BF_TEST_NPC="0.5,mp_mutant_filthy,enemy,dummy,-2.9,6,0,0;0.5,mp_mutant_molotov,enemy,dummy,-1.5,6,0,0;0.5,mp_mutant_ugly,enemy,dummy,1.5,6,0,0;0.5,mp_supermutant,enemy,dummy,2.9,6,0,0" BF_TEST_HEALTH=100`,
  frame 36; `BF_DUMP_FACES=<dir>` for the portraits): the Filthy's face is the brown, the Molotov's the tan and cream, the Ugly's the original
  pink and blue-shadow colours. **The Filthy and Molotov Mutant are the same model and textures in the data** (the models look alike in the frame);
  their two faces differ by the demo's choice of two textures of that model (h_1ac02ad3 and h_fe8edd48), a guess.
* The first version grew the art from the picture's bottom left and cut the head off: the art is at the picture's top left (the library keeps rows
  bottom first), found by looking at the dumped faces.
* **The fit, second version** (the product owner found the 32 / 27 grow cropped; `Refs #401`): the art's whole opaque bounds scaled down (0.889) into
  a 24 x 24 box, centred across and 3 rows from the top (see testtools/the-squad.md for the measurement of the nine other faces), the Ugly's and the
  Posse's Filthy included. A **grid texture** in place of the faces (temporary; a 32 x 32 gradient with white lines every 8 texels, all four slots
  of the Horde) shows the whole texture at the top, right, bottom and left: the frame covers none of it. The Horde and Posse rings at frame 55, each
  slot zoomed 4x: every mutant head sits inside its box with clear padding all round, nothing touches the box's edge; they are smaller than the cut
  faces' art. Side by side: scratchpad `t401dev/side_by_side2.png` (not in the repo). The Terrorist Cell ring is unchanged.
* `cargo build --bins` with no warnings and `cargo test`: the library's 94 (the box cleared, a black texel inside the head kept, the fit, the skins'
  shading, the labels, the Horde's seats and home slots, the Posse's Filthy at slot 3) and `bf_play`'s 318 (the Horde seated Ugly, Supermutant,
  Filthy, Molotov by place, hit points by seat).

**Followers** (#364), `--test` with `BF_MUTE=1 BF_BACKGROUND=1`, captures at 15 fps, frames looked at
(a side view of the run: `BF_CAMERA_PITCH=-0.5 BF_CAMERA_DISTANCE=11 BF_VIEW_YAW=1.5708`), `BF_FOLLOW_LOG=2`
for the rows ("followers | flint (NPC 1) state 0 17.7 m off (-12.0, 29.1)"). Against main's build
(`e1cbe41`, built from `git archive`), the same recipes:
* **The run and the stop** (`BF_TEST_GOTO=-20,30,20,30 BF_TEST_GO_AT=2 BF_TEST_SPRINT=2
  BF_TEST_NPC="0.3,flint,friend,fight+follow,-23,28;0.3,hawk,friend,dummy+follow,-23,32"`, 270 frames):
  Tex stands and both hold (3.6 m off) until he's 11.3 m off at 2.53 s (d0 11.2), then chase at the
  dash and trail his 40 m dash at 17.5-17.8 m (Flint) and 16.1-16.3 m (Hawk), at his speed (8.6 m/s
  while beyond d1's 14 m, the boost), and stop at 9.8 m (Hawk, 7.20 s) and 9.8 m (Flint, 7.40 s) once he
  has stopped ("follow state 0 -> 4 (within d2 of a leader who isn't running; its leader 9.8 m off)",
  "4 -> 2 (no world points to look for cover on)" on the flat floor). At rest 9.3-9.5 m off him, 1.6
  m from each other, kneeling (the frames). The squad on the same floor and run (`BF_TEST_FULL_SQUAD=1`)
  stops at 9.0-9.2 m, and take04's three 9.1, 8.5 and 8.9 m ([squad.md](../squad/the-follow.md)).
* **On a level, with its cover points** (take04's staging on e34, `BF_MAP=e34 BF_SCRIPT=off
  BF_TEST_NO_HOSTILES=1 "BF_TEST_WARP=0,flint,-91.08,-83.87;0,brutus,-87.21,-84.16;0,hawk,-89.53,-87.82"
  BF_TEST_GOTO=-83.39,-82.79,-49.25,-71.14,27 BF_TEST_GO_AT=2 BF_TEST_SPRINT=2` with
  `BF_TEST_NPC="0.5,flint,friend,fight+follow,-90.5,-86.5;0.5,tex,friend,dummy+follow,-88,-89.5"`, 270
  frames): the squad's three and the two followers all set off as Tex gets 11.3-11.8 m off; Brutus
  claims h_e1182318 (take04's Brutus's) and the follower Flint h_f7d1227d, 1.3 m off it; the others
  (the squad's Flint and Hawk, the follower Tex) find none free ("no cover point near its leader") and
  hold 9.4-9.7 m from Tex at the stop. No point is claimed twice (the unit test
  `two_followers_never_take_one_cover_point` runs it too: two followers, two points, a third finding none).
* **A fighter among them** (`BF_TEST_NPC="0.3,brutus,friend,fight+follow,-23,28;0.3,hawk,friend,dummy+follow,-23,32;0.3,flint,enemy,fight,0,48,,270"
  BF_TEST_NPC_HP=0.8,all,999 BF_COMBAT_LOG=1`, the same run, the enemy Flint 18 m off the run's line):
  the follower Brutus fires at him as it holds and as it sets off ("brutus (NPC 1) -> flint (NPC 3)"
  at 1.6, 2.0, 2.4, 3.33 and 3.73 s; the shots of the hold land late), none while it dashes (a dash
  can't aim, play.rs `can_aim`: 3.7-8.2 s), and again from 8.2 s, stopped, to the end; Flint's shots
  go to Tex and the followers; the dummy follower Hawk fires none.
* **Toggled**: `BF_TEST_NPC_FOLLOW="3,1,off;5,all;8,2,on"` with two followers 40 m out, chasing: NPC 1
  off at 3.07 ("NPC 1 (Hawk): friend fight", "no longer follows") stands in the field, about 22 m
  from Tex; the toggle of all at 5.07 puts her on again (she chases and stops 9.6 m off) and NPC 2 off
  (already at 9.7 m: stands); NPC 2 on at 8.07 holds, within d0. With the NPC under the crosshair, the
  free camera aimed at her down the run (`BF_TEST_FREECAM=0.5,-20,-0.3,-4,180,-5`),
  **the key itself**, `BF_TEST_KEYS="1.0,quote;3.5,quote"` ("test tools: key Quote pressed"): off at 1.0
  s ("NPC 1 (Hawk): friend dummy" on the screen, the frames), on at 3.5 s ("friend dummy, follow"),
  chasing to 9.4 m. **The menu by its keys**: `BF_TEST_KEYS="0.5,n;0.8,j;1.1,semicolon;1.4,quote;1.7,enter;
  2.0,down;2.3,enter;2.6,quote;2.9,down;3.2,enter;3.5,n"` (Tex dashing from 4 s): "NPC 1: friend Brutus
  (fight, follow)", "NPC 2: friend Flint (fight, follow)" (the setting kept for the next one), the key
  again, "NPC 3: friend Hawk (fight)"; the first two trail Tex and stop 9.3 and 9.4 m off, Hawk stays
  where she was put. The panel at 3 s (cropped frame): "J team: FRIEND   ;: DUMMY   ': FOLLOW YOU" and
  "0 spawned   J / ; / ' / Del on the one under the crosshair, Shift+Del all".
* **A hand-over** (`BF_TEST_SQUAD=flint BF_TEST_GOTO=-20,30,-20,30 BF_TEST_ORDER=flint,guard@0.5
  "BF_TEST_WARP=1,flint,10,30,90" BF_TEST_SELECT=1,3`, followers Hawk (fight) and Brutus (dummy) 8 m
  from Tex): they hold (8.2 m) while Tex leads; Flint takes control at 3.1 s, 33.2 and 29.3 m from them,
  and both chase him ("follow state 3 -> 0 (its leader beyond d0)") and stop 9.5 and 9.7 m from him; Tex,
  now an AI member, does the same.
* **Not a friend, no leader**: `BF_TEST_NPC_TEAM="2,1;3.5,1"` (J twice): at 2.0 s "NPC 1 (Hawk): enemy
  dummy, follow (idle: only a friend follows)", she stands where she was 60 m out (the rows say
  "(idle)"), at 3.53 s a friend again and chasing; in the edit mode (`BF_TEST_EDIT=5.5`) she stands
  ("no longer follows") and the placement stays "dummy, follow", and `BF_TEST_PLAY=8,start` brings the
  leader back and she chases ("tex leads at [-20.00, -1.05, 30.00]").
* **Types of their own**: a Confed Marine (fight+follow) and a Shrike Soldier (dummy+follow)
  (`confed marine@mp_common/dm`, `shrike soldier@m09_a`): the same states, at their clips' root
  speeds (trailing 21.8 and 17.5 m), stopping at 9.6 and 9.7 m, the Shrike kneeling.
* **Unchanged** (main's build against this one, the same recipe, the logs compared line by line and
  the frames pixel by pixel; two runs of main's alone differ in 114 of the 270 frames, 42 levels at
  most, the effects' noise): take04's e34 follow with the squad alone (`BF_ORDER_LOG=2` rows and
  follow lines, 146 lines, identical; frames within 11 levels); the tutorial's marines
  (`BF_MAP=tutorial BF_TEST_GOTO=-15.6,-87.4,-60,-75 BF_TEST_GO_AT=14`, 420 frames: 163 lines
  identical; 32 frames differ by up to 14 levels); the squad's follow on the test map's floor (131
  lines identical); and the NPC fight recipe above (`BF_TEST_NPC="1,flint,enemy,dummy,...;3,brutus,
  enemy,fight,..."`, 85 combat lines identical; 114 frames differ by up to 42, as main's alone do).
* `cargo test --bin bf_play`: 240 passed, among them the follow's (the leader and the `mates`, two
  followers and the cover points, the let-go, the removal, the pace record), the hooks' (the
  behaviour word, the messages, the keys by name, the key held one frame, the follow key's acts).
* Not done: a real keyboard (`BF_TEST_KEYS` presses the `ButtonInput` the keys are read from, so every
  Update system sees what a key gives it (not the `PreUpdate` ones: the squad menu, the objectives, the panels), but no key was pressed by hand: the window is unfocused under
  BF_BACKGROUND), and Delete on a follower that holds a cover point on a level (the unit test
  `a_follower_taken_off_the_map_frees_its_cover_point` only).

The unused music tracks (#396; **renamed "bank tracks" and corrected by #398**: the levels play all five, and
a track's share comes from its sound entry's Type, so `ambience19-2ch` and `ambiencehellish-2ch` are music at
x1.00, no longer beds at x0.80; the hook is `bank:<name>`, `unused:<name>` still works; the log lines
below now read "bank track X (e05.xwb) read: N bytes at O of e05.xwb, ..." and "music of bank track X
(...)"; see the #398 entry at the end of this page), `--test` with `BF_MUTE=1 BF_BACKGROUND=1 BF_NO_FADE=1 BF_TOOLS_LOG=1`
(the loop check not muted), captures at 15 fps, frames looked at:
* **The five tracks** (`BF_TEST_MUSIC="1.5,unused:creepy_estuary_mutant_01;..."`, in a row and one at
  a time): each logs "test tools: unused track X (e05.xwb) read: N bytes of 22050 Hz 2-channel audio, S
  s once decoded", S = 104.1, 44.8, 21.7, 164.5 and 157.2 (102.5, 44.1, 21.4, 162.0 and 154.8 since #399's decoder of 64 samples a block), then "music of unused track X (...): music X
  x1.00" for `creepy_estuary_mutant_01` and `caspian_amb_mux_temp`, "ambience X x0.80" for the other
  three, "(BF_MUTE: not played)". A pick while one loads is "ignored: still loading the music of
  unused track ..."; `unused:nothing` says "no unused track nothing"; `unused:hellish`,
  `unused:CREEPY` and `unused:3` pick by a part of the name, any case and the place. None of the five
  names' hashes is in any of the 61 decoded `sounds-*.xml` (the used tracks' are).
* **It loops** (not muted: `BF_MUSIC_VOLUME=0.03 BF_AUDIO_LOG=1 BF_TEST_MUSIC=1,unused:ambience19-2ch`,
  a 50 s run in real time, then killed): the track replaces the map's own two (the log's "1 players"),
  and "1 players, 1 sinks, 1 playing" holds every 2 s from t = 2 to t = 44, past its own 21.7 s: it
  goes round. The log says ", looping".
* **The menu** (`BF_TEST_KEYS="6,u;6.5,up;6.8,up;7.1,up;7.4,up;7.7,up;9,down;9.5,down;10,enter"`): Up
  from "off" wraps to the end; the window shows "[unused in the game: no level plays these]" and the
  entries with their first banks and lengths ("creepy_estuary_mutant_01  (e05.xwb, 104 s)", 45, 22, 165,
  157 s), the picked one's line "in the wave banks e05.xwb, sdm_e40.xwb only: no sound entry names it,
  so no level plays it"; Down, Down, Enter plays `ambience19-2ch`. A pick made before the banks'
  scan is in keeps its track (the banks come in before the group and the pick moves down with them).
* **Unchanged** (main's build, `bf_main/bf_play_56079a8.exe`, against this one, the same recipe): the
  music menu's panel (`BF_TEST_MUSIC_MENU=7` and Down at 9, 9.3, 9.6 and 11 s, 19 frames) is pixel
  for pixel the same.
* `cargo test`: the five tracks and their hook names and labels, the WAV length, the music mix of a
  track alone (`testworld::tests`).

The gallery of unused pictures, the two effect types on a body and the unused ALE effects (#397),
the same flags, captures at 15 fps, frames looked at:
* **The gallery**: `BF_TEST_GALLERY="1,1;3,2;5,3;7,4;9,5;11,6;13,7"` shows the seven pages in turn,
  "gallery: read 40 of 40 pictures in 0.09 s" (all found in splash_screen, common and the tutorial),
  each page's pictures at their own size with name, hash, library, size and format and the catalogue's
  line, the small ones also magnified beside themselves; the 32 x 32 faces and thumbnails, the 128 x
  128 select pictures, the 512 x 32 bar, the 4 x 256 gradient, the group picture and the map picture
  all upright and entire (the first layouts had them upside down and gaps of 100 to 170 px between
  the rows: both fixed). The keys, by `BF_TEST_KEYS="1,bracketleft;2.5,down;4,down;5.5,pagedown;7,
  pagedown;8.5,pageup;10,esc"`: `[` opens page 1, Down, Down: pages 2 and 3, Page Down: the map
  (4), Page Down: "other" (5), Page Up: the map again, Esc: the panel is gone. In edit mode
  (`--edit`) the help lists "[  gallery: the game's unused pictures and faces" and the key opens it.
* **The effects** ([effects.md](../effects.md), "Effects on a body", "Verified"): the shield's
  swirl of flares and Vengar's one puff on Tex, by `BF_TEST_EFFECT=<s>,vengar,me` and by the object
  menu (a click puts it on, another takes it off: "taken off tex: 1 effects gone"); seven of the 139
  unused ALE effects played once at places by `BF_TEST_PLACE` (`exp-mirv-flash`, `splash_med`, `powerup`,
  `stun_grenade`, `energyball`, `tornado`, `paralyzer_hit`), each logging its length.
* **Unchanged** (main's build, `bf_main/bf_play_56079a8.exe`, against this one, the same recipes): the
  object menu's panel (`BF_TEST_PLACER="2,medkit;6,radiation"`, 15 frames) is pixel for pixel the
  same up to the end of the scenery group, where this build's list goes on with the two new groups
  ("test tools: 81 objects to place" became 222: 81 + 2 + 139); "NPC menu: 128 entries" in both; the
  Molotov's cloud and the pound near a dummy Hawk (`BF_DAMAGE_LOG=1 BF_TEST_NPC="0.5,hawk,enemy,dummy,0,-7"
  BF_TEST_EFFECT="2,h_1a256542,0,-7;3,h_ece33110,2,-5"`): 30 damage ticks and 2 start lines, identical.
* `cargo test` (the library's 78 and bf_play's 314 pass): the 40 pictures each once, their names
  against their hashes, the pages and their groups, the page keys' jumps, the magnified sizes, the
  format names (`testgallery::tests`); the 139 effects against their hashes and order
  (`testfx::tests`); the hook's `<who>` form, the names of a body effect and of the characters
  (`effects::tests`); the new key names (`testtools::tests::keys_by_name`).
* Not done: the gallery and the menus by hand (a real mouse and keyboard: the hooks press the
  `ButtonInput`'s keys, and under `BF_BACKGROUND` the mouse is dropped, so no wheel or click was tried),
  the unused ALE effects other than the seven (they go through the same `start_effects` path), and a
  look at the effects beside the game's own: nothing in the game plays them.

The follow-up to #397 (`Refs #397`, the review's and the test's findings), the same flags, captures
at 15 fps, frames looked at; main's build is `bf_main/bf_play_56079a8.exe`:
* **pshield is not unused**: the object menu's group reads "[effects (unspawned types)]" with "Vengar
  aura (unused effect vengar)" and "pshield, the shields' hit effect (unspawned duplicate type)"
  (`BF_TEST_PLACER=1,pshield`, frame 39: the arrow on it and the panel's "types nothing spawns: the
  demo's use"); the log and the status line say "Shield hit effect (pshield) (h_13687abf) put on
  tex", "taken off tex" and "Vengar aura (h_fb1e5895) put on tex"
  (`BF_TEST_EFFECT="0.5,pshield,me;1.5,h_13687abf,me;2.0,vengar,me"`, frames 12 to 54: the flares,
  then none, then the puff). Two requests for one type and character in a frame
  (`"0.5,pshield,me;0.5,pshield,me"`) are both logged and one "put on" follows.
* **The gallery** (`BF_TEST_GALLERY=1,7`, frame 39): the panel is opaque (the HUD's bars and radar
  don't ghost through it), the 4 x 256 gradient is drawn at its own size (a thin line) and stretched
  across to 32 x 256 beside it ("right: stretched x8 across"), the 64 x 4 scan line with its x2 copy
  and the 8 x 16 ramp with its x4 copy.
* **The ALE effects that never end** ([effects.md](../effects.md), "Verified"): `singeflame`,
  `tornado_master` and `tornado_master_40` play 3.00 s with "(an estimate of N s: taken as one that
  never ends)" (frames every 0.8 s: the flame's column gone by 5.6 s, the dust by about 8.5 s);
  `tornado` still plays 5.74 s; a name that is neither an effect type nor an ALE effect says "no
  such effect type, and no ALE effect of that name hash".
* **The name match**: `BF_TEST_PLACER=1,rifle` picks `sonic_shotgun_rifle` (the arrow on it in the
  panel), where main's build says "test tools: no object rifle".
* **m02_a's bed**: `BF_TEST_MUSIC=1,m02_a` logged "music osiris_action1 x1.00, ambience ambience19-2ch
  x0.80", as the test map's m04_a did: the name rule's bed, which #398 corrected (it logs "ambience
  amb_shad_05 x0.80" now; `ambience19-2ch` is music).
* **Unchanged**: the effect-type path (`BF_DAMAGE_LOG=1 BF_TEST_NPC="0.5,hawk,enemy,dummy,0,-7"
  BF_TEST_EFFECT="2,h_1a256542,0,-7;3,h_ece33110,2,-5"`, 120 frames, main's build against this one):
  the 36 sim-time lines (the 2 starts and the damage ticks) are identical line for line. The
  level `m04_a`'s start (`BF_MAP=m04_a`, frame 49) looks the same in both, its own glow round the
  squad included.
* `cargo test` (the library's 78 and bf_play's 317 pass): the new ones are `a_repeat_in_one_frame_counts_once`,
  `an_effect_that_never_ends_is_cut_to_three_seconds` and the body effect's name
  (`effects::tests`); `a_thin_strip_is_stretched` (`testgallery::tests`), and the magnified-size
  test now reads `zoom_of`'s pair of factors.

The music menu's tracks and the bank tracks (#398), `--test` with `BF_MUTE=1 BF_BACKGROUND=1 BF_NO_FADE=1
BF_TOOLS_LOG=1 BF_SOUND_LOG=1`, captures at 15 fps, frames looked at; main's build is
`bf_main/bf_play_8dd94a2.exe`:
* **A track list by hook** (`BF_TEST_MUSIC="2,tracks:m03_b;6,track:m03_b:caspian_action7"`, 180 frames): the
  panel (frame 60) reads "MUSIC TRACKS of m03_b", the five waves numbered 0-4 with their Type and length
  (caspian_action18 music 36.8 s, caspian_action7 music 27.4 s, caspian_action10 music 39.5 s, amb_casp_01
  ambience 87.6 s, caspian_action5 music 77.5 s), under the picked one "m03_b.xwb: 911664 bytes at 2048" and
  "sound h_0e6ad420; alone: music x1.00"; at 6 s the arrow is on caspian_action7 and "now: track
  caspian_action7 (m03_b.xwb): music caspian_action7" (frame 130). The log: "test tools: reading the tracks of
  m03_b", "tracks of m03_b: 5: ...", "track caspian_action7 (m03_b.xwb) read: 679536 bytes at 915456 of
  m03_b.xwb, 22050 Hz 2-channel audio, 27.8 s once decoded", "music of track caspian_action7 (m03_b.xwb):
  music caspian_action7 x1.00 (BF_MUTE: not played)". With the final layout (`"2,tracks:m03_b;6,track:m03_b:3"`,
  frame 140): the arrow on 3, "now: track amb_casp_01 (m03_b.xwb): ambience amb_casp_01", the line "m03_b.xwb:
  2170368 bytes at 2574336 / sound h_fb034306; alone: ambience x0.80", and the log "track amb_casp_01
  (m03_b.xwb) read: 2170368 bytes at 2574336 of m03_b.xwb, 22050 Hz 2-channel audio, 88.9 s once decoded", "music
  of track amb_casp_01 (m03_b.xwb): ambience amb_casp_01 x0.80 (BF_MUTE: not played)".
* **The keys** (`BF_TEST_KEYS="3,u;4,down;4.5,down;5,shift;5,enter;6,down;6.5,enter;8,esc;9,backspace;10.5,shift;
  10.5,enter;11.5,backspace;13,esc"`, 240 frames): U opens the menu; two Downs pick sdm_e40, the first bank;
  Shift+Enter opens its list (frame 85: creepy_estuary_mutant_01 music 102.6 s, light_bird_bed_1 ambience 99.9
  s, "sound h_10fb2011; alone: music x1.00"); Down and Enter play the bed alone ("music of track
  light_bird_bed_1 (sdm_e40.xwb): ambience light_bird_bed_1 x0.80", frame 110); Esc goes back to the banks with
  the menu still open (frame 125); a first Backspace on the banks says "Backspace again to leave for the
  menu: the map isn't kept" (frame 140), as before; Shift+Enter again, then **Backspace in the list goes back
  to the banks with no leave message** (frame 178); Esc closes the menu (frame 200: no panel). The footer
  lists the three keys of the banks.
* **The five bank tracks** (`BF_TEST_MUSIC="2,bank:creepy;4,unused:hellish;6,bank:AMB_SINGE_02;8,bank:caspian;
  10,bank:2;12,bank:nothing"`): creepy "read: 2541744 bytes at 2072576 of e05.xwb, 22050 Hz 2-channel audio,
  104.1 s once decoded (102.5 since #399); the same wave is in sdm_e40.xwb" and "music creepy_estuary_mutant_01 x1.00";
  `amb_singe_02` "ambience amb_singe_02 x0.80" (e13.xwb, at 540672), `caspian_amb_mux_temp` "music ... x1.00"
  (m08_a.xwb, 3966976, 164.5 s, 162.0 since #399); `bank:nothing` says "no bank track nothing"; a pick while one loads is
  "ignored: still loading the music of bank track ..." (a pick now reads the level's sound bank for the
  Type, a second or two). The hook's other forms: `track:e05:osiris_victory1` plays that sting (8833024,
  22.0 s, 21.7 since #399), `track:e05:99` says "no track 99 in e05 (6 tracks)", `track:nowhere:1` "isn't
  track:<level>:<name or place> of a level".
* **The mixes by Type** (`BF_TEST_MUSIC="2,m02_a;7,sdm_m07;12,sdm_e13;17,sdm_e40;22,m08_a;27,e05"`, and the test
  map's own at its start): m04_a "music test_casp1_amb01 x1.00, ambience amb_shad_04 x0.80" (main's build: the
  bed was ambience19-2ch), m02_a "osiris_action1, ambience amb_shad_05" (was ambience19-2ch), sdm_m07 "music
  ambiencehellish-2ch x1.00, ambience amb_shad_int2 x0.80" (was ambience amb_shad_int2, ambiencehellish-2ch),
  sdm_e13 "tmp_full-on1a-f, amb_singe_02", sdm_e40 "creepy_estuary_mutant_01, light_bird_bed_1", m08_a
  "caspian_mellow5, amb_casp_int_01", e05 "creepy_estuary_mutant_01, amb_estu_01".
* **Unchanged**: the level's own sound-triggers' voices on the tutorial, m01_a and sdm_e34 in deathmatch (the
  same lines as main's build, see [maps/music.md](../maps/music.md), "Verified (#398)").
* `cargo test` (the library's 98 and bf_play's 322 pass): the bank tracks, their hook names and labels, the
  track hook's names, the lists' role words, the mix of a track alone by its Type (`testworld::tests`); the new
  key names (`testtools::tests::keys_by_name`); the lookup by file record (`audio::tests`).
* Not done: a real keyboard or mouse (the hooks press the `ButtonInput`'s keys, and under `BF_BACKGROUND`
  the mouse is dropped, so Shift+click and the wheel were not tried; the code is the same `take` as Enter),
  and listening to a track played alone (the tools were run muted; the sdm_e40 unmuted check is on
  [maps/music.md](../maps/music.md)).
* **The V-Squad** (2026-12-17, the product owner's request; the class squad `character_class::SQUADS`'s
  fourth, library `v_squad`: Corporal Stout, Sgt. Gonzales, Private Cogburn and the Ferguson Platoon's
  Confed Marine; the logs below, and the frames looked at):
  * **The test map** (`--test`, `BF_TESTMAP_LOG=1 BF_DUMP_TYPES=1`): "test map: 16 of 16 deathmatch
    class types (#394)", then "test map: class mp_vsquad_marine h_186ff89d", "class mp_sgt_gonzales
    h_184cf5ca", "class mp_corporal_stout h_0d7c89ef", "class mp_private_cogburn h_ebc25f13" (after the
    eight classes of #394 and before the Kingman Posse's four seats). `BF_DUMP_TYPES` lists them as
    `[reloaded/v_squad]` "Confed Marine" (from confed marine@mp_common/sdm_ferg: hp 80, slot 1), "Sgt.
    Gonzales" (from sgt. gonzales@e01: 90, slot 2), "Corporal Stout" (from corporal stout@e05: 90, slot
    3), "Private Cogburn" (from private cogburn@e01: 90, slot 4), each "rule gaps: none"; "16 demo class
    types (character_class.rs) and the 40 deathmatch types of mp_common's dm and sdm libraries".
  * **The squad menu** (`--test BF_TOOLS_LOG=1 BF_TEST_SQUAD_PRESET="0.5,v_squad"`): "NPC menu: 144
    entries" and the rows "Confed Marine (reloaded/v_squad, 80 hp) (h_186ff89d)", "Corporal Stout
    (e05, 90 hp) (h_fd89e6c8)" beside "Corporal Stout (reloaded/v_squad, 90 hp) (h_0d7c89ef)", "Private
    Cogburn (reloaded/v_squad, 90 hp) (h_ebc25f13)", "Sgt. Gonzales (reloaded/v_squad, 90 hp)
    (h_184cf5ca)"; "squad menu: 10 predefined squads" ... "V-Squad (reloaded/v_squad): 0 Corporal Stout
    h_0d7c89ef, 1 Sgt. Gonzales h_184cf5ca, 2 Private Cogburn h_ebc25f13, 3 Confed Marine h_186ff89d";
    the report: name guess on each ("the data has no mp_ name for the marine"; the Confed Marine "takes
    the squad's name" since mp_confed_marine is h_048b8580's), hit points, face, gun, skill and speeds
    real (the three marines' faces h_e4b07fde, h_ff145ed2, h_e94f5603 kept by face None; the Confed
    Marine's face h_f6754bb8), the marines' slot real (h_072ab4af 3, 2, 4) and the Confed Marine's slot
    guess, its camera real (the sdm_ferg block; the others' rule). Then "t 0.53: squad V-Squad
    (reloaded/v_squad) in all four slots", the four slots put (slot 1 Corporal Stout at [-1.50, -1.05,
    -3.25], 2 Sgt. Gonzales, 3 Private Cogburn, 4 Confed Marine "was Tex" at [0.00, -1.05, 0.00]), "4 of
    4 slots put"; the guns logged: Confed LZR-23 for the three marines, Saryl-45 for the Confed Marine
    (the marines' guns changed by the product owner's request of 2026-12-17: the entry below).
  * **The Orbital Beam** (`--test BF_TEST_SKILL=2.5 BF_SKILL_LOG=1`, the player's place Tex): "t=2.60
    Confed Marine: orbital beam: stamina -55 -> 45.00, its effect h_ff8e79d6 asked for"; with
    `BF_CHARACTER=brutus` (Corporal Stout): "t=2.60 Corporal Stout: orbital beam: stamina -99 -> 1.00,
    its effect h_ff8e79d6 asked for".
  * **A match** (`BF_MAP=sdm_e34 BF_MATCH="0.05,-,1,8,4"`, team 1 the V-Squad's place 8, team 2 the
    Ferguson Platoon's 4; since #792 with `BF_BOTS_START=1` too, for the starts it was run with, the
    bots and the other team's squad on the points after the player's: the squads now start apart, out
    of reach in its 3 s, [menu.md](../menu.md)): "squads: 1 libraries (sdm_ferg), 4 types, 2
    archives (5 classes made)", the four squad types with models (h_fe5ef6c4 Confed Marine,
    h_fac6fa93 McTavish, h_1563301d Militia, h_e714d929 Gunthar Ghent), "squad team 1: Confed
    Marine, Sgt. Gonzales, Corporal Stout, Private Cogburn", "squad team 2: Confed Marine, McTavish,
    Militia, Gunthar Ghent", four bots on team 3; the bots' guns the same, and the kill log
    ("Confed Marine -> hawk ...", "Sgt. Gonzales -> brutus") until "match over: 1 kill in 3.1 s
    (the time limit)".
  * **The front-end screens and a match from them** (`BF_MENU_SCREEN=teams BF_MENU_PICK=1 BF_MENU_SQUAD=8
    BF_MENU_SHOT=...`): SELECT SQUAD shows Team 1 "< V-Squad >" and Team 2 "Feral Hunting Pack", no
    picture for the V-Squad; `BF_MENU_SCREEN=members BF_MENU_PICK=3 BF_MENU_SQUAD=8`: JOIN SQUAD DEATH
    shows "V-Squad (1)" and "Private Cogburn". `BF_MENU_SCREEN=teams BF_MENU_PICK=1 BF_MENU_SQUAD=8
    BF_MENU_GO=1 BF_COMBAT_LOG=1 BF_MENU_SHOT=...`: plays sdm_e40 against the Feral Hunting Pack:
    "squads: 2 libraries (sdm_ferg, sdm_feral), 8 types, 2 archives (5 classes made)", "squad team 1:
    Confed Marine, Sgt. Gonzales, Corporal Stout, Private Cogburn", "squad team 2: Feral Colonist,
    Feral Shaman, Feral Outcast, Outcast Shaman", four bots on team 3; the frame shows the player a
    Confed Marine, the four helmeted faces round the radar and marines beside him.
  * **The ring and the editor**: `--test BF_TEST_GOTO=0,8,0,8 BF_TEST_SQUAD_PRESET="0.5,v_squad"`,
    frame 50: the four helmeted faces round the radar (the three campaign portraits kept and the
    Confed Marine's), the player a Confed Marine; `--edit BF_EDITOR_TOOL="0.5,npcs" BF_TOOLS_LOG=1`:
    "NPC menu: 144 entries" with "Confed Marine (reloaded/v_squad, 80 hp) (h_186ff89d)", "Corporal
    Stout (reloaded/v_squad, 90 hp) (h_0d7c89ef)", "Private Cogburn (reloaded/v_squad, 90 hp)
    (h_ebc25f13)", "Sgt. Gonzales (reloaded/v_squad, 90 hp) (h_184cf5ca)" and "V-Squad
    (reloaded/v_squad): 0 Corporal Stout h_0d7c89ef, 1 Sgt. Gonzales h_184cf5ca, 2 Private Cogburn
    h_ebc25f13, 3 Confed Marine h_186ff89d".
  * `cargo build --bins`: no warnings. `cargo test --lib`: 222 passed, 2 ignored (the new
    `the_v_squad_classes_keep_the_marines_data_and_take_the_free_top_place` and the updated class and
    squad tests among them); `cargo test --bin bf_play`: 1468 passed, 1 ignored (the 16 `testsquad`
    tests and the new `a_class_base_names_a_campaign_archive_or_an_option_squad_library` among them).
  * Not checked: a real keyboard and mouse (the hooks press the synthetic keys), and the members'
    voices (the runs were muted).
* **The V-Squad's guns** (2026-12-17, the product owner's request: the three marines get other guns in
  place of their campaign type's Confed LZR-23; logs only, no frames looked at):
  * **The test map** (`--test BF_TOOLS_LOG=1 BF_TEST_SQUAD_PRESET="0.5,v_squad"`): the report's three
    class blocks: Corporal Stout "gun: guess (the MK-ASLT h_0c3db625 and 120 High ROF Ammo
    h_02735ad0, in place of the campaign type's Confed LZR-23 (the 6 frag grenades h_060f95f7 kept):
    ...)" and "items [6 x h_060f95f7, 120 x h_02735ad0]"; Sgt. Gonzales "... the L-Shot-75
    h_f14691fc and 25 11mm Ammo h_12302d03 ... (the 2 frag grenades ...)" and "items [2 x
    h_060f95f7, 25 x h_12302d03]"; Private Cogburn "... the Jax-iR h_fa1e9bc8 and 100 Sonic Ammo
    h_ef0c4c1e ..." and "items [2 x h_060f95f7, 100 x h_ef0c4c1e]"; the Confed Marine's Saryl-45 and
    60 Particle Ammo unchanged. The spawned four: "Corporal Stout weapons: [\"MK-ASLT (class 1,
    stance w1) held by bone 0fb0fa10\"]", "Sgt. Gonzales weapons: [\"L-Shot-75 ...\"]", "Private
    Cogburn weapons: [\"Jax-iR ...\"]", "Confed Marine weapons: [\"Saryl-45 ...\"]".
  * **Matches** (`BF_COMBAT_LOG=1 BF_MAP=<map> BF_MATCH="0.05,-,1,8,4"`, team 1 the V-Squad's place
    8; since #792 with `BF_BOTS_START=1` too, for the kills below, as in the entry above): sdm_e34,
    sdm_e40 and sdm_m07: the same four gun logs (L-Shot-75, MK-ASLT, Jax-iR held); sdm_e01:
    "squads: class gun h_f14691fc loaded from sdm_e40" (the map's data has no L-Shot-75:
    `Game::load_weapon_assets`), then the same gun logs ("Sgt. Gonzales weapons: [\"L-Shot-75 ...\"]"
    etc.). The kills' lines show the new guns' hits on sdm_e01: "Sgt. Gonzales -> hawk (NPC 4): roll
    33.20 ... = 33.20" then "hit hawk (NPC 4) for 33.2 -> 31.8 hp ... by ammo type 1", and "Corporal
    Stout -> hawk (NPC 4): ... by ammo type 2". A Mutant Horde match on sdm_e34 (place 7): "squads:
    class gun h_fc8af8aa loaded from e23", "Filthy Mutant weapons: [\"Jax-iP (class 0, stance w1)
    held by bone 0fb0fa10\"]" (before this pass it was "Filthy Mutant weapons: []"). With
    `BF_TEX_LOG=1` the sdm_e01 run's missing-texture lines are the same as the sdm_e34 run's (the
    five and h_00000000), and the V-Squad's three gun logs are the same as before the fix that
    renamed the class results in `load_match_squads` (the "squads: no types from mp_..." lines,
    wrongly printed for the class results, are gone).
  * **The unit tests**: `cargo build --bins`: no warnings; `cargo test --lib`: 223 passed, 2 ignored
    (the new `every_armed_classes_gun_names_an_archive`, the updated class tests among them);
    `cargo test --bin bf_play`: 1468 passed, 1 ignored.
  * Not checked: frames (the screenshots were not looked at), and a player firing the new guns from
    the player's own hand.
* **Reloaded's own six squads** (2026-12-18, the product owner's request: the McTavish Clan, The Red
  Hand, Ferguson Militias, Ghent's Crew, the Feral Outcast Pack and the Feral Colonist Pack, each
  member with the guns the request lists, as a preset's loadout: `testsquad.rs` `OWN_SQUADS`,
  `Guns::squad_guns`):
  * **The list and the squad menu** (`--test BF_TOOLS_LOG=1`): "squad menu: 16 predefined squads",
    the six rows after V-Squad (the McTavish Clan's seats, the Feral Colonist Pack's seats and two
    guns changed after: the bullets "McTavish Clan's seats" and "The second pass on the own six"
    below), e.g. "McTavish Clan (mp_common/sdm_ferg): 0 Subversive h_1f330430
    [MK-ASLT], 1 Subversive h_1f330430 [Jax-iR], 2 Terrorist h_03589fbb [Confed LZR-23], 3 McTavish
    h_fac6fa93 [Rail RVR]"; "Ghent's Crew ... 2 Terrorist h_03589fbb [Sweeper V] ..."; "Feral
    Outcast Pack ... 2 Feral Meancast h_19d569c9 [Sweeper V], 3 Outcast Shaman h_130090e3" (its
    type's own guns); "Feral Colonist Pack (mp_common/sdm_bf) ... 3 Brutus h_ed26c1ea [Bower 20,
    Feral Cutter]". `BF_TEST_SQUAD_PRESET="0.5,mctavish clan;1.5,the red hand;2.5,ferguson
    militias;3.5,ghents crew;4.5,feral outcasts;5.5,feral colonists"`: each "4 of 4 slots put", and
    the spawned members' weapons: McTavish "Rail RVR", Subversives "MK-ASLT" and "Jax-iR", Terrorist
    "Confed LZR-23"; Red Hands "Confed LZR-23", "MK-ASLT", "MK-ASLT", "Saryl-45"; Militias "Confed
    LZR-23", "MK-ASLT", "MK-ASLT", "Bower 20"; Gunthar Ghent "MK-ASLT", Terrorists "MK-ASLT" (at
    Flint's place), "A10 Bioreactive", "Sweeper V (class 2, stance w1)"; Outcast Shaman "Feral
    Cutter" and "RVG50 Minigun", two Feral Outcasts "Feral Cutter", Feral Meancast "Sweeper V"; Brutus
    "Bower 20" and "Feral Cutter", three Feral Colonists "Feral Cutter".
  * **The NPC menu in play** (first pass, before the changes below; `--test BF_TEST_FREECAM=0.2,0,25,35,0,-55 BF_TEST_NPC_MENU=0.5
    BF_TEST_KEYS="0.7,Up;0.8,Enter;1.0,Up;1.1,Enter;...;2.8,Esc"`, 70 frames): the panel lists V-Squad,
    McTavish Clan, The Red Hand, Ferguson Militias, Ghent's Crew (picked: "Brutus: Terrorist   Flint:
    Terrorist" / "Hawk: Terrorist   Tex: Gunthar Ghent (you)"), Feral Outcast Pack, Feral Colonist
    Pack before "[character types]"; Enter on each spawned its four ("Spawned Feral Colonist Pack (4
    NPCs)" ...), e.g. "NPC 4: enemy Brutus (dummy) at [0.00, -1.05, 12.36] ..., type h_ed26c1ea, guns
    [Bower 20, Feral Cutter]", "NPC 7: enemy Feral Meancast ... type h_19d569c9, guns [Sweeper V]",
    "NPC 8: enemy Outcast Shaman ... type h_130090e3" (no guns: its own), each leader at the click.
    Frame 20 looked at: the menu list with the own six and the picked squad's members.
  * **The NPC tool in the editor** (`--edit BF_EDITOR_TOOL=0.5,npcs BF_TEST_POINTER=0.6,0.5,0.62
    BF_EDITOR_ROW=0.8,17 BF_TEST_KEYS="1.6,enter;2.4,Up;3.0,Up;3.6,enter"`, 75 frames): the browser
    reads "160 rows" (16 squads; the own six rows 14 to 19 under "squads"); row 17 picked Ghent's Crew
    ("row 17 of 160 shown: Ghent's Crew (squads)"), its copies h_03589fbb x3 and h_e714d929, Enter
    spawned "Spawned Ghent's Crew (4 NPCs)" with "guns [A10 Bioreactive]", "guns [MK-ASLT]", "guns
    [Sweeper V]", "guns [MK-ASLT]"; Up Up picked The Red Hand, its copies h_ebefd26c x4, Enter
    "Spawned The Red Hand (4 NPCs)" with "guns [MK-ASLT]", "[MK-ASLT]", "[Saryl-45]", "[Confed
    LZR-23]". Frames 12, 20 and 50 looked at: the browser listing the own six, the see-through copies
    with their guns, the spawned squad.
  * **The editor's squad tool and F5** (first pass, before the changes below; `--edit BF_EDITOR_TOOL=0.3,squad BF_EDITOR_ROW=1.0,19
    BF_TEST_PLAY=2.5,start`): row 19 Feral Colonist Pack picked (4 of 4 slots put), "play from the
    map's start: h_ed26c1ea leads ...": "Brutus weapons: [Bower 20 ..., Feral Cutter ...]", the three
    Feral Colonists "Feral Cutter" each.
  * **A map file's loadout** (first pass, before the changes below; `--edit BF_TEST_MAP_FILE=<file with the Feral Colonist Pack's types and
    weapons> BF_TEST_PLAY="2.0,start"`): "hook SquadGuns { slot: \"0\", weapons: [356885732] }" to
    slot "3" "[4204664477, 356885732]" (the Feral Cutter's and the Bower 20's hashes), the roster
    set, and after F5 the same four gun logs. Unit tests: `the_squads_loadouts_are_saved_and_read_back`,
    `the_squad_slots_guns_dress_a_fresh_squad`, `a_slots_gun_is_its_given_gun_then_its_loadouts_first`,
    `a_hook_names_the_own_six_squads_by_name_library_alias_or_a_word`,
    `the_own_six_squads_seat_their_members_by_their_places` and `a_squads_guns_go_with_its_members_places`.
  * **McTavish Clan's seats** (the product owner's request after the first pass: "move the terrorist
    portrait to the right and move the subversive to the left"): `--test BF_TOOLS_LOG=1
    BF_TEST_SQUAD_PRESET="0.5,mctavish clan"`: the list reads "McTavish Clan (mp_common/sdm_ferg):
    0 Subversive h_1f330430 [MK-ASLT], 1 Terrorist h_03589fbb [Confed LZR-23], 2 Subversive
    h_1f330430 [Jax-iR], 3 McTavish h_fac6fa93 [Rail RVR]" (before this change: 1 Subversive
    [Jax-iR] and 2 Terrorist [Confed LZR-23]); "squad slot 2 (Flint's place): Terrorist
    (reloaded/terrorist_cell, 50 hp) (h_03589fbb) at [1.75, -1.05, -4.00]", "squad slot 3 (Hawk's
    place): Subversive (reloaded/terrorist_cell, 70 hp) (h_1f330430) at [-0.80, -1.05, -5.75]",
    "4 of 4 slots put"; the spawned members' weapons: McTavish "Rail RVR", Subversive "MK-ASLT"
    (Brutus's place), Terrorist "Confed LZR-23" (Flint's), Subversive "Jax-iR" (Hawk's). Frame 30
    looked at (`BF_TEST_SQUAD_PICK="1.0,mctavish clan"`): the panel reads "1 Brutus's place:
    Subversive ... 2 Flint's place: Terrorist ... 3 Hawk's place: Subversive ... 4 Tex's place:
    McTavish (you)" and "Brutus: Subversive  Flint: Terrorist / Hawk: Subversive  Tex: McTavish
    (you)".
  * **The second pass on the own six** (the product owner's request after the McTavish Clan seating:
    Brutus's portrait at the bottom, a Feral Colonist at the top, Brutus's Bower 20 on his back, the
    Ferguson Militias' Bower 20 as a Saryl-45, and a check for a Feral Meancast portrait):
    `--test BF_TOOLS_LOG=1 BF_TEST_SQUAD_PRESET="0.5,feral colonists" BF_TEST_SQUAD_PICK="1.0,feral
    colonists"`: the list reads "Feral Colonist Pack (mp_common/sdm_feral): 0 Brutus h_ed26c1ea [Feral
    Cutter, Bower 20], 1 Feral Colonist h_01208936 [Feral Cutter], 2 Feral Colonist h_01208936 [Feral
    Cutter], 3 Feral Colonist h_01208936 [Feral Cutter]"; "squad slot 1 (Brutus's place): Brutus
    (mp_common/sdm_bf, 75 hp) (h_ed26c1ea) at [-1.50, -1.05, -3.25]", "4 (Tex's place): Feral Colonist
    (mp_common/sdm_feral, 75 hp) (h_01208936) at [0.00, -1.05, 0.00], was Tex", "4 of 4 slots put";
    the weapons: Brutus "Feral Cutter (class 1, stance w1) held by bone 0fb0fa10" then "Bower 20 ..."
    (Feral Cutter in hand, Bower 20 on his back), the Feral Colonist "Feral Cutter" each. Frame 30
    looked at: the panel "1 Brutus's place: Brutus ... 2 Flint's place: Feral Colonist ... 3 Hawk's
    place: Feral Colonist ... 4 Tex's place: Feral Colonist (you)" and the radar's portraits: Feral
    Colonist at the top, left and right, Brutus at the bottom. `--test BF_TEST_SQUAD_PRESET="0.5,ferguson
    militias"`: "Ferguson Militias (mp_common/sdm_ferg): 0 Militia h_1563301d [MK-ASLT], 1 Militia
    h_1563301d [MK-ASLT], 2 Militia h_1563301d [Saryl-45], 3 Militia h_1563301d [Confed LZR-23]", the
    spawned Militias' weapons "Confed LZR-23", "MK-ASLT", "MK-ASLT", "Saryl-45".
    **The Feral Meancast's portrait**: none. `BF_DUMP_TYPES=all BF_DUMP_TYPES_FAST=1` (the type report
    now prints `portrait` and `skull`, hash or `none`): "type h_19d569c9 [e06] \"Feral Meancast\" ...",
    "motion set ms_feral_colonist -> anim set h_f1da9590 (137 clips), face h_fe9b4549, flesh Some(21),
    default root-height 0.980, portrait none, skull none" (e10's h_ec828eed and m01_a/b's h_058ec9f0
    too), while the Feral Outcast h_19766085 has "portrait h_16790c63, skull h_18343e47", the Outcast
    Shaman h_130090e3 "portrait h_e62ae8d0, skull h_17bd5b5c", the Feral Colonist h_01208936 "portrait
    h_fda07cb5, skull h_fe6fa2af" and Brutus h_ed26c1ea "portrait h_fdfb4331, skull h_19da7869". In
    play the Feral Outcast Pack's radar shows "?" at Hawk's place (the Feral Meancast's): frame 30 of
    `--test BF_TEST_SQUAD_PRESET="0.5,feral outcasts" BF_TEST_SQUAD_PICK="1.0,feral outcasts"` looked
    at (Feral Outcast faces at the right and bottom, the Shaman's at the top). The data's
    `feral_meancast.tga` is a 128 x 128 select picture in splash_screen (the gallery's), not a 32 x 32
    face.
  * **"The type's own" for a loadout slot** (after the review): the gun list's first row on a slot
    that has a loadout (`Guns::choose`, `give_guns`) takes the loadout away too. `--edit
    BF_TEST_SQUAD_PRESET="1.0,feral colonists" BF_TEST_NPC_WEAPON="2.0,brutus,own"
    BF_TEST_PLAY="3.0,start"`: "t 2.07: gun: Slot 1 (Brutus's place): its own when play starts", and
    F5's play makes Brutus "weapons: [\"Bower 20 (class 1, stance w1) held by bone 0fb0fa10\", \"Feral
    Cutter (class 1, stance w1) held by bone 0fb0fa10\"]" (its type's own) while the other three keep
    the pack's "Feral Cutter" alone. Unit test `the_types_own_takes_a_slots_loadout_away`.
  * `cargo build --bins`: no warnings. `cargo test --bin bf_play`: 1485 passed, 1 ignored
    (`the_types_own_takes_a_slots_loadout_away` among them); `cargo test --lib`: 230 passed, 2 ignored.
  * **The Feral Meancast's derived portrait** (2026-12-18, the product owner's request after the second pass's
    "portrait: none"): the data has no portrait on any Feral Meancast type, so Reloaded's own derives one,
    `demo_face_feral_meancast.tga` (`FERAL_MEANCAST_FACE`): a cut of the head in the data's 128 x 128 select picture
    `feral_meancast.tga` (h_10b1e538, splash_screen's library). `feral_meancast_face` cuts columns 42 - 73 and
    picture rows 3 - 34 from the top (a fit by eye on the picture enlarged: the blue-scaled head, its yellow eye,
    the red hump and crest) and fits the 32 x 32 cut into the same 24 x 24 box as the mutants' faces (#401,
    `fit_face`: 32 texels to 24, bilinear, columns 4 - 27, picture rows 3 - 26; the dumped face's opaque bounds).
    The first version, an unfinished 1:1 cut filling all 32 x 32 texels, showed the face larger than the three
    other portraits' and painting over the radar frame's bracket at Hawk's place (the auditor's review); the fit
    fixed it. `Game::feral_meancast_portraits` gives the face to every loaded type labelled "Feral Meancast"
    (h_ff097f21) whose portrait is none (e06's h_19d569c9, e10's h_ec828eed, m01_a/b's h_058ec9f0); it is called
    beside `Game::add_classes` where the types load (play.rs `load_match_squads` and `BF_DUMP_TYPES`,
    play_testmap.rs's `add_classes` wrapper), after the review moved it out of `add_classes` itself.
    `Game::texture_rgba` now returns each derived face at its own `face.size` x `face.size` texels
    (`DerivedFace.size`, 32), where before it returned the source's size (128 x 128 for this one), and
    `DerivedFace::source_library` with `Game::load_derived_face_sources` loads the sources' libraries
    (splash_screen's textures for the picture) in the HUD's setup and `BF_DUMP_FACES`. `BF_DUMP_FACES=<dir>`:
    "demo_face_red_hand.tga: 32 x 32", the three mutants 32 x 32, and the new "demo_face_feral_meancast.tga: 32 x
    32" (4096 bytes each); the dumped face enlarged is the blue-scaled head with its yellow eye, the red hump and
    crest and the tan chest, inside the 24 x 24 box. `BF_DUMP_TYPES=all BF_DUMP_TYPES_FAST=1`: e06's h_19d569c9,
    e10's h_ec828eed and m01_a's h_058ec9f0 (m01_b shares the key) read "portrait h_1f4c4672, skull none"
    (`h_1f4c4672` the derived face's name hash), and those 3 are the only types in the dump with that portrait.
    Frame 30 of `--test BF_TEST_SQUAD_PRESET="0.5,feral outcasts" BF_TEST_SQUAD_PICK="1.0,feral outcasts"` looked
    at: the radar's left place (Hawk's, the Feral Meancast's) shows the feral face inside its box as the Feral
    Outcast faces at the right and bottom and the Outcast Shaman's at the top are, in place of the "?" the
    second pass saw, and the frame's bracket is clear. `cargo build --bins`: no warnings; `cargo test --lib`: 240
    passed, 2 ignored (the new `the_feral_meancast_face_is_the_select_pictures_head_and_its_types_take_it`);
    `cargo test --bin bf_play`: 1485 passed, 1 ignored. Not checked: a dead Feral Meancast's radar place in play
    (the code leaves its skull none, and the dump shows `skull none` on all 3 types).
  * **A Feral Outcast's Bower 20** (2026-12-18, the product owner's request: swap one Feral Outcast's Feral
    Cutter for a Bower 20 in the Feral Outcast Pack): `OWN_SQUADS`' Feral Outcast Pack member 1 (Flint's place,
    the right) now carries `[BOWER_20]` alone in place of `[FERAL_CUTTER]`; the other Feral Outcast (Brutus's
    place, the bottom) keeps the Feral Cutter, the Outcast Shaman its type's own guns and the Feral Meancast the
    Sweeper V (`the_own_six_squads_seat_their_members_by_their_places`'s guns check expects `BOWER_20` at Flint's
    place). `--test BF_TOOLS_LOG=1 BF_TEST_SQUAD_PRESET="0.5,feral outcasts" BF_TEST_SQUAD_PICK="1.0,feral
    outcasts"`: "Feral Outcast Pack (mp_common/sdm_feral): 0 Feral Outcast h_19766085 [Feral Cutter], 1 Feral
    Outcast h_19766085 [Bower 20], 2 Feral Meancast h_19d569c9 [Sweeper V], 3 Outcast Shaman h_130090e3"; the
    spawns: "Feral Outcast weapons: [\"Feral Cutter (class 1, stance w1) held by bone 0fb0fa10\"]" (slot 1,
    Brutus's place) and "Feral Outcast weapons: [\"Bower 20 (class 1, stance w1) held by bone 0fb0fa10\"]" (slot
    2, Flint's place), the Outcast Shaman its Feral Cutter and RVG50 Minigun, the Feral Meancast its Sweeper V;
    frame 30 looked at (the squad panel: "2 Flint's place: Feral Outcast (mp_common/sdm_feral, 75 hp)").
    `cargo build --bins`: no warnings; `cargo test --bin bf_play`: 1485 passed, 1 ignored. Not checked: the
    Bower 20 fired in play (held only, its model built on the member's weapon bone) and its shotgun reserve on
    a campaign map (the test map's reserve has full stacks).
  * **The Feral Outcast Pack's seats** (2026-12-18, the product owner's request after the Bower 20 swap): the
    Feral Meancast at Brutus's place (the bottom), the two Feral Outcasts at Flint's and Hawk's places (the right
    and left: the Bower 20 one at Flint's, the Feral Cutter one at Hawk's), the Outcast Shaman at Tex's place (the
    top, the leader). `OWN_SQUADS`' member order of the pack is now [Outcast Shaman, Feral Outcast (Bower 20),
    Feral Meancast (Sweeper V), Feral Outcast (Feral Cutter)] (Tex's, Flint's, Brutus's, Hawk's places), and the
    test `the_own_six_squads_seat_their_members_by_their_places` expects those types and guns by place (Brutus's:
    Feral Meancast, Sweeper V; Flint's: Feral Outcast, Bower 20; Hawk's: Feral Outcast, Feral Cutter; Tex's:
    Outcast Shaman, its type's own). `--test BF_TOOLS_LOG=1 BF_TEST_SQUAD_PRESET="0.5,feral outcasts"
    BF_TEST_SQUAD_PICK="1.0,feral outcasts"`: the list reads "Feral Outcast Pack (mp_common/sdm_feral): 0 Feral
    Meancast h_19d569c9 [Sweeper V], 1 Feral Outcast h_19766085 [Bower 20], 2 Feral Outcast h_19766085 [Feral
    Cutter], 3 Outcast Shaman h_130090e3" (by place: Brutus's, Flint's, Hawk's, Tex's); the slots: "squad slot 1
    (Brutus's place): Feral Meancast (e06, 37 hp) (h_19d569c9) at [-1.50, -1.05, -3.25]", "slot 2 (Flint's place):
    Feral Outcast (mp_common/sdm_feral, 75 hp) (h_19766085) at [1.75, -1.05, -4.00]", "slot 3 (Hawk's place):
    Feral Outcast (mp_common/sdm_feral, 75 hp) (h_19766085) at [-0.80, -1.05, -5.75]", "slot 4 (Tex's place):
    Outcast Shaman (mp_common/sdm_feral, 70 hp) (h_130090e3) at [0.00, -1.05, 0.00], was Tex"; the spawns:
    "Feral Meancast weapons: [\"Sweeper V (class 2, stance w2) held by bone 0fb0fa10\"]", "Feral Outcast weapons:
    [\"Bower 20 (class 1, stance w1) held by bone 0fb0fa10\"]", "Feral Outcast weapons: [\"Feral Cutter (class 1,
    stance w1) held by bone 0fb0fa10\"]", the Outcast Shaman its Feral Cutter and RVG50 Minigun. Frame 30 looked
    at: the radar shows the Outcast Shaman's face at the top, the Feral Outcast faces at the left and right, and
    the Feral Meancast's face at the bottom, inside its box. `cargo build --bins`: no warnings; `cargo test --bin
    bf_play`: 1485 passed, 1 ignored.
  * **The Feral Meancast's 75 HP and McTavish's Tracking** (2026-12-18, the product owner's request):
    the Feral Outcast Pack's Feral Meancast is now Reloaded's own tuned copy of e06's type,
    `feral meancast@feral_outcast_pack` (`character_class::FERAL_MEANCAST_PACK_KEY`,
    `FERAL_MEANCAST_PACK_TYPE`, `TunedType`; h_031a81b8), made by `Game::add_classes` beside the
    classes: **75 hp** and **McTavish's Tracking** (skill-set 12, cost 10, recovery 1.1, max-stamina
    100, the stamina update on, no sounds; the deathmatch McTavish's block), the rest of e06's type
    kept (radar-range 30, camera, speeds, weapons). It is in the archive `reloaded` and the pack's
    library (`reloaded/feral_outcast_pack`), not a class (`is_class` false, `is_tuned` true), and
    left out of the NPC menu's type list; `BF_DUMP_TYPES` lists it in its own tuned member types
    section after the classes. The data's e06 type (h_19d569c9, 37 hp) and the other Feral
    Meancasts (e10's h_ec828eed, 37 hp; m01_a/b's h_058ec9f0, 41 hp) keep their own values; the
    tuned copy takes Reloaded's derived portrait through `Game::feral_meancast_portraits` as before.
    `--test BF_CHARACTER=brutus BF_TEST_SQUAD_PRESET="0.5,feral outcasts" BF_TEST_SQUAD_PICK="1.0,feral
    outcasts" BF_TOOLS_LOG=1 BF_SKILL_LOG=1 BF_TEST_SKILL="2.0"` (45 frames captured): the squad log
    "t 0.53: squad slot 1 (Brutus's place): Feral Meancast (reloaded/feral_outcast_pack, 75 hp)
    (h_031a81b8) at [-0.01, -1.05, 0.00], was Brutus" and "squad Feral Outcast Pack: 4 of 4 slots
    put"; the skill log "t=2.07 Feral Meancast: toggle (key) at stamina 100.00, off: Now { overlay:
    false }", "t=2.07 Feral Meancast: targeting on, no rifle: the gun raised" (the Sweeper V is a
    cannon, so no rifle marker), "skill on at stamina 100.00", then the stamina 94.67 at 2.53, 89.33
    at 3.07, 84.67 at 3.53 and 79.33 at 4.07 (10 a second). Frame 30 looked at: the HUD shows
    "Tracking" under the bars, the squad panel "1 Brutus's place: Feral Meancast
    (reloaded/feral_outcast_pack, 75 hp) (you)" and the radar the feral face at the bottom.
    `--test BF_DUMP_TYPES=1 BF_DUMP_TYPES_FAST=1`: "128 character types ... 35 placements" (the
    data's types alone), "1 Reloaded's own tuned member types (character_class.rs): member
    h_031a81b8 [reloaded/feral_outcast_pack] \"Feral Meancast\" (from feral meancast@e06): hp 75,
    skill-set 12 cost 10 recovery 1.1, max-stamina 100, stamina update true", and e06's h_19d569c9
    "hp 37"; the NPC menu lists only the data's three Feral Meancasts (e06 37 hp, e10 37 hp, m01_a
    41 hp), not the tuned copy. `cargo build --bins`: no warnings; `cargo test --lib feral_meancast`:
    2 passed (the new `the_pack_feral_meancast_is_e06_with_75_hp_and_mctavishs_tracking`); `cargo
    test --lib the_own_six_squads_seat_their_members_by_their_places`: 1 passed. Not checked: the
    tuned type as a campaign enemy (the base type is unchanged), the Tracking marker/double/scoped
    factor with a rifle in its hand (the pack gives it the Sweeper V, a cannon), and the recovery
    after switching off in play (the unit test checks 1.1).
  * Not checked: a real keyboard and mouse (the hooks press synthetic keys), the Outcast Shaman's
    RVG50 Minigun fired (only held, in play as the type's own), a player firing the loadout guns from
    the player's own hand, and a campaign map's ammo reserve for the new guns (the test map's reserve
    has full stacks).
* **Deathmatch's 20 characters** (2026-12-18, the product owner's request: Select Character beyond
  Tex, Flint, Brutus and Hawk; `play_multiplayer_menu.rs` `character_entries` / `deathmatch_character`,
  `play_menu.rs` `Menu::rules`, `play_match.rs` `Rules::character_type`, `play.rs`
  `load_match_squads` / `seat_deathmatch_type`; `BF_MUTE=1 BF_BACKGROUND=1 BF_JOIN_LOG=1
  BF_COMBAT_LOG=1`, 1280 × 720 frames): a deathmatch's Select Character now lists all 20
  game-options characters in game-options' order (Tex, Flint, Brutus, Hawk, Confed Marine, Militia,
  Gunthar Ghent, McTavish, Feral Colonist, Feral Shaman, Feral Outcast, Outcast Shaman, Seer
  Follower, Seer Priest, Shadoon, Fire Hound, Shrike Hound, Shrike Soldier, Shrike Heavy, Hunter
  Lord), the four squad slots still values 0-3 and the rest their game-options index 4-19; squad
  deathmatch's spinner still holds to `member % 4`. The walk into mp1
  (`a@0.5;down@1.0;a@1.5;a@2.0;a@2.5;a@3.0;a@3.5;a@4.0;a@4.5;` then k Rights 0.2 s apart from 5.0, A,
  START; k = 0-19) showed "Confed Marine" with its face over Tex's flag selected at k = 4 (menu
  frame 128), one "Changed on quadrant 1" per Right in each join log, and for all 20 the picked
  character's `dm` type loaded and spawned: "squad type h_e00f4e1d: Tex (model)" through "h_e49fda49:
  Hunter Lord (model)" (the keys: Tex h_e00f4e1d, Flint h_03445be9, Brutus h_0068d2fc, Hawk
  h_01289a16, Confed Marine h_048b8580, Militia h_055acb5f, Gunthar Ghent h_1dc1aa6d, McTavish
  h_1e04e3d4, Feral Colonist h_086bd9cc, Feral Shaman h_f9170e8a, Feral Outcast h_e3a313c1, Outcast
  Shaman h_e973af9e, Seer Follower h_ec4569c4, Seer Priest h_1a552c2a, Shadoon h_f1dead6f, Fire
  Hound h_0c1886c0, Shrike Hound h_18ce0512, Shrike Soldier h_1afb57b7, Shrike Heavy h_1fd6ecfc,
  Hunter Lord h_e49fda49), each with its own weapons line (e.g. Confed Marine "Bower 20", McTavish
  "MK-ASLT", Seer Follower "Psionic Blast", Fire Hound "Breath Attack", Hunter Lord "RVG50
  Minigun"), no WARN or ERROR, and frame 11 of every run shows the model in third person on mp1 with
  its HUD. The bot squad's four are still Brutus, Flint, Hawk and Tex with their campaign weapons;
  the player's Tex, Flint, Brutus and Hawk now play their `dm` types' weapons too (Tex "RVG50 Minigun,
  Confed LZR-23", Flint "MK-ASLT, Foley 356 Tact", Brutus "Bower 20, Confed LZR-23", Hawk "Foley
  356 Tact, Bower 20"). McTavish (k = 7) with `BF_SKILL_LOG=1 BF_TEST_SKILL=0.4` (40 frames) toggled
  Tracking: "t=0.47 McTavish: toggle (key) at stamina 100.00, off: Now { overlay: false }", "t=0.47
  McTavish: skill on at stamina 100.00 ...", stamina 94.00 at 1.00, 84.00 at 2.00, 73.33 at 3.07
  and 63.33 at 4.07; frame 25 has "Tracking" under the bars, the stamina bar shorter and cyan
  tracking markers on the walls. `cargo build --bins`: no warnings; `cargo test --bin bf_play --
  menu::multiplayer::tests:: menu::tests::the_deathmatch_rules_carry_the_picked_characters_type
  tests::a_deathmatch_character_takes_its_own_type_and_hud_place`: 29 passed (with
  `a_deathmatch_pick_is_any_of_the_character_list`,
  `the_deathmatch_rules_carry_the_picked_characters_type`,
  `a_deathmatch_character_takes_its_own_type_and_hud_place`). A second pass ran all 20 again with
  `BF_TEST_FIRE=1 BF_TEST_SKILL=0.5 BF_SKILL_LOG=1` (40 frames each, exit 0, no WARN or ERROR):
  frame 35 of each shows the active skill labels and effects for Tex ("Berserker", on at t=1.13),
  Flint ("Targeting"), Brutus ("Vengar"), Hawk ("Stealth", on at t=1.47), Confed Marine ("orbital
  beam: stamina -55 -> 45.00, its effect h_ff8e79d6 asked for"), Militia ("Air Strike", on at
  stamina 80.00), Gunthar Ghent ("Cloak"), McTavish ("Tracking"), Feral Colonist ("Vengar"),
  Feral Outcast ("Spirit of Garner") and Outcast Shaman ("Wrath of Garner"), and no skill toggle
  for Feral Shaman (set 7), the three Seers (set 10), the two hounds, the three Shrikes and the
  Hunter Lord (set 0), as the code has them. Not checked: sounds (`BF_MUTE`), whether the hounds'
  Breath Attack and the Seers' Psionic Blast land hits, a squad deathmatch or a `BF_CHARACTER`
  deathmatch walked from the front end, and a real keyboard and mouse.
* **Reloaded's classes in deathmatch Select Character** (2026-12-18, the product owner's question
  "what about reloaded characters?" after the 20; `play_multiplayer_menu.rs` `CLASS_CHOICE_FIRST` /
  `character_entries` / `deathmatch_character`, `play.rs` `load_match_squads` / `seat_deathmatch_type`,
  `play_menu.rs` `Menu::rules`; `BF_MUTE=1 BF_BACKGROUND=1 BF_JOIN_LOG=1 BF_COMBAT_LOG=1`, 1280 × 720
  frames): Reloaded's twelve classes (`character_class::CLASSES`: Edward Kingman, Subversive, Red
  Hand, Terrorist, Supermutant, Molotov Mutant, Ugly Mutant, Filthy Mutant, the V-Squad's Confed
  Marine, Sgt. Gonzales, Corporal Stout, Private Cogburn) follow the 20 game-options characters in
  Select Character, their `CLASS_CHOICE_FIRST + k` values 20-31 (values as run for #832; since #843, Sgt. Gonzales on are one lower, the Confed Marine gone). The walk into mp1 (the same
  presses, then k = 20-31 Rights 0.2 s apart from 5.0, A, START): every run exits 0 with one
  "Changed on quadrant 1" per Right and "Begin(1)"; the k = 20 run's Select Character page shows
  "Edward Kingman" with his grey-suited select picture over Tex's flag (menu frame 133) and the
  ready line shows it too (frame 140). Each picked class logs `character type h_<key>: <name>
  (model)` (Kingman h_1b39dea1, Subversive h_1f330430, Red Hand h_ebefd26c, Terrorist h_03589fbb,
  Supermutant h_16122b66, Molotov Mutant h_02f7069a, Ugly Mutant h_0ca8ee04, Filthy Mutant
  h_fa73c507, Confed Marine h_186ff89d, Sgt. Gonzales h_184cf5ca, Corporal Stout h_0d7c89ef, Private
  Cogburn h_ebc25f13) and its own weapons line (Kman Auto x2, Bower 20, Saryl-45, MK-ASLT, MNR-7 Bio,
  Confed LZR-10, Foley 356 Tact, Jax-iP, Saryl-45, L-Shot-75, MK-ASLT, Jax-iR), and frame 25 of every
  run shows the class's model in third person on mp1 with its HUD (the Kingman Posse and V-Squad
  models incl. the Supermutant and the lit-bottle Molotov Mutant, the regular marines for the last
  four). The `squads:` line shows the class's base archive made with the others (7 classes made for
  Kingman, Subversive and Terrorist, 4 for Red Hand, 8 for the mutants, 2 for Gonzales, Stout and
  Cogburn) and, for the V-Squad's Confed Marine, "1 libraries (sdm_ferg), 4 types, 0 archives (3
  classes made)". No WARN or ERROR except the Ugly and Filthy Mutants' `corpse_eater` notice ("the
  effect type h_1eeb36f7 isn't in this map's objecttypes (m03_a and m03_b define it): the feed
  plays without the gore"). A second pass with `BF_TEST_FIRE=1 BF_TEST_SKILL=0.5 BF_SKILL_LOG=1`
  (40 frames each, exit 0, no other WARN): frame 35 shows the active skills for Kingman (Berserker,
  on at 0.60), Subversive, Red Hand, the V-Squad's Confed Marine, Sgt. Gonzales, Corporal Stout and
  Private Cogburn (orbital beam, stamina -55 -> 45 or -99 -> 1), Terrorist (Cloak), Supermutant
  (Ground Pound, on at 0.60 and off at 2.60), Molotov Mutant (the bottle lit in his left hand,
  Self-Destruct label, stamina draining 3 a second), and the two mutants' passive Corpse Eater (the
  key refused; the mutants' only WARN is the notice above). `cargo build --bins`: exit 0, 0
  warnings; `cargo test --bin bf_play -- menu::multiplayer::tests::
  menu::tests::the_deathmatch_rules_carry_the_picked_characters_type
  tests::a_deathmatch_character_takes_its_own_type_and_hud_place`: 29 passed (with the spinner now
  32 entries, 16 without the game-options data: Reloaded's four then the 12 classes;
  `a_deathmatch_pick_is_any_of_the_character_list` on Red Hand pick 22 wrapping round 32,
  `the_deathmatch_rules_carry_the_picked_characters_type` over all 12 classes). Not checked: sounds
  (`BF_MUTE`), the mutants' Corpse Eater gore on a map with m03_a/m03_b, a class pick on a
  deathmatch map other than mp1, the 16-entry fallback spinner in a run without the data (unit
  test only), a squad deathmatch with a class pick, a real keyboard and mouse, and the classes'
  damage and hit points in a fight.
* **Reloaded's own nine squads: the Hunter Lodge, the Shrike Assault Team and the Seer Zealots**
  (2026-12-19, the product owner's request: three more presets in `character_class::OWN_SQUADS` /
  `RELOADED_SQUADS`, playable in deathmatch and on the squad menu, with display covers; the Seer
  Zealots' Lesser Priest and Seer Slave with the Phase skill and Reloaded's own portraits cut from
  their cut select pictures; `testsquad.rs` `OWN_SQUADS`, `GUN_ARCHIVES`; `BF_MUTE=1 BF_BACKGROUND=1`,
  1280 × 720 frames unless noted):
  * **The squad menu and the presets** (`--test BF_CHARACTER=brutus BF_TOOLS_LOG=1
    BF_TEST_SQUAD_PRESET="0.5,hunter lodge;1.0,shrike assault team;1.5,seer zealots"
    BF_TEST_SQUAD_MENU=2.0 BF_TEST_SQUAD_PICK="2.3,seer zealots"`, 60 frames): "squad menu: 19
    predefined squads"; the list lines "Hunter Lodge (mp_common/sdm_shrike): 0 Shrike Hound
    h_15d1a23e, 1 Shrike Hound h_15d1a23e, 2 Shrike Hound h_15d1a23e, 3 Hunter Lord h_0959b0fc [PU
    Cutter]", "Shrike Assault Team (mp_common/sdm_shrike): 0 Shrike Soldier h_e08868ca [Rail RVR], 1
    Shrike Heavy h_e5a5d381 [Rail CLVR], 2 Shrike Soldier h_e08868ca [Jax-iR], 3 Shrike Heavy
    h_e5a5d381 [Therm Sweeper]" and "Seer Zealots (mp_common/sdm_seers): 0 Seer Follower h_16901a80,
    1 Lesser Priest (reloaded/seer_zealots, 47 hp) h_e3cbf5ae, 2 Seer Slave (reloaded/seer_zealots,
    23 hp) h_1f383b78, 3 Seer Priest h_0126470f". Each preset "4 of 4 slots put": the Hunter Lodge's
    three Shrike Hounds at Brutus's, Flint's and Hawk's places and the Hunter Lord at Tex's, the
    Shrike Assault Team's Soldier, Heavy, Soldier and Heavy, the Seer Zealots' Seer Follower, Lesser
    Priest, Seer Slave and Seer Priest. The spawned members' weapons: the Hunter Lord "PU Cutter
    (class 2, stance w1) held by bone 0fb0fa10", the Shrike Hounds "Breath Attack (class 7, ...)";
    Shrike Soldier "Rail RVR (class 1, ...)", Shrike Heavy "Rail CLVR (class 2, ...)", Shrike Soldier
    "Jax-iR (class 1, ...)", Shrike Heavy "Therm Sweeper (class 2, ...)"; Seer Follower, Lesser
    Priest, Seer Slave and Seer Priest "Psionic Blast (class 7, ...)". The Lesser Priest's and the
    Seer Slave's special use clips are the MT 38 ones: the Lesser Priest's `special use clips (MT 37
    w1, w2, MT 38 w1, w2, MT 39 w1, w2: start, loop, end) [None, None, None, None, None, None,
    Some(0.566667), Some(0.033333), Some(1.333333), ...]` and the Seer Slave's `[Some(1.033333),
    Some(2.033334), Some(1.033333), None, None, None, Some(0.933333), Some(0.2), Some(0.933333), ...]`.
    Frame 26 looked at: the HUD radar shows the four Seers' portraits (the Seer Priest's and Seer
    Follower's the game's, the Lesser Priest's and the Seer Slave's Reloaded's own), no "?"; frame
    45: the panel's rows "1 Brutus's place: Seer Follower (you) / 2 Flint's place: Lesser Priest
    (reloaded/seer_zealots, 47 hp) / 3 Hawk's place: Seer Slave (reloaded/seer_zealots, 23 hp) / 4
    Tex's place: Seer Priest (mp_common/sdm_seers, 85 hp)" and the list with "Hunter Lodge
    (mp_common/sdm_shrike)", "Shrike Assault Team (mp_common/sdm_shrike)", "> Seer Zealots
    (mp_common/sdm_seers)".
  * **The covers in the front end** (`BF_MENU_SCREEN=teams BF_MENU_PICK=1 BF_MENU_SQUAD=<15|16|17>
    BF_MENU_SHOT=<png> BF_MENU_SHOT_FRAME=240`): Team 1's box shows the Hunter Lodge's group picture
    (the Hunter Lord and the three Shrike Hounds), the Shrike Assault Team's (four Shrikes) and the
    Seer Zealots' (the Seer Priest's, the Lesser Priest's, the Seer Follower's and the Seer Slave's
    select pictures), each name between the spinner's arrows. The join page (`BF_MENU_SCREEN=members
    BF_MENU_PICK=1 BF_MENU_SQUAD=17 BF_MENU_PRESS="a@5;a@6" BF_MENU_SHOT_FRAME=480`) shows the Seer
    Zealots' group picture and the four members' select pictures with "Lesser Priest" picked.
  * **Squad deathmatches on sdm_e34** (`BF_MAP=sdm_e34 BF_MATCH="0.5,-,0,15,16" BF_COMBAT_LOG=1`, 45
    frames): "squads: 1 libraries (sdm_shrike), 4 types, 0 archives (0 classes made)", "squads:
    loadout gun h_0781db47 loaded from mp4", "squads: loadout gun h_160ad066 loaded from mp1", "squad
    team 1: Hunter Lord [PU Cutter], Shrike Hound, Shrike Hound, Shrike Hound", "squad team 2:
    Shrike Heavy [Therm Sweeper], Shrike Heavy [Rail CLVR], Shrike Soldier [Rail RVR], Shrike
    Soldier [Jax-iR]". `BF_MAP=sdm_e34 BF_MATCH="0.5,-,0,17,0" BF_SKILL_LOG=1 BF_TEST_SELECT="1,0.8"
    BF_TEST_SKILL=2.0` (90 frames): "squads: 2 libraries (sdm_seers, sdm_bf), 8 types, 1 archives (2
    classes made)" (m02_a, the tuned types' base), "squad team 1: Seer Priest, Lesser Priest, Seer
    Follower, Seer Slave"; the match starts on the Seer Slave (the fourth roster slot); the hand-over
    to Flint's place (the Lesser Priest) at 1.3 s; the press: "t=2.07 Lesser Priest: phase at
    stamina 100.00 (over 32): to h_11f04b5f, start point 11 at [-0.42, 31.04, 86.65] (drawn: 3 of
    the 7 free); fading out over 1 s, the effect h_e6c5afd7 at his place, the chain (stance w1)
    teleport_start 0.567 s, teleport_idle 0.033, teleport_stop 1.333", "t=2.60 Lesser Priest: phase
    chain: teleport_start over, teleport_stop from 0.00 s", "t=3.00 Lesser Priest: phase moves him to
    h_11f04b5f (start point 11) at 50.53 m: feet [-0.42, 30.17, 86.65] (the point's y 31.04), facing
    kept 137 deg; MT 40 asked for: teleport_stop playing already (0.40 s in); fading in over 1 s; ...",
    "t=4.00 Lesser Priest: phase timer 2.000, alpha 1.000 (shown), feet [-0.42, 30.17, 86.65],
    stamina 68.00, no chain clip", "t=4.00 Lesser Priest: skill off at stamina 68.00", "body whole
    again (5 materials)". The same with `BF_TEST_SKILL=1.2` (before the hand-over, 75 frames): "t=1.27
    Seer Slave: phase at stamina 100.00 (over 32): to h_11f04b5f ... teleport_start 0.933 s,
    teleport_idle 0.200, teleport_stop 0.933", "t=2.20 Seer Slave: phase moves him to h_11f04b5f
    (start point 11) at 47.06 m: feet [-0.42, 30.17, 86.65] ...", "t=3.20 Seer Slave: phase timer
    2.000, alpha 1.000 (shown), feet [-0.42, 30.17, 86.65], stamina 68.00, no chain clip", "t=3.20
    Seer Slave: skill off at stamina 68.00" (cost 16 a second for both, as the Seer Priest's block).
  * **The tuned types and the faces** (`--test BF_DUMP_TYPES=1 BF_DUMP_TYPES_FAST=1`): "3 Reloaded's
    own tuned member types (character_class.rs):" with "member h_e3cbf5ae [reloaded/seer_zealots]
    \"Lesser Priest\" (from lesser priest@m02_a): hp 47, skill-set 10 cost 16 recovery 1.07,
    max-stamina 100, stamina update true" and "member h_1f383b78 [reloaded/seer_zealots] \"Seer
    Slave\" (from seer slave@m02_a): hp 23, skill-set 10 cost 16 recovery 1.07, max-stamina 100,
    stamina update true"; the data's m02_a types h_e95d12ff "Lesser Priest" (47 hp) and h_ec929d4c
    "Seer Slave" (23 hp) stay, and the NPC menu reads "NPC menu: 144 entries" (the tuned copies are
    not listed). On the test map (`BF_TEST_SQUAD_SLOT="0.3,me,lesser priest@seer_zealots"` and
    `seer slave@seer_zealots`, `BF_SKILL_LOG=1 BF_TEST_SKILL=0.5`): both have the Phase, refused at
    its flat start ("t=0.60 Lesser Priest: phase refused: no start point free (a character within
    1.5 m across and 3 m up or down of each)", refused, the stamina 100; the same for the Seer
    Slave). `BF_DUMP_FACES=<dir>`: 7 faces including "demo_face_lesser_priest.tga: 32 x 32" and
    "demo_face_seer_slave.tga: 32 x 32"; the dumped faces viewed (enlarged 8x, on a dark ground): the
    Lesser Priest's is the bald head from lesserpriest.tga, the Seer Slave's the bald head and neck
    from slave.tga, in the same 24 x 24 box as the Feral Meancast's.
  * **The map editor's squad tool** (`--edit BF_EDITOR_TOOL=0.3,squad BF_TOOLS_LOG=1`): "163 rows"
    (the four slot rows Brutus, Flint, Hawk, Tex, rows 0 - 3; the 19 predefined rows 4 - 22: row 4
    Campaign squad, row 18 Feral Outcast Pack, row 19 Feral Colonist Pack, row 20 Hunter Lodge, row
    21 Shrike Assault Team, row 22 Seer Zealots; row 23 Brutus (m01_a)); rows 20 - 22 picked the
    three new squads: "row 20 of 163 shown: Hunter Lodge (predefined squads)" with "squad slot 1
    (Brutus's place): Shrike Hound (mp_common/sdm_shrike, 45 hp) (h_15d1a23e), was Brutus ...", row
    21 "Shrike Assault Team" (Shrike Soldier h_e08868ca), row 22 "Seer Zealots" (Seer Follower
    h_16901a80). Frames looked at: the list at frame 40 of `BF_EDITOR_TOOL=0.5,squad
    BF_EDITOR_SCROLL=2.0,4` ("163 rows", "predefined squads 19", the rows "Hunter Lodge", "Shrike
    Assault Team", "Seer Zealots" at the foot of the list with their pictures); the grid at frame 95
    of `BF_EDITOR_TOOL=0.5,squad BF_EDITOR_GRID=1.0,on BF_EDITOR_SCROLL="2.5,2;4.0,2;5.5,2;7.0,2;8.5,2"`
    (V-Squad, McTavish Clan, The Red Hand, Ferguson Militias, Ghent's Crew, Feral Outcast Pack, Feral
    Colonist Pack, Hunter Lodge, Shrike Assault Team) and at frame 132 of the same with the last
    scroll 1 notch (`...;8.5,1`): Seer Zealots above m01_a's types.
  * `cargo build --bins`: exit 0, no warnings. `cargo test --lib character_class::tests::`: 31
    passed (`the_seer_zealots_lesser_priest_and_seer_slave_carry_the_phase_and_their_own_faces`,
    `the_seer_zealots_faces_are_cut_from_the_cut_select_pictures_heads`,
    `reloaded_squads_are_the_class_squads_then_the_presets`, `every_reloaded_squad_has_a_picture`,
    `the_own_squads_seat_their_members_by_their_places` among them). `cargo test --bin bf_play --
    testsquad::tests:: menu::multiplayer::tests::
    menu::tests::the_deathmatch_rules_carry_the_picked_characters_type
    tests::a_deathmatch_character_takes_its_own_type_and_hud_place`: 50 passed
    (`a_hook_names_the_own_presets_by_name_library_alias_or_a_word` among them). Not checked:
    sounds (`BF_MUTE`), the Phase frames in a capture looked at (the skill logs were), the new guns
    fired in a fight, the tuned types on a campaign map, and a real keyboard and mouse.
* **Reloaded's own types: reloaded/dm and reloaded/<squad>** (#832, 2026-12-19, the product owner's
  request: each squad of Reloaded's seats types of its own, one per seat, listed under
  `reloaded/<library>`, and each deathmatch character of Reloaded's own has a `reloaded/dm` type, as
  the game's squads and deathmatch characters are split; `bf/own_types.rs`; `BF_MUTE=1
  BF_BACKGROUND=1 --test BF_TOOLS_LOG=1 BF_TESTMAP_LOG=1 BF_TEST_NPC_MENU=1`, 30 frames, the branch's
  build after its merge with main 1169c129 against main 1169c129's build):
  * **The squad menu** ("squad menu: 19 predefined squads" on both): each of Reloaded's thirteen
    squads gives its place as `reloaded/<library>` and seats four types of its own, e.g. "Hunter
    Lodge (reloaded/hunter_lodge): 0 Shrike Hound h_e6828101, 1 Shrike Hound h_ef85b197, 2 Shrike
    Hound h_02e614a2, 3 Hunter Lord h_e9dff175 [PU Cutter]" (main: "(mp_common/sdm_shrike)" and the
    sdm types, h_15d1a23e three times and h_0959b0fc). "The Red Hand (reloaded/red_hand)" (main: the
    Terrorist Cell's place, reloaded/terrorist_cell), and the McTavish Clan, Ferguson Militias,
    Ghent's Crew, Feral Outcast Pack, Feral Colonist Pack, Shrike Assault Team and Seer Zealots each
    under its own library (main: mp_common's sdm_ferg, sdm_feral, sdm_shrike or sdm_seers). The guns
    in brackets are main's. The game's six rows (Campaign squad, Brute Force, Feral Hunting Pack,
    Shrike Raiders, Seer Coven, Ferguson Platoon) are main's to the letter.
  * **The NPC menu**: "test map: 67 of 67 of Reloaded's own types (#394, #832)" (main: "16 of 16
    deathmatch class types (#394)") and "NPC menu: 195 entries" (main: 144; as run for #832: since #843
    reloaded/dm holds fourteen, without the Confed Marine, and the NPC menu 194). reloaded/dm's fifteen are
    the twelve classes under their old keys, "Feral Meancast (reloaded/dm, 75 hp) [Confed LZR-50]
    (h_117c2935)", "Lesser Priest (reloaded/dm, 70 hp) [Psionic Blast] (h_f32ff55a)" and "Seer Slave
    (reloaded/dm, 50 hp) [Psionic Blast] (h_e1248570)". Each squad's four come with their seats, e.g.
    "Brutus (reloaded/feral_colonist_pack, bottom, 75 hp) [Feral Cutter, Bower 20] (h_1cd7c24d)".
    Every key main listed is still listed.
  * The spawns by key, a map saved on main and loaded, the map editor's NPC tool, the matches
    against main, the deathmatch Medkit and the review's findings are in
    [character-types.md](../character-types.md)'s record of #832.
