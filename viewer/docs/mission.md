# Mission flow: from CAMPAIGN to the end screen and the next mission (#226)

Step 7 of the tutorial (#28): a new campaign started from the front end's CAMPAIGN, a level's
start (its fade from black, #266), a mission's end (its level-over trigger, or the squad's
death), the end screen (MISSION SUCCESSFUL, SQUAD KILLED), and what follows it: the next
mission's movies and zone, the zone again, the front end.

| File | What |
|---|---|
| `src/bin/play_campaign_menus.rs` | the front end's campaign path: CAMPAIGN TYPE to SELECT MISSION and JOIN CAMPAIGN, then a new campaign (a child of `play_menu.rs`) |
| `src/bin/play_mission.rs` | the campaign game mode, the world's end step, the screen fade, the status line, what an end screen choice leads to |
| `src/bin/play_endmenu.rs` | the end screen h_e8e14fcf and its confirmation box (a child of `play_mission.rs`) |
| `src/bin/play_level_over.rs` | the level-over and zone triggers (a child of `play_triggers.rs`) |
| `src/bin/play_fonts.rs` | the game's font records (body 10, 12, 14, 16 points, heading 24) drawn glyph by glyph: the end screen, the campaign path, the status line |
| `src/bf/menus.rs` | game-options' menus as data: their buttons, lists, keyboard, animations, styles |

Written from default.xbe (the addresses are in the code's comments and in
[code-map.md](code-map.md)); the takes in `todo/28-tutorial/` (take01 the menu path and the
movies, take05 and take10 the squad's death, take12 the ending) confirm the timing and the
layout. What's fitted to the footage says so.

```sh
# the campaign path from the title to the tutorial, on take01's timeline (its presses less 4.8 s),
# the movies skipped; frames: menu_NNN, brief_NNN, frame_NNN
BF_MENU_PRESS="a@0.5;a@2.0;a@4.7;a@7.3;a@12.5;a@15.7;a@18.3;a@27.8;start@30.5" BF_MOVIES_SKIP=4,7,10 \
  BF_MISSION_LOG=1 BF_CAPTURE=cap BF_CAPTURE_FRAMES=45 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# the tutorial's ending: both objectives, Tex on the base pad, the end screen's pages, Continue
BF_MAP=tutorial BF_TEST_GOTO=-55,80,-55,80 BF_MISSION_LOG=1 BF_END_PRESS="y@6;y@8;y@10;a@12" \
  BF_TRIGGER_FIRE="<the objectives' chains, then h_f82e0ba6,ENTER_DETECTOR,4>" cargo run --bin bf_play
# the squad's death: Tex dies at 3 s, SQUAD KILLED, its pages, Clone Squad
BF_MAP=tutorial BF_TEST_GOTO=57.5,68.22,57.5,68.22 BF_TEST_DIE=3 BF_MISSION_LOG=1 BF_END_PRESS="y@5;y@7;a@11" cargo run --bin bf_play
```

## The campaign path (the front end)

The main menu opens on CAMPAIGN (take01 at 2 s). Each screen is a game-options menu drawn from
its data: its panel (the picture set h_e462c760, h_ff6b96da for CAMPAIGN TYPE: a narrower body,
the background movie showing through on the right), its texts, buttons, list or keyboard, and its
legends, in the game's font records (a style with no font draws the body font at 14 points:
take01's "CAMPAIGN" 81 units of ink, the record's 83). The animations are the items' own
(`animation-id`): the buttons slide in from y 240 (translation-anims h_e2027fa6, h_f87fb560,
0.25 s; the first one's sound h_e8ace091), the texts fade in (color-anim h_17494bb2, 0.5 s: their
colour run up from 0 0 0 0 with their alpha, so they darken as well as clear; #507's D7), the
titles type out (style h_189b1ae9: 0.125 s a letter, the first at +0.125 s, each letter clicking,
h_f3a5b12b from FUN_0010a880, where one open sound played before #507), the selected button or row echoes
(select-anim h_e150ead3: 1.7 x, 50 185 250 at 150 fading, then pulsing as the main menu's).

| Screen | What | A |
|---|---|---|
| CAMPAIGN TYPE h_f9728897 | CAMPAIGN, QUICK CAMPAIGN, RESUME LAST under SINGLE XBOX CONSOLE; HOST SESSION, JOIN SESSION under SYSTEM LINK (headings: style h_e8b4c2d6, filled 100 100 160 at 160); the selected button's description (its buddy-control) at (314, 118). Since #788 its texts are in Reloaded's words for the Xbox ones (the product owner's D2, as the MULTIPLAYER panels'): the headings LOCAL PLAY and NETWORK PLAY, "on one PC", "on 2 to 4 PCs over a network" | CAMPAIGN runs the menu sequence h_0ff0b19d (its event-script, event 2 action 1); QUICK CAMPAIGN and RESUME LAST skip to the zone or the tutorial (#743, FUN_000f7340 / FUN_000f7560 and FUN_000f7230 / FUN_000f7140; [campaign.md](campaign.md) "Saved campaigns"); HOST SESSION runs the host's path (#788, the sequence h_e9d283fc: SELECT PROFILE, Reloaded's SESSION NAME, SELECT CAMPAIGN, SELECT DIFFICULTY, SELECT MISSION, then WAITING FOR PEERS in JOIN CAMPAIGN's place, where it stops: [menu.md](menu.md) "HOST SESSION"); JOIN SESSION gives the error sound (#27, #789) |
| SELECT PROFILE h_14761942 | a listbox (6 rows in 206 units, each centred; the arrows texture h_1cc0d333 above and below; a longer list scrolls, the selection kept in view): DEFAULT, INVERTED (the profiles' profile-id strings), the made profiles, "New Profile" (FUN_00101a30; #744, `play_profiles.rs` `Profiles::rows`), opening on the profile in force (the last profile); legends A Select, B Back, Y New Profile, X Delete Profile (grey on DEFAULT, INVERTED and New Profile: take03 17.3 s). Beside the list, the selected made profile's stats panel (#745, `play_profile_stats.rs`: the campaign's and the matches' Time Played, Score, Kills, Deaths and Accuracy, and a record that changes every 10 s; hidden for DEFAULT, INVERTED and New Profile; [saves.md](saves.md) "Profile stats") | a profile: in force, the last profile saved, SELECT CAMPAIGN (FUN_000f55b0); a made profile named GARNER also turns the character cheat on, with "Character cheat enabled!" on the status line for 4 s, and any other row turns it off (#740, FUN_000f5510: [menu.md](menu.md) "The locks"); New Profile, and Y on any row (0xf66b0): New Profile's ENTER NAME (FUN_00101d30), or at 30 made profiles the box "You have already created the maximum number of player profiles."; X on a made profile: the box "Are you sure you wish to delete this profile and lose its settings?" (FUN_00101e50; A deletes it, the list back on the profile in force, DEFAULT if it was the one; B keeps it), nothing on the others. **From OPTIONS' PROFILE OPTIONS** (#771) the list has no DEFAULT and INVERTED, A edits the row's profile and takes none, and B goes back to OPTIONS ([menu.md](menu.md) "SELECT PROFILE from OPTIONS") |
| ENTER NAME h_105c24bb (New Profile's) | the campaign's keyboard and box, "Enter a name for your player profile" (h_e3935311); the name "PLAYER" and the first number no made profile has (0x7e310: PLAYER001, take01 15.0 s), nor, Reloaded's own, a campaign ([saves.md](saves.md) "Default names"), standing selected, DONE selected | the keys as the campaign's, no name starting with a space; B back to SELECT PROFILE; DONE (FUN_00101ef0) makes the profile ("Saving...", 1 s; in force, the last profile) and opens PROFILE OPTIONS, or refuses an empty name ("Sorry, you cannot create a saved file with an empty name."), DEFAULT or INVERTED in any case ("This name is reserved / for default profiles.") and a made profile's or a campaign's name ("A saved game by that name already exists.": the game's saved games share one set of names, #774) in the box with A alone, whose A brings SELECT PROFILE back on New Profile (take04). The sound is the keyboard's (0x10d870): the error sound for an empty name, else the select sound, refused or not. The PC's keys type too (#878, [menu.md](menu.md) "ENTER NAME takes the PC's keyboard") |
| PROFILE OPTIONS h_edfe1721 (the new profile's; from OPTIONS' list, #771, any made one's: A saves or B drops and both come back to the list) | the OPTIONS screen's page for it (`play_settings_menu.rs` `PROFILE_TAB`): AIMING, Trigger Setup, Thumbstick Setup, Look Sensitivity (its slider, no number beside it), Controller Vibration, on AIMING, the descriptions by value (FUN_00104fd0); the title typing in, the rows there at once; legends A Accept, B Back, X Reset to defaults (take01 18.6-23.5 s) | Left / Right change the row; X sets DEFAULT's, silently (0x1063b0); A (Accept) saves them into the profile ("Saving...", 0x7df10) and goes on to SELECT CAMPAIGN with it chosen (take01 23.6 s; FUN_000f0780), after the GARNER check on it (#740: SELECT PROFILE's return runs FUN_000f5510 at 0xf6732, so a profile made as GARNER and accepted turns the character cheat on, its line after "Saving..."; not filmed); B drops the page's changes and New Profile's flag (0x1060d0, the flag at 0x1060f6: no check) and brings SELECT PROFILE back on the new profile (Reloaded's own: no take) |
| the message box h_0ec41ef2 (SELECT PROFILE's and SELECT CAMPAIGN's) | the box alone over the background at (184, 138), "Attention", the words, A Accept and B Back, B left out of a refusal (take03 2.8 s, take04; take08 9.5 s, the campaign's question) | as in the rows above and below |
| SELECT CAMPAIGN h_e61ae053 | the campaigns saved, by name (#741: the store's list, [saves.md](saves.md)), then "New Campaign" (FUN_000f1430), six shown at once: the window moves only when the row picked is pushed past its edge (the listbox's 0x102e60); opened from SELECT PROFILE on the install file's last campaign (else the first row), back from a later screen on the campaign taken (take06 36.8 s); X Delete Campaign grey on New Campaign | a campaign: read, then SELECT DIFFICULTY on its own; New Campaign: ENTER NAME (with 32 campaigns saved, FUN_000f3d40's box instead); X on a campaign: the message box's question (h_098e6d01), A deletes it (0x7e190) and lists again on the last campaign or the first row (take08), B keeps it |
| ENTER NAME h_e37b5c35 | "Enter a name for your campaign"; the keyboard h_f1eabb1b: its keys from the data (ten 40-unit slots a row, five rows; BACK, EXTRA ALPHA, SPACE, DONE wider), the name "CAMP001" ("CAMP" and the first number not taken, 0x7e1f0; Reloaded's own, no profile's either) standing selected over a lavender box, DONE selected, its word pulsing once a second | a key types (12 at most), BACK takes one back, EXTRA ALPHA switches to the keys' second set (with the name standing selected the first key replaces it and BACK clears it: the keyboard item's A, FUN_0010d9d0; no take types), SPACE only after a character (else the error sound, as the game's; [menu.md](menu.md)), DONE: "Saving..." on the status line (1 s, queued first by 0x7e570), the campaign's file made (#741), SELECT DIFFICULTY; a name refused (taken, a profile's among them since #774, reserved, past the limit: the store's words, `saves::name_refusal`) the message box; DONE with nothing typed the keyboard's own box (0x10d870: the error sound, h_06cd8112, no "Saving...", as take04's profile shows); a box's A goes back to SELECT CAMPAIGN on New Campaign (take04's profile's). The PC's keys type too (#878, [menu.md](menu.md) "ENTER NAME takes the PC's keyboard") |
| SELECT DIFFICULTY h_1a6884c5 | STANDARD, HARD, BRUTAL (heading 24, centred), the selected one's description; opens on STANDARD (FUN_000f1340: the session's, a new campaign's) | SELECT MISSION for a saved campaign (#742; a new campaign's progress is under 2, so it passes it as take01 shows), or JOIN CAMPAIGN |
| SELECT MISSION h_16ddaa42 (#742) | the saved campaign's missions in day order (FUN_00101810): every mission through the progress' index, then the first locked one (`Locked!`), or all 18 for a campaign named VENGAR; the selected mission's preview and its neighbours in a carousel (h_e1e43af2's 128-unit pictures at x 106 / 239 / 372, the middle outlined); a locked mission's picture is dimmed (the carousel style h_03268196's `color-disabled` 100 100 100 200) with its 64-unit padlock (h_eb0422cc, the style's texture-2) centered, and its name, day and planet are blank (take06 48.8 s); the four medal items at 392 (DNA), 428 (BRUTAL), 464 (HARD) and 500 (STANDARD), and the texts (FUN_000f0a30): the name at (74, 245), `Day: %d`, `Planet: %s`, `Status: %s` (`Locked!`, `In Progress` for a resumed mission past its first zone, `Mission Complete` with a completed bit, else `Available`), and `Best Score: %d / %d (%d%%)` only below the progress (the data's `%%` draws one `%`) | Left / Right or the mouse wheel (up previous, down next) scroll the carousel (wrapping); A takes the mission and goes to JOIN CAMPAIGN, except the locked one (the error sound) and an earlier mission when the resumed mission is past its first zone (`0xf4f08`'s box h_1ec45449, "Starting this mission will cause progress in '%s' to be lost. Press A to continue or B to cancel."; A goes on, B back); B back to SELECT DIFFICULTY. The no-loss icon's item (h_fde1e1bc) isn't in the menu's data, so its slot isn't drawn (B2: four icons) |
| JOIN CAMPAIGN h_0130d4e8 | four quadrant menus 232 x 129 from (68, 114): the first controller's h_ebad668d (the profile's name, the profile in force's since #744, the selected character's picture, "Select Character", the character spinner between the arrows h_158f87c1), the others' h_1ca7cb7b ("Press START to Join" and the pad h_e8047c6d in their disabled colours); their frames' texture isn't in the data: drawn as 1-unit borders in 153 209 251 at 100. The spinner lists the zone's available squad members in squad order (campaign-bf's `<squad-char>`s, FUN_00080f20): the tutorial's Tex; m01_b's Tex, Brutus; m02_a's Tex, Brutus, Hawk; later zones' Tex, Brutus, Flint, Hawk. The original game's list (the session's +0xf4, FUN_00080f20 and FUN_00080ff0) also adds the extra marines that fill its missing members' places (`<h_1f45a087>`, in order), but Reloaded's single-player choice omits them: they are reserved for co-op players 2-4 (Reloaded's own; co-op's character selection isn't offered yet: the other quadrants are still "Press START to Join"). It opens on the saved campaign's last character when the zone has it, else Tex | Left / Right, the mouse wheel (up previous, down next) or a click on the spinner's arrows scroll the spinner (wrapping) with the change sound; A: the ready line h_e3cb03c9 ("Controller 1 ready! / Press START to begin!"); START then begins as the selected character (`Campaign::start`'s `last_character`) |

B goes back a screen (JOIN after A: back to choosing). START begins the campaign taken (#741,
[campaign.md](campaign.md) "Saved campaigns"): its flags (a new campaign's the defaults, a saved
one's its file's) with `campaign/difficulty-setting` written (-4, 0 or 4: game-options'
`<difficulty-settings>`, FUN_000f13c0), at the mission and zone SELECT MISSION took (#742; a new
campaign's first mission, or the save's own zone when the list is passed), as the character JOIN
CAMPAIGN's spinner shows (the chosen one, else the save's last played one when the zone has it,
else Tex), saved there (0x7ede0) and made the install file's last campaign (FUN_00102210); the status line's
"Saving...", "Saving Campaign...", "Saving..." (1, 1 and 0.5 s: take01 35.85-38.38 s) over the
first movie, the zone's pre-movies (the tutorial's `Campaign_Intro`, `Tex_Intro_Final`, `mb01`:
[briefing.md](briefing.md)), LOADING, the zone. The game freezes for about half a second after
DONE and after START while it saves (take01 20.56-20.97 s, 35.35-35.83 s): Reloaded writes its
small files and goes on at once.

## A level's start (#266)

Every level load, a campaign zone or a deathmatch map, ends the same way, and the screen comes
out of black.

* **The code.** The session's pre-update (0x7a070, the first thing each app step runs, FUN_00068d20)
  takes the queued requests (0x7f730; the list at session+0x6cc, each request's flags byte at +8:
  bit 4 frees the world, bit 0 goes to 0x7f670, which clears the in-play bit, session+0x5bc bit 3,
  and goes on to FUN_00080700; otherwise it is a level start). The level start is **FUN_0007f960**: it sets the in-play
  bit, frees the last world (FUN_0007f620), installs the LOADING screen's progress callback
  (FUN_00078e60), loads the level (FUN_00080700, which ends by setting app+0x58, a reset request),
  takes the callback down (0x7fa06) and ends with **FUN_00069780(1.0) at 0x7fa2f, ECX 0 (from
  black), the colour record zeroed (black)**, then the session's +0x240 (0x84a80: its level clock
  session+0x5b8 = 0). The fade is the app's screen fade (FUN_000694f0 draws it every frame):
  k = (the app clock - its start) x one over its time, a fade in draws a black full-screen quad of
  alpha 255 x (1 - k) over everything drawn before it, blended on the picture's own (gamma)
  values, and turns itself off once k passes 1; it is cancelled outright while the session isn't in
  play. The clock is the app's (0x67d00: app+0x38 as seconds, which FUN_00068d20 adds each step's
  (int)(dt x 1000) to and which stands still while the app is paused), so the fade is **one
  second of the game's clock, linear, with the world live under it**: the script, the AI and the
  title card's clock all run from the same start.
* **Where it comes after the load.** FUN_00080700's app+0x58 makes the load frame's update step
  skip (FUN_00068d20) and the next frame's delta zero (FUN_00069270), so the step after the
  load has dt 0 and the one after that the real time of the frame before it, capped at 0.1 s
  (FUN_00069270 in session state 0). Nothing waits.
* **take01** (the tutorial, from the campaign path; LOADING 267.6-269.35 s) and **take12**
  (m01_a after the end screen, mb02, Brutus_Intro_Final; LOADING 574.27-578.87 s), the mean luma
  of the picture at 60 fps. Each shows the world under black for 0.53 / 0.47 s (luma 0.30-0.36
  and 0.22: the world under 253 of 255 black, the level's first frames), then a **straight line**:
  luma / plateau = 0.938 x (t - 269.693 s) in take01, 1 at 270.759 s (plateau 44.7; rms 0.023 of
  full over 42 frames) and 0.855 x (t - 579.200 s) in take12, 1 at 580.370 s (plateau 26.3; rms
  0.016 over 52 frames). take12's watch log has the app clock itself: `clk` held at 2235249 from
  578.88 to 579.21 s, then running (+75 ms at 579.28 s, +1022 at 580.29 s: 0.94-0.95 of the wall's
  over those seconds; the video's seconds are the wall's to 3e-10), and the picture follows it
  sample by sample: **k of the picture = 0.93 x (clk - 2235249) / 1000 + 0.03, rms 0.02, the
  picture 0.045 s after the sample**, k = 1 as the clock reaches about +1.0 s (sample 580.29 s,
  the picture's plateau at 580.33 s; the fit puts it at +1.04 s, within the samples' 0.07 s
  spacing). So the fade is one second of the app clock, and the video's slopes (0.94, 0.855)
  are the guest's speed against the recording's. The first lit frames come
  0.17-0.22 s after the lines' zero (take01 k 0.07 at 269.92 s; take12 0.03, 0.11, 0.21 at
  579.37-579.40 s): the level's first frames are long ones, the picture stands still while the
  clock holds, then the clock steps on (at most 0.1 s a frame, FUN_00069270) and the picture
  catches up. That reads as the guest's first frames being slow (every object's first update on
  the console, or xemu compiling the new level's shaders on their first draw: the takes can't
  tell which; the watch log's samples are 0.22 s apart across it, 578.99 to 579.21 s, while
  the guest's step is held), not a wait in the code, and it isn't reproduced: the demo's level
  is ready behind its LOADING cover (play_warmup.rs).
* **#232's takes** (`todo/232-campaign-cutscenes/`, xemu with a gdb tap on FUN_00069780 and the
  fade's fields at +0xf0, on a fresh start, so the app clock is 0 at the level's start) read the
  same call live and add the clock. Every level start hits the function with **type 0, colour 0 0
  0, 1.000 s** (take02 m01_a at 8.90 s, take01 e34 6.61, take03 m09_x 15.16 and m09_b 61.43), 0.04
  s before the script's start, and the fade's fields in the watch log read on 1, way 0, rgb 0,
  rate 1.0 and start 0.0 (the clock at the call), the on byte still 1 at clk 1000 ms and 0 by 1098
  (m01_a): the fade runs out as the clock passes its second. **The first running step is 100 ms**
  (clk 0, then 100 at the next sample, 0.12 s later: FUN_00069270's cap on the long first frame),
  and the picture's k (take02's luma / its plateau 26.3, 0.06 s after the sample) follows the
  clock: 0.097, 0.409, 0.505, 0.637, 0.737, 0.846, 0.994 at clk 0.10, 0.39, 0.52, 0.64, 0.74,
  0.87, 1.00 s (and 0.339 at 0.25: a 60 Hz step of the luma; the third m01_a start, with take12's; the black before the first lit frame is
  0.30 s there, 0.47 s in take12, 0.53 s in take01: the long first frames vary). The letterbox
  is still coming in during the fade: the game's view amount is 0.20 at clk 100, 0.50 at 252,
  0.78 at 386 and 1.0 at 515 ms (its show-duration, 0.5 s), and take12's picture has the bars'
  edge at row 19 of 103 at its first lit frame (579.383 s), 36 at 579.40, 51 at 579.50, 67 at
  579.60, 85 at 579.70, 91 at 579.75, 103 at 579.80 (the same amounts as the view's, at take12's clock): the demo's bars and its HUD fading with them (alpha 1 - 2
  x the amount, #380) are the game's, the take only starts later. **A script's own fade replaces
  the level's**: e34_startup's code 120 (dur 2000, type 0, black) at its start makes the fields
  read rate 0.5 (take01 at 6.70 s, off at clk 2055), and m09_b_startup's at its first step (clk
  100) restarts a 1 s one. Code 120 in the script controller (0x1761e5: type 0 from the colour,
  1 to it, colour 0 black or the script's r g b ints, dur ms / 1000, 0 for 1 s) is also what
  take03 and take04 film in colour: m09_b_startup's 1 s fade to red 191 0 0 (the letterbox bars
  go red as 191 x a: top bar R 36 at 74.40 s to 180 at 75.25 s; the pillar columns beside the
  4:3 picture stay black: the fade is the game's 640 x 480 frame) and M09_B_Whiteout's 0.5 s to
  white and 0.5 s from it (luma 38 to 252 and back).
* **The fade as machinery** (`Fade::start_colour(colour, secs, out)` is FUN_00069780's three
  arguments; `start(secs, out)` the black one the level's starts and ends use; the script
  controller's code 120 calls it through `start_script`, #390, [cutscenes.md](cutscenes.md) "The
  screen fade"): a colour (three ints), a way (to it or from
  it) and a time (0 is one second), replacing the fade under way. It is a full-window UI node over
  the world, the HUD and the letterbox bars (z 15), under the panels and the end screen. Its
  quad is blended in linear light: the alpha that darkens a grey of `GREY` (0.30) right, and for
  each channel the colour has the colour that makes a grey of `GREY_COLOUR` (0.12: a brightening
  weighs on the darker pixels) come out as the game's `(1 - a) v + a c` (`quad_colour`). Tested
  with `BF_TEST_FADE=<s>,<r>,<g>,<b>,<to|from>,<secs>[;...]` (fades started at those seconds of
  the game's clock; `BF_NO_FADE=1` to see them alone), 60 a second on the tutorial's opening
  against the same frames without them: **take04's whiteout** (`0.2,255,255,255,to,0.5;0.7,255,255,255,from,0.5`)
  has the mean luma's progress (L - L0) / (255 - L0) within 0.04 of the ideal a on the way up and
  0.06 on the way down (about 0.03 of either is the hook's start a frame early or late), against
  0.12 with the colour fitted at GREY; **take03's red** (`0.2,191,0,0,to,1.0`): the picture's R, G and B whole-frame
  means within 4.1 of the game's blend of them (of 255) all through (apart, R lags by up to 9.9:
  "Not done"), the letterbox bars' R at 191 x a plus
  up to 22 early (a black pixel has no weight in the fit: 16 against 3 at a = 0.017, 50 against
  29 at 0.15, 98 against 80 at 0.42, 185 against 181 at 0.95, 191 at 1.0), G and B 0; **e34's
  2.0 s from black** (`0,0,0,0,from,2.0`, replacing the level's, as the script's does): the
  ratio of the mean luma to the picture's is 0.071, 0.193, 0.320, 0.452, 0.591, 0.729, 0.870,
  0.939, 1.000 at 0.15, 0.42, 0.68, 0.95, 1.22, 1.48, 1.75, 1.88, 2.02 s against the line's
  0.075, 0.208, 0.342, 0.475, 0.608, 0.742, 0.875, 0.942, 1.0.
* **In the demo** (`Fade::waiting`, `LEVEL_FADE`, play_mission.rs): a map's start leaves the fade's
  black node opaque from its first frame, and the fade starts as the cover comes down and the held
  clock is let go (`fade`, the game's clock `frame_dt`, so it stands still under a pause and the
  capture's steps run it): 1.0 s linear in the picture's values (`linear_alpha`, GREY), the first
  frame after the cover at one frame's k. The cover, the title card (its clock is the same
  `frame_dt`: FadeIn at 4.00 s, Full 5.00, FadeOut 15.20, Gone 16.20 at 5 captured frames a
  second, with the fade and with `BF_NO_FADE=1`) and the letterbox are as they were: the frames
  from the fade's end on are pixel for pixel the ones without it (mean absolute difference 0.000,
  max 0). Not in the map editor's edit mode. Clone Squad's restart is a stand-in for the game's
  reclone (#41), which fades in for 1 s as well (FUN_00089da0, ECX 0), and gets the level fade.
  **Test hook `BF_NO_FADE=1`**: no level start fade (the first second of a capture as it was),
  and since #390 none of a script's 120s. Every `BF_CAPTURE` run now starts at the fade's first
  frame: its frames 0-14 at 15 a second are the ramp, so a comparison of early frames with an
  older capture needs the hook. **A script's 120 replaces it** (#390, `script_fades`): e34's, E01's,
  e13's, e23's and m07_a's, at the script's start behind the cover, are the only fade (the level's
  never begins); m09_b_startup's, a frame after the cover, restarts it; m09_x_intro's is the same
  1.0 s, one step later: its first frame in sight is black (k = 0, a script's fade; the level's own
  is one step in), the ramp as the level's from the 15th frame on ([cutscenes.md](cutscenes.md)
  "The screen fade").
* **The gaps and fades the takes show beside it, and what the demo does with them.**
  * **Between briefing movies** (take01: 0.35 s and 0.69 s): **not reproduced**, see
    [briefing.md](briefing.md) "The gaps between movies": no wait in the code, none after a skip
    (take02), and the takes' own picture-to-sound drift makes up most of the rest.
  * **After an end screen's Continue** (take12: the end screen until 413.58 s, black 413.60-413.72,
    mb02's first frames 413.73): **not reproduced**: the level's picture is gone as the session
    ends it and the movie's first frame comes after its open, as at the other movie starts (no
    wait in the code, [briefing.md](briefing.md)). FUN_00085200 ends by starting a 1 s fade to
    black (FUN_00069780(1.0) at 0x85304, ECX 1; Replay Mission's FUN_00084da0 and Replay Chapter's
    FUN_00084e80 start one of their own, Quit's FUN_00084f50 none), and only Clone Squad's is
    ever seen: take12's Continue and take10's Quit cut from the picture to black in one frame
    (Replay isn't filmed). **Why a fade never shows is open.** FUN_000694f0 cancels a fade while
    the session isn't in play, and by FUN_00085200's code a Continue to a next mission queues
    flags bits 1 and 2 with no bit 0, which 0x7f730's dispatch sends to the level start
    FUN_0007f960, which frees the world at once; only the last mission's Continue and Quit (flags
    `| 9`) take bit 0, 0x7f670. Read from the disassembly, not traced to the picture.
  * **Clone Squad** is the one choice that keeps the level in play (the mode's bit 2, FUN_00089da0
    returns while the fade runs): take05 shows the menu gone at 223.50 s (luma 40.7 to 33.3) and
    the end view then **fading linearly to black, 33.3 to 0.06 by 224.55 s** (a line of 0.98 of the
    picture a second, zero at 224.515 s, rms 0.24 of 33), the new squad out of black from 224.64 s.
    The demo does the first half: the menu hidden and the 1 s fade to black
    (`CHOICE_FADE`, `MissionMode::pending`; the frame's presses are still taken off the game
    meanwhile, so no reader of the game's runs on them — #266's review, when a Backspace left
    the mission at once with no quit box),
    then the restart behind LOADING with the level fade.
  * **Before the LOADING ring** the takes show 1.1 s (take01, after mb01) and 2-3 s (take12, after
    the end screen and its movies) of black: the load itself (the last world freed, the
    archives opened: the progress callback draws only once it has had 100 ms of calls). Not
    reproduced.
* **All of FUN_00069780's callers** (13): ECX 0 (from black) in the level start (1 s), the
  reclone (FUN_00089da0, 1 s) and the end screen's opening (FUN_001092e0, 1 s); ECX 1 (to black)
  in the level's end (FUN_000e0410, 0.5 s), the level-over trigger (0x208092, 0.5 s), the end
  choices (FUN_00085200, FUN_00084da0, FUN_00084e80 and two accepts of the message box, 0xfb113
  and 0x10767a: 1 s each), and the script event 120 (0x176216: run by the demo since #390); and squad
  deathmatch's intermission countdown and next round (FUN_000888f0, FUN_00088980, both called from
  the mode's update 0x88320: the restart's 1.0 s fade from black, #800, [menu.md](menu.md#sdm-rounds)).

## A mission's end

At a map's end, end_play removes the map's entities (`despawn_map`). Windows, pending screenshots and their
observers stay, as do pad entities with GamepadSettings (#863). A pad first connected in play
therefore keeps its entity ID for gilrs on the next map, even if it was unplugged. The teardown
test covers pads created after the snapshot. A run over flat, sdm_e34, flat, sdm_e10 and flat
(`BF_TEST_LEVEL`, `BF_TOOLS_LOG=1`) reported 0 of its own at each switch, and its 240 captured frames matched main's.

* **The campaign mode** (FUN_00089a50, vtable 0x3a21fc; made with each mission level,
  FUN_000d6490): its +0x24 flags (bit 0 the level is over, bit 1 the squad is dead, bit 2 a
  restart asked, bit 4 its countdown not run yet) and +0x20 the squad-dead countdown, 3.0 s. Its
  update (FUN_00089c90) runs the countdown (FUN_00089d30): while none of the squad record's
  members lives (FUN_0005baf0), the record's +0x20 has a death counted (a death outside a
  cutscene, the end screen's Operatives Lost) and no cutscene has the world, down by the frame's
  time; at 0 bits 1 and 0. take05: Tex dead at clk 324330, +0x24 48 -> 32 at once, 35 at clk
  327269. (Not run in a test session, the map editor's: its edit mode's stand-in counts as dead, and the
  whole squad dead respawns in play instead, the demo's own rule: editor.md, #615. The level-over and the zone's end don't run there either: they show a line and the editor stays, #616.) The record's members are the demo's squad and the squad types on its side that the
  session counts as members (their member flags set): the V-squad's marines once they've
  spawned, as take11 hands the control to one of them. With Tex dead and a marine alive there's
  no countdown (the demo doesn't hand the control over to a marine: its squad is the four).
* **The level-over trigger** (h_1f07be84, handler 0x207fe0): OPERATE with h_18f66101 (true by
  default) calls the mode's +0x14, its "over" bit: the mission's end (the tutorial's at 8.93 s of
  its ending script, [cutscenes.md](cutscenes.md)). Without it, the zone's end: a 0.5 s fade, the
  squad's state put in the save-game slots and store (#231, [campaign.md](campaign.md) "Saved
  campaigns"), the session's checkpoint save (0x7ed30: the campaign saved for the next zone, #741,
  with its "Saving..." for 1 s when the run has a campaign of its own; if it
  wrote, the DNA unlocks, #739, "Saving..." for 0.5 s when written
  ([pickups/dna-canisters.md](pickups/dna-canisters.md)); then "Saving Campaign..." for 1 s), then once the fade is done
  (0x207f70) the zone's post-movies and the zone the last **zone-trigger** named (its
  h_14b0089f, 0x207de0): its pre-movies, LOADING, the zone. A false level-over is not a failure:
  across the campaign it fires with a zone-trigger.
* **The world's end step** (FUN_000e0410, every world update): once the mode says over, every
  menu closes, a 0.5 s fade to black starts (FUN_00069780) and the cutscene bit is set (no input,
  no damage, no menus); once the fade is done (FUN_00087d70) the mode's end menu opens. The fade
  darkens the picture's own (gamma) values linearly (its draw, FUN_000694f0: a black quad at
  k x 255). The demo's black is blended in linear light, so its alpha is the one that darkens a
  grey of 0.3 by k in sRGB values (a fit: the end view's mean luma then falls linearly, within
  1%; a power law 1 - (1 - k)^2.2 crushed it to 2% at 0.92, against the take's 9%). take12:
  the luma falls linearly from 39.8 at 357.43 s to 3.56 at 357.90 s, stays there until the end
  screen at 358.37 s (the game saving the results as the screen opens, FUN_00106d10: the last
  frame drawn stays up), then the screen's world fades in from black over 1 s. The demo holds its
  fade at 0.92 for 0.47 s after a successful mission (a fit: the stall isn't in the code); after
  SQUAD KILLED nothing is saved and the screen opens with the fade. Under the countdown and the fade
  the view is still the dead character's death camera ([squad/death-camera-and-combat-log.md](squad/death-camera-and-combat-log.md),
  #249): nothing touches its orbit until the end screen's opening (FUN_001092e0) cuts the view to the
  level's end camera, 0.58 s after the mode is over in take05 and take10 (the orbit is turning in every
  sample before it).

## The end screen (h_e8e14fcf)

Drawn from its data, filled as its controller fills it (vtable 0x39e1cc; FUN_001070b0 by item
name):

* **Title** by its selector (FUN_00107e50): MISSION SUCCESSFUL when every enabled primary is
  complete, else SQUAD KILLED when the squad died, else MISSION FAILED; the A legend with it
  (Continue, Replay Mission, Replay Chapter, Clone Squad).
* **Three pages**, Y going round them (its three button items' buddy-controls): the summary
  ("Objectives n / n", "Cash $x / $y", "Operatives Lost", "DNA Sequences Recovered"), the
  objectives (each enabled one, its cash x the difficulty's scale, "Failed" or "Incomplete"), the
  cash ("Cash Awards" with the entries above 0, "Cash Penalties" with those below).
* **The cash**: x = the penalties + the awards capped at y (FUN_00106860); y = the zone's
  `max-score` (BRUTAL's) back at the difficulty played: 11760 / 1.4 x 0.6 = **5040** on STANDARD
  (FUN_00106b50): take12's and take05's "/ $5040". The numbers count up for 10 s as it opens
  (FUN_00107e90: t / 10 x the greater of a step and the target): take05's "$-1526" is a frame of
  the count to $-3000 (one death: -5000 x 0.6).
* **Operatives Lost**: the squad record's members who died on the level, the joined marines
  among them (FUN_00115d50 counts a death unless a cutscene has the world; take12's 1, Tex in the
  lava).
* The icons one every 0.5 s on success (objectives by the difficulty; cash when all of y was
  earned; DNA). The texts in their styles' disabled colours (FUN_000ef3a0), each after its shadow.
* As it opens (0x106ef0): the status line's "Saving...", "Saving...", "Saving Campaign..." on
  success (take12's, whatever is written), and the session's mission end 0x7ec40 at FUN_00106d10's
  end: the campaign saved for the next mission's first zone (#741, [campaign.md](campaign.md) "Saved
  campaigns"), then, if it wrote, the DNA unlocks (#739:
  [pickups/dna-canisters.md](pickups/dna-canisters.md)); the view cut to the level's end camera, the
  letterbox in at once and a 1 s fade from black (FUN_001092e0). A mission title card still up (a
  level-over in the level's first 16 s) is hidden from then on (#755, Reloaded's own: by the code the
  game's would go on under the screen and show through its title band; [cutscenes.md](cutscenes.md)
  "The mission title card", "Under the end screen").
* **Its buttons**: A, X or Y while it counts finishes the count first (FUN_001091f0, then
  FUN_001090e0 with a 1 s step: the icons still to come show at once), Y turning the page all
  the same (0x1079a5, #761); and once every number is done the update puts the clocks at their
  ends (0x10776a), so the presses after it go on. A then goes on (FUN_00085200):
  Continue (the zone's post-movies, the next mission's pre-movies, its first zone; take12: A at
  413.4 s, mb02 from 413.8 s), Clone Squad (the menu goes and the view fades to black for 1 s,
  take05; the demo then restarts the zone behind LOADING: the faithful reclone at the last save
  point is #41's), Replay Chapter / Mission. X asks "Are you
  sure you want to restart the mission?" and B "Are you sure you want to quit?" in the message
  box h_0ec41ef2 (A Accept, B Back; take10 at 209-226 s): Replay Mission, or the main menu on
  CAMPAIGN. The box's "Attention" is the lavender (180, 180, 230) with no shadow (#40: the title item
  has no style, so it keeps the item constructor's colours; it was the menus' light blue). The same
  box, `Go::ReplayMission`, `ReplayChapter` and `Quit` are the in-game pause menu's
  ([play/pause-menu.md](play/pause-menu.md), #40). While the box is up the end screen's update
  doesn't run: a menu's update calls its controller's +0x34 (here the end screen's update 0x107720)
  only while the menu's +0x28 bit 1 is set (0x1006f0 at 0x100746-0x100769), and in play 0xfe7d0
  clears that bit on every menu but the one FUN_000fe630 keeps for the pad, the message box first.
  So its clocks stand till Back (#761).
* **Its sounds** (#761), each a 2D voice at its library entry's volume in the menus' play block
  0x46d170 (FUN_0017e060: no class volume reaches it, so it plays under Master alone,
  `SoundClass::Menu`), a menu voice (`MenuVoice`), from `play_endmenu.rs` `play`:

  | Sound | When | The code | The takes |
  |---|---|---|---|
  | h_1395a95e (0.5), two 8.2 kHz beeps in 0.125 s, looping | while any number still counts (its done flags +0x54..+0x56) | the update 0x107720 at 0x1077a1: FUN_0017c170, fades none in and 0.2 s out (FUN_0017f330), FUN_0017c110 with the loop flag; stopped through that fade-out once all three are done (the sound system's +0x20 with 0, the envelope's release: 0.2 s x 48000 / 512 cut to 18 units, 0.192 s) | take12 from 358.36 s to its stop at 362.41 s ($2040 counted), take05 182.11-188.20 s ($-3000); a beat every 0.125 s; the beeps after the stop fall 230-340 dB a second, the model's 312 (60 dB over the release, linear in dB as the sound triggers' fade-out: play_sound_triggers.rs `FADE_OUT_DB`, shared) |
  | h_064fc497 (0.5), two 8.85 kHz beeps | each award icon as it shows | FUN_001090e0 at 0x109149 | take12's two at 358.76 and 359.30 s, 0.40 and 0.95 s into the count (0.5 and 1 s less the first update's 0.1) |
  | h_1dffc5a1 (0.85) | Y's page scroll | 0x107960 at 0x107a08 | take12's four, 0.04-0.07 s after each press (392.97, 395.09, 397.22, 399.30 s) |
  | h_0bb21169 (0.9) | A and X, first | 0x1074c0 at 0x10750b, 0x107800 at 0x107852 | only e16's library has it: none in take12's or take05's A |
  | h_e6b8bf54 (0.65) | A's select, whatever A does | the button item's input 0x1096f0: `menu_selection_made` once the A is taken | take12's Continue at 413.48 s, take05's Clone Squad at 223.39 s |
  | none | B, X's and B's box, its A and B | 0x107010; the message box | take10: B at 208.73 s, the box's A at 226.43 s |

  The box holds the tick as the game's holds every voice playing as it opens: the box opener
  0xfea50 (the menu system's +0x38) gives it the request flags 0x13 (0xfea81), whose bit 4 becomes
  the box's +0x66 bit 1, the pause's argument (0x100a90), and the pause steps each voice's pause
  count up (FUN_001824e0): take10's tick cut at 208.84 s, 0.11 s after the B, and nothing heard
  under it. **That Back lets it go on is the code's, not seen**: the box's close gives the pause
  back (0x100c00) and the count steps down, so the tick goes on where it stopped; no take has a
  Back (take10's only B that reached the screen led to Quit). Reloaded's box holds no other voice.
  A's choices that leave the map at once (Continue, Replay Mission, Replay Chapter) take their
  select along (play.rs `end_play`), where the game's plays 0.09 s before the level's end cuts it
  (take12). The box's choices (B's Quit, X's Replay Mission) have no select to cut: the box's A
  plays nothing (take10 at 226.43 s).

## The status line

The menu system's queue of texts (FUN_000fdd80; 0xff280 / 0xff2c0), each shown for its time in
turn, at game-options' `<console-text>` place (72, 378) in style h_f57d9843 (153 209 251, a
black shadow, the body font at 12 points). It shows over everything in every state: the front
end, a briefing, a map.

A direct `BF_MAP` or `--test` start enters Playing before Startup. The first map's snapshot
therefore precedes the status line and other startup entities. #859 adds the entities made by
the startup schedules to that snapshot, keeping them across map exits while leaving the first
map removable. A front-end start has no snapshot during Startup. The startup snapshot unit
test checks both cases.

For the screen check, the review used a scratch saves folder with a made profile as `last_profile`
and `BF_MAP=e34 BF_SCRIPT=off BF_TEST_GOTO=-83.39,-82.79,-83.39,-82.79
BF_TEST_PAUSE="esc@4;row:quit@4.5;a@5;a@5.5" BF_MENU_PRESS=x@60 BF_MENU_FRAMES=60
BF_CAPTURE_FRAMES=300`. The returned menu showed "Saving..." in frames 000-005. Console
logging alone cannot establish that the text was drawn.

**The cut** (#740, the rule #799 asked for; FUN_000fdfa0, run by the menu system's update 0xfe0b0
with the step's time; play_mission.rs `Console::step`): the line shown counts up its time each
update, and its limit is its own time while it is alone, but 1 s (`CUT_SECS`, the 1.0 at [0x3a4f78],
0xfe038-0xfe054) while another waits behind it, whether its own is longer or shorter. At its limit
it goes, and the next comes up at the following update, so one update passes with no line. A line
queued behind one that has been up for a second or more takes its place at once (take15 of
todo/27-saving-progress/: a second A's "This character is locked." 2.4 s into the first's 4 s, the
first off at 17.50 s and the second on at 17.53 for its own 4 s), and a short line with another
behind it stays its second: the zone end's "Saving..." of 0.5 s (the DNA unlocks, FUN_0007ba50)
shows 1 s with "Saving Campaign..." waiting, as todo/28-tutorial/ take12's mission end shows its
three lines a second each. A line said with none up shows at once for its whole time (4 s is 61
frames of a capture's 15 a second, as before the cut: the steps' sum in f32 falls just short of 4 at
the 60th). Checked: play_mission.rs `the_status_line_cuts_a_line_while_others_wait`, and a capture
of JOIN DEATHMATCH's locks ([menu.md](menu.md) "The locks", its recipe there): the first A's line up
from menu frame 172, the second A at frame 208 takes it off in that frame, and the new one is up
from 209 to 269.

## Test hooks

* `BF_MISSION_LOG=1`: the mode's flags, the countdown, the fades, the status line, the end
  screen's figures and choices, what follows; the front end's new campaign; the level start's
  fade ("the LOADING cover is down: a 1 s fade from black begins", then "the fade is done after
  1.00 s of the game's clock (n s of the app's real-time clock)": that clock is the machine's in
  live play and the capture's step a frame under `BF_CAPTURE`, so a capture shows 1.00 there too).
* `BF_END_PRESS=<a|b|x|y>@<s>[;...]`: the end screen's (and its box's) buttons that long after
  it opened (real time, the capture's steps under `BF_CAPTURE`).
* `BF_SOUND_LOG=1` ([play/sounds-and-test-hooks.md](play/sounds-and-test-hooks.md)): the end screen's sounds as they start, with
  its time (`end screen +0.07 s: sound 1395a95e vol 0.50 (the end screen's count's tick)
  (BF_MUTE: not played) [class menu: own 0.50 x master 1.00 = gain 0.50]`; unmuted it names the
  voice instead, `(voice 1234v1)`; a sound the loaded libraries lack says "not in the loaded
  libraries: silent"), and the tick's hold under the box and after Back (with its sink's state read
  back: `voice 1234v1: its sink paused`), its release (`own` each frame, in dB), and its end with
  the voice despawned. With the log the end screen's voices are listed as well, in every state
  (the `Last` schedule), whenever they or their sinks' states change (`t= 12.34 end screen voices
  (Playing): count's tick 1234v1 paused`, then `none`): how a run shows them made, held, let go and
  gone, and none left in the next state, without hearing them. Such a run unmuted and silent: a
  `BF_SETTINGS` file of `[audio]` `master = 0.0` (every voice's gain is then 0, so its sink is
  made at 0 and stays there) with `BF_BACKGROUND=1`.
* `BF_MENU_PRESS=<key>@<s>[;...]` (a, b, x, y, up, down, left, right, start): the front end's
  presses from the menu's first frame; with `BF_CAPTURE` each menu frame is `menu_NNN.png` (a
  fixed 1/15 s step a frame) and the run goes on through the briefing (`brief_NNN.png`) into the
  map (`frame_NNN.png`, `BF_CAPTURE_FRAMES` of them, then it quits); `BF_MENU_FRAMES=<n>` quits
  after n menu frames. [menu.md](menu.md)'s `BF_MENU_SCREEN` takes the path's screens too
  (`campaign`, `profile`, `slot`, `name`, `difficulty`, `join`).
* `BF_TEST_DIE=<s>` ([play.md](play.md)) kills the player: the squad-dead path.
* `BF_TRIGGER_FIRE` ([triggers.md](triggers.md)) fires the level-over and zone triggers.
* `BF_NO_FADE=1` (#266): no fade from black as a level starts (`Fade::waiting`), and since #390
  none of a script's 120s either (`Fade::scripts_off`), the picture as it was before the fades.
  Every level's start has it otherwise, behind the LOADING cover, so a capture's first second is
  the ramp. `BF_CAPTURE_FPS=60` shows it a frame at a time (`BF_CAPTURE_FRAMES=60` is its whole
  second).
* `BF_TEST_FADE=<s>,<r>,<g>,<b>,<to|from>,<secs>[;...]` (#266): screen fades of any colour, way
  and time (FUN_00069780's arguments, `Fade::start_colour`) started at those seconds of the game's
  clock (a time of 0 is one second: a script's `dur=0`); with `BF_MISSION_LOG` each is printed as
  it starts. Take04's whiteout is `0.2,255,255,255,to,0.5;0.7,255,255,255,from,0.5`, take03's red
  `11,191,0,0,to,1`, e34's 2.0 s from black `0,0,0,0,from,2` (it replaces the level's 1 s one).
  The scripts' code 120 calls the same (#390).

## Verified

`BF_MUTE=1 BF_BACKGROUND=1`, captures at 15 fps, the logs read and the frames set side by side
with the takes':

* **The path** (the first command above): CAMPAIGN TYPE, SELECT PROFILE, SELECT CAMPAIGN, ENTER
  NAME, SELECT DIFFICULTY and JOIN CAMPAIGN before and after A, against take01 at 8.6, 11.6, 17.0,
  20.0, 22.4, 31.5 and 34.5 s: the panels, titles, headings, buttons, descriptions, rows, keys,
  quadrants, pictures and legends at the take's places (the keyboard's keys, the quadrants' lines
  and Tex's picture to a unit); the take lists its saved CAMP001 and QUICK001 (the demo has none)
  and types its titles a little slower. Then "Saving..." / "Saving Campaign..." / "Saving..."
  over Campaign_Intro, the three movies, LOADING, the tutorial (the mission h_e26b9b3e, zone 0).
  At HARD (`down` on SELECT DIFFICULTY): `campaign/difficulty-setting -4 -> 0`.
* **SELECT MISSION** (#742; `BF_SAVES_DIR` with CAMP001 at progress 19 and
  `BF_MENU_PRESS="a@1;a@3;a@5;a@7;a@9;a@11;right@12.5;..."`): all 18 missions, their previews,
  names, days, planets, statuses, scores and the four icons against B2 (the order DNA, star,
  triangle, circle matches take05's contact sheet; the results' keys are the mission folders m00,
  m01 ...); the locked mission's dim preview and centered padlock against B3 (take06 48.8 s);
  the score line's escaped `(%d%%)` draws one `%` (a CAMP001 at progress 19 showed
  `Best Score: 2000 / 2000  (100%)`; take06's Available missions showed `(0%)`).
  The progress-4 list, its In Progress and Locked states, the start's own zone and the progress-4
  list (CAMP001 at 4, resuming m02_b) showed missions 1-3 Available, mission 4 In Progress and
  mission 5 Locked; its replay box from Cemetery Gates named "Hunting for Shadow", B went back
  to the list and A went on to JOIN CAMPAIGN. The start's own zone and the result merge are
  unit-tested (`a_selected_mission_starts_at_its_own_zone`, `a_mission_result_keeps_the_best_and_medals`).
* **QUICK CAMPAIGN and RESUME LAST** (#743): an empty saves folder draws RESUME LAST in the disabled
  style and A gives the error sound; QUICK CAMPAIGN makes QUICK001 at STANDARD and starts the
  tutorial; RESUME LAST on that folder starts its resume zone with no intermediate screen
  ([campaign.md](campaign.md) "Verified", the runs and the status lines).
* **The ending** (take12): the fade, MISSION SUCCESSFUL over the end camera, the pages and their
  lines at the take's places; Continue: mb02, Brutus_Intro_Final, LOADING, m01_a.
* **The squad's death** (take05, take10): the 3 s countdown, SQUAD KILLED with Objectives 0 / 2,
  Cash counting to $-3000 / $5040, Operatives Lost 1, "No DNA Found", its pages; Clone Squad: the
  tutorial again behind LOADING. B and X open the box.
* **The end view's colours** (#250): the end screen neither dims nor tints the world. As it opens
  FUN_001092e0 only cuts the view to the end camera, brings the letterbox in at once and fades
  from black over 1 s (FUN_00069780); the menu h_e8e14fcf has no full-screen picture (its three
  pictures are the 32-unit icons), and its texts and the title's fill are its only other
  drawing. The tester's lower-left patch ((0, 300)-(100, 380), the demo's (83, 78, 72) against
  take05's (58, 51, 22)) isn't the same picture: the takes' end view has a grass mound with
  yellow plants in its lower-left foreground where the demo's shows the lava pool, its embers
  and a dark rock (`BF_MAP=tutorial BF_TEST_GOTO=57.5,68.22,57.5,68.22 BF_TEST_DIE=3`, frame 140
  of a 15 fps capture, against take05 at 192 s: the far fence, cabin, tower and sandbags line up,
  the camera at take12's (-12.82, -5.63)). Where the two show the same thing the demo's world is
  bluer: the middle ground (57, 69, 77) against take05's (68, 68, 63) and take12's (56, 63, 60),
  the right-hand fence (39, 45, 72) against (38, 38, 51): the level's lighting, #181's.
* **A zone's end** (m01_a, its zone-trigger h_fd436c00 and false level-over h_ffc73ff3 fired):
  the fade, "Saving Campaign...", m01_b (zone 1 of the mission). In a saved campaign (#741, from the
  front end: [campaign.md](campaign.md) "Verified") "Saving..." (1 s), the unlocks' "Saving..." (0.5 s)
  and "Saving Campaign..." (1 s), over the fade and LOADING.
* **The sounds** (#761; `BF_SOUND_LOG=1` with the log read, as no run plays them aloud, and the
  sinks at Master 0 below): the
  tutorial's ending (the second command, the objectives fired as pickups.md does: `h_f0cac43d,10,2.5;
  h_065b02c7,10,2.6;h_065b02c7,10,2.7;h_065b02c7,10,2.8;h_f82e0ba6,ENTER_DETECTOR,4`): the tick
  from +0.07 s, the objectives icon's sound at +0.53 s, Y at 6 s finishing the cash's count ($3600
  of $5040 here, 7.1 s of counting) with its scroll and the tick released over 0.192 s, the
  scrolls at 8 and 10 s, A's h_0bb21169 "not in the loaded libraries: silent" and its select, then
  Continue. With the DNA canister taken first (pickups/dna-canisters.md's command) and
  `BF_END_PRESS="a@0.7;a@3"`: the objectives icon's sound by the clock at +0.53 s, A at 0.73 s
  finishing the count, the DNA icon's sound in the same frame, the tick released. The squad's death
  (the third command): the tick, Y at 5 s finishing the $-3000 count, Clone Squad with its select.
  The quit box over the count (`BF_END_PRESS="b@1;b@3;b@6;a@7"`): the tick held at 1 s, going on
  after Back at 3 s, held again at 6 s, Quit; no sound from B or the box. e16 (`BF_MAP=e16
  BF_TRIGGER_FIRE=h_e485be67,11,3`, its level-over: MISSION FAILED, nothing to count, so no tick):
  X's and A's h_0bb21169 at 0.90, the page scroll, Replay Mission. Under `BF_MUTE` the frames are
  main's (f4ed30d) to the pixel for the tutorial's ending through m01_a (2656 pictures), the DNA
  run (2518) and the squad's death (330); the quit box's differ, as they should, in the 45 frames
  between Back and the second box, in the summary's cash only (`$-705` where main's count ran on
  under the box to `$-1747`). `BF_SCHEDULE_DUMP=1` gives main's order in every schedule (745
  systems). After the review's round, merged with main 2387a00 (#643, #738): the tutorial's ending
  again main's to the pixel (2656 pictures), and the schedule main's (745 systems: the voices' log
  is added only under `BF_SOUND_LOG`).
* **The sounds' voices, unmuted and silent** (#761's review): the quit box over the count, the
  tutorial's ending and a Continue in the tick's release (`BF_END_PRESS="a@1;a@1.08"`), each without
  `BF_MUTE`, with a `BF_SETTINGS` file of `[audio]` `master = 0.0` (checked first, muted, with
  `BF_SOUND_PROBE=1`: every class's sink made at 0.000; in the runs every voice's line says `gain
  0.00` and none is untagged), `BF_BACKGROUND=1`, `BF_SOUND_LOG=1` and `BF_AUDIO_LOG=1`. The box: the
  tick's voice made at +0.07 s with its sink, playing; at the B (1 s) its sink paused, read back so
  and listed paused; after Back (3 s) playing; at the second B (6 s) paused (`BF_AUDIO_LOG`: 6 sinks,
  5 playing); after Quit no end screen voice in the front end (`Menu`). The ending: Y at 6 s finishes
  the count, the tick released, its `own` 0.0454 (-20.8 dB) and 0.0041 (-41.7 dB) at 0.067 and
  0.133 s into the release (the capture's 15 fps), the voice despawned at its end (0.2 s, past the
  0.192) and gone from the list. The Continue at 1.13 s, 0.067 s into the release: the tick's voice
  and the first A's select gone in the next state (`Briefing`), and none in the front end, LOADING
  or m01_a after. A Continue's select is despawned in the frame it's made (the state changes after
  `PreUpdate`), so it never gets a sink. How they sound is not checked here: the product owner's
  ear, after the merge.
* **The level's start fade** (#266; `BF_MAP=tutorial BF_CAPTURE_FPS=60 BF_CAPTURE_FRAMES=100`
  with and without `BF_NO_FADE=1`, the mean luma of each frame over the other's): the ratio is the
  line k = (frame + 1) / 60 to 0.013 (rms 0.0055; fitted 0.998 x t + 0.013, 1 at 0.989 s), frame 0
  at 0.017, frame 59 at 1.000; against take01's `luma / plateau` at the same levels (k 0.1, 0.25,
  0.5, 0.75, 1.0: the demo's frames 5, 14, 29, 44, 59 beside take01 at 269.983, 270.000, 270.183,
  270.467, 270.733 s) the same shot, the gate wall's, the sentry, the cliff and the sky, rising
  from black, the letterbox's bars in both. The fade's end on, the frames are the no-fade run's
  pixel for pixel; the title card's phases are the same (see above). With `BF_CAPTURE_EARLY=1`
  the cover's frames 0-23 (the ring), then the ramp from frame 24 (2.1 of the plateau's 47.1), 30
  frames to the plateau at 30 a second: no unfaded frame between. Through the front end's
  campaign path (the first command, `BF_CAPTURE_FPS=30`): the three movies skipped, LOADING, the
  tutorial's ramp 2.1 to 47.1 in 30 frames. sdm_e34 straight away: 2.4 to 54.4 in 30 frames. The
  tutorial's ending and Continue (`BF_END_PRESS="a@1;a@3"`, the objectives fired as pickups.md
  does): the level's 0.5 s fade and its stall, the end screen's 1 s fade from black, the end screen,
  mb02 and Brutus_Intro_Final skipped, m01_a's ramp at 15 a second 3.3 to 57.9 in 15 frames.
  **m01_a** (`BF_MAP=m01_a`, take12 at 579.38-580.33 s): the same shot (the walkway's pipe and
  the jungle) fading in at matching levels; the demo's mean luma against its no-fade run is below
  the line in the first half (0.12 at k 0.18, 0.44 at 0.50, 0.79 at 0.82, 0.979 at 0.98; at most
  0.075 below, rms 0.044): the linear-light black's known error on a dark picture (`GREY` 0.30 is
  the tutorial's end view's fit). Computed on the demo's own frames, the largest error of the
  mean luma ratio is -0.07 (where the picture is at 30% of its brightness) with GREY 0.30 on this
  picture and +0.033 with 0.15, and 0.009 on the tutorial's with 0.30: an exact multiply in the
  game's gamma values isn't a blend of the linear light, and the best GREY follows the picture's
  mean (about 1.6 x its mean luma). The frames 0-12 at 60 a second show the HUD fading with the
  letterbox's bars coming in (menu.md's "not fixed" on m01_a): that is the game's own, the view's
  amount is 0.20 at clk 100 ms and 0.50 at 252 (#232's take02) and take12's picture has the bars
  coming in through its fade too (above); the take's first lit frame is already at clk about
  0.18 s with the bars at 0.18 and the HUD at 0.64 alpha, hardly lit under the fade, so it
  never shows it. Clone Squad (`BF_END_PRESS="a@0.5;a@1.0"`, 30 a second): the menu hidden at the
  frame after A (luma 52.5 to 47.0), then 47.0 to 0.0 in 30 frames, 0.0 for two frames, the
  restarted tutorial's ramp 2.3 to 56.7 in 30 frames (take05: 33.3 to 0.06 in 1.05 s with the
  menu gone, black, the new squad's fade 1.08 s). The editor (`--edit`) starts at its full
  brightness (78.0 in the frames checked): no fade in edit mode.
* **Regressions**: the main menu, SELECT MISSION and a deathmatch map from it (`BF_MENU_GO`),
  sdm_e34 straight away, the editor (`--edit`), `BF_MOVIES=m00` with its subtitles. Unit tests
  (`cargo test --bin bf_play`): the end screen's count, the keyboard's layout, the records'
  widths, and (#266) the level start's, the choice's and a colour's fades, the quad's blend for
  black, white and red, and BF_TEST_FADE's list.
* **Carried squad (#231)**: m01_a's zone's end wrote Tex's slot and the store, saved the campaign
  at m01_b, and m01_b's start restored them into Tex's body (weapon slot 2, clips [17, 5], hit
  points 61 of 115, selection Medkit), with the store and reserve merged; a saved campaign resumed
  at m01_b with a dead slot removed the dead member and skipped both placements' inventories.
  The runs are in [campaign.md](campaign.md) "Verified" (the carried squad in play).

## Not done, or guessed

* Saving (#27): the campaigns (#741: at START, a zone's end and a successful mission's end), the DNA
  unlocks (#739, after the campaign's save when it wrote) and the player profiles (#744) are written;
  QUICK CAMPAIGN and RESUME LAST (#743) are done (the free-blocks test dropped on PC). What
  is Reloaded's own in the profiles is said in [saves.md](saves.md) "Player profiles" (the last profile
  saved whenever the profile in force changes, and with the campaign at JOIN CAMPAIGN's START; B on
  PROFILE OPTIONS back to SELECT PROFILE on the new profile; the select sound on the boxes' opening and
  A). ENTER NAME draws no caret after a name being typed, where the game's blinks after it (take04 7.0 to
  9.0 s, the profile's; the campaign's is the same keyboard item). The front end's save stalls (half a
  second after DONE and after START) aren't reproduced; the end screen's is, as a fitted wait. The zone's
  end's status lines are the code's (no take films one).
* Clone Squad restarts the zone: the flags carry on as they are, the cash and Operatives Lost
  start again with the level's new record. The game reclones the squad at its last save point
  in the same level, its record kept (#41), with no LOADING screen and black for 0.05 s between
  the two fades (take05); the demo's stand-in shows LOADING and the cover in between.
* The 1 s fade an end screen choice starts (FUN_00085200 -> FUN_00069780(1.0) at 0x85304) is run
  for Clone Squad only, as the game shows it (#266, "A level's start"). take12's Continue and
  take10's Quit never show one (take12 shows the end screen until 413.58 s, A at 413.4 s, then
  black at once, mb02's first frame at 413.73 s and the movie's own fade-in over 0.5 s; Replay
  isn't filmed), and the demo cuts to the movie (black, fading in) the frame after A. Why is
  open ("A level's start"). The 0.17-0.24 s between a press
  and the picture changing in the takes (A at 413.408 s, the picture gone at 413.60 s; take10 A at
  226.43, gone at 226.67 s) is the console's input and display latency, not reproduced.
* The level start's first 0.5 s of black (the first update's long frames, above) and the picture's
  lag behind the clock in the takes' first lit frames aren't reproduced; nor is the black before
  LOADING's ring (1.1-3 s after the last movie), the load's.
* **The fade's blend** is linear-light (`GREY` 0.30), a fit; #379 (the stored-value blend) is
  the fix. What the tester measured of it, beside the m01_a figure above (the mean luma up to 0.07
  under the line at mid-ramp):
  * the black fade is not a uniform multiply as the game's is (take01's every pixel is the same
    fraction of itself): per pixel the ratio depends on the pixel's level, at k 0.25 0.13 of a
    dark pixel against 0.32 of a bright one;
  * a fade to a colour is fitted for a darker grey (`GREY_COLOUR` 0.12); the "within 0.04 (white)
    and 4.1 of 255 (red)" above are whole-frame means. Measured apart, the picture's red lags the
    game's blend by up to 9.9 (rms 5.1), and the letterbox bars lead it: by up to 0.139 of
    progress in the white fade (35 of 255) and up to 22 red in the red fade (a black pixel isn't
    in the fit); take04's bars track its picture;
  * the takes' first lit frame is already at k 0.05-0.17, a visible ramp of about 0.85-0.9 s; the
    demo's starts at one frame's k and runs the whole second.
  An exact gamma-space multiply with alpha blending is impossible, and a shader pass would
  darken the menus drawn over the fade (the end screen, the panels, the status line) as well.
* The scripts' fades (code 120: 0x1761e5) run since #390, through `Fade::start_script`
  ([cutscenes.md](cutscenes.md) "The screen fade"). On m09_b_startup's own red fade (the real
  script, the letterbox in) the blend's errors against the game's `(1 - a) v + a c`, on the mean
  over the bars and over the rest of the frame: the bars' R up to +18 early (k 0.13-0.27), the
  rest's R up to -22 late (k 0.27-0.33), G and B within 3.7 (a single bright pixel 25 off); the
  black fade-ins of e34 and m09_b up to 0.023 and 0.059 under the line of the mean luma; the
  white-out within 0.025 of the line. `BF_TEST_FADE` still tries colours and times without a
  script.
* **A fade's first frame.** The game draws every FUN_00069780 fade at k = 0 in its first frame:
  the call stores the app clock and the same step's draw reads it (FUN_00068d20 adds the step to
  the clock, runs the update, then FUN_00069390 draws). The demo does this for a script's 120
  only (`Fade::start_script`, #390: e34's first frame in sight is black, then one frame's k).
  The end fade (`END_FADE`), the zone end's (`ZONE_FADE`), an end screen choice's
  (`CHOICE_FADE`), the end screen's opening fade, `BF_TEST_FADE`'s and the level's start
  (`LEVEL_FADE`) take the clock's step in the frame they start, so their first frame is one step
  in: up to 1/15 s at a capture's step, 1/60 s in play. The level's start one was left so by
  #266 (one frame's k at a capture's 15 fps, 0.067, is inside the takes' first lit frames at k
  0.05-0.17, above); moving the others to k = 0 is not done, and no take shows one at a frame's
  resolution.
* The DNA line names the DNA canister the squad took on the level (#228: "Confed Marine DNA" and
  its icon, as take12; [pickups.md](pickups.md), "DNA canisters"), not the save's
  campaign/save-game/dna-archetype, which isn't written (the session's +0xa4 at a zone's end,
  FUN_00083a50: not done, #741's notes); the end camera is the level's first
  (the game picks one with its random state); the mission's score isn't written to the flags; the
  music isn't stopped at the countdown (FUN_00179e10).
* The end screen's sounds (#761): the message box doesn't pause the game and its other sounds as
  the game's does (take10 is silent under it; only the tick is held). The count's first step is
  the frame's, where the game's first update takes 0.1 s after the save's stall (take12's $50 in
  its first frame), so the tick's stop and the icons come 0.1 s later in the count's time than
  take12's. A choice that leaves the map at once cuts its select at once (the game's plays for
  0.09 s). The pad's START doesn't work as A (the button item's mask 3). No run has played the
  sounds aloud: the loop, the hold under the box, the release's `own` and the voices' despawn are
  checked in the code and in the sinks at Master 0 (Verified), not by ear.
* Fits from take01: the keyboard's slots centred in the item, the keys 4 units smaller than their
  slots, the name's lavender box (199 199 254) and the selected key's pulse (1 s; the code isn't
  traced); the quadrants' borders for their missing texture; the JOIN profile name in its normal
  colour (a static text elsewhere takes its disabled one).
* The game's menu path has no mouse: the keys and the pad drive it. Reloaded's own mouse support on
  every screen of the campaign path (invisible targets over the controls: pointing picks, a click
  acts as A or does the legend's button; [menu.md](menu.md) "The campaign path") is described there.
