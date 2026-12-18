# Changelog

What changes in each release of Brute Force Reloaded. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html); the 0.x releases are alphas.

## [Unreleased]

### Added

- The first-run setup (#801): without the game's files, a few pages with Back and Next take the player
  from choosing the disc image (Browse, or a drop on the window) and the folder the files go in (any
  folder or drive, checked for room and for writing before anything is copied) to ffmpeg (found,
  installed with winget in its own window, or left out), the copy with one bar and the time left, and
  the game. The folder is noted in the saves' install file, and a start that doesn't find the files
  there names it. OPTIONS' new GAME FILES tab shows the folder, and copies the files from the disc into
  another one.

## [0.1.0] - 2026-12-18

**Brute Force Reloaded v0.1.0 (alpha)**, the first release: an unofficial, fan-made rebuild of Brute
Force (Digital Anvil / Microsoft Game Studios, Xbox, 2003) for Windows x64. It plays the original game's
own files, imported from the player's own disc image, and the download holds none of them. Where the
original has nothing to copy, Reloaded adds its own, and says so: the map editor, a drivable hummer,
the first-person view, the multiplayer menu's grouping and the test map. The numbers are the project's
issues.

### Added

#### Getting the game in

- Reloaded finds the game's files beside its exe, in `game\`, and when they aren't there it says so on
  a screen of its own, with what is missing and where to put it (#762).
- The import: drop an image of the Brute Force disc (an xiso or a full image) on that screen, or on the
  exe, or run `--import` on a command prompt. Reloaded reads the Xbox disc's file system itself, checks
  the disc's title and region from `default.xbe`, and copies the 173 files it reads (1.17 GB from the
  European disc) once, going on after a stop; another game's image, or a compressed or split one, is
  refused in plain words (#763).
- The import then converts the disc's 40 Bink movies (the menu's background, the opening, the credits,
  the briefings) with the player's own ffmpeg, and the Game Demos launcher's pictures, sounds and videos
  for the title's DEMOS (#764, #790).
- The release itself: `BruteForceReloaded.exe` in a zip with its README, licence and this changelog; no
  console window, its log in `logs\latest.log` beside the exe, the window titled Brute Force Reloaded,
  and the version on the title screen (#765).

#### The front end, settings and saves

- The game's front end: the boot screen with the game's own Loading emblem and its pulse (#381), the
  title (START, and DEMOS for the disc's Game Demos launcher: #9), the main menu over the background
  movie, with Reloaded's MULTIPLAYER entry grouping the game's DEATHMATCH and SQUAD DEATHMATCH (#310),
  and the end screen's counting, award and button sounds (#761).
- The pause menu on Esc: resume, restart, the settings and quit, with the mouse (#40, #514, #760; #312).
- OPTIONS in the game's look, its tabs, sliders and spinners, the settings kept in
  `%APPDATA%\BruteForceReloaded\settings.toml`: audio by the game's sound classes (master, effects,
  music, speech), video (window mode, resolution, monitor, VSync, a frame cap and brightness, with a
  timed revert) and gameplay (aim invert, look and mouse sensitivity, camera and HUD options, subtitles)
  (#506, #507, #508, #509, #510).
- Saves, in `%APPDATA%\BruteForceReloaded\saves`: player profiles with their controller options
  (SELECT PROFILE, New Profile, Delete Profile: #744); campaigns saved at every zone's and mission's end
  and loaded from SELECT CAMPAIGN (#738, #741), carrying the squad's health, weapons, cash and DNA over
  a zone's end (#772); SELECT MISSION from a campaign's progress, with each mission's best score and
  medals (#742); RESUME LAST and QUICK CAMPAIGN (#743); a DNA canister unlocking its character for good
  (#739).
- The multiplayer front end on the game's own screens: DEATHMATCH TYPE and SQUAD DEATHMATCH TYPE, their
  rules pages, SELECT SQUAD and the join page's quadrants for one to four players' devices (#784, #785,
  #786, #787); HOST SESSION with a typed session name and WAITING FOR PEERS, and JOIN SESSION with its
  session list and a typed join code, both stopping short of a network (#788, #789).

#### Campaign: the tutorial, missions, cutscenes and scripts

- The mission flow, from CAMPAIGN to MISSION SUCCESSFUL and the next briefing: the zones, their
  transitions and rosters, the level's end, the mission title cards, objectives, game flags and score,
  from the tutorial, Welcome to the 23rd!, on (#22, #25, #28, #221, #226, #231, #248).
- Briefing and cutscene movies with their subtitles, and the fades between them and at a zone's start
  (#23, #225, #266).
- In-engine cutscenes (the game's `.gscr` scripts): cameras, the letterbox and its HUD fade, warps,
  clips, look-ats, attached cameras and objects on paths (e40's dropship), script fades, camera shakes,
  the squad's walks at the game's pace, and a script camera's own vision mode (#24, #222, #232, #380,
  #390, #391, #392, #424, #499, #500, #546, #783; #256).
- The level scripts' trigger runtime: signals, detectors, timers, counters, spawners, object events,
  looped scripts, the events that hearing and turrets raise, the AI triggers' goals (e23's Rollers,
  grenade volleys and the Supermutant's pound), the mover-trigger's bridges, and trigger-spawned blasts
  that do their damage (#220, #230, #428, #443, #450, #568, #747, #782).
- The tutorial's parts: sound-triggers, voice lines and music cues, the HUD hints with button glyphs,
  input gates and the tutorial panels, radar waypoints, checkpoint chimes, mines, lava bursts, the damage
  plate, the DNA pickup, and the Red Hand's patrols and the marines who follow Tex (#223, #224, #227,
  #228, #241).
- Gates opened from their wall panels or consoles, doors that animate, objects shot open, Hostile
  Reception's turning axes and blade doors (#39, #125, #261, #262, #263, #486, #488).
- Mission items taken by walking over them, the cash awards for named kills, and the farcast pad that
  ends a mission (#491, #631, #746).

#### Characters, animation and level objects

- The characters from the game's own models, animations and outfits, each zone's squad outfits among
  them, standing on the floor in every stance, the gun's raise eased rather than snapped (#92, #172,
  #284).
- Faces: lip-sync from the sound library's viseme tracks on every speech path, blinks, faces at rest, and
  expressions such as Tex's Berserker face (#255, #325, #326).
- Level objects placed as the game places them (Battle of Bulgar's buildings, mirrored gate leaves,
  compound models through their joint chains), their clips replayed when their trigger sends again, and
  scenery that breaks, explodes and gets knocked about (#12, #14, #85, #483, #545).
- Edward Kingman carries his briefcase and drops it when he dies (#201).

#### The squad and its commands

- The squad of four (Tex, Brutus, Hawk, Flint) and the switch between them, control handed to joined
  NPCs such as the tutorial's marines and orders for them (#265, #643).
- Squad commands: the AI's command modes (Stand Ground, Cover Me, Fire At Will, Move To), the Squad
  Command menu with member selection and the Move To cursor, Toggle Ability, and the order lines and
  acknowledgements (#33, #318, #319, #320, #333, #348).
- The squad's AI at the game's distances and speeds: following 12-16 m behind, the dash at the game's
  pace, healing themselves when low, shooting only hostile teams, keeping out of lava and acid, and
  falling with the game's knock-down clip, not a ragdoll (#1, #175, #329, #331, #343, #345, #363, #471).

#### AI: enemies, routes and sight

- Enemies from the game's character types: the Shrike Soldier and Heavy and the rest of the cast, the
  creatures' Breath Attack and Psionic Blast, the Filthy Mutants' corpse eating, the Molotov Mutant's
  run and blast, the Supermutant's ground pound, and an effect's own damage areas (#83, #84, #128, #129,
  #210, #211, #212, #373, #431, #434).
- The enemy AI's goals as the game has them: cover, falling back from a target that comes too close,
  the strafe, crouch and dodge draws, grenade throws, hearing and investigating, calling for help,
  alerts, dodging shots, hiding from an unreachable target, idle behaviours, and non-squad characters'
  skills (#374, #383, #384, #385, #386, #387, #388, #389, #405, #453, #620).
- Routes over each level's world-point graph: an A* search, the squad's and the enemies' walks, patrols
  and pursuits, cutscene walks, door steps, and feelers that keep the walkers off hinters and blockers
  (#242, #243, #334, #335, #336, #337, #344, #346, #539, #563).
- Sight: the line-of-sight ray between the game's eye points, its filters and range, and the target pick
  and muzzle line that go with it (#197, #244, #340, #547, #548).
- The AI's movement and turns matched to the original's, its hurt lines through the chatter gate, the
  AI Hawk's own gun on e05, and the escort goals of NPC squads (#34, #328, #444, #452, #470, #655).

#### Deathmatch and squad deathmatch

- The game's deathmatch arenas and squad deathmatch maps, with MATCH SETUP's time and score limits and
  Reloaded's bot squads (#420); squads that start apart, each together (#792).
- Squad deathmatch's rounds as the game plays them: a round is won by wiping out the other squad, the
  score counts rounds won, and the round's banner holds the fight for an intermission before everyone
  starts again, the map left as it was (#800).
- The multiplayer pickups from their spawn-triggers, with their respawn (#278); each map's music (#403).
- The squads' members speaking from their own chatter libraries, lip-synced (#357); their portraits as
  the game draws them (#358), and portraits, pictures and fitting cameras for Reloaded's own squads
  (#795).

#### Special skills

- Stamina and the skill toggle, with Tex's Berserker, Brutus's Spirit of Vengar, Hawk's Stealth (drawn
  with the game's invisibility material and its shimmer) and Flint's Advanced Targeting (#35, #120, #121,
  #122, #123, #124, #198, #219, #417, #647).
- The deathmatch characters' skills: Orbital Beam, Spirit of Vengar, Air Strike, Cloak, Tracking, Wrath
  of Garner, Spirit of Garner, Breath of Vengar and the Seers' Phase with its character fade (#200, #202,
  #203, #204, #205, #206, #207, #208, #209).
- The special actions: Tex disarms mines, Hawk bypasses systems and kills silently with the Power Blade
  (#145).

#### Weapons, grenades, shots and damage

- All the game's guns: the A10 and A50 Bioreactive, Bower 20, Confed LZR-10, LZR-23 and LZR-50, Feral
  Cutter, Foley 356 Tact, iKhan-GPL, Ion Beamer, Jax-iC, Jax-iP and Jax-iR, Kman Auto, L-Shot-50 and
  L-Shot-75, MK-ASLT, MNR-7 Bio, PU Cutter, Rail CLVR and Rail RVR, the RVG50 Minigun, Saryl-23, Saryl-45
  and Saryl-99, the Sweeper V and the Therm Sweeper (#47, #48, #49, #50, #51, #52, #53, #54, #55, #56,
  #57, #58, #59, #60, #61, #62, #63, #64, #65, #66, #67, #68, #69, #70, #71, #72, #73).
- All the grenades: Energy, Frag, Gas, Light, Molotov, Roller, Sentry, Sonic and Thermo, thrown 15
  degrees above the aim at the game's speed (#74, #75, #76, #77, #78, #79, #80, #81, #82, #108, #109,
  #119, #161, #300, #317).
- The shooting itself: the crosshair, shared ammo, reloads and dry fire, fire timing, bursts and
  pellets, accuracy, decals, muzzle flashes and tracers, bolts that fly, instant rays with their beams,
  lobbed rounds, ricochets and pass-through, the scope's zoom steps (#7, #114, #115, #136, #237, #238,
  #239, #246, #287, #360, #429; #170, #229).
- Damage: the difficulty step and the hit factors, fall damage, bioreactive kills and their build-up,
  Flint's grey blood (#99, #127, #147, #157, #419).
- Bodies: blood, dropped weapons, bodies that lie on the floor and move when shot, and the game's ragdoll
  for every character at the game's pace (#94, #96, #97, #259, #280, #307, #366).
- Weapon switches with their sounds, swaps and pickups that keep the right place and rounds (#282, #293,
  #297, #299).

#### Pickups and items

- Pickups of every kind: weapons, ammo, the grenade packs, health, the OrgSen and the power-ups, their
  shared walk-over, their lines and how long a taken one takes to come back (#13, #15, #16, #17, #18,
  #19, #20, #21, #95, #314).
- Loose pickups that tumble, are kicked and blown about, or let a character who can't take them walk
  through (#91, #356).
- The DNA as the game's green cube (#43), the squad's starting grenades, medkits and items from the
  zone (#281), the medkit's heal at its clip's event (#361), and no memory chips on sdm_e13 (#315).

#### HUD and radar

- The HUD as the game draws it: the health and stamina bars in their frames, sized to the character,
  the crosshair's colours, the throw meter, the weapon panel's ammo and its low-ammo blink, the scope's
  frame and Flint's overlay, the score popups, and the red fade at death (#30, #31, #32, #86, #141, #162,
  #176, #283, #408).
- The radar: the game's contacts by type and side, the red blip where an enemy fires, its place, disc
  and colours (#160, #245, #347).
- The squad's portraits: the real squad, empty slots and joined marines, the skulls of the dead, the
  red flash on a hit and the low-health blink, the speech bubble, the skill's "!" and the scope ring
  (#251, #303, #332, #342, #351, #354, #355).
- The inventory's item box and item list, the squad-switch name label, the stats counted during play,
  and the hint lines' glyphs (#88, #196, #214, #542).
- A guard against a crash: a number that isn't finite (a NaN) is kept out of the UI's layout, and the
  log says where it came from (#349).

#### Sound and music

- Level music by its triggers, one cue replacing the last, looked up as the game does (#6, #254, #398).
- Footsteps by the game's volume and pitch rule, the liquids' sounds, and every chatter line through
  the game's one gate (#5, #155, #324).
- The Xbox ADPCM decoder at the game's 64 samples a block, so sounds run at the game's timing (#399).

#### Effects, liquids, lighting, sky and terrain

- Liquids as the game has them: the water shimmer and the lava blends, the glare over lava, sludge and
  toxic waste, and what they do to a character: damage, going under, falls (#4, #146, #152, #264, #289,
  #640).
- Level lights by each light-object's type and falloff, effects' lights at the game's strength, and
  lights that go with their object (#3, #143, #272, #308, #327).
- Effects: particles turned by their facing type, the ambient dust, spores and embers, and decals that
  go with what they're on (#258, #286, #290, #301).
- The screen's depth of field for the scope and low health (#38); materials marked two-sided drawn from
  both sides (#781).
- The sky turning at its speed and drawn around the right camera; the terrain's detail textures, bump
  map and holes, with no blue screen before a session's first level draws (#199, #257, #271, #288,
  #296, #311, #485).

#### Camera, first person, movement and collision

- The follow camera as the game's, with its field of view, wall test and the body's fade up close, and
  the death camera that circles the body (#42, #126, #249, #269, #275).
- Movement: crouching and the crouch walk, side steps while aiming, falls at the game's gravity and drag,
  and the squad's real start points (#93, #98, #102, #106, #270, #294).
- Collision with boulders, rocks, blockers and hinters as the game's, the levels' invisible barriers
  where the game has them, and the damage plate's box (#285, #292, #298, #338, #341, #487).
- A first-person view (P), Reloaded's own: the character's own body and arms following the third-person
  clips, with its shadow and sprint (#268, #465, #468, #482, #484, #497, #498).

#### Vehicles: the hummer (Reloaded's own)

- A hummer to drive: getting in and out, the throttle, brakes, reverse, steering and suspension on the
  level's ground (the handling is Reloaded's: the game drives nothing), its camera and HUD, and a horn
  (#553, #554, #555, #556, #645, #680).
- Impacts with characters, scenery and walls; the AI seeing it, shooting at it and getting out of its
  way; its damage shown by smoke, sparks and fire, its death, its wreck, and a driver safe inside (#557,
  #558, #559, #649, #663, #677).
- Riders: squad mates who board with the leader, sit visibly in the cab and the bed, run to it when out
  of reach, and shoot from it (#561, #668, #678, #679).
- Its engine, tyre, knock and door sounds; righting it when it overturns, backing up ramps, sinking in
  deep liquid; the Move To cursor and the view aboard (#630, #635, #636, #639, #648, #650).

#### Turrets

- The game's turrets: their models and hinges, damage and death, taking one, aiming and firing it with
  its HUD, reprogramming or blowing one up, their own AI and the turret consoles of m09 and e05 (#233,
  #475, #476, #477, #478, #479, #480, #481).
- AI characters attacking hostile turrets and answering their hits, instant-ray turret weapons, each
  shot's sound, and the friendly-fire and kill-award rules (#492, #494, #540, #543, #549, #566).

#### The map editor (Reloaded's own)

- An EDITOR entry and menu (CREATE LEVEL with an optional name, LOAD LEVEL, IMPORT LEVEL, TEST LEVEL),
  an edit mode with free-camera controls, a mouse-first screen with a browser and thumbnails built off
  the main thread, and a switch to play and back (#191, #193, #309, #520, #521, #522, #690).
- Placing any level's buildings and scenery, liquid pools, lights, effects that stay, turrets, NPCs with
  any weapon, and a drivable hummer; selecting, moving, turning, copying and deleting them with undo,
  the level's own doors, turrets and pools included (#185, #186, #187, #189, #538, #614, #619, #622,
  #623, #624, #625, #629, #662, #691, #769).
- The ground: sculpting, painting with the game's terrain textures, a Cut brush for holes, carved caves,
  sizes up to 1024 m with a drop at the edge, and brushes measured in 3D (#194, #195, #674, #692, #693,
  #714, #716).
- The map's fog, lighting (sun, fill, ambient and presets), indoor lighting per piece and a Shade brush
  (#699, #704, #705).
- Saving and loading maps, freezing the map to set up a battle, and an invincible squad; the squad's
  death and the level's end don't end an editor session (#188, #192, #615, #616, #618).

#### The test map and tools

- The test map (`--test`): every weapon and pickup, campaign-only guns on the rack, instant kill and the
  controls panel; a free camera, teleport, NPCs friend or enemy, objects at the crosshair, skies, music
  (the unused tracks too), levels, and a gallery of the game's unused pictures and effects (#90, #100,
  #111, #116, #118, #167, #364, #396, #397).
- Squads built from a roster of every character type, predefined squads (the campaign's and squad
  deathmatch's), and Reloaded's own deathmatch classes and squads, with their skills, faces, Kingman's
  second gun and his reach animations (#180, #252, #302, #330, #339, #365, #394, #400, #401, #402, #407,
  #409, #410, #412, #667).
- For the project's own work: test hooks for agents running beside the player, captures that repeat
  exactly, the BXML names, the code map's corrections, the docs split into areas, footage studies and
  the key-prompt sheet (#103, #139, #140, #156, #163, #240, #393, #406, #432, #433, #447, #448, #459,
  #503, #571).

### Known issues

- **Only the European (PAL) disc is supported**, the one Reloaded is made and tested with. A Japan/Asia
  disc imports with a warning but isn't supported: its menu text comes out garbled, and it has never
  been played to a map. No US disc has been tested.
- English only: the text and the voices (the disc's other languages aren't imported).
- Windows 10 and 11, 64-bit, with a DirectX 12 or Vulkan graphics card. The exe isn't signed, so
  SmartScreen warns on its first start ("More info", then "Run anyway").
- On foot, the keyboard and mouse only: a gamepad works in the menus, drives the hummer and aims and
  fires a turret, but doesn't control a character on foot yet.
- No online play: HOST SESSION and JOIN SESSION go as far as their screens, and local matches are
  against bots.
- The movies need ffmpeg, which isn't included: without it the menu shows on black, the opening,
  briefings and credits are skipped, and the title has no DEMOS.
- Not every mission has been played to its end against the original: some later missions' scripted
  events, enemies and effects are missing or differ. The project's open issues list what is known.

[Unreleased]: https://github.com/kduong-dev/brute-force-2003-reloaded/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/kduong-dev/brute-force-2003-reloaded/releases/tag/v0.1.0
