# Changelog

All the notable changes to Brute Force Reloaded, newest first. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the version numbers follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html). Versions starting with 0 are alphas.

## [Unreleased]

### Added

- The Atlas, a Confed troop ship with furnished rooms you can walk through: a cockpit, a crew room, a gunner's room and an engine room, with consoles and panels on their walls.
- The Phoenix: the wrecked Confed ship of the campaign levels e06 and e40 made whole again, with a cabin, a cockpit and a hold you can walk through, twin guns under its nose, rocket pods under its arms, and jets for its engines. It doesn't shoot yet. The name is our own.
- Fly the Atlas, the Phoenix and both Shrike ships (the dropship and Ship X) that a map has in it: hold Use at the pilot's seat, or on the glowing pad under a Shrike and again on its bridge. The mouse or the right stick aims the ship, the wheel or Shift and Ctrl set a throttle that stays where you leave it, and the ship levels off and hovers when you let go. The attack chopper and the transport fly the same way. The old controls are kept as "Classic" in the options. If the pilot leaves the controls in the air, the aircraft falls.
- The Atlas and the Phoenix have working legs and ramps: G folds the legs and R moves the ramp from the pilot's seat, and a switch in the hold works the ramp for everyone: it is green when the ramp is open, red when it is shut, and blinks while it moves. Neither closes on anyone, and an empty ship opens its ramp again by itself. Without its legs a ship lands on its belly, and it can't be boarded again if you leave it like that: let the legs down first.
- The Phoenix's ramp has its finished look: steel treads, two pistons that carry it, striped edges, and a bay of its own in the belly. Shut, it is level with the cabin's floor, and the hull's plates go on across it underneath.
- Sit in the Atlas and the Phoenix: hold Use at any free seat to sit down, and press it to get up, on the ground or in the air. The pilot sits at the controls too. If you switch to another squad member, the one you leave stays in his seat, and a pilot keeps the ship hovering until you are back with him, or until you take the controls from him: hold Use at the pilot's seat, and he moves to the nearest free one. Everyone aboard can be hurt, the pilot too, and whoever dies in the ship stays in it with his gun. The hounds and the Shadoon aren't built for a chair, and are told so.
- The first-person view (P) works in every seat of the Atlas and the Phoenix, so you can fly them from the cockpit. The Phoenix's tall windows show the ground you land on, and the pilot of either ship has his speed, height, heading and the horizon on the windscreen.
- The large ships' engines are heard and seen: they start up, rise with the throttle and wind down, and their jets follow what the pilot asks of them.
- Map editor: place the Atlas and the Phoenix, both under "vehicles" in the object list. They stand on their legs with the ramp down, as many as you like, and you move, turn, copy, undo and save them like anything else you place. The editor says when the ground is too steep or uneven for one.
- The map editor's vehicles group now has the attack chopper and a transport chopper (made from the original transport model as a stand-in). Both can be placed, moved, copied, saved in a map and flown.
- Getting in and out of the attack chopper and the transport plays a climb with the game's countdown ring over it: walk at the attack chopper's steps to board it, and its side door opens and the steps unfold, then close again after you get out. The transport's passenger doors are its own sliding panels that open and close by hand, its doorways are open to walk through into the cabin, and a ladder inside it is the way up to the controls. Only the climb and getting into the seat play.
- Squad mates near the transport chopper board its four cabin chairs and sit there during the flight.
- Leaving the transport chopper sets you down on the ground outside its left door, with the camera clear of the hull.
- The first-person view (P) works in vehicles: you see from the hummer's seats and from the chopper's cockpit, and can look round from there.
- Flying the chopper has a HUD of its own: speed, height and heading round the craft, or on the cockpit's glass with the horizon in the first-person view.

### Changed

- The hummer has a furnished cab with real window glass, and its driver and passenger sit in it.
- The chopper has a furnished cockpit under a glass canopy, and you can see its pilot at the sticks.
- Whoever drives the hummer or flies the attack chopper or the transport can now be hurt in the seat, just as the passengers can: enemies who shoot at the driver hit him and not the hummer. Before, nothing could hurt him in there. If he dies, the hummer rolls out and everyone gets out; a chopper in the air falls, and everyone in it gets out where it comes down. Crashing the hummer, landing hard and the blast of your own wreck still do the one at the controls no harm.
- The map editor's scenery list now offers the levels' sliding doors and gates, among them the campaign's big gates, and lists the doors and gates together under "Doors and gates". A door or gate stands shut or open all the way: press C or the Door button before you put it down, or on a selected one. It goes in at the same height over the floor as in the level it comes from, so an open one can be walked through and a shut one blocks the way. The other doors the list already had can stand open too, and also go in at their height. Doors already in your saved maps stay where they are. Version 0.2.1 leaves the sliding doors out of such a map and shows the others shut, and saving the map with it shuts its doors.
- Doors and gates you place in the map editor can now open and shut in play. C or the Door button goes through the ways: shut, open, auto (it opens when anyone walks up and shuts behind the last one), green and red (it opens with a switch). Anyone can use a green switch, and the door stays open for 10 seconds; only Hawk can use a red one, yourself or on an order, and it stays open for 30. The switches appear by themselves beside the door, one on each side, and you can move, turn or delete each of them. A door never shuts on somebody standing in it. With Shift+C or the Leaf button only one half of a two-part gate opens and the other stays shut. With Alt+C or the button after it, a door that opens stays open for good instead of shutting again. Your squad and enemies walk through automatic doors but don't use switches on their own. Version 0.2.1 leaves the sliding ones out of such a map, shows the others shut, and forgets these settings if it saves the map.

## [0.2.2] - 2027-01-01

Menus, profiles and fixes: a Profile tab in Options, names typed on your keyboard, and bots that keep off
edges, out of pits and off teleporter pads they don't mean to take.

### Added

- Options has a new Profile tab. Its Profile Options lists your saved profiles, as in the original, so you can change any of them, or make a new one, without switching to it. Before, a profile's Trigger, Thumbstick and Vibration settings could only be set as you made it.
- On Enter Name, for a new profile or a new campaign, you can now type the name on your PC's keyboard: Backspace deletes, Enter is Done and Esc goes back. Letters come out in capitals, as on the on-screen keyboard, which still works as before.

### Changed

- Profiles and campaigns now share one set of names, as in the original: a new campaign can't take a profile's name, or a new profile a campaign's. The names Reloaded suggests (PLAYER001, CAMP001, QUICK001) skip one that is taken, so they are never refused.
- The menus' lists go round, as in the original: Down on the last line takes you to the first, and Up on the first to the last. Before, they stopped there with the error sound. The lists of profiles, campaigns, sessions and saved maps still stop at their ends.
- Holding Up or Down in the pause menu keeps stepping, faster the longer you hold, as in the other menus.

### Fixed

- Choosing a copy of the game's files that Reloaded made, in the setup, shows its own region and says it has no movies or demos to convert. Before, a European copy was called the US disc, and the next pages said the movies and demos were already there.
- A Browse window in the setup that fails says so, instead of looking cancelled.
- The setup's last page no longer asks you to install ffmpeg when you installed it while the files were copying.
- In the map editor, the line after loading a map with problems now fits the bar, so you can see which log file has them.
- In the map editor, people and pickups saved on a scenery piece (a rock, a tower, a roof) are still on it when the map loads. Before, they came down to the ground, or past the edge of the ground a guard was moved onto it and a pickup was lost, and saving the map again kept the guards where they had ended up. A piece put out past the edge or over a hole now holds your squad too: F5 there starts you on it. People, turrets, vehicles, crates and pickups now appear once all of the map's scenery is in, which takes up to a minute on a very large map, and the map can't be saved until then.
- Esc and B now press Back to OPTIONS on the last page after you change the game folder in Options.
- With the game folder on a network share that can't be reached, Reloaded's window now opens at once and says it is looking for the files, instead of showing nothing until Windows gives up, some 20 seconds later.
- Look again, on the setup's missing-files page, no longer stops the window while such a folder answers, and after a second without an answer you can press Next to set the files up again without waiting.
- A hummer no longer stalls in water that only reaches its wheels: it drives on through water, sludge and toxic waste, slower the deeper it is, and you can get in and out of it there. It stalls for good only once it is completely under, or, in lava, as soon as the lava reaches its wheel hubs.
- The name fields (Enter Name, and the map editor's Rename and new map name) now refuse a character their font can't draw, with the error sound. Before, the map editor's showed an empty box for it.
- Done on a new profile's name now makes a sound when the name is refused, as in the original: the error sound for an empty one.
- The name of a profile or a campaign can't start with a space any more: Space on an empty or suggested name gives the error sound, as in the original.
- In the menus, a key pressed with Ctrl held no longer types into a name or code field (Ctrl+V used to type a "v").
- When a profile or campaign can't be saved or deleted, the message says so in plain words, without the file's full path.
- Select Profile and Select Campaign make no sound when you press Up or Down at the end of the list, as in the original: before, they played the error sound. The editor's Load Level and Import Level lists stop quietly too.
- In first person, the deathmatch Hunter Lord's gun stays in view while he runs and dashes, straight ahead or diagonally, and while he steps sideways, fires or aims on the move. Before, it dipped out of the bottom of the screen for most of each stride and jumped across it as he set off, and once a stride his arms and gun swung up over most of the screen when he fired, aimed or moved sideways. Now the raised gun only sways a little with his steps. His left hand holds the cannon's side handle; before, it hovered next to it.
- In first person, Tex, Brutus, the ferals and their shamans, and the Shrike Heavy now hold a cannon by its side handle, the left fist round it, while they stand, run, kneel and fire. Before, the hand pushed against the side of the gun or hung short of the handle. Their arm and gun also cover less of the view as they fire, the Shrike Heavy's less than half of what they did, and the ferals' guns no longer jump across the view as they start to run diagonally or backwards. The Shrike Heavy's cannon stays low and steady in the view as he runs and sprints; before, it and his arm swung up across it with every stride.
- The Terrorist Cell, Kingman Posse, Mutant Horde, Red Hand, McTavish Clan and Ghent's Crew now shoot enemy turrets, as do the Feral Meancast, the Seer Zealots' Lesser Priest and Seer Slave, and campaign enemies you put into a squad; before, turrets fired at them and they did nothing. Those six squads also open fire under Cover Me once they are shot at, use the squad's medkits when badly hurt, and at rest under Cover Me now and then stand easy, as the other squads do.
- With your gun out of ammo beside something you can pick up or use, the "switch to" hint no longer draws over that prompt: only the prompt shows, as in the original, and the hint comes back once you walk away. The hint also moves down under a tutorial message instead of drawing over it, and it now stands under a skill's name, where before the name stood under the hint.
- A grenade thrown hard or steeply no longer goes through a thin wall, a closed door, a ledge or a roof and drops out of the level, or through a wall you're standing against: on mp1, one thrown down beside the first start point fell into the chasm.
- An AI character with someone else's head or arms in its line of fire now holds its fire until the line is clear, as in the original, whether that is you or anyone else. Before, it only saw the body up to the shoulders of a tall character: Hawk, say, fired past Tex's neck at an enemy up a slope and hit him in the back. While it waits its gun stays on its target; before, the gun lifted a little, found the line clear from up there and fired into whoever stood in it, again and again. As in the original, it still shoots when it can see the enemy's head past you, and such a shot can hit you.
- How far past a ledge a character stays up now goes by its size, as in the original. Before, it was the same for everyone: now Hawk and Flint step off a little sooner and Brutus a little later. It holds for everyone: you, your squad, the bots and the enemies.
- A match's time limit no longer comes late when frames are slow: the match clock follows the real clock, so a 10 minute match lasts 10 minutes. If the game freezes, at most 5 seconds of the freeze count. A pause that stops the match still doesn't count.
- Squad mates, enemies and bots raise their gun once after a reload, a crouch, a weapon switch or a dash, as in the original. Before, the raise kept starting over, for up to two seconds.
- A squad mate on Move To now runs while it can see an enemy, so it fires on the way, as in the original. Before, it sprinted the whole way with its gun down and barely fired until it got there.

#### Bots and arenas

- A deathmatch bot that is just getting itself free is no longer moved along its route at that moment, and one moved after sticking three times at one spot now tries another way there before it is moved again.
- On mp4 (The Bush), bots' routes no longer go up a bank under an overhang that caught them as they climbed.
- A deathmatch bot stopped at an edge no longer stands there turning left and right, as they did on mp2, or pressed against the side of the deck it slipped off, as on mp6: it steps back up at once, or after half a second there turns to its next point or picks another way, which can take most of another second.
- On mp6, deathmatch bots no longer dodge or run off the deck down the slope into the pit under it, where one could stand for up to 25 seconds. A bot that does land somewhere with no way out, such as that pit or the ledge under mp1's west platform, is back on its route after about 3 seconds.
- When frames are slow, a deathmatch bot dodging down a hill keeps its feet on the ground. Before, it could fly off the slope, on mp6 into the lava below.
- Deathmatch bots now walk round a teleporter pad they aren't using, in a fight too. Before, one could step on it by accident and end up across the map, and on mp2 bots went down by the pad on the plateau and came straight back up. A bot with no other way out, as behind mp6's pads, still goes by the pad.
- A deathmatch bot that a teleporter pad doesn't carry steps off and back on sooner, and after 8 seconds goes another way.
- On mp7, a deathmatch bot no longer gets stuck in the gap between two rock spikes on the west floor.

### Known issues

- **Only the European (PAL) disc is supported.** A Japanese/Asian disc imports with a warning, but its
  menu text comes out garbled. US discs haven't been tested.
- English only, for both text and voices.
- On foot, you play with a keyboard and mouse. A gamepad works in the menus, the hummer and turrets,
  but not on foot yet.
- No online play, and no split-screen yet. Matches are you against bots.
- The exe isn't signed, so Windows SmartScreen warns you the first time: click "More info", then
  "Run anyway".

## [0.2.1] - 2026-12-25

Better bots: they hunt, fight back and find their way round the arenas, and characters stand, run and
roll more as they do in the original.

### Changed

- AI squad members and deathmatch bots switch to their other gun when a target is out of reach or their gun runs dry.
- The Bots page is now optional: open it from the Bots row of Deathmatch Rules. It takes the mouse, and bots you don't set up play on Standard, so they aim less well than in 0.2.0, where they played on Hard.
- The rules page keeps your score limit, time limit and bots count from one match to the next, until you quit.
- Pausing a match against bots, or opening the item list or Squad Command, now stops its time limit.
- Holding a direction in the menus keeps stepping, faster the longer you hold, as Options already did: the rules' limits and bots, the Bots page, the map carousel and every list.

### Fixed

#### Bots and arenas

- A deathmatch bot that can't see, hit or reach its target no longer stands waiting. It goes round to where it can see you, waits until it recognises you, then fights; if it can't get to you, it leaves you alone for 15 seconds and hunts someone else.
- Deathmatch bots keep their targets instead of switching between enemies every frame.
- Deathmatch bots no longer stand still for long stretches when they hear footsteps: they look round, then go on hunting.
- Deathmatch bots keep to walkways, ramps and decks better: they no longer cut corners over an edge, and they find their way again after a fall.
- A deathmatch bot held at a ledge's edge, such as mp6's Shadoon on the bridge, is put back on its route after a few seconds instead of standing there.
- Deathmatch bots no longer run in place against a wall, a truss or a burning shore: after a few seconds they turn away or are put back on their route.
- You and the bots can walk away from every start point on mp4: before, whoever started under its leaning tube was held there.
- Deathmatch bots no longer run into a wall where they turn short of a point on their route, such as the corner of mp4's boardwalk ramp.
- Deathmatch bots fight back when you hit them: they turn on whoever hurt them instead of circling, standing still or walking off toward a noise.
- The deathmatch arenas' teleporter pads work: they carry you and the bots, and bots use them to reach and leave mp7's raised floors.

#### Characters and guns

- Hawk, Flint and Tex hold each gun in its own pose in deathmatch and squad deathmatch, and so do the campaign's ferals with a cannon: rifles, pistols and cannons no longer share one stance.
- Characters no longer freeze in one pose when they stand still in deathmatch and squad deathmatch: yours, your squad and the other team breathe, shift and look round.
- Your character's body no longer swings round when you switch guns while aiming.
- The Seer Priest, Shadoon and the Hunter Lord run at their full speed when you play them, and the ferals and the arena Brutus dash at their own type's speed: faster for most, a little slower for the Feral Meancast. In deathmatch the Hunter Lord now runs instead of skating along on his walk, and his gun no longer fills the first-person view while he runs.
- Shadoon aims with his arm, standing or moving in any direction. Before, he bent over backwards to fire when he stood still.
- Dodge rolls match the gun in your hand, and Brutus, the ferals, the Confed Marine, the priests and the Shrike Heavy roll their full distance. A roll can take you off a ledge.
- Characters who carry one gun, such as the Feral Meancast and the feral packs, can swap it for a cannon: before, the prompt showed and nothing happened.
- A gun someone else is already picking up is no longer offered to you.
- Seers, Shadoon and the hounds no longer leave their own attack behind as a pickup nobody can use when they die.
- A dropped gun disappears after its usual time even if someone started to pick it up and didn't finish; before, it lay there for good.

#### Scoring

- A Molotov Mutant's own Self-Destruct no longer takes a point off his score, and two mutants who blow up on each other each get the other's kill.

### Known issues

- **Only the European (PAL) disc is supported.** A Japanese/Asian disc imports with a warning, but its
  menu text comes out garbled. US discs haven't been tested.
- English only, for both text and voices.
- On foot, you play with a keyboard and mouse. A gamepad works in the menus, the hummer and turrets,
  but not on foot yet.
- No online play, and no split-screen yet. Matches are you against bots.
- The exe isn't signed, so Windows SmartScreen warns you the first time: click "More info", then
  "Run anyway".

## [0.2.0] - 2026-12-22

The second alpha: deathmatch against bots. The arenas now fill up with bots that fight with the
campaign's own AI, come back when they die, and keep score.

### Added

#### Deathmatch against bots

- Up to seven bots in a deathmatch, each with its own character and team. They fight the way the
  campaign's enemies do: they take cover, strafe, throw grenades, and come running when they hear
  gunfire.
- Bots don't stand around. When nothing is happening they go looking for the nearest enemy, and when
  there's no one left to fight they roam the arena.
- A **Bots** page after Deathmatch Rules. Pick each bot's character (or leave it to chance), its team
  and its difficulty: Standard, Hard or Brutal, which, as in the original, change how well it aims.
  Your choices are kept between matches.
- Players and bots come back 6 seconds after they die, at the start point farthest from everyone
  else, with full health and their character's own kit.
- Every kill is credited to whoever made it, and team scores are added up.
- **The results screen.** When a match ends, at its score limit, its time limit, its last round, or
  when you quit from the pause menu, you get the original's results: who won, everyone's rank, score,
  kills and deaths, and each bot's accuracy. Replay it with the same bots, or pick another arena or
  character. Restarting from the pause menu keeps the same bots too. Your profile counts the matches
  and rounds you win; quitting counts nothing.
- **The score board.** Press Backspace (or Back on a pad) during a deathmatch or squad deathmatch to
  see the live score: ranks, score, deaths and kills, and each team's rounds. In a campaign mission,
  Backspace also opens the objectives.
- Bots are named by the character they play, such as "Feral Shaman", with a number where two bots
  play the same character: "Feral Shaman (1)" and "Feral Shaman (2)".
- When you die in a match, "Flint killed PLAYER 2." shows on your screen until you come back, and
  whoever made the kill sees your name rise as a green popup, as in the original.
- Bots find their way around the arenas, The Bush included.

#### Profiles and unlocks

- Your profile keeps its campaign and deathmatch stats, added up at the end of every mission and
  match, and shows them on Select Profile. The Default and Inverted profiles aren't saved, as in the
  original.
- Locked characters and squads show a padlock on the deathmatch and squad deathmatch pages. A squad
  opens once all its members are unlocked.
- The original's GARNER profile cheat, which unlocks every character for the session.

#### Setup and Windows

- The setup's last page can put a Brute Force Reloaded shortcut on your desktop, with the game's own
  icon.
- If your graphics card runs out of memory or stops responding, Reloaded now tells you what to try
  instead of closing without a word.

### Changed

- Four characters are tougher in deathmatch and in the squads that use them: the Red Hand has 75
  health, and the Molotov Mutant, the Terrorist and the Seer Slave have 65. This is Reloaded's own
  balance; the campaign is unchanged.
- Your squad and the enemies fire the way the original's do. On Stand Ground your squad keeps
  firing; on Fire At Will and Cover Me they fire in bursts of a few seconds with 2-second pauses;
  enemies near you in their attack keep up their fire, and those with self-recharging guns no longer
  run dry.

### Fixed

- The README and the setup now agree on the free space needed: about 3.4 GB for the game's files.
- A save file held for a moment by another program (a backup tool, an antivirus scan, a sync client)
  no longer stops that profile or campaign from saving for the rest of the session.
- A gamepad plugged in during a map stopped working once the map ended.
- Running two copies of Reloaded at once lost one copy's log. Each copy now keeps a log of its own.
- When the game's files were on a network drive that couldn't be reached, the window froze for about
  20 seconds at a time.
- Starting the test map with `--test` lost the status line and the mouse pointer after leaving the
  first map.

### Known issues

- **Only the European (PAL) disc is supported.** A Japanese/Asian disc imports with a warning, but its
  menu text comes out garbled. US discs haven't been tested.
- English only, for both text and voices.
- On foot, you play with a keyboard and mouse. A gamepad works in the menus, the hummer and turrets,
  but not on foot yet.
- No online play, and no split-screen yet. Matches are you against bots.
- The exe isn't signed, so Windows SmartScreen warns you the first time: click "More info", then
  "Run anyway".
- On one arena, bots can't reach the raised floors that only its jump pads lead to.
- On The Bush (mp4), a player who starts at one of its start points can't walk away from it (#919).

## [0.1.0] - 2026-12-19

The first alpha. Brute Force Reloaded is an unofficial fan rebuild of Brute Force (Digital Anvil,
Xbox, 2003) for Windows PCs. It runs on the original game's own files, which you copy from your own
copy of the disc. The download itself contains none of the game's files.

Most of what's here is the original game, rebuilt to look, sound and play the way it did on the Xbox.
A few things are new. The original didn't have them, so they're Reloaded's own: a map editor, a
drivable hummer, a flyable chopper, a first-person view, new squads and characters, and a test map.

### Added

#### Getting started

- A setup wizard the first time you start Reloaded. It walks you through picking your Brute Force disc
  image (browse for it or drag it onto the window), choosing where the game's files should go, and
  getting ffmpeg for the movies. Then it copies everything over with a progress bar and drops you at
  the title screen.
- Disc images of other games, or images Reloaded can't read, are turned away with a plain explanation.
- The game's movies (the intro, the briefings, the credits and the menu background) are converted with
  ffmpeg, if you have it.
- If the game's files go missing later, Reloaded tells you which folder it looked in. The **Game Files**
  tab in Options shows where they are, and can copy them from your disc into a different folder.
- The title screen tells you when a newer release is out. You can turn this off with **Check for
  Updates** in Options.
- The download includes THIRD-PARTY-NOTICES.txt, which credits the open-source code Reloaded is
  built on and lists its licences.

#### Menus, settings and saves

- The original front end: the loading screen, the title screen, the main menu over its movie, and
  the Game Demos from the disc.
- A pause menu (Esc) to resume, restart, change settings or quit.
- Options styled like the game's own: volume for sound effects, music and speech; video settings
  (window mode, resolution, monitor, VSync, frame cap, brightness); and gameplay settings (invert aim,
  sensitivity, camera, HUD and subtitles).
- Player profiles, and campaign saves at the end of every mission. You can resume your last game, pick
  any mission you've reached, and see your best score and medals for each.
- The multiplayer menus, laid out like the original's. Hosting and joining go as far as their screens.
  There's no online play yet.

#### The campaign

- The campaign from the tutorial on: briefings, objectives, scoring, and moving from one mission to the
  next.
- Briefing and cutscene movies with subtitles, and the in-game cutscenes with their camera moves.
- The levels' scripted events: enemies that arrive on cue, doors and gates, moving bridges, timers
  and traps.
- The tutorial, with its voice-over, on-screen hints and checkpoints.

#### Your squad

- Tex, Brutus, Hawk and Flint. Switch between them at any time, and take command of the marines who
  join you along the way.
- Squad orders: Stand Ground, Cover Me, Fire At Will and Move To. Your squad mates follow you, answer
  your orders, heal themselves when they're hurt and stay out of lava.
- Each character's special skill: Tex's Berserker rage, Brutus's Spirit of Vengar, Hawk's Stealth and
  Flint's Advanced Targeting. The deathmatch characters' skills are all here too.
- Tex disarms mines. Hawk hacks systems and takes enemies down silently with her blade.
- Faces that blink, change expression and move their lips in time with the dialogue.

#### Enemies

- The original game's enemies, each with its own attacks: soldiers, creatures, mutants and the
  Supermutant.
- Enemies fight like they did in the original. They take cover, strafe, throw grenades, dodge, call for
  help, and come looking when they hear you.
- Characters find their way around each level and only see you when they really have a line of sight.

#### Weapons and combat

- All 27 of the game's guns and all 9 grenade types, from the Frag to the Sentry and the Roller.
- Shooting the way the game does it: reloads, bursts, spread, the scope's zoom, ricochets, bullet holes,
  tracers and muzzle flashes.
- Damage as the game works it out: difficulty, hit locations and falls. Bodies ragdoll, bleed and drop
  their weapons.
- Pickups for weapons, ammo, grenades, health and power-ups, which come back after a while. DNA
  canisters unlock new characters for good.
- Turrets you can take over and fire (E to get on and off), reprogram to fight on your side, or
  blow up.

#### Deathmatch and squad deathmatch

- The original arenas and squad deathmatch maps against squads of bots, with time and score limits.
- Squad deathmatch in rounds: wipe out the other squad to win a round, then everyone starts over.
- Each map's own music and pickups, and squad members who talk.
- Every deathmatch character starts with a Medkit and no grenades, as in the original.

#### Look and sound

- The HUD as the original drew it: health and stamina bars, the crosshair, ammo, the radar, squad
  portraits and the scope.
- Water, lava, sludge and toxic waste that look right and hurt when you walk into them.
- The levels' lights, particle effects, skies and terrain.
- Each level's music, changing with the action, plus footsteps and the squad's chatter.
- The game's follow camera, and a camera that circles your body when you die.

#### New in Reloaded

- **First-person view.** Press P to switch, with your character's body and arms in view.
- **A hummer to drive.** Your squad can ride along and shoot from it. It takes damage, catches fire and
  can be flipped back onto its wheels. Press E to get in and out, and Space to brake. Destroy it and
  the blast throws the wreck, which slides and rolls to a stop.
- **A chopper to fly.** On the maps where the game parks choppers, climb into one, take off, fly over
  the map and land again. Space climbs and Shift descends. The original only ever flew them in
  cutscenes.
- **A map editor.** Build levels from any of the game's buildings, props, lights, enemies and turrets.
  Shape and paint the terrain, set up the lighting and fog, then jump straight in and play.
- **Nine new squads.** Squads put together from the game's own characters, ready to pick in the
  squad menu or to fight as bots: McTavish Clan, The Red Hand, Ferguson Militias, Ghent's Crew, the
  Feral Outcast Pack, the Feral Colonist Pack, the Hunter Lodge, the Shrike Assault Team and the
  Seer Zealots.
- **New characters to play.** Characters the original only ever had as enemies or allies in the
  campaign are now playable: Edward Kingman, the Subversive, the Red Hand and the Terrorist; the
  Supermutant and the Molotov, Ugly and Filthy Mutants; Sgt. Gonzales, Corporal Stout and Private
  Cogburn; and the Feral Meancast and the Seer Zealots' Lesser Priest and Seer Slave. All of
  them can be picked in Select Character for deathmatch.
- **A test map** (start with `--test`). Try every weapon and pickup, spawn friends and enemies, and
  browse the game's unused art, effects and music.

### Known issues

- **Only the European (PAL) disc is supported.** A Japanese/Asian disc imports with a warning, but its
  menu text comes out garbled. US discs haven't been tested.
- English only, for both text and voices.
- Needs 64-bit Windows 10 or 11 and a graphics card that supports DirectX 12 or Vulkan. The exe isn't
  signed, so Windows SmartScreen will warn you the first time: click "More info", then "Run anyway".
- On foot, you play with a keyboard and mouse. A gamepad works in the menus, the hummer and turrets,
  but not on foot yet.
- No online play. Multiplayer matches are local, against bots.
- The movies need ffmpeg, which isn't included. Without it the menu background is black, the intro,
  briefings and credits are skipped, and there are no Game Demos.
- Not every mission has been played through and checked against the original yet. Some later missions
  are missing scripted events, enemies or effects. The
  [open issues](https://github.com/kduong-dev/brute-force-2003-reloaded/issues) list what's known.

[Unreleased]: https://github.com/kduong-dev/brute-force-2003-reloaded/compare/v0.2.2...HEAD
[0.2.2]: https://github.com/kduong-dev/brute-force-2003-reloaded/releases/tag/v0.2.2
[0.2.1]: https://github.com/kduong-dev/brute-force-2003-reloaded/releases/tag/v0.2.1
[0.2.0]: https://github.com/kduong-dev/brute-force-2003-reloaded/releases/tag/v0.2.0
[0.1.0]: https://github.com/kduong-dev/brute-force-2003-reloaded/releases/tag/v0.1.0
